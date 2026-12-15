use super::*;
use crate::db::service::message_queue_control_service as control;
use crate::db::test_helpers;

fn input(id: &str) -> QueueItemInput {
    QueueItemInput {
        id: id.into(),
        draft_json: serde_json::json!({
            "displayText": id,
            "blocks": [{"type":"text","text":id}, {"type":"image","data":"base64-image","mimeType":"image/png"}],
            "attachments": [{"path":"/repo/context.txt"}]
        }).to_string(),
        mode_id: Some("plan".into()),
        adopt_send_time_mode: true,
    }
}

async fn copy(db: &DatabaseConnection, source: &str, target: &str) -> Result<(), DbError> {
    let txn = write_transaction(db).await?;
    copy_for_continuation_on(&txn, source, target).await?;
    txn.commit().await?;
    Ok(())
}

async fn prompt(db: &DatabaseConnection, owner: &str, text: &str) -> control::QueueTurnAttempt {
    let draft =
        serde_json::json!({"displayText": text, "blocks": [{"type": "text", "text": text}]});
    control::begin_attempt(db, owner, "connection", text, &draft.to_string(), None)
        .await
        .unwrap()
}

async fn settle(db: &DatabaseConnection, attempt: control::QueueTurnAttempt, success: bool) {
    control::complete_attempt(
        db,
        &control::QueueTurnCompletion {
            attempt_id: attempt.id,
            owner_id: attempt.owner_id,
            success,
            cancelled: false,
            user_cancelled: false,
            error: (!success).then(|| "session_turn_limit_exceeded".into()),
        },
    )
    .await
    .unwrap();
}

async fn finish_first_prompt(db: &DatabaseConnection, owner: &str) {
    let first = prompt(db, owner, "continue in a new session").await;
    settle(db, first, true).await;
}

#[tokio::test]
async fn continuation_copies_drafts_order_schedule_modes_and_item_pause_without_moving_source() {
    let db = test_helpers::fresh_in_memory_db().await;
    save(
        &db.conn,
        "42",
        vec![input("later"), input("paused"), input("next")],
    )
    .await
    .unwrap();
    set_schedule(
        &db.conn,
        "42",
        "later",
        Some(Utc::now() + chrono::Duration::hours(2)),
    )
    .await
    .unwrap();
    set_paused(&db.conn, "42", "paused", true).await.unwrap();
    let original = list(&db.conn, "42").await.unwrap();
    copy(&db.conn, "42", "43").await.unwrap();
    let copied = list(&db.conn, "43").await.unwrap();
    assert_eq!(copied.len(), 3);
    for (old, new) in original.iter().zip(&copied) {
        assert_ne!(old.id, new.id);
        assert_eq!(old.draft_json, new.draft_json);
        assert_eq!(old.mode_id, new.mode_id);
        assert_eq!(old.adopt_send_time_mode, new.adopt_send_time_mode);
        assert_eq!(old.scheduled_at, new.scheduled_at);
        assert_eq!(old.delivery_state, new.delivery_state);
    }
    let after = list(&db.conn, "42").await.unwrap();
    assert_eq!(
        serde_json::to_value(&original).unwrap(),
        serde_json::to_value(after).unwrap()
    );
    assert!(claim_next(&db.conn, "43", "too-early")
        .await
        .unwrap()
        .is_none());
    finish_first_prompt(&db.conn, "43").await;
    let claim = claim_next(&db.conn, "43", "after-continuation")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claim.item.draft_json, original[2].draft_json);
}

