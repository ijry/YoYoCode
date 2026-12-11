//! Exercise the production preview hub without compiling unrelated library unit tests.
#![cfg(feature = "test-utils")]
use codeg_lib::acp::{types::TurnCompletionOrigin, AcpEvent};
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
        origin: TurnCompletionOrigin::Prompt,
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
fn preview_includes_exposed_thinking_and_child_text_and_stops_without_losing_tail() {
    let hub = PreviewHub::default();
    hub.observe(
        1,
        &AcpEvent::Thinking {
            text: "checking".into(),
            parent_tool_use_id: None,
        },
    );
    let thinking = hub.changes(&[1], 0).1;
    assert_eq!(thinking[0].kind, "thinking");
    assert!(thinking[0].text.contains("checking"));
    hub.observe(
        1,
        &AcpEvent::ContentDelta {
            text: "child output".into(),
            parent_tool_use_id: Some("tool".into()),
        },
    );
    let before = hub.changes(&[1], 0);
    assert!(before.1[0].text.contains("子智能体"));
    assert!(before.1[0].text.ends_with("child output"));
    hub.observe(1, &complete());
    let stopped = hub.changes(&[1], before.0).1;
    assert_eq!(stopped[0].text, before.1[0].text);
    let wire = serde_json::to_value(&stopped[0]).unwrap();
    assert_eq!(wire["active"], false);
    hub.observe(1, &text("new turn"));
    assert_eq!(hub.changes(&[1], before.0).1[0].text, "new turn");
}

#[test]
fn tool_updates_show_safe_identity_and_status_not_raw_payloads() {
    let hub = PreviewHub::default();
    let event: AcpEvent = serde_json::from_value(serde_json::json!({
        "type":"tool_call", "tool_call_id":"t", "title":"exec_command", "kind":"execute", "status":"in_progress",
        "raw_input":"API_KEY=secret", "raw_output":"huge secret output"
    })).unwrap();
    hub.observe(1, &event);
    let row = hub.changes(&[1], 0).1.remove(0);
    assert_eq!(row.kind, "tool");
    assert!(row.text.contains("exec_command"));
    assert!(!row.text.contains("secret"));
    let update: AcpEvent = serde_json::from_value(serde_json::json!({
        "type":"tool_call_update", "tool_call_id":"t", "status":"completed"
    }))
    .unwrap();
    hub.observe(1, &update);
    assert!(hub.changes(&[1], row.revision).1[0]
        .text
        .ends_with("exec_command · 已完成"));
    let cursor = hub.changes(&[1], 0).0;
    hub.observe(1, &update);
    assert!(hub.changes(&[1], cursor).1.is_empty());
}

#[test]
fn execution_events_and_child_sessions_flow_to_the_parent_without_attach() {
    let hub = PreviewHub::default();
    let events = [
        serde_json::json!({"type":"delegation_started", "parent_connection_id":"p", "parent_tool_use_id":"t", "child_connection_id":"c", "child_conversation_id":2, "agent_type":"codex", "task_preview":"test", "task_id":"task"}),
        serde_json::json!({"type":"async_task", "delta":{"task_id":"bg", "spawned":true, "name":"build", "state":"running"}}),
        serde_json::json!({"type":"plan_update", "entries":[{"content":"run checks", "priority":"high", "status":"in_progress"}]}),
        serde_json::json!({"type":"permission_request", "request_id":"r", "tool_call":{}, "options":[]}),
        serde_json::json!({"type":"permission_resolved", "request_id":"r"}),
        serde_json::json!({"type":"question_request", "question_id":"q", "questions":[]}),
        serde_json::json!({"type":"question_resolved", "question_id":"q"}),
        serde_json::json!({"type":"turn_retrying", "message":"retry", "attempt":2}),
    ];
    for event in events {
        let cursor = hub.changes(&[1], 0).0;
        hub.observe(1, &serde_json::from_value(event.clone()).unwrap());
        assert!(!hub.changes(&[1], cursor).1.is_empty(), "{event}");
    }
    hub.observe(
        2,
        &AcpEvent::Thinking {
            text: "child reasoning".into(),
            parent_tool_use_id: None,
        },
    );
    assert!(hub.changes(&[1], 0).1[0].text.ends_with("child reasoning"));
    hub.observe(2, &complete());
    let parent = serde_json::to_value(&hub.changes(&[1], 0).1[0]).unwrap();
    assert_eq!(parent["active"], true);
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
        .query_one_raw(timestamp())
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
        .query_one_raw(timestamp())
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
    use codeg_lib::acp::{emit::emit_with_state, SessionState};
    use codeg_lib::models::agent::AgentType;
    use codeg_lib::web::event_bridge::{EventEmitter, WebEventBroadcaster};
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

#[test]
fn metadata_only_subagent_progress_is_visible_and_duplicate_ticks_are_coalesced() {
    let hub = PreviewHub::default();
    let event: AcpEvent = serde_json::from_value(serde_json::json!({
        "type":"tool_call_update", "tool_call_id":"agent",
        "meta":{"grokSubagentProgress":{"toolCallCount":7}, "unrelated":"secret"}
    }))
    .unwrap();
    hub.observe(1, &event);
    let (cursor, rows) = hub.changes(&[1], 0);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].text.contains("7 次工具调用"));
    assert!(!rows[0].text.contains("secret"));
    hub.observe(1, &event);
    assert!(hub.changes(&[1], cursor).1.is_empty());
}

