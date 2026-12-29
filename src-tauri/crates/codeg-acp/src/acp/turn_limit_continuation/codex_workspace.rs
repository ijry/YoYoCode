//! Some relays return a final answer instead of the typed 100-turn rejection
//! on the last allowed request. Neither an answer nor a count alone is a
//! provider error. Corroborate both, on a foreground prompt, before settlement.

use std::sync::{Arc, LazyLock};
use std::time::Duration;

use regex::Regex;
use tokio::sync::RwLock;

use super::{ContinuationInjection, ContinuationKind, InferredStop, TurnLimitContinuationMode};
use crate::acp::emit::emit_with_state_gated;
use crate::acp::session_state::{LiveContentBlock, SessionState};
use crate::acp::types::{AcpEvent, SessionFailureRecord};
use crate::models::agent::AgentType;
use crate::web::event_bridge::EventEmitter;

fn reports_workspace_stop(answer: &str) -> bool {
    // A first-person clause, not a quoted diagnostic, an example, or a
    // description of the bug. Do not generalize this to "cannot continue".
    static STOP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?:^|[。；，！？,;!?])\s*(?:\*\*)?(?:但(?:是)?)?(?:本轮我|我?(?:当前|目前)(?:暂时)?)无法继续操作(?:项目)?工作区(?:\*\*)?(?:$|[。；，！？,;!?])",
        )
        .expect("workspace stop pattern")
    });
    if !answer.contains("无法继续操作") {
        return false;
    }
    let mut fenced = false;
    for line in answer.lines().map(str::trim) {
        if line.starts_with("```") || line.starts_with("~~~") {
            fenced = !fenced;
        } else if !fenced && !line.starts_with('>') && STOP.is_match(line) {
            return ![
                "权限",
                "只读",
                "审批",
                "拒绝访问",
                "授权",
                "502",
                "403",
                "401",
                "429",
            ]
            .iter()
            .any(|reason| line.contains(reason));
        }
    }
    false
}

fn confirmed_stop(responses: usize, answer: &str) -> bool {
    // The last response can itself be a closing summary after 100 replies.
    // Beyond that narrow window we have no evidence of this relay's cap.
    matches!(responses, 100 | 101) && reports_workspace_stop(answer)
}

fn eligible(s: &SessionState, session_id: &str, cancel_epoch: u64, since_ms: u64) -> bool {
    s.agent_type == AgentType::Codex
        && s.external_id.as_deref() == Some(session_id)
        && s.queue_attempt.is_some()
        && s.conversation_id.is_some()
        && s.folder_id.is_some()
        && s.turn_in_flight
        && !s.agent_initiated_turn
        && !s.suppress_turn_limit_continuation
        && !s.cancel_by_user
        && s.admission_cancels == cancel_epoch
        && s.pending_permission.is_none()
        && s.pending_question.is_none()
        && s.pending_plan_approval.is_none()
        && !s
            .session_failures
            .values()
            .any(|f| !f.resolved && f.severity == "error")
        && !s.tool_approvals.iter().any(|approval| {
            approval.option_kind.starts_with("reject")
                && approval.decided_at.timestamp_millis() >= since_ms as i64
        })
}

