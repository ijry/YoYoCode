//! Backend-owned continuation when a provider rejects a turn for exceeding
//! the session's model turn limit.
//!
//! The provider error is a JSON envelope whose `error.code` is
//! `session_turn_limit_exceeded`. `connection.rs` extracts that code onto the
//! `AcpEvent::Error` or reads it from a terminal AIR failure, then hands a
//! [`ContinuationRequest`] to this module through
//! [`ContinuationInjection`]. The worker here does what the UI's continuation
//! action does, but without a client: compact mode persists a priority queue
//! item on the OLD session, while `new_session` mode settles the old row,
//! creates a fresh session with the OLD selector state (so the model is the
//! same), and sends its prompt. Compact mode NEVER creates a new session — if
//! compaction is unavailable or fails it still queues the continuation in
//! place and announces the degraded outcome on
//! [`TURN_LIMIT_CONTINUATION_RECOVERY_EVENT`]. Both frontends only render the
//! events this flow already emits.
//!
//! Two other failures share the intake and the durable-queue path: Codex's
//! stream disconnect and a generic upstream rate limit. Both are capped per
//! conversation, reset by a successful turn, and always continue the OLD
//! session — a rate limit can only be waited out, never compacted away.

mod codex_workspace;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{broadcast, mpsc, RwLock};

use crate::acp::error::AcpError;
use crate::acp::manager::ConnectionManager;
use crate::acp::service_error::{is_rate_limit_code, STREAM_DISCONNECTED_CODE};
use crate::acp::session_state::SessionState;
use crate::acp::types::{AcpEvent, ConnectionStatus, EventEnvelope, PromptInputBlock};
use crate::acp::InternalEventBus;
use crate::db::entities::conversation::ConversationStatus;
use crate::db::service::conversation_service;
use crate::db::service::message_queue_control_service;
use crate::db::service::message_queue_service::{self, QueueItemInput};
use crate::db::AppDatabase;
use crate::models::agent::AgentType;
use crate::models::ConversationSelection;
use crate::web::event_bridge::{
    emit_event, ConversationChange, EventEmitter, MessageQueueChange, TurnLimitNewSession,
    TurnLimitRecoveryOutcome, TurnLimitRecoveryReport, CONVERSATION_CHANGED_EVENT,
    MESSAGE_QUEUE_CHANGED_EVENT, MESSAGE_QUEUE_STATE_EVENT,
    TURN_LIMIT_CONTINUATION_NEW_SESSION_EVENT, TURN_LIMIT_CONTINUATION_RECOVERY_EVENT,
};

/// The provider code this module reacts to.
pub const TURN_LIMIT_EXCEEDED_CODE: &str = "session_turn_limit_exceeded";

/// Same wording as the UI's `continuePromptText` (zh-CN) and mobile's
/// `CONTINUE_PROMPT_SUFFIX`: the backend is display-agnostic and the user's
/// locale is not available here, so this is the canonical continuation text.
const CONTINUATION_PROMPT: &str = "请继续上面会话的工作。";

/// What to do when a provider rejects a turn for hitting the session's turn
/// limit. `Compact` keeps the same session and queues the continuation at the
/// front of the persisted queue after compaction; it is offered as unverified because compaction
/// has no mechanism here to reset a provider-side turn counter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnLimitContinuationMode {
    #[default]
    Off,
    NewSession,
    Compact,
}

/// Hot-swappable recovery mode. Automatic recovery is off unless the user
/// explicitly enables it.
/// Recovery settings for the stream-disconnect error. Enabled by default
/// because a dead response stream leaves the turn unfinished; capped so a
/// broken provider cannot retry forever.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamDisconnectContinuationConfig {
    pub enabled: bool,
    pub max_count: u32,
}

impl Default for StreamDisconnectContinuationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_count: 3,
        }
    }
}

/// Recovery settings for a generic upstream rate limit. Enabled by default
/// because the provider will serve the retried turn once the window resets;
/// capped so a provider that keeps rejecting cannot retry forever.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitContinuationConfig {
    pub enabled: bool,
    pub max_count: u32,
}

impl Default for RateLimitContinuationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_count: 10,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnLimitContinuationConfig {
    pub mode: TurnLimitContinuationMode,
    pub stream_disconnect: StreamDisconnectContinuationConfig,
    pub rate_limit: RateLimitContinuationConfig,
}

/// Shared handle read by the worker on every request, so a settings save
/// reaches the next error without restarting a session.
#[derive(Clone, Debug, Default)]
pub struct TurnLimitContinuationRuntimeConfig {
    inner: Arc<RwLock<TurnLimitContinuationConfig>>,
}

impl TurnLimitContinuationRuntimeConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn snapshot(&self) -> TurnLimitContinuationConfig {
        self.inner.read().await.clone()
    }

    pub async fn set(&self, config: TurnLimitContinuationConfig) {
        *self.inner.write().await = config;
    }

    pub async fn mode(&self) -> TurnLimitContinuationMode {
        self.inner.read().await.mode
    }
    pub async fn stream_disconnect(&self) -> StreamDisconnectContinuationConfig {
        self.inner.read().await.stream_disconnect.clone()
    }

    pub async fn set_stream_disconnect(&self, config: StreamDisconnectContinuationConfig) {
        self.inner.write().await.stream_disconnect = config;
    }

    pub async fn rate_limit(&self) -> RateLimitContinuationConfig {
        self.inner.read().await.rate_limit.clone()
    }

    pub async fn set_rate_limit(&self, config: RateLimitContinuationConfig) {
        self.inner.write().await.rate_limit = config;
    }
}

/// Which provider error asked for recovery. All kinds share the intake and
/// dedup path; the turn limit has its own two recovery strategies, while the
/// other two always queue a continuation in the original session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContinuationKind {
    TurnLimit,
    StreamDisconnect,
    RateLimit,
}

/// Everything the manager-side worker needs to continue one failed session.
#[derive(Clone)]
pub struct ContinuationRequest {
    pub kind: ContinuationKind,
    pub conversation_id: i32,
    pub connection_id: String,
    pub agent_type: AgentType,
    pub working_dir: String,
    pub folder_id: i32,
    pub owner_window_label: String,
    /// The OLD session's live selector state, so the new session runs on the
    /// same model. Passed as one-shot client values to the new session.
    pub selection: ConversationSelection,
    /// Stable identity of the rejected user turn. The same turn can report
    /// its limit through both the RPC error and a terminal failure record, but
    /// a later prompt in the same conversation must be eligible again.
    pub turn_started_at_ms: u64,
    /// Only for inferred limits: the already answered attempt (and stop epoch)
    /// must still own the paused queue when the worker gets to it.
    inferred: Option<InferredStop>,
    pub emitter: EventEmitter,
}

#[derive(Clone)]
struct InferredStop {
    failed_attempt_id: String,
    cancel_epoch: u64,
}

/// Injected into every ACP connection so its error path can hand off to the
/// worker without holding a `ConnectionManager` or a database handle.
#[derive(Clone, Debug)]
pub struct ContinuationInjection {
    pub config: TurnLimitContinuationRuntimeConfig,
    tx: mpsc::UnboundedSender<ContinuationRequest>,
}

impl ContinuationInjection {
    pub fn new(tx: mpsc::UnboundedSender<ContinuationRequest>) -> Self {
        Self {
            tx,
            config: TurnLimitContinuationRuntimeConfig::new(),
        }
    }

    /// Both rejected RPCs and AIR failures delivered in successful responses
    /// must enter the same backend-owned recovery path.
    pub(crate) fn try_send_for_error(
        &self,
        code: Option<&str>,
        state: &SessionState,
        turn_started_at_ms: u64,
        emitter: &EventEmitter,
    ) {
        let kind = match code {
            Some(TURN_LIMIT_EXCEEDED_CODE) => ContinuationKind::TurnLimit,
            Some(STREAM_DISCONNECTED_CODE) => ContinuationKind::StreamDisconnect,
            Some(code) if is_rate_limit_code(code) => ContinuationKind::RateLimit,
            _ => return,
        };
        self.request(kind, state, turn_started_at_ms, emitter, None);
    }

    fn request(
        &self,
        kind: ContinuationKind,
        state: &SessionState,
        turn_started_at_ms: u64,
        emitter: &EventEmitter,
        inferred: Option<InferredStop>,
    ) {
        if state.suppress_turn_limit_continuation
            || crate::acp::approval_review::blocks_automatic_continuation(
                state.session_failures.values(),
            )
        {
            // Recovery prompts must not recursively recover themselves, and
            // no limit may replay an approval-rejected command.
            return;
        }
        let (Some(conversation_id), Some(folder_id)) = (state.conversation_id, state.folder_id)
        else {
            tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
                "[turn-limit-continuation] session not bound to a conversation/folder; skipping"
            );
            return;
        };
        self.try_send(ContinuationRequest {
            kind,
            inferred,
            conversation_id,
            connection_id: state.connection_id.clone(),
            agent_type: state.agent_type,
            working_dir: state
                .working_dir
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
            folder_id,
            owner_window_label: state.owner_window_label.clone(),
            selection: crate::acp::selection::selection_snapshot(state),
            turn_started_at_ms,
            emitter: emitter.clone(),
        });
    }

    /// Terminal failures may arrive in response metadata OR on the update
    /// channel. The live state merges both and settles old failures when the
    /// next user turn starts, so inspect only its unresolved terminal records.
    pub(crate) fn try_send_for_failures(
        &self,
        state: &SessionState,
        turn_started_at_ms: u64,
        emitter: &EventEmitter,
    ) {
        let code = state
            .session_failures
            .values()
            .filter(|record| record.severity == "error" && !record.resolved)
            .find_map(|record| {
                record
                    .details
                    .as_deref()
                    .and_then(crate::acp::service_error::agent_error_code)
                    .or_else(|| crate::acp::service_error::agent_error_code(&record.title))
            })
            .filter(|code| {
                code == TURN_LIMIT_EXCEEDED_CODE
                    || code == STREAM_DISCONNECTED_CODE
                    || is_rate_limit_code(code)
            });
        self.try_send_for_error(code.as_deref(), state, turn_started_at_ms, emitter);
    }

    /// Never block the error path: the event must still be emitted and the
    /// turn recorded even when the worker is gone.
    pub fn try_send(&self, request: ContinuationRequest) {
        if let Err(e) = self.tx.send(request) {
            tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation", "[turn-limit-continuation] worker unavailable: {e}");
        }
    }
}

/// The prompt text the new session receives: the old-session link is the same
/// text the UI composer sends, and the injected `get_session_info` tool is
/// what lets the agent read the old session's work from it.
pub fn build_continuation_prompt(title: &str, conversation_id: i32) -> String {
    format!("[{title}](codeg://session/{conversation_id}) {CONTINUATION_PROMPT}")
}

