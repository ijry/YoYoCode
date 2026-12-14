//! Guidance and diagnostics for long-lived interactive terminal processes.
//!
//! Codex's `exec_command` + `write_stdin` model keeps a process handle alive
//! across turns and resumes. When a session is resumed (codeg's
//! `thread/resume`), the rollout still names a process id that no longer
//! exists in the fresh Codex process, so a follow-up `write_stdin` fails with
//! `Unknown process id` / `stdin is closed for this session` and the turn
//! aborts. Upstream (openai/codex) does not yet rebuild those handles on
//! resume, and an injected system prompt is lost at every compaction — so
//! codeg delivers this guidance on EVERY session request (new / load / resume)
//! via `sessionCapabilities.systemPrompt`, and separately recognizes the
//! failure so the user gets an actionable hint instead of a blank turn.

use agent_client_protocol::schema::v1::{SessionUpdate, ToolCallStatus};
use serde_json::Value;

use crate::models::agent::AgentType;

/// The stable machine-readable code for a stale terminal-process failure.
pub const TERMINAL_PROCESS_STALE_CODE: &str = "terminal_process_stale";

/// Guidance delivered to Codex on every session request. Kept as plain text
/// so it can ride an append-mode `systemPrompt` unchanged.
pub const CODEX_TERMINAL_GUIDANCE: &str = "\
## Interactive terminal processes (codeg)\n\
- Do not rely on `write_stdin` to keep interacting with a process launched in \
an earlier turn or an earlier session. Session resumes invalidate process \
handles: writing to a stale id fails with 'Unknown process id'.\n\
- For long-running work (dev servers, watchers, interactive CLIs), start the \
process in the background with output redirected to a log file, then inspect \
it with fresh `exec_command` calls (read the log / check the port or pid). \
Each command should be self-contained.\n\
- Only use `write_stdin` for a process started in the SAME turn, and never as \
the last step of a turn you expect to resume. If a turn may be resumed, finish \
it with the process already stopped or fully detached.";

/// True when `text` is the signature of a write to a dead process handle.
///
/// Matched against the raw output of a failed Codex tool call, in either the
/// plain-string or the `{output, formatted_output}` envelopes codex-acp uses.
fn is_stale_process_output(text: &str) -> bool {
    let lowered = text.to_ascii_lowercase();
    lowered.contains("unknown process id")
        || lowered.contains("stdin is closed for this session")
        || (lowered.contains("write_stdin") && lowered.contains("failed"))
}

/// Extract the readable rejection text from a failed tool call's raw output.
fn rejection_text(output: Option<&Value>) -> Option<&str> {
    let output = output?;
    output.as_str().or_else(|| {
        output
            .get("output")
            .and_then(Value::as_str)
            .or_else(|| output.get("formatted_output").and_then(Value::as_str))
    })
}

/// Recognize a stale terminal-process failure in a Codex tool result frame.
///
/// Mirrors `approval_review::failure_for_update`: inspect the ORIGINAL frame
/// (before display normalization), accept both the `completed` and `failed`
/// labels codex-acp has used for terminal failures, and only look at the two
/// result envelopes — never at arbitrary command output.
pub fn stale_process_error(agent_type: AgentType, update: &SessionUpdate) -> bool {
    if agent_type != AgentType::Codex {
        return false;
    }
    let raw_output = match update {
        SessionUpdate::ToolCall(call)
            if matches!(
                call.status,
                ToolCallStatus::Failed | ToolCallStatus::Completed
            ) =>
        {
            call.raw_output.as_ref()
        }
        SessionUpdate::ToolCallUpdate(call)
            if matches!(
                call.fields.status,
                Some(ToolCallStatus::Failed | ToolCallStatus::Completed)
            ) =>
        {
            call.fields.raw_output.as_ref()
        }
        _ => return false,
    };
    rejection_text(raw_output)
        .map(is_stale_process_output)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_client_protocol::schema::v1::ToolCall;
    use serde_json::json;

    fn codex_failed(raw_output: Value) -> SessionUpdate {
        let mut call = ToolCall::new("call_1", "write_stdin");
        call.status = ToolCallStatus::Failed;
        call.raw_output = Some(raw_output);
        SessionUpdate::ToolCall(call)
    }

    #[test]
    fn detects_plain_unknown_process_id() {
        let update = codex_failed(json!("write_stdin failed: Unknown process id 3716"));
        assert!(stale_process_error(AgentType::Codex, &update));
    }

    #[test]
    fn detects_stdin_closed_in_output_envelope() {
        let update = codex_failed(json!({
            "output": "write_stdin failed: stdin is closed for this session; rerun exec_command"
        }));
        assert!(stale_process_error(AgentType::Codex, &update));
    }

    #[test]
    fn ignores_other_agents() {
        let update = codex_failed(json!("write_stdin failed: Unknown process id 1"));
        assert!(!stale_process_error(AgentType::Antigravity, &update));
    }

    #[test]
    fn ignores_unrelated_failure() {
        let update = codex_failed(json!("npm ERR! code ENOENT"));
        assert!(!stale_process_error(AgentType::Codex, &update));
    }

    #[test]
    fn ignores_normal_command_output_mentioning_process() {
        let update = codex_failed(json!("process list: 3716 running"));
        assert!(!stale_process_error(AgentType::Codex, &update));
    }

    #[test]
    fn guidance_is_nonempty() {
        assert!(CODEX_TERMINAL_GUIDANCE.contains("write_stdin"));
    }
}
