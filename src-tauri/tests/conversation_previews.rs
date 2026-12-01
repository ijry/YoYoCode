//! Exercise the production preview hub without compiling unrelated library unit tests.
#![cfg(feature = "test-utils")]
#[path = "../src/web/preview_projection.rs"]
mod projection;
use codeg_lib::acp::AcpEvent;
use codeg_lib::web::conversation_previews::PreviewHub;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use std::sync::Arc;

fn text(value: &str) -> AcpEvent {
    AcpEvent::ContentDelta {
        text: value.into(),
        parent_tool_use_id: None,
    }
}
fn complete() -> AcpEvent {
    AcpEvent::TurnComplete {
        session_id: "s".into(),
        stop_reason: "end_turn".into(),
        agent_type: "codex".into(),
    }
}

#[test]
fn preview_coalesces_sessions_and_scopes_changes() {
    let hub = PreviewHub::default();
    hub.observe(1, &text("first"));
    hub.observe(2, &text("other"));
    hub.observe(1, &text(" last"));
    let (cursor, rows) = hub.changes(&[1], 0);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].text, "first last");
    assert!(hub.changes(&[1], cursor).1.is_empty());
    assert_eq!(hub.changes(&[2], 0).1[0].text, "other");
}

#[test]
fn preview_bounds_unicode_tail_and_normalizes_whitespace() {
    let hub = PreviewHub::default();
    hub.observe(1, &text(&"中".repeat(200)));
    hub.observe(1, &text("\n  hello\tworld"));
    let rows = hub.changes(&[1], 0).1;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].text.chars().count(), 128);
    assert!(rows[0].text.ends_with(" hello world"));
}

#[test]
fn preview_does_not_leak_thinking_or_child_output_and_survives_completion() {
    let hub = PreviewHub::default();
    hub.observe(1, &text("visible"));
    let before = hub.changes(&[1], 0).0;
    hub.observe(
        1,
        &AcpEvent::Thinking {
            text: "secret".into(),
            parent_tool_use_id: None,
        },
    );
    hub.observe(
        1,
        &AcpEvent::ContentDelta {
            text: "child".into(),
            parent_tool_use_id: Some("tool".into()),
        },
    );
    hub.observe(1, &complete());
    assert_eq!(hub.changes(&[1], 0).1[0].text, "visible");
    assert!(hub.changes(&[1], before).1.is_empty());
    hub.observe(1, &text("new turn"));
    assert_eq!(hub.changes(&[1], before).1[0].text, "new turn");
}
#[tokio::test]
async fn preview_persists_without_changing_conversation_sort_time() {
    use codeg_lib::db::test_helpers::{fresh_in_memory_db, seed_conversation, seed_folder};
    use codeg_lib::models::agent::AgentType;
    let db = fresh_in_memory_db().await;
    let folder = seed_folder(&db, "/preview-test").await;
    let id = seed_conversation(&db, folder, AgentType::Codex).await;
    let timestamp = || {
        Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "SELECT CAST(updated_at AS TEXT) AS stamp FROM conversation WHERE id = ?",
            [id.into()],
        )
    };
    let before: String = db
        .conn
        .query_one(timestamp())
        .await
        .unwrap()
        .unwrap()
        .try_get("", "stamp")
        .unwrap();
    let hub = Arc::new(PreviewHub::default());
    hub.start(db.conn.clone());
    hub.observe(id, &text("durable final"));
    hub.observe(id, &complete());
    hub.flush().await.unwrap();
    let reloaded = Arc::new(PreviewHub::default());
    reloaded.start(db.conn.clone());
    let rows = reloaded.snapshot(&[id, id + 10000]).await.unwrap().1;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].text, "durable final");
    let after: String = db
        .conn
        .query_one(timestamp())
        .await
        .unwrap()
        .unwrap()
        .try_get("", "stamp")
        .unwrap();
    assert_eq!(before, after);
}

#[tokio::test]
async fn preview_snapshot_then_changes_never_requires_full_attach() {
    let hub = Arc::new(PreviewHub::default());
    hub.observe(1, &text("first"));
    let mut scope = hub.subscribe(vec![1]);
    assert_eq!(scope.snapshot().await.unwrap()[0].text, "first");
    hub.observe(2, &text("not in scope"));
    hub.observe(1, &text(" last"));
    assert_eq!(scope.changes()[0].text, "first last");
    assert!(scope.changes().is_empty());
    drop(scope);
    assert_eq!(hub.changes(&[2], 0).1[0].text, "not in scope");
}

#[tokio::test]
async fn canonical_events_update_previews_without_global_text_broadcast() {
    use codeg_lib::acp::SessionState;
    use codeg_lib::models::agent::AgentType;
    use codeg_lib::web::event_bridge::{emit_with_state, EventEmitter, WebEventBroadcaster};
    let broadcaster = Arc::new(WebEventBroadcaster::new());
    let mut global = broadcaster.subscribe();
    let emitter = EventEmitter::test_web_only(Arc::clone(&broadcaster));
    let state = Arc::new(tokio::sync::RwLock::new(SessionState::new(
        "preview-pipeline".into(),
        AgentType::Codex,
        None,
        "test".into(),
        None,
    )));
    state.write().await.conversation_id = Some(12);
    emit_with_state(&state, &emitter, text("live without attach")).await;
    assert_eq!(
        broadcaster.previews.changes(&[12], 0).1[0].text,
        "live without attach"
    );
    assert!(
        global.try_recv().is_err(),
        "preview text must never use the global firehose"
    );
    emit_with_state(&state, &emitter, complete()).await;
    assert_eq!(
        broadcaster.previews.changes(&[12], 0).1[0].text,
        "live without attach"
    );
}