/// Consume continuation requests for the lifetime of the process.
pub async fn worker(
    mut rx: mpsc::UnboundedReceiver<ContinuationRequest>,
    db: AppDatabase,
    manager: ConnectionManager,
    data_dir: PathBuf,
    bus: Arc<InternalEventBus>,
    config: TurnLimitContinuationRuntimeConfig,
) {
    // One continuation per rejected turn: a provider may emit the same
    // rejection through multiple paths for one turn. Do not key this only by
    // conversation, because a user may stop and submit a later turn in that
    // same conversation which hits the limit again.
    let mut handled = HashSet::<(String, u64)>::new();
    // Consecutive failures per (conversation, recovery kind). Stream
    // disconnects and rate limits have independent budgets, but a successful
    // turn clears both streaks so a long-lived conversation keeps them.
    let mut consecutive_failures = HashMap::<(i32, ContinuationKind), u32>::new();
    let mut success_rx = bus.subscribe();
    while let Some(request) = rx.recv().await {
        // Settle completions that landed before this failure first. Only a
        // genuine end_turn with no unresolved error record counts as success:
        // AIR adapters can disguise a failure as end_turn.
        while let Ok(env) = success_rx.try_recv() {
            let successful = matches!(
                &env.payload,
                AcpEvent::TurnComplete { stop_reason, .. }
                    if stop_reason == "end_turn" || stop_reason.is_empty()
            );
            if successful {
                if let Some(state) = manager.get_state(&env.connection_id).await {
                    let (cid, failed) = {
                        let s = state.read().await;
                        (
                            s.conversation_id,
                            s.session_failures
                                .values()
                                .any(|record| record.severity == "error" && !record.resolved),
                        )
                    };
                    if let Some(cid) = cid {
                        if !failed {
                            consecutive_failures.remove(&(cid, ContinuationKind::StreamDisconnect));
                            consecutive_failures.remove(&(cid, ContinuationKind::RateLimit));
                        }
                    }
                }
            }
        }
        if !claim_continuation(
            &mut handled,
            &request.connection_id,
            request.turn_started_at_ms,
        ) {
            tracing::debug!(target: "codeg_lib::acp::turn_limit_continuation",
                "[turn-limit-continuation] already recovered connection {} turn {}",
                request.connection_id,
                request.turn_started_at_ms
            );
            continue;
        }
        let result = match request.kind {
            ContinuationKind::TurnLimit => {
                let mode = config.mode().await;
                match mode {
                    TurnLimitContinuationMode::Off => {
                        tracing::debug!(target: "codeg_lib::acp::turn_limit_continuation",
                            "[turn-limit-continuation] off, skipping conversation {}",
                            request.conversation_id
                        );
                        Ok(())
                    }
                    TurnLimitContinuationMode::NewSession => {
                        handle_continuation(&request, &db, &manager, &data_dir).await
                    }
                    TurnLimitContinuationMode::Compact => {
                        handle_compact_continuation(&request, &db, &manager, &bus).await
                    }
                }
            }
            ContinuationKind::StreamDisconnect => {
                let settings = config.stream_disconnect().await;
                if !settings.enabled {
                    tracing::debug!(target: "codeg_lib::acp::turn_limit_continuation",
                        "[turn-limit-continuation] stream-disconnect recovery disabled"
                    );
                    Ok(())
                } else {
                    handle_budgeted_continuation(
                        &request,
                        &db,
                        &manager,
                        &mut consecutive_failures,
                        settings.max_count,
                    )
                    .await
                }
            }
            ContinuationKind::RateLimit => {
                let settings = config.rate_limit().await;
                if !settings.enabled {
                    tracing::debug!(target: "codeg_lib::acp::turn_limit_continuation",
                        "[turn-limit-continuation] rate-limit recovery disabled"
                    );
                    Ok(())
                } else {
                    handle_budgeted_continuation(
                        &request,
                        &db,
                        &manager,
                        &mut consecutive_failures,
                        settings.max_count,
                    )
                    .await
                }
            }
        };
        if let Err(e) = result {
            tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
                "[turn-limit-continuation] failed for conversation {}: {e}",
                request.conversation_id
            );
        }
    }
}

/// The shared recovery path for the two failures that can only be retried in
/// place: stream disconnects and upstream rate limits. Both enqueue a
/// continuation at the front of the ORIGINAL session's queue and resume a
/// paused queue; each kind has its own consecutive-failure budget.
async fn handle_budgeted_continuation(
    request: &ContinuationRequest,
    db: &AppDatabase,
    manager: &ConnectionManager,
    failures: &mut HashMap<(i32, ContinuationKind), u32>,
    max_count: u32,
) -> Result<(), AcpError> {
    let label = match request.kind {
        ContinuationKind::RateLimit => "rate limit",
        _ => "stream-disconnect",
    };
    // The failure record lands before the turn's gate settles. Wait so the
    // queue is provably idle before enqueue + resume.
    let state = manager.get_state(&request.connection_id).await;
    if let Err(error) = wait_for_turn_settlement(
        state.as_ref(),
        db,
        request.conversation_id,
        RecoveryTarget::InPlace,
        Duration::from_secs(10),
    )
    .await
    {
        tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
            "[turn-limit-continuation] {label} settlement failed: {error}"
        );
        return Ok(());
    }
    let count = failures
        .entry((request.conversation_id, request.kind))
        .or_insert(0);
    if *count >= max_count {
        tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
            "[turn-limit-continuation] {label} cap {max_count} reached for conversation {}",
            request.conversation_id
        );
        emit_event(
            &request.emitter,
            TURN_LIMIT_CONTINUATION_RECOVERY_EVENT,
            TurnLimitRecoveryReport {
                conversation_id: request.conversation_id,
                outcome: TurnLimitRecoveryOutcome::MaxRetriesReached,
            },
        );
        return Ok(());
    }
    *count += 1;
    queue_continuation_in_old_session(request, db, manager).await?;
    emit_event(
        &request.emitter,
        TURN_LIMIT_CONTINUATION_RECOVERY_EVENT,
        TurnLimitRecoveryReport {
            conversation_id: request.conversation_id,
            outcome: TurnLimitRecoveryOutcome::Queued,
        },
    );
    // A failed turn leaves the queue paused. Enqueueing alone strands the
    // continuation behind the pause banner, so resume it the way the banner
    // button does.
    let owner = request.conversation_id.to_string();
    match message_queue_control_service::get_state(&db.conn, &owner).await {
        Ok(control) if control.status == "paused" => {
            if let Some(failed) = control.failed_attempt_id.clone() {
                match message_queue_control_service::request_continue(&db.conn, &owner, &failed)
                    .await
                {
                    Ok(next) => {
                        emit_event(&request.emitter, MESSAGE_QUEUE_STATE_EVENT, next);
                        manager.notify_message_queue(request.conversation_id);
                    }
                    Err(error) => {
                        tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
                            "[turn-limit-continuation] could not resume queue for {}: {error}",
                            request.conversation_id
                        )
                    }
                }
            }
        }
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
                "[turn-limit-continuation] could not read queue state for {}: {error}",
                request.conversation_id
            )
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum RecoveryTarget {
    InPlace,
    NewSession,
}

impl RecoveryTarget {
    fn blocking_hold(self, hold: Option<&str>) -> Option<&str> {
        // A new session copies the inherited error hold without draining the
        // queue. In-place recovery needs the queue itself. Stop, manual pause
        // (including an old handoff's duplicate guard) and unknown holds block both.
        match (self, hold) {
            (Self::NewSession, Some(message_queue_control_service::HOLD_CONTINUATION_ERROR)) => {
                None
            }
            _ => hold,
        }
    }
}

/// `TurnComplete` releases the in-memory gate before the lifecycle subscriber
/// persists its queue completion. Both barriers must settle before recovery:
/// sending after only the first one races admission's active-attempt check;
/// copying a new session at that point snapshots unfinished execution state.
async fn wait_for_turn_settlement(
    state: Option<&Arc<RwLock<SessionState>>>,
    db: &AppDatabase,
    conversation_id: i32,
    target: RecoveryTarget,
    timeout: Duration,
) -> Result<(), AcpError> {
    wait_for_turn_settlement_with_delay(state, db, conversation_id, target, timeout, || {
        tokio::time::sleep(Duration::from_millis(25))
    })
    .await
}

async fn wait_for_turn_settlement_with_delay<F>(
    state: Option<&Arc<RwLock<SessionState>>>,
    db: &AppDatabase,
    conversation_id: i32,
    target: RecoveryTarget,
    timeout: Duration,
    mut poll_delay: impl FnMut() -> F,
) -> Result<(), AcpError>
where
    F: std::future::Future<Output = ()>,
{
    let owner = conversation_id.to_string();
    tokio::time::timeout(timeout, async {
        loop {
            let in_flight = if let Some(state) = state {
                let s = state.read().await;
                if s.conversation_id != Some(conversation_id) {
                    return Err(AcpError::protocol("recovery conversation binding changed"));
                }
                // A denial may arrive after the recovery request was queued.
                if crate::acp::approval_review::blocks_automatic_continuation(
                    s.session_failures.values(),
                ) {
                    return Err(AcpError::protocol("automatic recovery blocked by approval denial"));
                }
                s.turn_in_flight
            } else {
                // A failed compact can lose its process entirely. The durable
                // barrier still has to settle before a fresh session is made.
                false
            };
            let control = message_queue_control_service::get_state(&db.conn, &owner)
                .await
                .map_err(|e| AcpError::protocol(format!("read recovery queue state: {e}")))?;
            // Waiting must not overrule a Stop/Pause or take over a recovery
            // already requested by the user while this worker was suspended.
            if let Some(hold) = target.blocking_hold(control.hold.as_deref()) {
                return Err(AcpError::protocol(format!(
                    "automatic recovery blocked by queue hold: {hold}"
                )));
            }
            if control.active_attempt_id.is_none() {
                // Until completion commits, error can still describe the
                // PREVIOUS failed attempt, not the turn we are waiting for.
                // A removed connection has no live failure records to inspect;
                // completion preserves the approval error on the durable barrier.
                if control.error.as_deref()
                    .and_then(crate::acp::service_error::agent_error_code)
                    .as_deref()
                    == Some(crate::acp::service_error::APPROVAL_REVIEW_TURN_LIMIT_CODE)
                {
                    return Err(AcpError::protocol("automatic recovery blocked by approval denial"));
                }
                if !matches!(control.status.as_str(), "open" | "paused") {
                    return Err(AcpError::protocol("another queue recovery already requested"));
                }
                if !in_flight {
                    return Ok(());
                }
            }
            poll_delay().await;
        }
    })
    .await
    .map_err(|_| AcpError::protocol(
        "turn-limit recovery timed out waiting for the live turn and durable queue attempt to settle",
    ))?
}