#[tokio::test]
async fn continuation_never_replays_delivered_items_or_reuses_execution_credentials() {
    let db = test_helpers::fresh_in_memory_db().await;
    let states = [
        "claimed",
        "sending",
        "failed",
        "uncertain",
        "submitted",
        "removed",
    ];
    save(&db.conn, "42", states.iter().map(|s| input(s)).collect())
        .await
        .unwrap();
    for state in states {
        db.conn.execute_raw(Statement::from_sql_and_values(DbBackend::Sqlite,
            "UPDATE message_queue_item SET delivery_state=?,claim_token='old-token',last_error='old-error' WHERE owner_id='42' AND item_uid=?",
            vec![state.into(), state.into()])).await.unwrap();
    }
    control::begin_attempt(&db.conn, "42", "old-connection", "old-message", "{}", None)
        .await
        .unwrap();
    let source_control = control::get_state(&db.conn, "42").await.unwrap();
    copy(&db.conn, "42", "43").await.unwrap();
    let copied = list(&db.conn, "43").await.unwrap();
    assert_eq!(copied.len(), 4);
    assert_eq!(
        copied
            .iter()
            .map(|item| item.delivery_state.as_deref())
            .collect::<Vec<_>>(),
        vec![
            Some("uncertain"),
            Some("uncertain"),
            Some("failed"),
            Some("uncertain")
        ]
    );
    let rows = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq("43"))
        .all(&db.conn)
        .await
        .unwrap();
    assert!(rows.iter().all(|row| row.claim_token.is_none()));
    let state = control::get_state(&db.conn, "43").await.unwrap();
    assert!(state.active_attempt_id.is_none());
    assert!(state.failed_attempt_id.is_none());
    let attempts = db
        .conn
        .query_one_raw(Statement::from_string(
            DbBackend::Sqlite,
            "SELECT COUNT(*) AS n FROM message_queue_attempt WHERE owner_id='43'".to_owned(),
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(attempts.try_get::<i64>("", "n").unwrap(), 0);
    assert_eq!(
        control::get_state(&db.conn, "42")
            .await
            .unwrap()
            .active_attempt_id,
        source_control.active_attempt_id
    );
    finish_first_prompt(&db.conn, "43").await;
    assert!(claim_next(&db.conn, "43", "must-not-replay")
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn continuation_preserves_manual_and_error_pauses_after_a_successful_initial_turn() {
    let db = test_helpers::fresh_in_memory_db().await;
    for (index, (status, hold, expected_hold)) in [
        ("open", Some("manual_pause"), "manual_pause"),
        ("paused", Some("manual_pause"), "manual_pause"),
        ("paused", None, "continuation_error"),
        ("resume_requested", None, "continuation_error"),
        ("resuming", Some("manual_stop"), "continuation_error"),
    ]
    .into_iter()
    .enumerate()
    {
        let source = format!("source-{index}");
        let target = format!("target-{index}");
        save(&db.conn, &source, vec![input("task")]).await.unwrap();
        db.conn.execute_raw(Statement::from_sql_and_values(DbBackend::Sqlite,
            "INSERT INTO message_queue_state(owner_id,status,hold,failed_attempt_id,error,revision,updated_at) VALUES(?,?,?,'old-attempt','old-error',9,?)",
            vec![source.clone().into(), status.into(), hold.into(), Utc::now().to_rfc3339().into()])).await.unwrap();
        copy(&db.conn, &source, &target).await.unwrap();
        let copied = control::get_state(&db.conn, &target).await.unwrap();
        assert_eq!(copied.hold.as_deref(), Some(expected_hold));
        assert!(copied.active_attempt_id.is_none());
        assert!(copied.failed_attempt_id.is_none());
        finish_first_prompt(&db.conn, &target).await;
        assert!(!control::can_drain(&db.conn, &target).await.unwrap());
        control::release_hold(&db.conn, &target).await.unwrap();
        assert!(claim_next(&db.conn, &target, "resumed")
            .await
            .unwrap()
            .is_some());
        assert_eq!(
            control::get_state(&db.conn, &source).await.unwrap().status,
            if status == "resume_requested" {
                "paused"
            } else {
                status
            }
        );
    }
}

#[tokio::test]
async fn a_successful_compact_after_a_new_error_releases_only_the_inherited_error_pause() {
    for manually_paused in [false, true] {
        let db = test_helpers::fresh_in_memory_db().await;
        let db = &db.conn;
        save(db, "42", vec![input("later")]).await.unwrap();
        if manually_paused {
            control::pause_queue(db, "42").await.unwrap();
        }
        settle(db, prompt(db, "42", "original").await, false).await;
        copy(db, "42", "43").await.unwrap();
        finish_first_prompt(db, "43").await;
        assert!(!control::can_drain(db, "43").await.unwrap());

        settle(db, prompt(db, "43", "next task").await, false).await;
        let compact = prompt(db, "43", "/compact").await;
        assert!(compact.pause_lifted);
        save(db, "43", vec![input("继续")]).await.unwrap();
        assert!(claim_next(db, "43", "during").await.unwrap().is_none());
        settle(db, compact, true).await;

        let next = claim_next(db, "43", "after").await.unwrap();
        if manually_paused {
            assert!(next.is_none(), "an explicit pause survives /compact");
        } else {
            assert_eq!(next.expect("resume after /compact").item.id, "继续");
        }
        assert!(claim_next(db, "42", "old-copy").await.unwrap().is_none());
    }
}

#[tokio::test]
async fn a_legacy_manual_pause_survives_successful_compact_until_explicit_release() {
    let db = test_helpers::fresh_in_memory_db().await;
    let db = &db.conn;
    save(db, "42", vec![input("later")]).await.unwrap();
    settle(db, prompt(db, "42", "original failure").await, false).await;
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "UPDATE message_queue_state SET hold='manual_pause' WHERE owner_id='42'",
        vec![],
    ))
    .await
    .unwrap();

    // Older versions used manual_pause for both user pauses and inherited
    // error barriers. Keep that ambiguous hold rather than guessing its origin.
    let compact = prompt(db, "42", "/compact").await;
    assert!(compact.pause_lifted);
    assert!(!control::can_drain(db, "42").await.unwrap());
    settle(db, compact, true).await;

    let state = control::get_state(db, "42").await.unwrap();
    assert_eq!(state.hold.as_deref(), Some(control::HOLD_MANUAL_PAUSE));
    assert!(!control::can_drain(db, "42").await.unwrap());
    assert_eq!(list(db, "42").await.unwrap()[0].delivery_state, None);

    control::release_hold(db, "42").await.unwrap();
    assert!(control::can_drain(db, "42").await.unwrap());
    // Do not claim or execute the queued item here: this only verifies that an
    // explicit user release restores the drainable state.
}

#[tokio::test]
async fn an_inherited_error_survives_another_copy_and_a_failed_compact_with_continue_queued() {
    let db = test_helpers::fresh_in_memory_db().await;
    let db = &db.conn;
    settle(db, prompt(db, "42", "original").await, false).await;
    copy(db, "42", "43").await.unwrap();
    finish_first_prompt(db, "43").await;
    copy(db, "43", "44").await.unwrap();
    finish_first_prompt(db, "44").await;
    assert!(!control::can_drain(db, "44").await.unwrap());

    settle(db, prompt(db, "44", "next task").await, false).await;
    let compact = prompt(db, "44", "/compact").await;
    save(db, "44", vec![input("继续")]).await.unwrap();
    settle(db, compact, false).await;
    assert_eq!(control::get_state(db, "44").await.unwrap().status, "paused");
    assert!(claim_next(db, "44", "early").await.unwrap().is_none());

    settle(db, prompt(db, "44", "try again").await, true).await;
    assert!(claim_next(db, "44", "retry").await.unwrap().is_some());
    assert!(!control::can_drain(db, "43").await.unwrap());
}

#[tokio::test]
async fn continuation_rolls_back_items_if_copying_control_state_fails() {
    let db = test_helpers::fresh_in_memory_db().await;
    save(&db.conn, "42", vec![input("task")]).await.unwrap();
    db.conn.execute_unprepared("CREATE TRIGGER reject_copy BEFORE INSERT ON message_queue_state WHEN NEW.owner_id='43' BEGIN SELECT RAISE(ABORT,'test failure'); END").await.unwrap();
    assert!(copy(&db.conn, "42", "43").await.is_err());
    assert!(list(&db.conn, "43").await.unwrap().is_empty());
    assert_eq!(list(&db.conn, "42").await.unwrap().len(), 1);
}

#[tokio::test]
async fn continuation_refuses_to_overwrite_an_existing_queue_or_itself() {
    let db = test_helpers::fresh_in_memory_db().await;
    save(&db.conn, "42", vec![input("old")]).await.unwrap();
    save(&db.conn, "43", vec![input("new")]).await.unwrap();
    assert!(copy(&db.conn, "42", "42").await.is_err());
    assert!(copy(&db.conn, "42", "43").await.is_err());
    assert_eq!(list(&db.conn, "43").await.unwrap()[0].id, "new");
}

#[tokio::test]
async fn continuation_keeps_the_old_queue_visible_but_prevents_double_dispatch() {
    let db = test_helpers::fresh_in_memory_db().await;
    save(&db.conn, "42", vec![input("task")]).await.unwrap();
    copy(&db.conn, "42", "43").await.unwrap();
    assert_eq!(list(&db.conn, "42").await.unwrap().len(), 1);
    assert!(!control::can_drain(&db.conn, "42").await.unwrap());
    finish_first_prompt(&db.conn, "42").await;
    assert!(!control::can_drain(&db.conn, "42").await.unwrap());
    assert_eq!(
        control::get_state(&db.conn, "42")
            .await
            .unwrap()
            .hold
            .as_deref(),
        Some(control::HOLD_MANUAL_PAUSE)
    );
}

#[tokio::test]
async fn continuation_withdraws_the_old_queued_recovery_before_it_can_start() {
    let db = test_helpers::fresh_in_memory_db().await;
    let old = control::begin_attempt(&db.conn, "42", "old", "old", "{}", None)
        .await
        .unwrap();
    control::complete_attempt(
        &db.conn,
        &control::QueueTurnCompletion {
            attempt_id: old.id.clone(),
            owner_id: "42".into(),
            success: false,
            cancelled: false,
            user_cancelled: false,
            error: Some("error".into()),
        },
    )
    .await
    .unwrap();
    control::request_continue(&db.conn, "42", &old.id)
        .await
        .unwrap();
    copy(&db.conn, "42", "43").await.unwrap();
    assert!(control::pending_recoveries(&db.conn)
        .await
        .unwrap()
        .is_empty());
    assert!(
        control::begin_attempt(&db.conn, "42", "late", "late", "{}", Some(&old.id))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn an_empty_continuation_accepts_later_enqueues_after_its_initial_turn() {
    let db = test_helpers::fresh_in_memory_db().await;
    copy(&db.conn, "42", "43").await.unwrap();
    assert!(list(&db.conn, "43").await.unwrap().is_empty());
    finish_first_prompt(&db.conn, "43").await;
    save(&db.conn, "43", vec![input("later")]).await.unwrap();
    assert!(claim_next(&db.conn, "43", "new-task")
        .await
        .unwrap()
        .is_some());
}
