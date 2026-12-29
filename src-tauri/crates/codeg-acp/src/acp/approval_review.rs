//! Fail-closed diagnostics for a provider-limited execution approval service.

use agent_client_protocol::schema::v1::{SessionUpdate, ToolCallStatus};
use serde_json::{json, Value};

use crate::acp::service_error::{
    agent_error_code, is_approval_review_turn_limit, APPROVAL_REVIEW_TURN_LIMIT_CODE,
    APPROVAL_REVIEW_TURN_LIMIT_MESSAGE,
};

use crate::acp::types::SessionFailureRecord;
use crate::models::agent::AgentType;

/// Inspect original adapter output, not a display-normalized/delta payload.
/// Only final Codex execution frames carrying the runtime rejection qualify.
/// codex-acp 1.12.0 can mislabel that rejection as completed.
pub(crate) fn failure_for_update(
    agent_type: AgentType,
    update: &SessionUpdate,
) -> Option<SessionFailureRecord> {
    if agent_type != AgentType::Codex {
        return None;
    }
    let (tool_call_id, output) = match update {
        SessionUpdate::ToolCall(call)
            if matches!(
                call.status,
                ToolCallStatus::Failed | ToolCallStatus::Completed
            ) =>
        {
            (call.tool_call_id.to_string(), call.raw_output.as_ref())
        }
        SessionUpdate::ToolCallUpdate(call)
            if matches!(
                call.fields.status,
                Some(ToolCallStatus::Failed | ToolCallStatus::Completed)
            ) =>
        {
            (
                call.tool_call_id.to_string(),
                call.fields.raw_output.as_ref(),
            )
        }
        _ => return None,
    };
    if tool_call_id.trim().is_empty() {
        return None;
    }
    let output = output?;
    // These are codex-acp's two result envelopes. Do not recursively search
    // arbitrary tool/user fields or normal command-output chunks for advice.
    let rejection = output.as_str().or_else(|| {
        output
            .get("output")
            .and_then(Value::as_str)
            .or_else(|| output.get("formatted_output").and_then(Value::as_str))
    })?;
    if !is_approval_review_turn_limit(rejection) {
        return None;
    }
    Some(turn_limit_failure(&tool_call_id))
}

/// Also used for a rejection delivered as an RPC error instead of a tool frame.
pub(crate) fn turn_limit_failure(incident_id: &str) -> SessionFailureRecord {
    SessionFailureRecord {
        id: format!("codeg:approval-review:{incident_id}"),
        revision: 1,
        category: "limit".into(),
        severity: "error".into(),
        title: "Execution approval blocked by the approval service's model-turn limit".into(),
        // The original rejection remains on the failed tool card. Use a
        // stable, path-free diagnostic here, never command arguments or a
        // misleading top-level main-session limit that could request replay.
        details: Some(
            json!({"error": {
                "code": APPROVAL_REVIEW_TURN_LIMIT_CODE,
                "message": APPROVAL_REVIEW_TURN_LIMIT_MESSAGE,
            }})
            .to_string(),
        ),
        actions: Vec::new(),
        resolved: false,
        echoed_in_reply: false,
        echoed_text: None,
    }
}

fn is_review_limit(record: &SessionFailureRecord) -> bool {
    [record.details.as_deref(), Some(record.title.as_str())]
        .into_iter()
        .flatten()
        .any(|text| agent_error_code(text).as_deref() == Some(APPROVAL_REVIEW_TURN_LIMIT_CODE))
}

/// Prefer this error at completion boundaries so a concurrent main-session
/// error cannot silently replace it with an automatically resumable failure.
pub(crate) fn blocking_failure<'a>(
    failures: impl IntoIterator<Item = &'a SessionFailureRecord>,
) -> Option<&'a SessionFailureRecord> {
    failures
        .into_iter()
        .find(|record| !record.resolved && record.severity == "error" && is_review_limit(record))
}

pub(crate) fn blocks_automatic_continuation<'a>(
    failures: impl IntoIterator<Item = &'a SessionFailureRecord>,
) -> bool {
    blocking_failure(failures).is_some()
}