enum CompactTurnOutcome {
    Completed,
    Failed,
}

/// Wait for the compaction turn on `connection_id` to settle. Only events
/// strictly newer than `watermark` count — the rejected turn that triggered
/// this request publishes its own `TurnComplete` AFTER the handoff, and that
/// one must not be mistaken for the compaction's ending.
async fn wait_for_compaction_turn(
    rx: &mut broadcast::Receiver<Arc<EventEnvelope>>,
    state: &Arc<RwLock<SessionState>>,
    connection_id: &str,
    watermark: u64,
) -> CompactTurnOutcome {
    const LIVENESS_TICK: Duration = Duration::from_millis(500);
    const HARD_DEADLINE: Duration = Duration::from_secs(600);

    // The state fallback must not fire on the burst of events right after the
    // send (before the turn is admitted): seq rises while turn_in_flight is
    // still false. Require a turn we actually saw as in flight first.
    let mut saw_in_flight = false;
    tokio::time::timeout(HARD_DEADLINE, async {
        loop {
            tokio::select! {
                received = rx.recv() => match received {
                    Ok(env) if env.connection_id == connection_id && env.seq > watermark => {
                        match &env.payload {
                            AcpEvent::TurnComplete { stop_reason, .. } => {
                                return if stop_reason == "end_turn" || stop_reason.is_empty() {
                                    CompactTurnOutcome::Completed
                                } else {
                                    CompactTurnOutcome::Failed
                                };
                            }
                            AcpEvent::Error { terminal: true, .. } => {
                                return CompactTurnOutcome::Failed;
                            }
                            // AIR adapters report a failed compact with an
                            // error record followed by a disguised end_turn.
                            AcpEvent::SessionFailure { record }
                                if record.severity == "error" && !record.resolved =>
                            {
                                return CompactTurnOutcome::Failed;
                            }
                            AcpEvent::StatusChanged {
                                status: ConnectionStatus::Disconnected | ConnectionStatus::Error,
                            } => return CompactTurnOutcome::Failed,
                            _ => {}
                        }
                    }
                    Ok(_) => {}
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        // A lagging receiver may have dropped the TurnComplete;
                        // the live state still records whether the turn ended.
                        let s = state.read().await;
                        if s.turn_in_flight {
                            saw_in_flight = true;
                        } else if saw_in_flight && s.event_seq > watermark {
                            return CompactTurnOutcome::Completed;
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        return CompactTurnOutcome::Failed;
                    }
                },
                _ = tokio::time::sleep(LIVENESS_TICK) => {
                    let s = state.read().await;
                    if matches!(s.status, ConnectionStatus::Disconnected | ConnectionStatus::Error) {
                        return CompactTurnOutcome::Failed;
                    }
                    if s.turn_in_flight {
                        saw_in_flight = true;
                    } else if saw_in_flight && s.event_seq > watermark {
                        return CompactTurnOutcome::Completed;
                    }
                }
            }
        }
    })
    .await
    .unwrap_or(CompactTurnOutcome::Failed)
}

/// Re-check the durable barrier immediately before sending `/compact`. The
/// settlement wait above can pass and then the user's error-bar "继续" flips
/// the queue to `resume_requested`; a compaction turn sent on top of that
/// races the manual resume and can be misread as a compaction failure.
/// Fail closed: a state we cannot read is a state we cannot prove safe to
/// take over.
async fn manual_recovery_took_over(db: &AppDatabase, conversation_id: i32) -> bool {
    let owner = conversation_id.to_string();
    match message_queue_control_service::get_state(&db.conn, &owner).await {
        Ok(control) => {
            control.status == "resume_requested"
                || control.status == "resuming"
                || control.active_attempt_id.is_some()
                || control.hold.is_some()
        }
        Err(error) => {
            tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
                "[turn-limit-continuation] could not recheck queue barrier: {error}"
            );
            true
        }
    }
}

/// Put the continuation at the front of the ORIGINAL conversation's queue.
/// Shared by compact degradation, stream-disconnect and rate-limit recovery:
/// none of them creates a new session.
async fn queue_continuation_in_old_session(
    request: &ContinuationRequest,
    db: &AppDatabase,
    manager: &ConnectionManager,
) -> Result<(), AcpError> {
    let title = conversation_service::get_by_id(&db.conn, request.conversation_id)
        .await
        .map_err(|e| AcpError::protocol(format!("read old conversation: {e}")))?
        .title
        .unwrap_or_else(|| format!("session {}", request.conversation_id));
    let owner_id = request.conversation_id.to_string();
    let inserted = message_queue_service::enqueue_front_once(
        &db.conn,
        &owner_id,
        continuation_queue_item(
            &title,
            request.conversation_id,
            request.turn_started_at_ms,
            request.kind,
        ),
    )
    .await
    .map_err(|e| AcpError::protocol(format!("queue continuation prompt: {e}")))?;
    if inserted {
        let items = message_queue_service::list(&db.conn, &owner_id)
            .await
            .map_err(|e| AcpError::protocol(format!("read continuation queue: {e}")))?;
        emit_event(
            &request.emitter,
            MESSAGE_QUEUE_CHANGED_EVENT,
            MessageQueueChange {
                owner_id: owner_id.clone(),
                origin: match request.kind {
                    ContinuationKind::RateLimit => "backend-rate-limit",
                    _ => "backend-turn-limit",
                }
                .into(),
                items,
            },
        );
        manager.notify_message_queue(request.conversation_id);
        tracing::info!(target: "codeg_lib::acp::turn_limit_continuation",
            "[turn-limit-continuation] queued continuation for conversation {}",
            request.conversation_id
        );
    } else {
        tracing::debug!(target: "codeg_lib::acp::turn_limit_continuation",
            "[turn-limit-continuation] continuation already queued or settled for conversation {}",
            request.conversation_id
        );
    }
    Ok(())
}

/// Providers can keep retrying a rejected request on the same turn (Codex
/// announces every attempt before the turn finally fails). Recovery is
/// handed off on the FIRST such announcement, so stop the turn here instead
/// of waiting out the agent's whole retry budget.
async fn stop_retrying_turn(manager: &ConnectionManager, request: &ContinuationRequest) {
    let in_flight = match manager.get_state(&request.connection_id).await {
        Some(state) => {
            let s = state.read().await;
            s.turn_in_flight && s.conversation_id == Some(request.conversation_id)
        }
        None => false,
    };
    if in_flight {
        if let Err(e) = manager.interrupt_turn(&request.connection_id).await {
            tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
                "[turn-limit-continuation] could not interrupt retrying turn {}: {e}",
                request.connection_id
            );
        } else {
            tracing::info!(target: "codeg_lib::acp::turn_limit_continuation",
                "[turn-limit-continuation] interrupted retrying turn on {}",
                request.connection_id
            );
        }
    }
}

/// Explicit provider retries can still be in flight. A normal Codex end, on
/// the other hand, is already settling: interrupting now could cancel the
/// user's NEXT turn. Only recover if that very failure still owns the queue.
async fn settle_turn_limit(
    request: &ContinuationRequest,
    db: &AppDatabase,
    manager: &ConnectionManager,
    state: Option<&Arc<RwLock<SessionState>>>,
    target: RecoveryTarget,
) -> Result<bool, AcpError> {
    if request.inferred.is_none() {
        stop_retrying_turn(manager, request).await;
    }
    wait_for_turn_settlement(
        state,
        db,
        request.conversation_id,
        target,
        Duration::from_secs(10),
    )
    .await?;
    let Some(stop) = &request.inferred else {
        return Ok(true);
    };
    let Some(state) = state else { return Ok(false) };
    let control =
        message_queue_control_service::get_state(&db.conn, &request.conversation_id.to_string())
            .await
            .map_err(|e| AcpError::protocol(format!("read inferred limit queue state: {e}")))?;
    let s = state.read().await;
    Ok(control.status == "paused"
        && control.failed_attempt_id.as_deref() == Some(stop.failed_attempt_id.as_str())
        && target.blocking_hold(control.hold.as_deref()).is_none()
        && control.active_attempt_id.is_none()
        && !s.turn_in_flight
        && s.admission_cancels == stop.cancel_epoch)
}

/// The compact mode: send the agent's compact command on the SAME session,
/// wait for that turn, then queue the continuation prompt at the front of the
/// persisted queue. This mode never creates a new session: an absent or failed
/// compact command still lands the continuation in the old queue, and the
/// degraded outcome is announced on TURN_LIMIT_CONTINUATION_RECOVERY_EVENT
/// so a client can warn the user the context was not actually compacted.
async fn handle_compact_continuation(
    request: &ContinuationRequest,
    db: &AppDatabase,
    manager: &ConnectionManager,
    bus: &InternalEventBus,
) -> Result<(), AcpError> {
    let state = manager
        .get_state(&request.connection_id)
        .await
        .ok_or(AcpError::ProcessExited)?;
    if !settle_turn_limit(request, db, manager, Some(&state), RecoveryTarget::InPlace).await? {
        return Ok(());
    }

    let (advertised, watermark) = {
        let s = state.read().await;
        (s.available_commands.clone(), s.event_seq)
    };
    let outcome = match codeg_core::acp::compact::resolve_compact_command(
        None,
        request.agent_type,
        &advertised,
    ) {
        None => {
            tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
                "[turn-limit-continuation] no compact command for {:?}; queuing in the old session without compaction",
                request.agent_type
            );
            TurnLimitRecoveryOutcome::CompactionUnavailable
        }
        Some(command) => {
            // The user's "继续" may have landed in the window between
            // settlement and this send. Let that manual resume own the
            // session rather than racing a compaction turn into it.
            if manual_recovery_took_over(db, request.conversation_id).await {
                tracing::info!(target: "codeg_lib::acp::turn_limit_continuation",
                    "[turn-limit-continuation] manual recovery took over conversation {}; skipping automatic compaction",
                    request.conversation_id
                );
                return Ok(());
            }
            // Subscribe BEFORE the send: the turn can finish the instant it is queued.
            let mut rx = bus.subscribe();
            match manager
                .send_turn_limit_recovery_prompt(
                    db,
                    &request.connection_id,
                    vec![PromptInputBlock::Text {
                        text: command.clone(),
                    }],
                    request.folder_id,
                    request.conversation_id,
                )
                .await
            {
                Ok(_) => {
                    tracing::info!(target: "codeg_lib::acp::turn_limit_continuation",
                        "[turn-limit-continuation] compacting conversation {} with {command}",
                        request.conversation_id
                    );
                    // Enqueue now that the compact attempt owns the queue
                    // slot: the item is visible at the front for the whole
                    // compaction turn and cannot be drained before it.
                    queue_continuation_in_old_session(request, db, manager).await?;
                    if matches!(
                        wait_for_compaction_turn(
                            &mut rx,
                            &state,
                            &request.connection_id,
                            watermark
                        )
                        .await,
                        CompactTurnOutcome::Failed
                    ) {
                        tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
                            "[turn-limit-continuation] compaction failed; queuing in the old session without compaction"
                        );
                        TurnLimitRecoveryOutcome::CompactionFailed
                    } else {
                        TurnLimitRecoveryOutcome::Compacted
                    }
                }
                Err(error) => {
                    tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
                        "[turn-limit-continuation] compaction send failed: {error}; queuing in the old session"
                    );
                    TurnLimitRecoveryOutcome::CompactionFailed
                }
            }
        }
    };

    queue_continuation_in_old_session(request, db, manager).await?;
    // The compact-start enqueue could not drain while its attempt owned the
    // slot. That attempt has settled now; wake the drainer for the row at
    // the front of the queue.
    manager.notify_message_queue(request.conversation_id);
    emit_event(
        &request.emitter,
        TURN_LIMIT_CONTINUATION_RECOVERY_EVENT,
        TurnLimitRecoveryReport {
            conversation_id: request.conversation_id,
            outcome,
        },
    );
    Ok(())
}