#[test]
fn async_usage_only_ticks_do_not_replay_the_same_execution_notice() {
    let hub = PreviewHub::default();
    let event: AcpEvent = serde_json::from_value(serde_json::json!({
        "type":"async_task", "delta":{"task_id":"bg", "spawned":true, "name":"build", "state":"running"}
    })).unwrap();
    hub.observe(1, &event);
    let cursor = hub.changes(&[1], 0).0;
    let tick: AcpEvent = serde_json::from_value(serde_json::json!({
        "type":"async_task", "delta":{"task_id":"bg", "spawned":false, "usage":{"total_tokens":30, "tool_uses":2, "duration_ms":100}}
    })).unwrap();
    hub.observe(1, &tick);
    assert!(hub.changes(&[1], cursor).1.is_empty());
}

#[test]
fn background_upserts_append_only_growth_then_stop_without_replaying_the_transcript() {
    let hub = PreviewHub::default();
    let event = |text: &str, outstanding: u32| -> AcpEvent {
        serde_json::from_value(serde_json::json!({
            "type":"background_activity", "session_id":"s", "watermark":10,
            "outstanding":outstanding, "turns":[{
                "id":"bg-1", "role":"assistant", "blocks":[{"type":"thinking", "text":text}],
                "timestamp":"2026-12-01T00:00:00Z"
            }]
        }))
        .unwrap()
    };
    hub.observe(1, &event("hello", 1));
    let cursor = hub.changes(&[1], 0).0;
    hub.observe(1, &event("hello", 1));
    assert!(hub.changes(&[1], cursor).1.is_empty());
    hub.observe(1, &event("hello world", 1));
    let row = &hub.changes(&[1], cursor).1[0];
    assert!(row.text.ends_with("hello world"));
    assert_eq!(row.kind, "thinking");
    hub.observe(1, &event("hello world", 0));
    assert_eq!(
        serde_json::to_value(&hub.changes(&[1], 0).1[0]).unwrap()["active"],
        false
    );
}

#[tokio::test]
async fn stopped_kind_is_persisted_and_reloaded_as_an_inactive_snapshot() {
    use codeg_lib::db::test_helpers::{fresh_in_memory_db, seed_conversation, seed_folder};
    use codeg_lib::models::agent::AgentType;
    let db = fresh_in_memory_db().await;
    let folder = seed_folder(&db, "/preview-kind").await;
    let id = seed_conversation(&db, folder, AgentType::Codex).await;
    let hub = Arc::new(PreviewHub::default());
    hub.start(db.conn.clone());
    hub.observe(
        id,
        &AcpEvent::Thinking {
            text: "final exposed reasoning".into(),
            parent_tool_use_id: None,
        },
    );
    hub.observe(id, &complete());
    hub.flush().await.unwrap();
    let cold = Arc::new(PreviewHub::default());
    cold.start(db.conn.clone());
    let row = &cold.snapshot(&[id]).await.unwrap().1[0];
    assert_eq!(row.kind, "thinking");
    assert_eq!(serde_json::to_value(row).unwrap()["active"], false);
}

