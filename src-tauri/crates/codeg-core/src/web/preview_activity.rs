//! Bounded semantic adapter for list previews. Never retains tool payloads.
use super::preview_projection::{PreviewFragment, PreviewProjection};
use crate::acp::{
    types::AcpEvent,
    types::{ConnectionStatus, DelegationResultSummary},
};
use crate::models::message::{ContentBlock, TurnRole};
use std::collections::{HashMap, HashSet};

const CACHE_LIMIT: usize = 4096;

#[derive(Default)]
pub(super) struct PreviewActivity {
    parents: HashMap<i32, i32>,
    turns: HashSet<i32>,
    tasks: HashMap<(i32, String), bool>,
    labels: HashMap<(i32, String), (String, String)>,
    progress: HashMap<(i32, String), usize>,
    notices: HashMap<(i32, String), String>,
}

fn bounded_insert<K: Eq + std::hash::Hash + Clone, V>(map: &mut HashMap<K, V>, key: K, value: V) {
    if map.len() >= CACHE_LIMIT && !map.contains_key(&key) {
        if let Some(oldest) = map.keys().next().cloned() {
            map.remove(&oldest);
        }
    }
    map.insert(key, value);
}

fn summary(text: &str) -> String {
    // Redact BEFORE truncation, so a credential cannot straddle the retained edge.
    codeg_history::acp::stderr_tail::sanitize_diagnostic(text)
        .chars()
        .filter(|c| !c.is_control())
        .take(72)
        .collect()
}

fn status_label(status: &str) -> &'static str {
    match status {
        "completed" | "complete" | "success" => "已完成",
        "failed" | "error" => "失败",
        "cancelled" | "canceled" | "stopped" => "已停止",
        "pending" => "待执行",
        "paused" => "已暂停",
        _ => "执行中",
    }
}

impl PreviewActivity {
    fn active(&self, id: i32) -> bool {
        self.turns.contains(&id) || self.tasks.keys().any(|(owner, _)| *owner == id)
    }

    fn task(&mut self, id: i32, key: String, running: bool) {
        if running {
            bounded_insert(&mut self.tasks, (id, key), true);
        } else {
            self.tasks.remove(&(id, key));
        }
    }

    fn emit(&self, p: &mut PreviewProjection, id: i32, fragment: PreviewFragment<'_>) {
        p.fragment(id, fragment);
        // A semantic notice is not a new turn (tool completion may arrive late).
        p.set_active(id, self.active(id));
        // Route directly from the canonical child event: no subscriptions/attach/tasks.
        let mut seen = HashSet::from([id]);
        let mut child = id;
        while let Some(&parent) = self.parents.get(&child) {
            if !seen.insert(parent) {
                break;
            }
            p.fragment(
                parent,
                PreviewFragment {
                    source: &format!("child:{id}:{}", fragment.source),
                    label: &format!("子智能体 · {}", fragment.label),
                    ..fragment
                },
            );
            p.set_active(parent, self.active(parent));
            child = parent;
        }
    }

    fn note(&self, p: &mut PreviewProjection, id: i32, kind: &'static str, text: &str) {
        self.emit(
            p,
            id,
            PreviewFragment {
                kind,
                source: "activity",
                label: "",
                text,
                chunk: false,
            },
        );
    }

    fn changed_note(
        &mut self,
        p: &mut PreviewProjection,
        id: i32,
        key: &str,
        kind: &'static str,
        text: String,
    ) {
        let key = (id, key.to_owned());
        if self.notices.get(&key) == Some(&text) {
            return;
        }
        self.note(p, id, kind, &text);
        bounded_insert(&mut self.notices, key, text);
    }