fn claim_continuation(
    handled: &mut HashSet<(String, u64)>,
    connection_id: &str,
    turn_started_at_ms: u64,
) -> bool {
    handled.insert((connection_id.to_owned(), turn_started_at_ms))
}

fn continuation_queue_item(
    title: &str,
    conversation_id: i32,
    turn_started_at_ms: u64,
    kind: ContinuationKind,
) -> QueueItemInput {
    // Each kind gets its own stable id: a rate-limit continuation must not
    // dedup against a stream-disconnect one for the same rejected turn, and
    // both must survive a stale client's full queue save.
    let prefix = match kind {
        ContinuationKind::RateLimit => "system:rate-limit-continue:",
        _ => "system:turn-limit-continue:",
    };
    QueueItemInput {
        id: format!("{prefix}{conversation_id}:{turn_started_at_ms}"),
        draft_json: serde_json::json!({
            "blocks": [{
                "type": "text",
                "text": build_continuation_prompt(title, conversation_id),
            }]
        })
        .to_string(),
        mode_id: None,
        adopt_send_time_mode: true,
    }
}

async fn handle_continuation(
    request: &ContinuationRequest,
    db: &AppDatabase,
    manager: &ConnectionManager,
    data_dir: &Path,
) -> Result<(), AcpError> {
    let state = manager.get_state(&request.connection_id).await;
    if !settle_turn_limit(
        request,
        db,
        manager,
        state.as_ref(),
        RecoveryTarget::NewSession,
    )
    .await?
    {
        return Ok(());
    }

    // Stop the rejected turn first. `cancel` already flips the row to
    // `Cancelled` and broadcasts the status change, so no UI is left showing
    // a session that can no longer make progress.
    if let Err(e) = manager
        .cancel(&db.conn, &request.connection_id, false)
        .await
    {
        tracing::warn!(target: "codeg_lib::acp::turn_limit_continuation",
            "[turn-limit-continuation] could not cancel {}: {e}",
            request.connection_id
        );
    }
    conversation_service::update_status(
        &db.conn,
        request.conversation_id,
        ConversationStatus::Completed,
    )
    .await
    .map_err(|e| AcpError::protocol(format!("mark old conversation completed: {e}")))?;
    emit_event(
        &request.emitter,
        CONVERSATION_CHANGED_EVENT,
        ConversationChange::Status {
            id: request.conversation_id,
            status: "completed".to_string(),
        },
    );

    let old = conversation_service::get_by_id(&db.conn, request.conversation_id)
        .await
        .map_err(|e| AcpError::protocol(format!("read old conversation: {e}")))?;
    let title = old
        .title
        .unwrap_or_else(|| format!("session {}", request.conversation_id));
    let (new_id, folder_id, working_dir) =
        if old.kind == crate::db::entities::conversation::ConversationKind::Chat {
            // Each chat continuation owns a fresh hidden folder, just like a
            // manually continued chat, never a second row in the old scratch dir.
            let created = crate::commands::conversation_ops::create_chat_continuation_core(
                &db.conn,
                data_dir,
                request.agent_type,
                Some(title.clone()),
                None,
                Some(request.conversation_id),
            )
            .await
            .map_err(|e| AcpError::protocol(format!("create chat continuation: {e}")))?;
            (
                created.conversation_id,
                created.folder_id,
                created.folder.path,
            )
        } else {
            let id = crate::commands::conversation_ops::create_conversation_with_continuation_core(
                &db.conn,
                request.folder_id,
                request.agent_type,
                Some(title.clone()),
                Some(request.conversation_id),
            )
            .await
            .map_err(|e| AcpError::protocol(format!("create continuation conversation: {e}")))?;
            (id, request.folder_id, request.working_dir.clone())
        };
    crate::commands::conversation_ops::emit_conversation_upsert(&request.emitter, &db.conn, new_id)
        .await;

    crate::commands::conversation_ops::emit_continuation_queue_states(
        &request.emitter,
        &db.conn,
        Some(request.conversation_id),
        new_id,
    )
    .await;

    let runtime_env =
        crate::commands::acp::build_session_runtime_env(db, request.agent_type, None, data_dir)
            .await?;
    crate::commands::acp::verify_agent_installed(request.agent_type).await?;
    let spawned = crate::commands::acp::spawn_and_bind_conversation_selection(
        manager,
        &db.conn,
        request.agent_type,
        Some(working_dir),
        None, // a fresh session: resuming the old one would just hit the limit again
        runtime_env,
        request.owner_window_label.clone(),
        request.emitter.clone(),
        Some(new_id),
        request.selection.mode_id.clone(),
        request.selection.config_values.clone(),
    )
    .await?;
    spawned
        .bound
        .map_err(|e| AcpError::protocol(format!("bind continuation conversation: {e}")))?;

    // A fresh spawn returns before `session/new` finishes. Wait for the agent
    // session so the auto-sent prompt cannot be dropped on a half-open one.
    let state = manager
        .get_state(&spawned.connection_id)
        .await
        .ok_or(AcpError::ProcessExited)?;
    tokio::time::timeout(Duration::from_secs(70), async {
        loop {
            {
                let state = state.read().await;
                if matches!(
                    state.status,
                    ConnectionStatus::Error | ConnectionStatus::Disconnected
                ) {
                    return Err(AcpError::ProcessExited);
                }
                if state.external_id.is_some() && state.status == ConnectionStatus::Connected {
                    return Ok(());
                }
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .map_err(|_| AcpError::InitializeTimeout)??;

    manager
        .send_turn_limit_recovery_prompt(
            db,
            &spawned.connection_id,
            vec![PromptInputBlock::Text {
                text: build_continuation_prompt(&title, request.conversation_id),
            }],
            folder_id,
            new_id,
        )
        .await?;
    // Creation alone is not success: the agent may fail to start or refuse the prompt.
    emit_new_session_continuation(&request.emitter, request.conversation_id, new_id, folder_id);
    tracing::info!(target: "codeg_lib::acp::turn_limit_continuation",
        "[turn-limit-continuation] conversation {} -> {} ({})",
        request.conversation_id,
        new_id,
        spawned.connection_id
    );
    Ok(())
}

fn emit_new_session_continuation(
    emitter: &EventEmitter,
    source_conversation_id: i32,
    target_conversation_id: i32,
    target_folder_id: i32,
) {
    emit_event(
        emitter,
        TURN_LIMIT_CONTINUATION_NEW_SESSION_EVENT,
        TurnLimitNewSession {
            source_conversation_id,
            target_conversation_id,
            target_folder_id,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failed_state() -> SessionState {
        let mut state = SessionState::new(
            "conn-limit".into(),
            AgentType::Codex,
            Some(PathBuf::from("project")),
            "main".into(),
            Some(7),
        );
        state.conversation_id = Some(42);
        state.current_mode = Some("plan".into());
        state
    }

    fn failure_record() -> crate::acp::types::SessionFailureRecord {
        serde_json::from_value(serde_json::json!({
            "id": "turn:error", "revision": 1, "category": "request",
            "severity": "error", "title": "This conversation has reached 100 model turns.",
            "details": r#"{"error":{"code":"session_turn_limit_exceeded","type":"invalid_request_error"}}"#,
        })).unwrap()
    }

    async fn wait_for_recovery_item(
        db: &AppDatabase,
        owner: &str,
        item_id: &str,
    ) -> crate::models::MessageQueueItem {
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                let items = message_queue_service::list(&db.conn, owner).await.unwrap();
                if let Some(item) = items.into_iter().find(|item| item.id == item_id) {
                    return item;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("recovery queue item {item_id} was not queued"))
    }

    async fn fail_recovery_attempt(
        db: &AppDatabase,
        owner: &str,
        connection: &str,
        item: &crate::models::MessageQueueItem,
        error: &str,
    ) {
        use crate::db::service::message_queue_control_service as control;

        let state = tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                let state = control::get_state(&db.conn, owner).await.unwrap();
                if state.status == "resume_requested" {
                    return state;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the queued recovery must request continuation before it can be sent");
        let failed_attempt_id = state
            .failed_attempt_id
            .expect("the recovery must reference the failed user attempt");
        let claim = message_queue_service::claim_item(
            &db.conn,
            owner,
            &item.id,
            &format!("test-claim-{}", item.id),
        )
        .await
        .unwrap()
        .expect("the recovery item must be claimable");
        message_queue_service::mark_sending(&db.conn, &claim)
            .await
            .unwrap();
        message_queue_service::acknowledge(&db.conn, &claim)
            .await
            .unwrap();
        let attempt = control::begin_attempt(
            &db.conn,
            owner,
            connection,
            &item.id,
            &item.draft_json,
            Some(&failed_attempt_id),
        )
        .await
        .unwrap();
        let state = control::complete_attempt(
            &db.conn,
            &control::QueueTurnCompletion {
                attempt_id: attempt.id,
                owner_id: owner.into(),
                success: false,
                cancelled: false,
                user_cancelled: false,
                error: Some(error.into()),
            },
        )
        .await
        .unwrap();
        assert_eq!(state.status, "paused");
    }

    async fn fail_manual_follow_up(db: &AppDatabase, owner: &str, connection: &str, error: &str) {
        use crate::db::service::message_queue_control_service as control;

        let attempt =
            control::begin_attempt(&db.conn, owner, connection, "user-follow-up", "{}", None)
                .await
                .unwrap();
        let state = control::complete_attempt(
            &db.conn,
            &control::QueueTurnCompletion {
                attempt_id: attempt.id,
                owner_id: owner.into(),
                success: false,
                cancelled: false,
                user_cancelled: false,
                error: Some(error.into()),
            },
        )
        .await
        .unwrap();
        assert_eq!(state.status, "paused");
    }

    #[test]
    fn terminal_session_failure_requests_recovery_with_the_live_selection() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let injection = ContinuationInjection::new(tx);
        let mut state = failed_state();
        let record = failure_record();
        state.session_failures.insert(record.id.clone(), record);
        injection.try_send_for_failures(&state, 100, &EventEmitter::Noop);
        let request = rx
            .try_recv()
            .expect("terminal AIR failures must reach the recovery worker");
        assert_eq!(request.conversation_id, 42);
        assert_eq!(request.folder_id, 7);
        assert_eq!(request.connection_id, "conn-limit");
        assert_eq!(request.agent_type, AgentType::Codex);
        assert_eq!(request.selection.mode_id.as_deref(), Some("plan"));
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn retry_warnings_resolved_failures_and_other_errors_do_not_recover() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let injection = ContinuationInjection::new(tx);
        let mut warning = failure_record();
        warning.severity = "warning".into();
        let mut resolved = failure_record();
        resolved.resolved = true;
        let mut other = failure_record();
        other.details = Some(r#"{"error":{"code":"some_other_error"}}"#.into());
        for record in [warning, resolved, other] {
            let mut state = failed_state();
            state.session_failures.insert(record.id.clone(), record);
            injection.try_send_for_failures(&state, 100, &EventEmitter::Noop);
            assert!(rx.try_recv().is_err());
        }
    }

    #[test]
    fn rate_limit_failure_requests_recovery_with_rate_limit_kind() {
        for details in [
            r#"rate limit exceeded: Upstream rate limit exceeded, please retry later"#,
            r#"{"error":{"code":"rate_limit_exceeded"}}"#,
            r#"{"error":{"code":"rate_limit_error"}}"#,
            r#"{"status":429,"error":{"message":"slow down"}}"#,
        ] {
            let (tx, mut rx) = mpsc::unbounded_channel();
            let injection = ContinuationInjection::new(tx);
            let mut state = failed_state();
            let mut record = failure_record();
            record.details = Some(details.into());
            state.session_failures.insert(record.id.clone(), record);
            injection.try_send_for_failures(&state, 100, &EventEmitter::Noop);
            let request = rx
                .try_recv()
                .unwrap_or_else(|_| panic!("rate limit must reach recovery: {details}"));
            assert_eq!(request.kind, ContinuationKind::RateLimit, "{details}");
            assert!(rx.try_recv().is_err());
        }
    }

    #[test]
    fn turn_limit_in_a_failure_title_also_requests_recovery() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let injection = ContinuationInjection::new(tx);
        let mut state = failed_state();
        let mut record = failure_record();
        record.title = record.details.take().unwrap();
        state.session_failures.insert(record.id.clone(), record);
        injection.try_send_for_failures(&state, 100, &EventEmitter::Noop);
        assert_eq!(rx.try_recv().unwrap().conversation_id, 42);
    }

    #[test]
    fn an_adapter_normalized_failure_also_requests_recovery() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let injection = ContinuationInjection::new(tx);
        let mut state = failed_state();
        let mut record = failure_record();
        record.title = "This conversation has reached 100 model turns. Run /compact to continue with a summarized context, or /new to start a new session.".into();
        record.details = None;
        state.session_failures.insert(record.id.clone(), record);
        injection.try_send_for_failures(&state, 100, &EventEmitter::Noop);
        assert_eq!(rx.try_recv().unwrap().conversation_id, 42);
    }

    #[test]
    fn an_unresolved_approval_rejection_blocks_all_automatic_turn_limit_recovery() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let injection = ContinuationInjection::new(tx);
        let mut state = failed_state();
        let mut approval = failure_record();
        approval.id = "review:exec-7".into();
        approval.title = "Execution approval failed".into();
        approval.details =
            Some(r#"{"error":{"code":"approval_review_turn_limit_exceeded"}}"#.into());
        state.session_failures.insert(approval.id.clone(), approval);
        let main = failure_record();
        state.session_failures.insert(main.id.clone(), main);
        injection.try_send_for_error(
            Some(TURN_LIMIT_EXCEEDED_CODE),
            &state,
            100,
            &EventEmitter::Noop,
        );
        injection.try_send_for_failures(&state, 100, &EventEmitter::Noop);
        assert!(
            rx.try_recv().is_err(),
            "automatic continuation would replay an approval-rejected action"
        );
        state
            .session_failures
            .get_mut("review:exec-7")
            .unwrap()
            .resolved = true;
        injection.try_send_for_failures(&state, 100, &EventEmitter::Noop);
        assert_eq!(rx.try_recv().unwrap().conversation_id, 42);
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn automatic_recovery_turn_cannot_recover_itself_but_later_user_can() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let injection = ContinuationInjection::new(tx);
        let mut state = failed_state();
        state.suppress_turn_limit_continuation = true;
        let failure = failure_record();
        state.session_failures.insert(failure.id.clone(), failure);
        injection.try_send_for_error(
            Some(TURN_LIMIT_EXCEEDED_CODE),
            &state,
            101,
            &EventEmitter::Noop,
        );
        injection.try_send_for_failures(&state, 101, &EventEmitter::Noop);
        assert!(
            rx.try_recv().is_err(),
            "automatic recovery must not recursively recover itself"
        );

        state.suppress_turn_limit_continuation = false;
        injection.try_send_for_failures(&state, 102, &EventEmitter::Noop);
        assert_eq!(rx.try_recv().unwrap().turn_started_at_ms, 102);
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn prompt_admission_marks_only_automatic_recovery_and_resets_for_a_user() {
        use crate::db::test_helpers;
        for origin in [
            "direct-recovery",
            "queued-recovery",
            "ordinary-queue",
            "manual-recovery",
        ] {
            let db = test_helpers::fresh_in_memory_db().await;
            let folder = test_helpers::seed_folder(&db, "/tmp/recovery-boundary").await;
            let cid = test_helpers::seed_conversation(&db, folder, AgentType::Codex).await;
            let manager = ConnectionManager::new();
            let mut commands = manager
                .insert_test_connection_live(
                    "conn-limit",
                    AgentType::Codex,
                    None,
                    EventEmitter::Noop,
                )
                .await;
            let state = manager.get_state("conn-limit").await.unwrap();
            {
                let mut state = state.write().await;
                state.conversation_id = Some(cid);
                state.folder_id = Some(folder);
            }
            let blocks = || {
                vec![PromptInputBlock::Text {
                    text: "/compact".into(),
                }]
            };
            match origin {
                "direct-recovery" => manager
                    .send_turn_limit_recovery_prompt(&db, "conn-limit", blocks(), folder, cid)
                    .await
                    .unwrap(),
                "manual-recovery" => manager
                    .send_manual_queued_prompt(
                        &db,
                        "conn-limit",
                        blocks(),
                        folder,
                        cid,
                        None,
                        "queue-system:turn-limit-continue:42:100".into(),
                        None,
                    )
                    .await
                    .and_then(crate::acp::types::PromptSendOutcome::into_result)
                    .unwrap(),
                _ => manager
                    .send_queued_prompt(
                        &db,
                        "conn-limit",
                        blocks(),
                        folder,
                        cid,
                        None,
                        if origin == "queued-recovery" {
                            "queue-system:turn-limit-continue:42:100"
                        } else {
                            "queue-user-queued-work"
                        }
                        .into(),
                        None,
                    )
                    .await
                    .and_then(crate::acp::types::PromptSendOutcome::into_result)
                    .unwrap(),
            };
            assert!(commands.try_recv().is_ok());
            let automatic = matches!(origin, "direct-recovery" | "queued-recovery");
            assert_eq!(
                state.read().await.suppress_turn_limit_continuation,
                automatic,
                "{origin}"
            );

            let (tx, mut rx) = mpsc::unbounded_channel();
            let injection = ContinuationInjection::new(tx);
            {
                let current = state.read().await;
                injection.try_send_for_error(
                    Some(TURN_LIMIT_EXCEEDED_CODE),
                    &current,
                    101,
                    &EventEmitter::Noop,
                );
            }
            assert_eq!(rx.try_recv().is_err(), automatic, "{origin}");

            // An actual later admission replaces the policy: this is not a
            // permanent connection-wide ban on recovery after compaction.
            state.write().await.turn_in_flight = false;
            manager
                .send_prompt("conn-limit", blocks(), crate::acp::prompt_admission::PromptSource::user())
                .await
                .unwrap();
            assert!(!state.read().await.suppress_turn_limit_continuation);
            {
                let current = state.read().await;
                injection.try_send_for_error(
                    Some(TURN_LIMIT_EXCEEDED_CODE),
                    &current,
                    102,
                    &EventEmitter::Noop,
                );
            }
            assert_eq!(rx.try_recv().unwrap().turn_started_at_ms, 102);
        }
    }

    #[tokio::test]
    async fn compact_recovery_waits_for_durable_rejected_turn_settlement() {
        use crate::db::service::message_queue_control_service as control;
        use crate::db::test_helpers;

        let db = test_helpers::fresh_in_memory_db().await;
        let folder = test_helpers::seed_folder(&db, "/tmp/compact-settlement").await;
        let cid = test_helpers::seed_conversation(&db, folder, AgentType::Codex).await;
        let owner = cid.to_string();
        let manager = ConnectionManager::new();
        let mut commands = manager
            .insert_test_connection_live("conn-limit", AgentType::Codex, None, EventEmitter::Noop)
            .await;
        let state = manager.get_state("conn-limit").await.unwrap();
        {
            let mut s = state.write().await;
            s.conversation_id = Some(cid);
            s.folder_id = Some(folder);
            // TurnComplete has already cleared the live gate, but its
            // lifecycle subscriber has not committed complete_attempt yet.
            s.turn_in_flight = false;
        }
        let rejected =
            control::begin_attempt(&db.conn, &owner, "conn-limit", "user-turn", "{}", None)
                .await
                .unwrap();
        let request = ContinuationRequest {
            inferred: None,
            kind: ContinuationKind::TurnLimit,
            conversation_id: cid,
            connection_id: "conn-limit".into(),
            agent_type: AgentType::Codex,
            working_dir: "/tmp/compact-settlement".into(),
            folder_id: folder,
            owner_window_label: "test-window".into(),
            selection: ConversationSelection::default(),
            turn_started_at_ms: 100,
            emitter: EventEmitter::Noop,
        };
        let bus = InternalEventBus::new(Arc::new(crate::acp::EventBusMetrics::default()));
        let recover = handle_compact_continuation(&request, &db, &manager, &bus);
        let lifecycle = async {
            // Hold the durable barrier long enough for the worker to observe
            // it. There must not be a compact command before this commit.
            tokio::time::sleep(Duration::from_millis(75)).await;
            assert!(commands.try_recv().is_err());
            control::complete_attempt(
                &db.conn,
                &control::QueueTurnCompletion {
                    attempt_id: rejected.id,
                    owner_id: owner.clone(),
                    success: false,
                    cancelled: false,
                    user_cancelled: false,
                    error: Some(failure_record().details.unwrap()),
                },
            )
            .await
            .unwrap();
            let command = tokio::time::timeout(Duration::from_secs(2), commands.recv())
                .await
                .expect("compact must be sent after durable settlement")
                .unwrap();
            let crate::acp::connection::ConnectionCommand::Prompt { blocks, .. } = command else {
                panic!("expected compact prompt");
            };
            assert!(matches!(&blocks[..], [PromptInputBlock::Text { text }] if text == "/compact"));
            let attempt = control::get_state(&db.conn, &owner)
                .await
                .unwrap()
                .active_attempt_id
                .expect("compact owns its own durable attempt");
            control::complete_attempt(
                &db.conn,
                &control::QueueTurnCompletion {
                    attempt_id: attempt,
                    owner_id: owner.clone(),
                    success: true,
                    cancelled: false,
                    user_cancelled: false,
                    error: None,
                },
            )
            .await
            .unwrap();
            let seq = {
                let mut s = state.write().await;
                s.turn_in_flight = false;
                s.event_seq += 1;
                s.event_seq
            };
            bus.send(Arc::new(EventEnvelope {
                seq,
                connection_id: "conn-limit".into(),
                payload: AcpEvent::TurnComplete {
                    origin: Default::default(),
                    session_id: "session".into(),
                    stop_reason: "end_turn".into(),
                    agent_type: "codex".into(),
                },
            }));
        };
        let (result, ()) = tokio::join!(recover, lifecycle);
        result.expect("recovery must not race the lifecycle DB completion");
        let items = message_queue_service::list(&db.conn, &owner).await.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, format!("system:turn-limit-continue:{cid}:100"));
        assert!(control::can_drain(&db.conn, &owner).await.unwrap());
        assert!(
            commands.try_recv().is_err(),
            "only one compact command is sent"
        );
    }

    #[tokio::test]
    async fn compact_without_command_queues_in_old_session_and_reports_degraded_outcome() {
        use crate::db::service::message_queue_control_service as control;
        use crate::db::test_helpers;
        use crate::web::event_bridge::WebEventBroadcaster;

        let db = test_helpers::fresh_in_memory_db().await;
        let folder = test_helpers::seed_folder(&db, "/tmp/compact-no-command").await;
        let cid = test_helpers::seed_conversation(&db, folder, AgentType::ZCode).await;
        let owner = cid.to_string();
        let manager = ConnectionManager::new();
        let mut commands = manager
            .insert_test_connection_live("conn-zcode", AgentType::ZCode, None, EventEmitter::Noop)
            .await;
        let state = manager.get_state("conn-zcode").await.unwrap();
        {
            let mut s = state.write().await;
            s.conversation_id = Some(cid);
            s.folder_id = Some(folder);
            s.turn_in_flight = false;
        }
        let rejected =
            control::begin_attempt(&db.conn, &owner, "conn-zcode", "user-turn", "{}", None)
                .await
                .unwrap();
        control::complete_attempt(
            &db.conn,
            &control::QueueTurnCompletion {
                attempt_id: rejected.id,
                owner_id: owner.clone(),
                success: false,
                cancelled: false,
                user_cancelled: false,
                error: Some(failure_record().details.unwrap()),
            },
        )
        .await
        .unwrap();

        let broadcaster = Arc::new(WebEventBroadcaster::new());
        let mut global_rx = broadcaster.subscribe();
        let emitter = EventEmitter::test_web_only(broadcaster);
        let request = ContinuationRequest {
            inferred: None,
            kind: ContinuationKind::TurnLimit,
            conversation_id: cid,
            connection_id: "conn-zcode".into(),
            agent_type: AgentType::ZCode,
            working_dir: "/tmp/compact-no-command".into(),
            folder_id: folder,
            owner_window_label: "test-window".into(),
            selection: ConversationSelection::default(),
            turn_started_at_ms: 200,
            emitter,
        };
        let bus = InternalEventBus::new(Arc::new(crate::acp::EventBusMetrics::default()));

        handle_compact_continuation(&request, &db, &manager, &bus)
            .await
            .unwrap();

        // No new conversation row and no compact prompt: the continuation
        // lands in the queue of the ORIGINAL conversation instead.
        assert_eq!(
            conversation_service::list_by_folder(&db.conn, folder, None, None, None, None)
                .await
                .unwrap()
                .len(),
            1
        );
        assert!(commands.try_recv().is_err());
        let items = message_queue_service::list(&db.conn, &owner).await.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, format!("system:turn-limit-continue:{cid}:200"));

        let event = loop {
            let event = global_rx
                .try_recv()
                .expect("degraded outcome must be announced");
            assert_ne!(event.channel, TURN_LIMIT_CONTINUATION_NEW_SESSION_EVENT);
            if event.channel == TURN_LIMIT_CONTINUATION_RECOVERY_EVENT {
                break event;
            }
        };
        let payload = &*event.payload;
        assert_eq!(payload["conversationId"], cid);
        assert_eq!(payload["outcome"], "compaction_unavailable");
        while let Ok(event) = global_rx.try_recv() {
            assert_ne!(event.channel, TURN_LIMIT_CONTINUATION_NEW_SESSION_EVENT);
        }
    }

    #[tokio::test]
    async fn manual_recovery_took_over_detects_user_resume() {
        use crate::db::service::message_queue_control_service as control;
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        assert!(!manual_recovery_took_over(&db, 42).await);
        let active = control::begin_attempt(&db.conn, "42", "conn", "user", "{}", None)
            .await
            .unwrap();
        assert!(manual_recovery_took_over(&db, 42).await);
        control::complete_attempt(
            &db.conn,
            &control::QueueTurnCompletion {
                attempt_id: active.id.clone(),
                owner_id: "42".into(),
                success: false,
                cancelled: false,
                user_cancelled: false,
                error: None,
            },
        )
        .await
        .unwrap();
        assert!(!manual_recovery_took_over(&db, 42).await);
        control::request_continue(&db.conn, "42", &active.id)
            .await
            .unwrap();
        assert!(manual_recovery_took_over(&db, 42).await);
    }

    // Park at the polling delay rather than at an arbitrary timeout, which
    // can suspend the waiter while it still owns SQLite's only connection.
    async fn change_during_settlement<T>(
        state: &Arc<RwLock<SessionState>>,
        db: &AppDatabase,
        change: impl std::future::Future<Output = T>,
    ) -> (Result<(), AcpError>, T) {
        let waiting = tokio::sync::Notify::new();
        let resume = tokio::sync::Notify::new();
        let wait = wait_for_turn_settlement_with_delay(
            Some(state),
            db,
            42,
            RecoveryTarget::NewSession,
            Duration::from_secs(5),
            || async {
                waiting.notify_one();
                resume.notified().await;
            },
        );
        tokio::pin!(wait);
        tokio::select! {
            result = &mut wait => panic!("settlement finished before waiting: {result:?}"),
            () = waiting.notified() => {}
        }
        let observed = change.await;
        resume.notify_one();
        (wait.await, observed)
    }

    #[tokio::test]
    async fn settlement_waits_for_the_live_gate_even_without_a_durable_attempt() {
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        let state = Arc::new(RwLock::new(failed_state()));
        state.write().await.turn_in_flight = true;
        let (result, ()) = change_during_settlement(&state, &db, async {
            state.write().await.turn_in_flight = false;
        })
        .await;
        result.unwrap();
    }

    #[tokio::test]
    async fn settlement_timeout_preserves_the_active_durable_attempt() {
        use crate::db::service::message_queue_control_service as control;
        // A timeout can cancel an SQLx query and replace its connection. Use
        // production-like disk SQLite: replacing :memory: loses its schema.
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::test_helpers::fresh_disk_db(dir.path()).await;
        let state = Arc::new(RwLock::new(failed_state()));
        let active = control::begin_attempt(&db.conn, "42", "conn-limit", "user", "{}", None)
            .await
            .unwrap();
        let before = control::get_state(&db.conn, "42").await.unwrap();
        let error = wait_for_turn_settlement(
            Some(&state),
            &db,
            42,
            RecoveryTarget::NewSession,
            Duration::from_millis(40),
        )
        .await
        .unwrap_err();
        assert!(error.to_string().contains("durable queue attempt"));
        let after = control::get_state(&db.conn, "42").await.unwrap();
        assert_eq!(after.active_attempt_id.as_deref(), Some(active.id.as_str()));
        assert_eq!(after.revision, before.revision);
    }

    #[tokio::test]
    async fn settlement_rechecks_manual_pause_and_approval_denial_while_waiting() {
        use crate::db::service::message_queue_control_service as control;
        for (pause, reason) in [(true, "manual_pause"), (false, "approval denial")] {
            let db = crate::db::test_helpers::fresh_in_memory_db().await;
            let state = Arc::new(RwLock::new(failed_state()));
            let active = control::begin_attempt(&db.conn, "42", "conn-limit", "user", "{}", None)
                .await
                .unwrap();
            let (result, before) = change_during_settlement(&state, &db, async {
                if pause {
                    control::pause_queue(&db.conn, "42").await.unwrap();
                } else {
                    let failure = crate::acp::approval_review::turn_limit_failure("late-denial");
                    state
                        .write()
                        .await
                        .session_failures
                        .insert(failure.id.clone(), failure);
                }
                control::get_state(&db.conn, "42").await.unwrap()
            })
            .await;
            let error = result.expect_err("automatic recovery must respect a late user/safety block");
            assert!(
                matches!(&error, AcpError::Protocol(message) if message.contains(reason)),
                "expected {reason}, got {error}"
            );
            let after = control::get_state(&db.conn, "42").await.unwrap();
            assert_eq!(after.active_attempt_id.as_deref(), Some(active.id.as_str()));
            assert_eq!(after.hold, before.hold);
            assert_eq!(after.revision, before.revision);
        }
    }

    #[tokio::test]
    async fn settlement_does_not_take_over_a_manually_requested_continuation() {
        use crate::db::service::message_queue_control_service as control;
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        let state = Arc::new(RwLock::new(failed_state()));
        let active = control::begin_attempt(&db.conn, "42", "conn-limit", "user", "{}", None)
            .await
            .unwrap();
        control::complete_attempt(
            &db.conn,
            &control::QueueTurnCompletion {
                attempt_id: active.id.clone(),
                owner_id: "42".into(),
                success: false,
                cancelled: false,
                user_cancelled: false,
                error: Some("turn limit".into()),
            },
        )
        .await
        .unwrap();
        control::request_continue(&db.conn, "42", &active.id)
            .await
            .unwrap();
        let before = control::get_state(&db.conn, "42").await.unwrap();
        wait_for_turn_settlement(
            Some(&state),
            &db,
            42,
            RecoveryTarget::NewSession,
            Duration::from_secs(1),
        )
        .await
        .expect_err("the manual recovery already owns admission");
        let after = control::get_state(&db.conn, "42").await.unwrap();
        assert_eq!(after.status, "resume_requested");
        assert_eq!(after.revision, before.revision);
    }

    #[test]
    fn manual_and_unknown_holds_block_both_recovery_targets() {
        use crate::db::service::message_queue_control_service as control;

        for target in [RecoveryTarget::InPlace, RecoveryTarget::NewSession] {
            for hold in [
                control::HOLD_MANUAL_PAUSE,
                control::HOLD_MANUAL_STOP,
                "unknown",
            ] {
                assert_eq!(target.blocking_hold(Some(hold)), Some(hold));
            }
        }
    }

    #[tokio::test]
    async fn inherited_error_allows_another_new_session_without_releasing_the_queue() {
        use crate::db::service::message_queue_control_service as control;
        use crate::db::test_helpers;

        let db = test_helpers::fresh_in_memory_db().await;
        let folder = test_helpers::seed_folder(&db, "/tmp/repeated-handoff").await;
        let first = test_helpers::seed_conversation(&db, folder, AgentType::Codex).await;
        fail_manual_follow_up(&db, &first.to_string(), "first", "previous failure").await;
        let current = conversation_service::create_continuation(
            &db.conn,
            first,
            folder,
            AgentType::Codex,
            None,
            None,
        )
        .await
        .unwrap();
        let owner = current.id.to_string();
        let mut state = failed_state();
        state.conversation_id = Some(current.id);
        state.folder_id = Some(folder);
        let mut record = failure_record();
        record.title = "unexpected status 502 Bad Gateway".into();
        record.details = Some("当前会话上下文已接近 250K 上限，请直接新开一个会话继续".into());
        fail_manual_follow_up(
            &db,
            &owner,
            "conn-limit",
            record.details.as_deref().unwrap(),
        )
        .await;
        state.session_failures.insert(record.id.clone(), record);
        let (tx, mut rx) = mpsc::unbounded_channel();
        ContinuationInjection::new(tx).try_send_for_failures(&state, 100, &EventEmitter::Noop);
        let request = rx.try_recv().unwrap();
        assert_eq!(request.kind, ContinuationKind::TurnLimit);
        let before = control::get_state(&db.conn, &owner).await.unwrap();
        assert_eq!(before.hold.as_deref(), Some("continuation_error"));

        let manager = ConnectionManager::new();
        let state = Arc::new(RwLock::new(state));
        settle_turn_limit(
            &request,
            &db,
            &manager,
            Some(&state),
            RecoveryTarget::InPlace,
        )
        .await
        .expect_err("in-place retries must not use a held queue");
        assert!(settle_turn_limit(
            &request,
            &db,
            &manager,
            Some(&state),
            RecoveryTarget::NewSession
        )
        .await
        .expect("an inherited error is not a manual pause"));
        let after = control::get_state(&db.conn, &owner).await.unwrap();
        assert_eq!(after.revision, before.revision);
        assert_eq!(after.hold, before.hold);
        assert!(!control::can_drain(&db.conn, &owner).await.unwrap());
    }

    #[tokio::test]
    async fn settlement_preserves_new_session_fallback_after_source_disconnect() {
        use crate::db::service::message_queue_control_service as control;
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        let state = Arc::new(RwLock::new(failed_state()));
        state.write().await.status = ConnectionStatus::Disconnected;
        for source in [Some(&state), None] {
            wait_for_turn_settlement(
                source,
                &db,
                42,
                RecoveryTarget::NewSession,
                Duration::from_secs(1),
            )
            .await
            .expect("a settled lost process must still allow a fresh-session fallback");
        }
        let active = control::begin_attempt(&db.conn, "42", "conn-limit", "user", "{}", None)
            .await
            .unwrap();
        let approval = crate::acp::approval_review::turn_limit_failure("lost-process");
        control::complete_attempt(
            &db.conn,
            &control::QueueTurnCompletion {
                attempt_id: active.id,
                owner_id: "42".into(),
                success: false,
                cancelled: false,
                user_cancelled: false,
                error: approval.details,
            },
        )
        .await
        .unwrap();
        for source in [Some(&state), None] {
            wait_for_turn_settlement(
                source,
                &db,
                42,
                RecoveryTarget::NewSession,
                Duration::from_secs(1),
            )
            .await
            .expect_err("a durable approval denial blocks recovery even without live state");
        }
    }

    #[tokio::test]
    async fn settlement_does_not_treat_a_previous_approval_error_as_the_current_failure() {
        use crate::db::service::message_queue_control_service as control;
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        let state = Arc::new(RwLock::new(failed_state()));
        let previous = control::begin_attempt(&db.conn, "42", "conn-limit", "previous", "{}", None)
            .await
            .unwrap();
        let approval = crate::acp::approval_review::turn_limit_failure("previous-turn");
        control::complete_attempt(
            &db.conn,
            &control::QueueTurnCompletion {
                attempt_id: previous.id,
                owner_id: "42".into(),
                success: false,
                cancelled: false,
                user_cancelled: false,
                error: approval.details,
            },
        )
        .await
        .unwrap();
        // An explicit later user turn is admitted over the error pause. The
        // old error stays on the barrier until THIS attempt is completed.
        let current = control::begin_attempt(&db.conn, "42", "conn-limit", "user", "{}", None)
            .await
            .unwrap();
        let (result, ()) = change_during_settlement(&state, &db, async {
            control::complete_attempt(
                &db.conn,
                &control::QueueTurnCompletion {
                    attempt_id: current.id,
                    owner_id: "42".into(),
                    success: false,
                    cancelled: false,
                    user_cancelled: false,
                    error: failure_record().details,
                },
            )
            .await
            .unwrap();
        })
        .await;
        result.expect("only the current turn's durable failure can block its recovery");
    }

    #[test]
    fn same_conversation_can_recover_again_for_a_new_turn() {
        let mut handled = HashSet::new();

        assert!(claim_continuation(&mut handled, "conn-limit", 100));
        assert!(
            !claim_continuation(&mut handled, "conn-limit", 100),
            "duplicate error paths for one turn must still be coalesced"
        );
        assert!(
            claim_continuation(&mut handled, "conn-limit", 101),
            "a later user turn in the same conversation must be recoverable"
        );
    }
    #[test]
    fn an_unbound_session_does_not_request_recovery() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let injection = ContinuationInjection::new(tx);
        let mut state = failed_state();
        state.conversation_id = None;
        injection.try_send_for_error(
            Some(TURN_LIMIT_EXCEEDED_CODE),
            &state,
            100,
            &EventEmitter::Noop,
        );
        assert!(rx.try_recv().is_err());
    }

    #[tokio::test]
    async fn a_compaction_failure_is_not_a_successful_end_turn() {
        let (tx, mut rx) = broadcast::channel(8);
        let state = Arc::new(RwLock::new(failed_state()));
        for (seq, payload) in [
            AcpEvent::SessionFailure {
                record: failure_record(),
            },
            AcpEvent::TurnComplete {
                origin: Default::default(),
                session_id: "session".into(),
                stop_reason: "end_turn".into(),
                agent_type: "codex".into(),
            },
        ]
        .into_iter()
        .enumerate()
        {
            tx.send(Arc::new(EventEnvelope {
                seq: seq as u64 + 11,
                connection_id: "conn-limit".into(),
                payload,
            }))
            .unwrap();
        }
        assert!(matches!(
            wait_for_compaction_turn(&mut rx, &state, "conn-limit", 10).await,
            CompactTurnOutcome::Failed
        ));
    }

    #[test]
    fn compact_continuation_is_persisted_as_a_priority_queue_prompt() {
        let item = continuation_queue_item("My task", 42, 100, ContinuationKind::TurnLimit);
        assert_eq!(item.id, "system:turn-limit-continue:42:100");
        let rate_item = continuation_queue_item("My task", 42, 100, ContinuationKind::RateLimit);
        assert_eq!(rate_item.id, "system:rate-limit-continue:42:100");
        assert!(item.adopt_send_time_mode);
        let draft: serde_json::Value = serde_json::from_str(&item.draft_json).unwrap();
        assert_eq!(
            draft["blocks"][0]["text"],
            "[My task](codeg://session/42) 请继续上面会话的工作。"
        );
    }

    #[test]
    fn continuation_prompt_links_the_old_session_and_says_to_continue() {
        assert_eq!(
            build_continuation_prompt("My task", 42),
            "[My task](codeg://session/42) 请继续上面会话的工作。"
        );
    }

    #[tokio::test]
    async fn runtime_config_defaults_to_off_and_is_hot_swappable() {
        let config = TurnLimitContinuationRuntimeConfig::new();
        assert_eq!(config.mode().await, TurnLimitContinuationMode::Off);
        assert_eq!(
            config.rate_limit().await,
            RateLimitContinuationConfig {
                enabled: true,
                max_count: 10,
            }
        );
        let rate_limit = RateLimitContinuationConfig {
            enabled: false,
            max_count: 20,
        };
        config
            .set(TurnLimitContinuationConfig {
                mode: TurnLimitContinuationMode::Compact,
                stream_disconnect: StreamDisconnectContinuationConfig::default(),
                rate_limit: rate_limit.clone(),
            })
            .await;
        assert_eq!(config.mode().await, TurnLimitContinuationMode::Compact);
        assert_eq!(config.rate_limit().await, rate_limit);
        config
            .set_rate_limit(RateLimitContinuationConfig::default())
            .await;
        assert_eq!(
            config.snapshot().await,
            TurnLimitContinuationConfig {
                mode: TurnLimitContinuationMode::Compact,
                stream_disconnect: StreamDisconnectContinuationConfig::default(),
                rate_limit: RateLimitContinuationConfig::default(),
            }
        );
    }

    #[test]
    fn mode_serializes_as_the_dropdown_value() {
        assert_eq!(
            serde_json::to_string(&TurnLimitContinuationMode::Off).unwrap(),
            "\"off\""
        );
        assert_eq!(
            serde_json::to_string(&TurnLimitContinuationMode::Compact).unwrap(),
            "\"compact\""
        );
        assert_eq!(
            serde_json::to_string(&TurnLimitContinuationMode::NewSession).unwrap(),
            "\"new_session\""
        );
        assert_eq!(
            serde_json::from_str::<TurnLimitContinuationMode>("\"compact\"").unwrap(),
            TurnLimitContinuationMode::Compact
        );
    }

    #[tokio::test]
    async fn stream_disconnect_recovery_caps_consecutive_failures() {
        use crate::db::service::message_queue_control_service as control;
        use crate::db::test_helpers;
        use crate::web::event_bridge::WebEventBroadcaster;

        let db = test_helpers::fresh_in_memory_db().await;
        let folder = test_helpers::seed_folder(&db, "/tmp/stream-cap").await;
        let cid = test_helpers::seed_conversation(&db, folder, AgentType::Codex).await;
        let owner = cid.to_string();
        let manager = ConnectionManager::new();
        let _commands = manager
            .insert_test_connection_live("conn-stream", AgentType::Codex, None, EventEmitter::Noop)
            .await;
        let state = manager.get_state("conn-stream").await.unwrap();
        {
            let mut s = state.write().await;
            s.conversation_id = Some(cid);
            s.folder_id = Some(folder);
            s.turn_in_flight = false;
        }
        let rejected = control::begin_attempt(&db.conn, &owner, "conn-stream", "user", "{}", None)
            .await
            .unwrap();
        control::complete_attempt(
            &db.conn,
            &control::QueueTurnCompletion {
                attempt_id: rejected.id,
                owner_id: owner.clone(),
                success: false,
                cancelled: false,
                user_cancelled: false,
                error: Some("stream disconnected before completion".into()),
            },
        )
        .await
        .unwrap();

        let broadcaster = Arc::new(WebEventBroadcaster::new());
        let mut events = broadcaster.subscribe();
        let emitter = EventEmitter::test_web_only(broadcaster);
        let config = TurnLimitContinuationRuntimeConfig::new();
        config
            .set(TurnLimitContinuationConfig {
                mode: TurnLimitContinuationMode::Off,
                stream_disconnect: StreamDisconnectContinuationConfig {
                    enabled: true,
                    max_count: 2,
                },
                rate_limit: RateLimitContinuationConfig::default(),
            })
            .await;

        let (tx, requests) = mpsc::unbounded_channel();
        let bus = Arc::new(InternalEventBus::new(Arc::new(
            crate::acp::EventBusMetrics::default(),
        )));
        let task = tokio::spawn(worker(
            requests,
            AppDatabase {
                conn: db.conn.clone(),
            },
            manager,
            PathBuf::from("."),
            bus,
            config,
        ));
        let mut queued_ids = Vec::new();
        for ms in 1_u64..=3 {
            tx.send(ContinuationRequest {
                inferred: None,
                kind: ContinuationKind::StreamDisconnect,
                conversation_id: cid,
                connection_id: "conn-stream".into(),
                agent_type: AgentType::Codex,
                working_dir: "/tmp/stream-cap".into(),
                folder_id: folder,
                owner_window_label: "test".into(),
                selection: ConversationSelection::default(),
                turn_started_at_ms: ms,
                emitter: emitter.clone(),
            })
            .unwrap();

            if ms < 3 {
                let item_id = format!("system:turn-limit-continue:{cid}:{ms}");
                let item = wait_for_recovery_item(&db, &owner, &item_id).await;
                queued_ids.push(item.id.clone());
                fail_recovery_attempt(
                    &db,
                    &owner,
                    "conn-stream",
                    &item,
                    "stream disconnected before completion",
                )
                .await;
                // A recovery prompt cannot recursively recover itself. The
                // next counted failure is a separate manual user follow-up.
                fail_manual_follow_up(
                    &db,
                    &owner,
                    "conn-stream",
                    "stream disconnected before completion",
                )
                .await;
            }
        }
        drop(tx);
        task.await.unwrap();

        assert_eq!(
            queued_ids.len(),
            2,
            "the cap must stop the third continuation"
        );
        assert!(queued_ids
            .iter()
            .all(|id| id.starts_with("system:turn-limit-continue:")));
        let items = message_queue_service::list(&db.conn, &owner).await.unwrap();
        assert!(
            items.is_empty(),
            "both allowed recoveries were sent; the capped third was not queued"
        );
        let control = control::get_state(&db.conn, &owner).await.unwrap();
        assert_eq!(
            control.status, "paused",
            "the cap must leave the failed queue paused"
        );
        let mut saw_cap = false;
        while let Ok(env) = events.try_recv() {
            if env.channel == TURN_LIMIT_CONTINUATION_RECOVERY_EVENT {
                let payload = &*env.payload;
                if payload["outcome"] == "max_retries_reached" {
                    saw_cap = true;
                }
            }
        }
        assert!(saw_cap, "the cap must be announced");
    }

    #[tokio::test]
    async fn rate_limit_recovery_caps_consecutive_failures_in_the_old_session() {
        use crate::db::service::message_queue_control_service as control;
        use crate::db::test_helpers;
        use crate::web::event_bridge::WebEventBroadcaster;

        let db = test_helpers::fresh_in_memory_db().await;
        let folder = test_helpers::seed_folder(&db, "/tmp/rate-cap").await;
        let cid = test_helpers::seed_conversation(&db, folder, AgentType::Codex).await;
        let owner = cid.to_string();
        let manager = ConnectionManager::new();
        let _commands = manager
            .insert_test_connection_live("conn-rate", AgentType::Codex, None, EventEmitter::Noop)
            .await;
        let state = manager.get_state("conn-rate").await.unwrap();
        {
            let mut s = state.write().await;
            s.conversation_id = Some(cid);
            s.folder_id = Some(folder);
            s.turn_in_flight = false;
        }
        let rejected = control::begin_attempt(&db.conn, &owner, "conn-rate", "user", "{}", None)
            .await
            .unwrap();
        control::complete_attempt(
            &db.conn,
            &control::QueueTurnCompletion {
                attempt_id: rejected.id,
                owner_id: owner.clone(),
                success: false,
                cancelled: false,
                user_cancelled: false,
                error: Some(
                    "rate limit exceeded: Upstream rate limit exceeded, please retry later".into(),
                ),
            },
        )
        .await
        .unwrap();

        let broadcaster = Arc::new(WebEventBroadcaster::new());
        let mut events = broadcaster.subscribe();
        let emitter = EventEmitter::test_web_only(broadcaster);
        let config = TurnLimitContinuationRuntimeConfig::new();
        config
            .set(TurnLimitContinuationConfig {
                mode: TurnLimitContinuationMode::Off,
                stream_disconnect: StreamDisconnectContinuationConfig::default(),
                rate_limit: RateLimitContinuationConfig {
                    enabled: true,
                    max_count: 2,
                },
            })
            .await;

        let (tx, requests) = mpsc::unbounded_channel();
        let bus = Arc::new(InternalEventBus::new(Arc::new(
            crate::acp::EventBusMetrics::default(),
        )));
        let task = tokio::spawn(worker(
            requests,
            AppDatabase {
                conn: db.conn.clone(),
            },
            manager,
            PathBuf::from("."),
            bus,
            config,
        ));
        let mut queued_ids = Vec::new();
        for ms in 1_u64..=3 {
            tx.send(ContinuationRequest {
                inferred: None,
                kind: ContinuationKind::RateLimit,
                conversation_id: cid,
                connection_id: "conn-rate".into(),
                agent_type: AgentType::Codex,
                working_dir: "/tmp/rate-cap".into(),
                folder_id: folder,
                owner_window_label: "test".into(),
                selection: ConversationSelection::default(),
                turn_started_at_ms: ms,
                emitter: emitter.clone(),
            })
            .unwrap();

            if ms < 3 {
                let item_id = format!("system:rate-limit-continue:{cid}:{ms}");
                let item = wait_for_recovery_item(&db, &owner, &item_id).await;
                queued_ids.push(item.id.clone());
                fail_recovery_attempt(
                    &db,
                    &owner,
                    "conn-rate",
                    &item,
                    "rate limit exceeded: Upstream rate limit exceeded, please retry later",
                )
                .await;
                // A recovery prompt cannot recursively recover itself. The
                // next counted failure is a separate manual user follow-up.
                fail_manual_follow_up(
                    &db,
                    &owner,
                    "conn-rate",
                    "rate limit exceeded: Upstream rate limit exceeded, please retry later",
                )
                .await;
            }
        }
        drop(tx);
        task.await.unwrap();

        assert_eq!(
            queued_ids.len(),
            2,
            "the cap must stop the third continuation"
        );
        assert!(queued_ids
            .iter()
            .all(|id| id.starts_with("system:rate-limit-continue:")));
        let items = message_queue_service::list(&db.conn, &owner).await.unwrap();
        assert!(
            items.is_empty(),
            "both allowed recoveries were sent; the capped third was not queued"
        );
        let control = control::get_state(&db.conn, &owner).await.unwrap();
        assert_eq!(
            control.status, "paused",
            "the cap must leave the failed queue paused"
        );
        let mut saw_cap = false;
        while let Ok(env) = events.try_recv() {
            if env.channel == TURN_LIMIT_CONTINUATION_RECOVERY_EVENT {
                let payload = &*env.payload;
                if payload["outcome"] == "max_retries_reached" {
                    saw_cap = true;
                }
            }
        }
        assert!(saw_cap, "the cap must be announced");
    }

    #[test]
    fn new_session_continuation_event_carries_source_and_target() {
        let broadcaster = Arc::new(crate::web::event_bridge::WebEventBroadcaster::new());
        let mut events = broadcaster.subscribe();
        let emitter = EventEmitter::test_web_only(broadcaster);

        emit_new_session_continuation(&emitter, 42, 84, 9);

        let event = events
            .try_recv()
            .expect("new-session event must be emitted");
        assert_eq!(event.channel, "turn-limit-continuation://new-session");
        assert_eq!(event.payload["sourceConversationId"], 42);
        assert_eq!(event.payload["targetConversationId"], 84);
        assert_eq!(event.payload["targetFolderId"], 9);
    }
}