impl ContinuationInjection {
    pub(crate) async fn recover_workspace_stop(
        &self,
        state: &Arc<RwLock<SessionState>>,
        session_id: &str,
        since_ms: u64,
        cancel_epoch: u64,
        emitter: &EventEmitter,
    ) {
        let (parser, attempt) = {
            let s = state.read().await;
            let (Some(parser), Some(attempt), Some(live)) =
                (&s.codex_parser, &s.queue_attempt, &s.live_message)
            else {
                return;
            };
            // Only main-thread reply text after the last tool call. Deltas
            // are already merged by SessionState; never scan tools or thoughts.
            let candidate = live
                .content
                .iter()
                .rev()
                .take_while(|b| !matches!(b, LiveContentBlock::ToolCallRef { .. }))
                .any(|b| {
                    matches!(
                        b, LiveContentBlock::Text { text, parent_tool_use_id: None }
                            if reports_workspace_stop(text)
                    )
                });
            if !candidate || !eligible(&s, session_id, cancel_epoch, since_ms) {
                return;
            }
            (parser.clone(), attempt.clone())
        };
        if self.tx.is_closed() || self.config.mode().await == TurnLimitContinuationMode::Off {
            return;
        }
        let thread = session_id.to_owned();
        let read =
            tokio::task::spawn_blocking(move || parser.completed_turn_responses(&thread, since_ms));
        let Ok(Ok(Some((responses, answer)))) =
            tokio::time::timeout(Duration::from_secs(2), read).await
        else {
            return;
        };
        if !confirmed_stop(responses, &answer)
            || self.config.mode().await == TurnLimitContinuationMode::Off
        {
            return;
        }

        // A successful queue completion would release later tasks before
        // /compact owns the queue. Use the normal failure barrier, keeping
        // the actual answer visible and distinguishing inference from RPC errors.
        let record = SessionFailureRecord {
            id: format!("codeg:codex-workspace-limit:{}", attempt.id),
            revision: 1,
            category: "limit".into(),
            severity: "error".into(),
            title: "Codex stopped with work unfinished near the session turn limit.".into(),
            details: None,
            actions: Vec::new(),
            resolved: false,
            echoed_in_reply: false,
            echoed_text: None,
        };
        if emit_with_state_gated(state, emitter, AcpEvent::SessionFailure { record }, |s| {
            eligible(s, session_id, cancel_epoch, since_ms)
                && s.queue_attempt.as_ref().is_some_and(|a| a.id == attempt.id)
        })
        .await
        {
            let s = state.read().await;
            self.request(
                ContinuationKind::TurnLimit,
                &s,
                since_ms,
                emitter,
                Some(InferredStop {
                    failed_attempt_id: attempt.recovery_of.unwrap_or(attempt.id),
                    cancel_epoch,
                }),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_workspace_stop_requires_a_direct_report_and_the_observed_boundary() {
        let text = "检查还没完成。当前暂时无法继续操作工作区，尚未发布。";
        for n in [0, 1, 99, 102, 200] {
            assert!(!confirmed_stop(n, text));
        }
        for answer in [
            text,
            "本轮我无法继续操作工作区。",
            "我已经定位到这两处差异，但当前暂时无法继续操作工作区，尚未完成修复。",
            "当前无法继续操作项目工作区，所以不会把未验证的改动说成已完成。",
            "**目前暂时无法继续操作工作区**。",
        ] {
            assert!(confirmed_stop(100, answer), "{answer}");
            assert!(confirmed_stop(101, answer), "{answer}");
        }
        for answer in [
            "所有测试通过，已完成。",
            "如果当前暂时无法继续操作工作区，请按重试。",
            "已修复‘当前暂时无法继续操作工作区’问题。",
            "报错内容：`当前暂时无法继续操作工作区`。",
            "> 当前暂时无法继续操作工作区。",
            "```text\n当前暂时无法继续操作工作区。\n```",
            "当前无法继续操作工作区的原因是权限不足。",
            "当前暂时无法继续操作工作区，请授予写入权限。",
            "当前无法继续操作工作区，等待审批。",
            "当前暂时无法继续操作工作区，HTTP 502。",
            "暂时无法继续。",
        ] {
            assert!(!confirmed_stop(101, answer), "{answer}");
        }
    }

    #[test]
    fn codex_workspace_stop_never_overrides_stop_recovery_or_approval() {
        use crate::db::service::message_queue_control_service::QueueTurnAttempt;
        let mut state = SessionState::new(
            "conn".into(),
            AgentType::Codex,
            None,
            "main".into(),
            Some(1),
        );
        state.external_id = Some("s1".into());
        state.conversation_id = Some(42);
        state.turn_in_flight = true;
        state.queue_attempt = Some(QueueTurnAttempt {
            id: "attempt".into(),
            owner_id: "42".into(),
            recovery_of: None,
            pause_lifted: false,
        });
        assert!(eligible(&state, "s1", 0, 0));
        assert!(!eligible(&state, "s2", 0, 0));
        state.cancel_by_user = true;
        assert!(!eligible(&state, "s1", 0, 0));
        state.cancel_by_user = false;
        state.admission_cancels = 1;
        assert!(!eligible(&state, "s1", 0, 0));
        state.suppress_turn_limit_continuation = true;
        assert!(!eligible(&state, "s1", 1, 0));
        state.suppress_turn_limit_continuation = false;
        state.agent_type = AgentType::ClaudeCode;
        assert!(!eligible(&state, "s1", 1, 0));
        state.agent_type = AgentType::Codex;
        let record = crate::acp::approval_review::turn_limit_failure("tool");
        state.session_failures.insert(record.id.clone(), record);
        assert!(!eligible(&state, "s1", 1, 0));
        state.session_failures.clear();
        state
            .tool_approvals
            .push(crate::acp::types::ToolApprovalInfo {
                tool_call_id: "tool".into(),
                option_kind: "reject_once".into(),
                option_name: "No".into(),
                origin: "user".into(),
                decided_at: chrono::Utc::now(),
            });
        assert!(!eligible(&state, "s1", 1, 0));
    }
}