#[test]
fn late_parented_chunks_do_not_resurrect_a_stopped_preview() {
    let hub = PreviewHub::default();
    hub.observe(1, &text("parent finished"));
    hub.observe(1, &complete());
    let cursor = hub.changes(&[1], 0).0;
    for event in [
        AcpEvent::ContentDelta {
            text: "late child reply".into(),
            parent_tool_use_id: Some("agent".into()),
        },
        AcpEvent::Thinking {
            text: "late child reasoning".into(),
            parent_tool_use_id: Some("agent".into()),
        },
    ] {
        hub.observe(1, &event);
        assert!(hub.changes(&[1], cursor).1.is_empty());
    }
    let background = |outstanding| -> AcpEvent {
        serde_json::from_value(serde_json::json!({
            "type":"background_activity", "session_id":"s", "watermark":10,
            "outstanding":outstanding, "turns":[{
                "id":"bg-late", "role":"assistant",
                "blocks":[{"type":"thinking", "text":"tracked background progress"}],
                "timestamp":"2026-12-01T00:00:00Z"
            }]
        }))
        .unwrap()
    };
    hub.observe(1, &background(1));
    let row = hub.changes(&[1], cursor).1.remove(0);
    assert!(row.active);
    assert!(row.text.ends_with("tracked background progress"));
    hub.observe(1, &background(0));
    assert!(!hub.changes(&[1], 0).1[0].active);
}

#[test]
fn delegated_lifecycle_drains_after_parent_turn_and_unbinds_child_output() {
    let hub = PreviewHub::default();
    for event in [
        serde_json::json!({"type":"delegation_child_running", "child_connection_id":"c", "running":true}),
        serde_json::json!({"type":"delegation_started", "parent_connection_id":"p", "parent_tool_use_id":"t", "child_connection_id":"c", "child_conversation_id":2, "agent_type":"codex", "task_preview":"test", "task_id":"task"}),
    ] {
        hub.observe(1, &serde_json::from_value(event).unwrap());
    }
    hub.observe(1, &complete());
    assert!(hub.changes(&[1], 0).1[0].active);
    // Broker emits the lifecycle edge before the terminal card event.
    hub.observe(
        1,
        &AcpEvent::DelegationChildRunning {
            child_connection_id: "c".into(),
            running: false,
        },
    );
    hub.observe(
        1,
        &serde_json::from_value(serde_json::json!({
            "type":"delegation_completed", "parent_connection_id":"p", "parent_tool_use_id":"t",
            "child_connection_id":"c", "child_conversation_id":2, "agent_type":"codex",
            "result":{"kind":"ok", "text_preview":"done", "duration_ms":1}
        }))
        .unwrap(),
    );
    assert!(!hub.changes(&[1], 0).1[0].active);
    let cursor = hub.changes(&[1], 0).0;
    hub.observe(2, &text("independent child turn"));
    assert!(hub.changes(&[1], cursor).1.is_empty());
}

#[test]
fn late_tool_status_updates_keep_a_settled_turn_inactive() {
    let hub = PreviewHub::default();
    hub.observe(1, &text("working"));
    hub.observe(
        1,
        &serde_json::from_value(serde_json::json!({
            "type":"tool_call", "tool_call_id":"last-tool", "title":"exec_command",
            "kind":"execute", "status":"in_progress"
        }))
        .unwrap(),
    );
    hub.observe(1, &complete());
    hub.observe(
        1,
        &serde_json::from_value(serde_json::json!({
            "type":"tool_call_update", "tool_call_id":"last-tool", "status":"completed"
        }))
        .unwrap(),
    );
    let row = hub.changes(&[1], 0).1.remove(0);
    assert!(row.text.ends_with("exec_command · 已完成"));
    assert!(!row.active, "a late status is not a new live turn");
}

#[test]
fn unknown_async_progress_does_not_create_a_phantom_running_preview() {
    let hub = PreviewHub::default();
    let tick: AcpEvent = serde_json::from_value(serde_json::json!({
        "type":"async_task", "delta":{"task_id":"unannounced", "spawned":false,
        "usage":{"total_tokens":30, "tool_uses":2, "duration_ms":100}}
    }))
    .unwrap();
    hub.observe(1, &tick);
    assert!(hub.changes(&[1], 0).1.is_empty());
    hub.observe(1, &text("done"));
    hub.observe(1, &complete());
    let cursor = hub.changes(&[1], 0).0;
    hub.observe(1, &tick);
    assert!(hub.changes(&[1], cursor).1.is_empty());
    assert!(!hub.changes(&[1], 0).1[0].active);
}