    fn agent_progress(
        &mut self,
        p: &mut PreviewProjection,
        id: i32,
        key: &str,
        meta: &serde_json::Value,
    ) {
        if let Some(progress) = meta.get("grokSubagentProgress") {
            let parts: Vec<_> = [
                ("toolCallCount", "次工具调用"),
                ("turnCount", "轮"),
                ("errorCount", "次异常"),
            ]
            .into_iter()
            .filter_map(|(key, unit)| {
                progress
                    .get(key)
                    .and_then(|v| v.as_u64())
                    .map(|n| format!("{n} {unit}"))
            })
            .collect();
            if !parts.is_empty() {
                self.changed_note(
                    p,
                    id,
                    &format!("progress:{key}"),
                    "agent",
                    format!("子智能体 · {}", parts.join(" · ")),
                );
            }
        }
    }

    fn tool(
        &mut self,
        p: &mut PreviewProjection,
        id: i32,
        key: &str,
        title: Option<&str>,
        status: Option<&str>,
    ) {
        let key = (id, format!("tool:{key}"));
        let previous = self.labels.get(&key);
        let title = title
            .map(summary)
            .filter(|s| !s.is_empty())
            .or_else(|| previous.map(|v| v.0.clone()))
            .unwrap_or_else(|| "工具".into());
        let status = status
            .map(status_label)
            .map(str::to_owned)
            .or_else(|| previous.map(|v| v.1.clone()))
            .unwrap_or_else(|| "执行中".into());
        if previous == Some(&(title.clone(), status.clone())) {
            return;
        }
        self.note(p, id, "tool", &format!("工具 · {title} · {status}"));
        bounded_insert(&mut self.labels, key, (title, status));
    }