/// An AIR adapter can report the same denial as a session-level error with
/// generic Retry/New Session actions. Keep its identity/revision but remove
/// actions that would replay an approval-rejected command.
pub(crate) fn normalize_failure(record: &mut SessionFailureRecord) {
    if record.severity != "error" || !is_review_limit(record) {
        return;
    }
    let diagnostic = turn_limit_failure(&record.id);
    record.category = diagnostic.category;
    record.title = diagnostic.title;
    record.details = diagnostic.details;
    record.actions.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn rejection() -> &'static str {
        include_str!("../../../../tests/fixtures/codex/approval-review-turn-limit.txt").trim()
    }

    fn frame(kind: &str, status: Option<&str>, output: Value) -> SessionUpdate {
        let mut frame = json!({
            "sessionUpdate": kind,
            "toolCallId": "exec-7",
            "title": "Run tests",
            "kind": "execute",
            "rawOutput": output,
        });
        if let Some(status) = status {
            frame["status"] = json!(status);
        }
        serde_json::from_value(frame).expect("valid ACP tool frame")
    }

    #[test]
    fn a_review_limit_becomes_a_terminal_failure_without_replay_actions() {
        for output in [
            json!(rejection()),
            json!({"output": rejection()}),
            json!({"formatted_output": rejection(), "exit_code": null}),
        ] {
            let update = frame("tool_call_update", Some("failed"), output);
            let failure = failure_for_update(AgentType::Codex, &update)
                .expect("approval-service failure must be visible outside the tool card");
            assert_eq!(failure.category, "limit");
            assert_eq!(failure.severity, "error");
            assert!(!failure.resolved);
            assert!(!failure.echoed_in_reply);
            assert!(
                failure.actions.is_empty(),
                "must never offer an automatic retry/new session"
            );
            assert!(failure.title.contains("approval"));
            let details: Value = serde_json::from_str(failure.details.as_deref().unwrap()).unwrap();
            assert_eq!(
                details["error"]["code"],
                "approval_review_turn_limit_exceeded"
            );
            assert!(details["error"]["message"]
                .as_str()
                .unwrap()
                .contains("not executed"));
            assert!(blocks_automatic_continuation([&failure]));
        }
    }

    #[test]
    fn complete_tool_frames_and_updates_share_one_incident_identity() {
        let complete = frame("tool_call", Some("failed"), json!({"output": rejection()}));
        let update = frame(
            "tool_call_update",
            Some("failed"),
            json!({"output": rejection()}),
        );
        let first = failure_for_update(AgentType::Codex, &complete).expect("complete frame");
        let replay = failure_for_update(AgentType::Codex, &update).expect("update frame");
        assert_eq!(
            first.id, replay.id,
            "replayed frames must not create a second incident"
        );
        assert_eq!(first.revision, replay.revision);
        assert!(first.revision >= 1);
    }

    #[test]
    fn an_old_adapter_completed_label_does_not_hide_a_runtime_rejection() {
        // codex-acp 1.12.0's looksLikeCommandFailure misses the literal
        // "exec_command failed: CreateProcess" prefix and says completed.
        for kind in ["tool_call", "tool_call_update"] {
            let update = frame(kind, Some("completed"), json!({"output": rejection()}));
            assert!(
                failure_for_update(AgentType::Codex, &update).is_some(),
                "runtime-authored rejection wins over the adapter's incorrect final status"
            );
        }
    }

    #[test]
    fn in_progress_and_statusless_frames_do_not_create_failures() {
        for status in [Some("in_progress"), Some("pending"), None] {
            let update = frame("tool_call_update", status, json!({"output": rejection()}));
            assert!(failure_for_update(AgentType::Codex, &update).is_none());
        }
    }

    #[test]
    fn non_codex_tools_and_arbitrary_output_are_not_reclassified() {
        let update = frame(
            "tool_call_update",
            Some("failed"),
            json!({"output": rejection()}),
        );
        for agent in [
            AgentType::ClaudeCode,
            AgentType::Gemini,
            AgentType::OpenCode,
        ] {
            assert!(failure_for_update(agent, &update).is_none());
        }
        for output in [
            Value::Null,
            json!({"toolResult": rejection()}),
            json!({"output": format!("Chunk ID: test\nProcess exited with code 1\nOutput:\n{}", rejection())}),
            json!({"output": "exec_command failed: CreateProcess { message: \"Access is denied. (os error 5)\" }"}),
            json!({"output": "This conversation has reached 100 model turns. Run /compact or /new."}),
            json!({"output": "Automatic approval review failed: temporary network failure."}),
        ] {
            for status in ["failed", "completed"] {
                let update = frame("tool_call_update", Some(status), output.clone());
                assert!(failure_for_update(AgentType::Codex, &update).is_none());
            }
        }
    }

    #[test]
    fn an_upstream_terminal_approval_failure_loses_unsafe_retry_actions() {
        let update = frame(
            "tool_call_update",
            Some("failed"),
            json!({"output": rejection()}),
        );
        let mut record = failure_for_update(AgentType::Codex, &update).unwrap();
        record.id = "upstream:error".into();
        record.revision = 3;
        record.title = "Provider error".into();
        record.details = Some(rejection().into());
        record.actions = vec!["retry".into(), "new_session".into()];
        normalize_failure(&mut record);
        assert_eq!(record.id, "upstream:error");
        assert_eq!(record.revision, 3);
        assert!(
            record.actions.is_empty(),
            "an upstream retry button must not replay the refused action"
        );
        assert!(record.title.contains("approval"));
        assert!(blocks_automatic_continuation([&record]));
    }

    #[test]
    fn resolved_and_warning_records_do_not_block_ordinary_recovery() {
        let update = frame(
            "tool_call_update",
            Some("failed"),
            json!({"output": rejection()}),
        );
        let failure = failure_for_update(AgentType::Codex, &update).expect("approval failure");
        let mut resolved = failure.clone();
        resolved.resolved = true;
        let mut warning = failure.clone();
        warning.severity = "warning".into();
        let mut main_limit = failure.clone();
        main_limit.details = Some(r#"{"error":{"code":"session_turn_limit_exceeded"}}"#.into());
        assert!(!blocks_automatic_continuation([
            &resolved,
            &warning,
            &main_limit
        ]));
        assert!(blocks_automatic_continuation([&main_limit, &failure]));
    }
}
