//! Optional latest-value list previews. No full attach, transcript, or global broadcast.
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, DbErr, Statement, TransactionTrait};
use serde::Serialize;
use tokio::sync::Notify;

use super::preview_activity::PreviewActivity;
use super::preview_projection::{PreviewProjection, ProjectedPreview};
use crate::acp::types::AcpEvent;

pub const PREVIEW_INTERVAL: Duration = Duration::from_millis(100);
pub const MAX_PREVIEW_IDS: usize = 4096;
const PERSIST_DEBOUNCE: Duration = Duration::from_millis(500);
const IDLE_CACHE_LIMIT: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ConversationPreview {
    pub conversation_id: i32,
    pub text: String,
    pub kind: &'static str,
    pub revision: u64,
    pub stream_id: u64,
    pub offset: u64,
    pub active: bool,
}

impl From<ProjectedPreview> for ConversationPreview {
    fn from(value: ProjectedPreview) -> Self {
        Self {
            conversation_id: value.conversation_id,
            text: value.text,
            kind: value.kind,
            revision: value.revision,
            stream_id: value.stream_id,
            offset: value.offset,
            active: value.active,
        }
    }
}

#[derive(Default)]
pub struct PreviewHub {
    projection: Mutex<PreviewProjection>,
    activity: Mutex<PreviewActivity>,
    database: OnceLock<DatabaseConnection>,
    flush_wake: Arc<Notify>,
    flush_gate: tokio::sync::Mutex<()>,
}

impl PreviewHub {
    /// Call within the runtime once the database is open, before agents start.
    pub fn start(self: &Arc<Self>, database: DatabaseConnection) {
        if self.database.set(database).is_err() {
            return;
        }
        let weak = Arc::downgrade(self);
        let wake = Arc::clone(&self.flush_wake);
        tokio::spawn(async move {
            let mut checkpoint = tokio::time::interval(Duration::from_secs(30));
            checkpoint.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    _ = checkpoint.tick() => {},
                    _ = wake.notified() => {
                        // Coalesce simultaneous turn endings into one database transaction.
                        tokio::time::sleep(PERSIST_DEBOUNCE).await;
                    }
                }
                let Some(hub) = weak.upgrade() else {
                    break;
                };
                if let Err(error) = hub.flush().await {
                    tracing::warn!(target: "codeg_lib::web::conversation_previews", "[conversation-previews] persistence failed: {error}");
                }
            }
        });
    }

    /// Called under the canonical session lock. No full attach or transcript reads.
    pub fn observe(&self, id: i32, event: &AcpEvent) {
        if id <= 0 {
            return;
        }
        let flush = {
            let mut activity = self.activity.lock().unwrap_or_else(|e| e.into_inner());
            let mut projection = self.projection.lock().unwrap_or_else(|e| e.into_inner());
            activity.observe(&mut projection, id, event)
        };
        if flush {
            self.flush_wake.notify_one();
        }
    }

    pub fn changes(&self, ids: &[i32], since: u64) -> (u64, Vec<ConversationPreview>) {
        let (revision, rows) = self
            .projection
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .changes(ids, since);
        (revision, rows.into_iter().map(Into::into).collect())
    }

    pub fn subscribe(self: &Arc<Self>, ids: Vec<i32>) -> PreviewScope {
        self.projection
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pin(&ids);
        PreviewScope {
            hub: Arc::clone(self),
            ids,
            revision: 0,
        }
    }

    pub async fn snapshot(&self, ids: &[i32]) -> Result<(u64, Vec<ConversationPreview>), DbErr> {
        let mut rows = BTreeMap::new();
        let mut allowed = HashSet::new();
        if let Some(db) = self.database.get() {
            // Bound SQL parameters, even when the visible list is large.
            for chunk in ids.chunks(400) {
                let placeholders = vec!["?"; chunk.len()].join(",");
                let sql = format!("SELECT c.id, p.text, p.kind FROM conversation c LEFT JOIN conversation_preview p ON p.conversation_id = c.id WHERE c.deleted_at IS NULL AND c.id IN ({placeholders})");
                for row in db
                    .query_all_raw(Statement::from_sql_and_values(
                        DbBackend::Sqlite,
                        sql,
                        chunk
                            .iter()
                            .copied()
                            .map(Into::into)
                            .collect::<Vec<sea_orm::Value>>(),
                    ))
                    .await?
                {
                    let id: i32 = row.try_get("", "id")?;
                    allowed.insert(id);
                    if let Some(text) = row.try_get::<Option<String>>("", "text")? {
                        rows.insert(
                            id,
                            ConversationPreview {
                                conversation_id: id,
                                text,
                                kind: match row.try_get::<String>("", "kind")?.as_str() {
                                    "thinking" => "thinking",
                                    "tool" => "tool",
                                    "agent" => "agent",
                                    "status" => "status",
                                    _ => "text",
                                },
                                revision: 0,
                                stream_id: 0,
                                offset: 0,
                                active: false,
                            },
                        );
                    }
                }
            }
        } else {
            allowed.extend(ids.iter().copied());
        }
        // Read the cursor AND overlay atomically AFTER disk I/O. Updates during the
        // query are included here or have a strictly newer revision on the stream.
        let (revision, live) = self.changes(ids, 0);
        for row in live {
            if allowed.contains(&row.conversation_id) {
                rows.insert(row.conversation_id, row);
            }
        }
        Ok((revision, rows.into_values().collect()))
    }

    pub async fn flush(&self) -> Result<(), DbErr> {
        let Some(db) = self.database.get() else {
            return Ok(());
        };
        let _writer = self.flush_gate.lock().await;
        let pending = self
            .projection
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .dirty();
        if !pending.is_empty() {
            let transaction = db.begin().await?;
            for row in &pending {
                transaction.execute_raw(Statement::from_sql_and_values(
                    DbBackend::Sqlite,
                    "INSERT INTO conversation_preview (conversation_id, text, kind) SELECT id, ?, ? FROM conversation WHERE id = ? AND deleted_at IS NULL ON CONFLICT(conversation_id) DO UPDATE SET text = excluded.text, kind = excluded.kind",
                    vec![row.text.clone().into(), row.kind.into(), row.conversation_id.into()],
                )).await?;
            }
            transaction.commit().await?;
        }
        self.projection
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .acknowledge(&pending, IDLE_CACHE_LIMIT);
        Ok(())
    }
}

/// Pins visible rows against idle-cache eviction. Drop = unsubscribe; no task per row.
pub struct PreviewScope {
    hub: Arc<PreviewHub>,
    ids: Vec<i32>,
    revision: u64,
}

impl PreviewScope {
    pub async fn snapshot(&mut self) -> Result<Vec<ConversationPreview>, DbErr> {
        let (revision, rows) = self.hub.snapshot(&self.ids).await?;
        self.revision = revision;
        Ok(rows)
    }

    pub fn changes(&mut self) -> Vec<ConversationPreview> {
        let (revision, rows) = self.hub.changes(&self.ids, self.revision);
        self.revision = revision;
        rows
    }
}

impl Drop for PreviewScope {
    fn drop(&mut self) {
        self.hub
            .projection
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .unpin(&self.ids);
    }
}