    pub(super) fn observe(&mut self, p: &mut PreviewProjection, id: i32, event: &AcpEvent) -> bool {
        let mut flush = false;
        match event {
            AcpEvent::ContentDelta {
                text,
                parent_tool_use_id,
            }
            | AcpEvent::Thinking {
                text,
                parent_tool_use_id,
            } => {
                // Match SessionState: late async child chunks cannot reopen a settled
                // parent turn. Its background watcher supplies tracked progress instead.
                if parent_tool_use_id.is_some() && !self.turns.contains(&id) {
                    return false;
                }
                self.turns.insert(id);
                let thinking = matches!(event, AcpEvent::Thinking { .. });
                let kind = if thinking { "thinking" } else { "text" };
                let source = parent_tool_use_id.as_deref().unwrap_or("main");
                let label = match (thinking, parent_tool_use_id.is_some()) {
                    (true, true) => "子智能体 · 思考 · ",
                    (false, true) => "子智能体 · ",
                    (true, false) => "思考 · ",
                    (false, false) => "",
                };
                self.emit(
                    p,
                    id,
                    PreviewFragment {
                        kind,
                        source,
                        label,
                        text,
                        chunk: true,
                    },
                );
            }
            AcpEvent::ToolCall {
                tool_call_id,
                title,
                status,
                meta,
                ..
            } => {
                self.tool(p, id, tool_call_id, Some(title), Some(status));
                if let Some(meta) = meta {
                    self.agent_progress(p, id, tool_call_id, meta);
                }
            }
            AcpEvent::ToolCallUpdate {
                tool_call_id,
                title,
                status,
                meta,
                ..
            } => {
                if title.is_some() || status.is_some() {
                    self.tool(p, id, tool_call_id, title.as_deref(), status.as_deref());
                }
                if let Some(meta) = meta {
                    self.agent_progress(p, id, tool_call_id, meta);
                }
            }
            AcpEvent::StatusChanged {
                status: ConnectionStatus::Prompting,
            } => {
                self.turns.insert(id);
                p.begin_turn(id);
            }
            AcpEvent::StatusChanged {
                status: ConnectionStatus::Connecting,
            } => self.note(p, id, "status", "正在连接智能体"),
            AcpEvent::StatusChanged {
                status: ConnectionStatus::Connected,
            }
            | AcpEvent::SessionStarted { .. } => {}
            AcpEvent::TurnComplete { .. } => {
                self.turns.remove(&id);
                p.set_active(id, self.active(id));
                flush = true;
            }
            AcpEvent::StatusChanged {
                status: ConnectionStatus::Disconnected | ConnectionStatus::Error,
            } => {
                self.turns.remove(&id);
                self.tasks.retain(|(owner, _), _| *owner != id);
                p.end_turn(id);
                flush = true;
            }
            AcpEvent::Error { terminal, .. } => {
                self.note(
                    p,
                    id,
                    "status",
                    if *terminal {
                        "执行失败"
                    } else {
                        "执行异常"
                    },
                );
                if *terminal {
                    self.turns.remove(&id);
                    self.tasks.retain(|(owner, _), _| *owner != id);
                    p.end_turn(id);
                    flush = true;
                }
            }
            AcpEvent::TurnRetrying { attempt, .. } => self.note(
                p,
                id,
                "status",
                &format!("正在重试 · 第 {} 次", attempt.unwrap_or(1)),
            ),
            AcpEvent::SessionFailure { record } => {
                self.note(
                    p,
                    id,
                    "status",
                    if record.resolved {
                        "执行已恢复"
                    } else {
                        "执行遇到问题"
                    },
                );
                if record.severity == "error" && !record.resolved {
                    self.turns.remove(&id);
                    p.end_turn(id);
                    flush = true;
                }
            }
            AcpEvent::SessionNotice { notice } => self.note(
                p,
                id,
                "status",
                &format!("提示 · {}", summary(&notice.title)),
            ),
            AcpEvent::PermissionRequest { .. } => self.note(p, id, "status", "等待工具授权"),
            AcpEvent::PermissionResolved { .. } => self.note(p, id, "status", "工具授权已处理"),
            AcpEvent::QuestionRequest { .. } => self.note(p, id, "status", "等待回答问题"),
            AcpEvent::QuestionResolved { .. } => self.note(p, id, "status", "问题已处理"),
            AcpEvent::PlanApprovalRequest { .. } => self.note(p, id, "status", "等待计划审批"),
            AcpEvent::PlanApprovalResolved { .. } => self.note(p, id, "status", "计划审批已处理"),
            AcpEvent::PlanUpdate { entries } => {
                if let Some(entry) = entries
                    .iter()
                    .find(|e| e.status == "in_progress")
                    .or_else(|| entries.last())
                {
                    self.note(
                        p,
                        id,
                        "status",
                        &format!(
                            "计划 · {} · {}",
                            summary(&entry.content),
                            status_label(&entry.status)
                        ),
                    );
                }
            }
            AcpEvent::DelegationStarted {
                child_conversation_id,
                assistant_name,
                agent_type,
                ..
            } => {
                if *child_conversation_id > 0 && *child_conversation_id != id {
                    bounded_insert(&mut self.parents, *child_conversation_id, id);
                    self.task(id, format!("child:{child_conversation_id}"), true);
                }
                let name = assistant_name
                    .clone()
                    .unwrap_or_else(|| format!("{agent_type:?}"));
                self.note(
                    p,
                    id,
                    "agent",
                    &format!("子智能体 · {} · 已启动", summary(&name)),
                );
            }
            AcpEvent::DelegationCompleted {
                child_conversation_id,
                result,
                ..
            } => {
                self.parents.remove(child_conversation_id);
                self.task(id, format!("child:{child_conversation_id}"), false);
                self.note(
                    p,
                    id,
                    "agent",
                    if matches!(result, DelegationResultSummary::Ok { .. }) {
                        "子智能体 · 已完成"
                    } else {
                        "子智能体 · 失败或已取消"
                    },
                );
                p.set_active(id, self.active(id));
                flush = true;
            }
            AcpEvent::DelegationChildRunning {
                child_connection_id,
                running,
            } => {
                self.task(id, format!("connection:{child_connection_id}"), *running);
                self.note(
                    p,
                    id,
                    "agent",
                    if *running {
                        "子智能体 · 执行中"
                    } else {
                        "子智能体 · 已结束"
                    },
                );
                p.set_active(id, self.active(id));
                flush = !running;
            }
            AcpEvent::AsyncTask { delta } => {
                let key = (id, format!("task:{}", delta.task_id));
                let old = self.labels.get(&key);
                // Match the canonical task merge: only an announcement creates a task.
                if !delta.spawned && old.is_none() {
                    return false;
                }
                let name = delta
                    .name
                    .as_deref()
                    .map(summary)
                    .or_else(|| old.map(|v| v.0.clone()))
                    .unwrap_or_else(|| "后台任务".into());
                let state = delta
                    .state
                    .clone()
                    .or_else(|| old.map(|v| v.1.clone()))
                    .unwrap_or_else(|| "running".into());
                let running = !matches!(
                    state.as_str(),
                    "completed" | "failed" | "stopped" | "cancelled"
                );
                self.task(id, key.1.clone(), running);
                let phase_key = (id, format!("phase:{}", delta.task_id));
                let phase = delta
                    .phase
                    .as_deref()
                    .or(delta.last_tool_name.as_deref())
                    .or(delta.current_agent.as_deref())
                    .map(summary)
                    .or_else(|| self.notices.get(&phase_key).cloned())
                    .unwrap_or_default();
                bounded_insert(&mut self.notices, phase_key, phase.clone());
                self.changed_note(
                    p,
                    id,
                    &key.1,
                    "status",
                    format!(
                        "后台任务 · {name} · {}{}{}",
                        status_label(&state),
                        if phase.is_empty() { "" } else { " · " },
                        phase
                    ),
                );
                bounded_insert(&mut self.labels, key, (name, state));
                p.set_active(id, self.active(id));
                flush = !running;
            }
            AcpEvent::BackgroundTaskProgress {
                tool_use_id, meta, ..
            } => {
                self.agent_progress(p, id, tool_use_id, meta);
            }
            AcpEvent::BackgroundActivity {
                turns,
                outstanding,
                settled,
                ..
            } => {
                self.task(id, "background".into(), *outstanding > 0);
                // Background turns are whole upserts: retain only byte cursors, not transcripts.
                if let Some(turn) = turns
                    .iter()
                    .rev()
                    .find(|t| matches!(t.role, TurnRole::Assistant))
                {
                    if let Some((index, block)) =
                        turn.blocks.iter().enumerate().rev().find(|(_, b)| {
                            matches!(
                                b,
                                ContentBlock::Text { .. }
                                    | ContentBlock::Thinking { .. }
                                    | ContentBlock::ToolUse { .. }
                            )
                        })
                    {
                        match block {
                            ContentBlock::Text { text } | ContentBlock::Thinking { text } => {
                                let key = (id, format!("bg:{}:{index}", turn.id));
                                let offset = self.progress.get(&key).copied().unwrap_or(0);
                                if text.len() > offset {
                                    let delta = text.get(offset..).unwrap_or(text.as_str());
                                    let kind = if matches!(block, ContentBlock::Thinking { .. }) {
                                        "thinking"
                                    } else {
                                        "text"
                                    };
                                    let tail: String = delta
                                        .chars()
                                        .rev()
                                        .take(128)
                                        .collect::<Vec<_>>()
                                        .into_iter()
                                        .rev()
                                        .collect();
                                    self.emit(
                                        p,
                                        id,
                                        PreviewFragment {
                                            kind,
                                            source: &key.1,
                                            label: "后台 · ",
                                            text: &tail,
                                            chunk: true,
                                        },
                                    );
                                }
                                bounded_insert(&mut self.progress, key, text.len());
                            }
                            ContentBlock::ToolUse {
                                tool_name,
                                tool_use_id,
                                status,
                                ..
                            } => self.tool(
                                p,
                                id,
                                tool_use_id.as_deref().unwrap_or(&turn.id),
                                Some(tool_name.as_str()),
                                status.as_deref(),
                            ),
                            _ => {}
                        }
                    }
                }
                for task in settled {
                    self.note(
                        p,
                        id,
                        "agent",
                        &format!("后台任务 · {}", status_label(&task.status)),
                    );
                }
                p.set_active(id, self.active(id));
                flush = *outstanding == 0;
            }
            // Configuration/usage/user-input/raw SDK frames are not execution output.
            _ => {}
        }
        flush
    }
}
