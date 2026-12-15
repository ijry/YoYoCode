use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ActiveValue::NotSet, ColumnTrait, Condition, ConnectionTrait,
    DatabaseConnection, DatabaseTransaction, DbBackend, EntityTrait, QueryFilter, QueryOrder, Set,
    Statement, TransactionTrait,
};
use serde::Deserialize;

use crate::db::entities::message_queue_item;
use crate::db::error::DbError;
use crate::models::MessageQueueItem;

/// A queue item as supplied by the frontend when saving. Field names are
/// camelCase on the wire (both the Tauri command and the axum web handler
/// expect it), so serde rename handles the mapping to the Rust fields.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItemInput {
    pub id: String,
    pub draft_json: String,
    pub mode_id: Option<String>,
    pub adopt_send_time_mode: bool,
}

const PENDING: &str = "pending";
const PAUSED: &str = "paused";
const CLAIMED: &str = "claimed";
const SENDING: &str = "sending";
const SUBMITTED: &str = "submitted";
const REMOVED: &str = "removed";
const FAILED: &str = "failed";
const UNCERTAIN: &str = "uncertain";
const TURN_LIMIT_CONTINUATION_PREFIX: &str = "system:turn-limit-continue:";
const RATE_LIMIT_CONTINUATION_PREFIX: &str = "system:rate-limit-continue:";

/// A continuation the backend queued itself: turn-limit recovery, stream
/// disconnect or a rate limit. A stale client's full save must keep it, and
/// admission must not let it trigger another recovery turn.
pub fn is_turn_limit_continuation(item_id: &str) -> bool {
    item_id.starts_with(TURN_LIMIT_CONTINUATION_PREFIX)
        || item_id.starts_with(RATE_LIMIT_CONTINUATION_PREFIX)
}

fn to_item(m: message_queue_item::Model) -> MessageQueueItem {
    MessageQueueItem {
        id: m.item_uid,
        draft_json: m.draft_json,
        mode_id: m.mode_id,
        adopt_send_time_mode: m.adopt_send_time_mode,
        scheduled_at: m.scheduled_at,
        delivery_state: (m.delivery_state != PENDING).then_some(m.delivery_state),
        last_error: m.last_error,
    }
}

async fn list_on<C: ConnectionTrait>(
    conn: &C,
    owner_id: &str,
) -> Result<Vec<MessageQueueItem>, DbError> {
    let rows = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::DeliveryState.is_not_in([SUBMITTED, REMOVED]))
        .order_by_asc(message_queue_item::Column::SortOrder)
        .order_by_asc(message_queue_item::Column::Id)
        .all(conn)
        .await?;
    Ok(rows.into_iter().map(to_item).collect())
}

pub async fn list(
    conn: &DatabaseConnection,
    owner_id: &str,
) -> Result<Vec<MessageQueueItem>, DbError> {
    list_on(conn, owner_id).await
}

/// Snapshot a continuation's queue inside the SAME transaction that creates
/// its conversation. New identities prevent old claims/stale saves from
/// settling copied items. In-flight deliveries are uncertain, never retried
/// automatically. Source items stay intact, but its queue is held to prevent
/// both copies from automatically dispatching the same pending work.
pub(crate) async fn copy_for_continuation_on(
    txn: &DatabaseTransaction,
    source_owner: &str,
    target_owner: &str,
) -> Result<(), DbError> {
    if source_owner == target_owner {
        return Err(DbError::Validation(
            "continuation must use a new queue owner".into(),
        ));
    }
    let occupied = txn.query_one_raw(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "SELECT 1 FROM message_queue_item WHERE owner_id=? UNION ALL SELECT 1 FROM message_queue_state WHERE owner_id=? LIMIT 1",
        vec![target_owner.into(), target_owner.into()],
    )).await?;
    if occupied.is_some() {
        return Err(DbError::Conflict(
            "continuation queue already exists".into(),
        ));
    }
    let rows = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(source_owner))
        .filter(message_queue_item::Column::DeliveryState.is_not_in([SUBMITTED, REMOVED]))
        .order_by_asc(message_queue_item::Column::SortOrder)
        .order_by_asc(message_queue_item::Column::Id)
        .all(txn)
        .await?;
    let now = Utc::now();
    for row in rows {
        let in_flight = matches!(row.delivery_state.as_str(), CLAIMED | SENDING);
        message_queue_item::ActiveModel {
            id: NotSet,
            owner_id: Set(target_owner.into()),
            item_uid: Set(uuid::Uuid::new_v4().to_string()),
            draft_json: Set(row.draft_json),
            mode_id: Set(row.mode_id),
            adopt_send_time_mode: Set(row.adopt_send_time_mode),
            scheduled_at: Set(row.scheduled_at),
            sort_order: Set(row.sort_order),
            delivery_state: Set(if in_flight {
                UNCERTAIN.into()
            } else {
                row.delivery_state
            }),
            claim_token: Set(None),
            last_error: Set(if in_flight {
                Some(
                    "Delivery in the previous session is unconfirmed; review before retrying"
                        .into(),
                )
            } else {
                row.last_error
            }),
            created_at: Set(now),
            updated_at: Set(now),
        }
        .insert(txn)
        .await?;
    }
    use super::message_queue_control_service as control;
    let source = control::get_state(txn, source_owner).await?;
    // The source's failed attempt cannot be resumed here. Protect copied work
    // across the initial prompt without turning an error into a permanent user
    // pause. A second handoff must not lose that distinction either.
    let hold = match source.hold.as_deref() {
        Some(control::HOLD_MANUAL_PAUSE) => control::HOLD_MANUAL_PAUSE,
        Some(control::HOLD_CONTINUATION_ERROR) => control::HOLD_CONTINUATION_ERROR,
        _ if source.status != "open" => control::HOLD_CONTINUATION_ERROR,
        _ => control::HOLD_MANUAL_STOP,
    };
    txn.execute_raw(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "INSERT INTO message_queue_state (owner_id,status,hold,revision,updated_at) VALUES (?,'open',?,1,?)",
        vec![target_owner.into(), hold.into(), now.to_rfc3339().into()],
    )).await?;
    // Keep the source as a recoverable copy, not a second live dispatcher.
    // Do not disturb its active attempt: a late completion must still settle
    // against the original credentials and must not clear this manual pause.
    txn.execute_raw(Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "INSERT INTO message_queue_state (owner_id,status,hold,revision,updated_at) VALUES (?,'open',?,1,?) ON CONFLICT(owner_id) DO UPDATE SET status=CASE WHEN message_queue_state.status='resume_requested' THEN 'paused' ELSE message_queue_state.status END,hold=excluded.hold,revision=message_queue_state.revision+1,updated_at=excluded.updated_at WHERE message_queue_state.hold IS NOT 'manual_pause' OR message_queue_state.status='resume_requested'",
        vec![source_owner.into(), control::HOLD_MANUAL_PAUSE.into(), now.to_rfc3339().into()],
    )).await?;
    Ok(())
}

/// Take SQLite's writer lock before reading the queue. A deferred transaction
/// that reads first races another writer when promoted; the harmless UPDATE
/// reserves the writer without changing any item or its timestamps.
async fn write_transaction(conn: &DatabaseConnection) -> Result<DatabaseTransaction, DbError> {
    let txn = conn.begin().await?;
    txn.execute_raw(Statement::from_string(
        DbBackend::Sqlite,
        "UPDATE message_queue_item SET id = id WHERE id = -1".to_owned(),
    ))
    .await?;
    Ok(txn)
}

/// Replace editable items while protecting the backend's live claim and
/// submitted-id watermarks. Old clients may save an outdated whole queue;
/// they must not resurrect a delivered prompt or delete an admitted one.
pub async fn save(
    conn: &DatabaseConnection,
    owner_id: &str,
    items: Vec<QueueItemInput>,
) -> Result<Vec<MessageQueueItem>, DbError> {
    let mut seen = HashSet::new();
    for item in &items {
        if item.id.is_empty() || !seen.insert(item.id.as_str()) {
            return Err(DbError::Validation(
                "queue item ids must be non-empty and unique".into(),
            ));
        }
    }
    let txn = write_transaction(conn).await?;
    let rows = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .order_by_asc(message_queue_item::Column::SortOrder)
        .order_by_asc(message_queue_item::Column::Id)
        .all(&txn)
        .await?;
    let existing: HashMap<&str, &message_queue_item::Model> = rows
        .iter()
        .map(|row| (row.item_uid.as_str(), row))
        .collect();
    let protected: Vec<&message_queue_item::Model> = rows
        .iter()
        .filter(|row| matches!(row.delivery_state.as_str(), CLAIMED | SENDING))
        .collect();
    // Backend-created recovery prompts are priority items. A stale client may
    // not know about them yet, so retain them and keep them immediately after
    // live claims instead of letting a whole-queue save delete or reorder them.
    let priority: Vec<&message_queue_item::Model> = rows
        .iter()
        .filter(|row| {
            is_turn_limit_continuation(&row.item_uid)
                && !matches!(
                    row.delivery_state.as_str(),
                    CLAIMED | SENDING | SUBMITTED | REMOVED
                )
        })
        .collect();
    let retained: HashSet<&str> = items.iter().map(|item| item.id.as_str()).collect();
    for row in &rows {
        // Scheduled rows are only touched through the schedule/remove patch
        // APIs: a legacy full save that omits one keeps it (and its time)
        // instead of deleting it, and removed ids stay tombstoned so a stale
        // list cannot resurrect them. Backend recovery prompts are likewise
        // retained until explicitly removed by the user.
        if !matches!(
            row.delivery_state.as_str(),
            CLAIMED | SENDING | SUBMITTED | REMOVED
        ) && row.scheduled_at.is_none()
            && !is_turn_limit_continuation(&row.item_uid)
            && !retained.contains(row.item_uid.as_str())
        {
            message_queue_item::Entity::delete_by_id(row.id)
                .exec(&txn)
                .await?;
        }
    }
    let now = Utc::now();
    for (position, row) in protected.iter().enumerate() {
        let mut active: message_queue_item::ActiveModel = (*row).clone().into();
        active.sort_order = Set(position as i32);
        active.update(&txn).await?;
    }
    let mut position = protected.len() as i32;
    for row in priority {
        let mut active: message_queue_item::ActiveModel = row.clone().into();
        active.sort_order = Set(position);
        active.update(&txn).await?;
        position += 1;
    }
    for item in items {
        if is_turn_limit_continuation(&item.id) {
            continue;
        }
        if let Some(row) = existing.get(item.id.as_str()) {
            if matches!(
                row.delivery_state.as_str(),
                CLAIMED | SENDING | SUBMITTED | REMOVED
            ) {
                continue;
            }
            let changed = row.draft_json != item.draft_json
                || row.mode_id != item.mode_id
                || row.adopt_send_time_mode != item.adopt_send_time_mode;
            let mut active: message_queue_item::ActiveModel = (*row).clone().into();
            active.draft_json = Set(item.draft_json);
            active.mode_id = Set(item.mode_id);
            active.adopt_send_time_mode = Set(item.adopt_send_time_mode);
            active.sort_order = Set(position);
            active.updated_at = Set(now);
            if changed {
                if row.delivery_state != PAUSED {
                    active.delivery_state = Set(PENDING.into());
                }
                active.claim_token = Set(None);
                active.last_error = Set(None);
            }
            active.update(&txn).await?;
        } else {
            message_queue_item::ActiveModel {
                id: NotSet,
                owner_id: Set(owner_id.into()),
                item_uid: Set(item.id),
                draft_json: Set(item.draft_json),
                mode_id: Set(item.mode_id),
                adopt_send_time_mode: Set(item.adopt_send_time_mode),
                scheduled_at: Set(None),
                sort_order: Set(position),
                delivery_state: Set(PENDING.into()),
                claim_token: Set(None),
                last_error: Set(None),
                created_at: Set(now),
                updated_at: Set(now),
            }
            .insert(&txn)
            .await?;
        }
        position += 1;
    }
    let saved = list_on(&txn, owner_id).await?;
    txn.commit().await?;
    Ok(saved)
}

/// A database claim keeps the item's original body until prompt admission
/// succeeds. The token prevents a stale task from settling a later retry.
#[derive(Debug, Clone)]
pub struct QueueClaim {
    pub owner_id: String,
    pub token: String,
    pub item: MessageQueueItem,
}

pub async fn claim_next(
    conn: &DatabaseConnection,
    owner_id: &str,
    token: &str,
) -> Result<Option<QueueClaim>, DbError> {
    let txn = write_transaction(conn).await?;
    if !super::message_queue_control_service::can_drain(&txn, owner_id).await? {
        txn.commit().await?;
        return Ok(None);
    }
    let active = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::DeliveryState.is_in([CLAIMED, SENDING]))
        .one(&txn)
        .await?;
    if active.is_some() {
        txn.commit().await?;
        return Ok(None);
    }
    let now = Utc::now();
    let head = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::DeliveryState.is_not_in([SUBMITTED, REMOVED, PAUSED]))
        // Individually paused rows are transparent to automatic delivery.
        // A pending message whose schedule has not arrived is transparent:
        // the head skips it so ordinary messages keep flowing. Failed,
        // uncertain and in-flight items still block the queue until resolved.
        .filter(
            Condition::any()
                .add(message_queue_item::Column::DeliveryState.ne(PENDING))
                .add(message_queue_item::Column::ScheduledAt.is_null())
                .add(message_queue_item::Column::ScheduledAt.lte(now)),
        )
        .order_by_asc(message_queue_item::Column::SortOrder)
        .order_by_asc(message_queue_item::Column::Id)
        .one(&txn)
        .await?;
    let Some(head) = head.filter(|head| head.delivery_state == PENDING) else {
        txn.commit().await?;
        return Ok(None);
    };
    let mut active: message_queue_item::ActiveModel = head.into();
    active.delivery_state = Set(CLAIMED.into());
    active.claim_token = Set(Some(token.into()));
    active.last_error = Set(None);
    active.updated_at = Set(Utc::now());
    let claimed = active.update(&txn).await?;
    txn.commit().await?;
    Ok(Some(QueueClaim {
        owner_id: owner_id.into(),
        token: token.into(),
        item: to_item(claimed),
    }))
}

/// Claim ONE specific item for a user-initiated send (`message_queue_send_now`).
/// Unlike [`claim_next`] it targets an id instead of the FIFO head and
/// deliberately ignores the control layer's hold — the user is overriding it —
/// but it still honors the one-claim-at-a-time invariant and only takes a
/// pending row. A scheduled row may be sent ahead of its time: the schedule is
/// a "not before", and the user clicking send now is explicitly "now".
pub async fn claim_item(
    conn: &DatabaseConnection,
    owner_id: &str,
    item_id: &str,
    token: &str,
) -> Result<Option<QueueClaim>, DbError> {
    let txn = write_transaction(conn).await?;
    let active = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::DeliveryState.is_in([CLAIMED, SENDING]))
        .one(&txn)
        .await?;
    if active.is_some() {
        txn.commit().await?;
        return Ok(None);
    }
    let row = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::ItemUid.eq(item_id))
        .filter(message_queue_item::Column::DeliveryState.eq(PENDING))
        .one(&txn)
        .await?;
    let Some(row) = row else {
        txn.commit().await?;
        return Ok(None);
    };
    let mut active: message_queue_item::ActiveModel = row.into();
    active.delivery_state = Set(CLAIMED.into());
    active.claim_token = Set(Some(token.into()));
    active.last_error = Set(None);
    active.updated_at = Set(Utc::now());
    let claimed = active.update(&txn).await?;
    txn.commit().await?;
    Ok(Some(QueueClaim {
        owner_id: owner_id.into(),
        token: token.into(),
        item: to_item(claimed),
    }))
}

async fn settle_claim(
    conn: &DatabaseConnection,
    claim: &QueueClaim,
    state: &str,
    error: Option<&str>,
    draft_json: Option<&str>,
) -> Result<(), DbError> {
    let mut update = message_queue_item::Entity::update_many()
        .col_expr(
            message_queue_item::Column::DeliveryState,
            sea_orm::sea_query::Expr::value(state),
        )
        // A settled delivery is no longer a scheduled one: only pending items
        // may carry a schedule, so a failed/uncertain row must not keep the
        // past instant — that would shield it from legacy full saves forever
        // (a zombie) and make `retry` fire immediately with a stale plan.
        .col_expr(
            message_queue_item::Column::ScheduledAt,
            sea_orm::sea_query::Expr::value(None::<DateTime<Utc>>),
        )
        .col_expr(
            message_queue_item::Column::LastError,
            sea_orm::sea_query::Expr::value(error),
        )
        .col_expr(
            message_queue_item::Column::ClaimToken,
            sea_orm::sea_query::Expr::value(None::<String>),
        )
        .col_expr(
            message_queue_item::Column::UpdatedAt,
            sea_orm::sea_query::Expr::value(Utc::now()),
        )
        .filter(message_queue_item::Column::OwnerId.eq(&claim.owner_id))
        .filter(message_queue_item::Column::ItemUid.eq(&claim.item.id))
        .filter(message_queue_item::Column::ClaimToken.eq(&claim.token))
        .filter(message_queue_item::Column::DeliveryState.is_in([CLAIMED, SENDING]));
    if let Some(draft_json) = draft_json {
        update = update.col_expr(
            message_queue_item::Column::DraftJson,
            sea_orm::sea_query::Expr::value(draft_json),
        );
    }
    let updated = update.exec(conn).await?;
    if updated.rows_affected != 1 {
        return Err(DbError::Conflict(
            "queue claim no longer belongs to this sender".into(),
        ));
    }
    Ok(())
}

pub async fn mark_sending(conn: &DatabaseConnection, claim: &QueueClaim) -> Result<(), DbError> {
    let updated = message_queue_item::Entity::update_many()
        .col_expr(
            message_queue_item::Column::DeliveryState,
            sea_orm::sea_query::Expr::value(SENDING),
        )
        .filter(message_queue_item::Column::OwnerId.eq(&claim.owner_id))
        .filter(message_queue_item::Column::ItemUid.eq(&claim.item.id))
        .filter(message_queue_item::Column::ClaimToken.eq(&claim.token))
        .filter(message_queue_item::Column::DeliveryState.eq(CLAIMED))
        .exec(conn)
        .await?;
    if updated.rows_affected != 1 {
        return Err(DbError::Conflict("queue item is no longer claimed".into()));
    }
    Ok(())
}

pub async fn acknowledge(conn: &DatabaseConnection, claim: &QueueClaim) -> Result<(), DbError> {
    settle_claim(conn, claim, SUBMITTED, None, None).await
}

pub async fn release(
    conn: &DatabaseConnection,
    claim: &QueueClaim,
    error: Option<&str>,
) -> Result<(), DbError> {
    settle_claim(conn, claim, PENDING, error, None).await
}

pub async fn fail(
    conn: &DatabaseConnection,
    claim: &QueueClaim,
    error: &str,
) -> Result<(), DbError> {
    settle_claim(conn, claim, FAILED, Some(error), None).await
}

/// Retain a rerouted admission's display and replacement handle in the same
/// claim-token update that releases the row. Stale senders cannot overwrite it.
pub async fn release_with_draft(
    conn: &DatabaseConnection,
    claim: &QueueClaim,
    draft_json: &str,
    error: Option<&str>,
) -> Result<(), DbError> {
    settle_claim(conn, claim, PENDING, error, Some(draft_json)).await
}

/// Keep the refused original editable without replaying its consumed handle.
pub async fn fail_with_draft(
    conn: &DatabaseConnection,
    claim: &QueueClaim,
    draft_json: &str,
    error: &str,
) -> Result<(), DbError> {
    settle_claim(conn, claim, FAILED, Some(error), Some(draft_json)).await
}

pub async fn retry(
    conn: &DatabaseConnection,
    owner_id: &str,
    item_id: &str,
) -> Result<(), DbError> {
    let updated = message_queue_item::Entity::update_many()
        .col_expr(
            message_queue_item::Column::DeliveryState,
            sea_orm::sea_query::Expr::value(PENDING),
        )
        .col_expr(
            message_queue_item::Column::LastError,
            sea_orm::sea_query::Expr::value(None::<String>),
        )
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::ItemUid.eq(item_id))
        .filter(message_queue_item::Column::DeliveryState.is_in([FAILED, UNCERTAIN]))
        .exec(conn)
        .await?;
    if updated.rows_affected != 1 {
        return Err(DbError::Conflict(
            "only a failed or uncertain queue item can be retried".into(),
        ));
    }
    Ok(())
}

/// Only the elected drainer calls this on boot. A sending item has crossed
/// the dispatch boundary; leave it visible and require confirmation, rather
/// than automatically repeating a prompt the agent may already have run.
pub async fn recover_abandoned_claims(conn: &DatabaseConnection) -> Result<(), DbError> {
    message_queue_item::Entity::update_many()
        .col_expr(
            message_queue_item::Column::DeliveryState,
            sea_orm::sea_query::Expr::value(UNCERTAIN),
        )
        .col_expr(
            message_queue_item::Column::ClaimToken,
            sea_orm::sea_query::Expr::value(None::<String>),
        )
        // Same rule as `settle_claim`: uncertain means the outcome is unknown,
        // not scheduled — retrying it is an explicit "send now".
        .col_expr(
            message_queue_item::Column::ScheduledAt,
            sea_orm::sea_query::Expr::value(None::<DateTime<Utc>>),
        )
        .col_expr(
            message_queue_item::Column::LastError,
            sea_orm::sea_query::Expr::value("host stopped before queue delivery was confirmed"),
        )
        .filter(message_queue_item::Column::DeliveryState.eq(SENDING))
        .exec(conn)
        .await?;
    message_queue_item::Entity::update_many()
        .col_expr(
            message_queue_item::Column::DeliveryState,
            sea_orm::sea_query::Expr::value(PENDING),
        )
        .col_expr(
            message_queue_item::Column::ClaimToken,
            sea_orm::sea_query::Expr::value(None::<String>),
        )
        .filter(message_queue_item::Column::DeliveryState.eq(CLAIMED))
        .exec(conn)
        .await?;
    Ok(())
}

pub async fn pending_owners(conn: &DatabaseConnection) -> Result<Vec<String>, DbError> {
    let now = Utc::now();
    let rows = conn
        .query_all_raw(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            r#"
            SELECT DISTINCT m.owner_id
            FROM message_queue_item m
            WHERE m.delivery_state = 'pending'
              AND (m.scheduled_at IS NULL OR m.scheduled_at <= ?)
              AND NOT EXISTS (
                  SELECT 1 FROM message_queue_item h
                  WHERE h.owner_id = m.owner_id
                    AND h.delivery_state NOT IN ('submitted', 'removed', 'paused')
                    AND NOT (h.delivery_state = 'pending'
                             AND h.scheduled_at IS NOT NULL AND h.scheduled_at > ?)
                    AND (h.sort_order < m.sort_order
                         OR (h.sort_order = m.sort_order AND h.id < m.id))
              )
            ORDER BY m.owner_id
            "#,
            [now.into(), now.into()],
        ))
        .await?;
    let mut owners = Vec::new();
    for row in rows {
        owners.push(row.try_get::<String>("", "owner_id")?);
    }
    Ok(owners)
}

/// RFC 3339 wire input for a one-off schedule time; absent or empty means
/// ordinary. Parsed here so the Tauri command and the HTTP handler accept
/// exactly the same shape as `work_task_schedule`.
pub fn parse_schedule_input(raw: Option<String>) -> Result<Option<DateTime<Utc>>, DbError> {
    match raw.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(raw) => Ok(Some(
            chrono::DateTime::parse_from_rfc3339(raw)
                .map_err(|error| DbError::Validation(format!("invalid scheduled_at: {error}")))?
                .with_timezone(&Utc),
        )),
    }
}

/// Append one message atomically, optionally with a one-off schedule time.
/// Concurrent enqueues from several clients serialize on the writer lock,
/// and a retry with the same id updates the row instead of duplicating it.
/// The full-queue save never carries a schedule, so a time only enters the
/// queue through this path or `set_schedule`.
pub async fn enqueue(
    conn: &DatabaseConnection,
    owner_id: &str,
    item: QueueItemInput,
    scheduled_at: Option<DateTime<Utc>>,
) -> Result<(), DbError> {
    if item.id.is_empty() {
        return Err(DbError::Validation(
            "queue item ids must be non-empty".into(),
        ));
    }
    if scheduled_at.is_some_and(|at| at <= Utc::now()) {
        return Err(DbError::Validation(
            "a scheduled time must be in the future".into(),
        ));
    }
    let txn = write_transaction(conn).await?;
    let existing = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::ItemUid.eq(&item.id))
        .one(&txn)
        .await?;
    let tail = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .order_by_desc(message_queue_item::Column::SortOrder)
        .one(&txn)
        .await?
        .map_or(-1, |row| row.sort_order);
    let now = Utc::now();
    match existing {
        Some(row) if matches!(row.delivery_state.as_str(), CLAIMED | SENDING) => {
            return Err(DbError::Conflict(
                "the queue item is being delivered".into(),
            ));
        }
        Some(row) if matches!(row.delivery_state.as_str(), SUBMITTED | REMOVED) => {
            return Err(DbError::Conflict(
                "the queue item id was already delivered or removed".into(),
            ));
        }
        Some(row) => {
            let paused = row.delivery_state == PAUSED;
            let mut active: message_queue_item::ActiveModel = row.into();
            active.draft_json = Set(item.draft_json);
            active.mode_id = Set(item.mode_id);
            active.adopt_send_time_mode = Set(item.adopt_send_time_mode);
            active.scheduled_at = Set(scheduled_at);
            active.sort_order = Set(tail + 1);
            active.delivery_state = Set(if paused { PAUSED } else { PENDING }.into());
            active.claim_token = Set(None);
            active.last_error = Set(None);
            active.updated_at = Set(now);
            active.update(&txn).await?;
        }
        None => {
            message_queue_item::ActiveModel {
                id: NotSet,
                owner_id: Set(owner_id.into()),
                item_uid: Set(item.id),
                draft_json: Set(item.draft_json),
                mode_id: Set(item.mode_id),
                adopt_send_time_mode: Set(item.adopt_send_time_mode),
                scheduled_at: Set(scheduled_at),
                sort_order: Set(tail + 1),
                delivery_state: Set(PENDING.into()),
                claim_token: Set(None),
                last_error: Set(None),
                created_at: Set(now),
                updated_at: Set(now),
            }
            .insert(&txn)
            .await?;
        }
    }
    txn.commit().await?;
    Ok(())
}

/// Insert one backend priority item after live claims and before all other
/// queue entries. The stable id makes retries idempotent; an existing row,
/// including a tombstone, is never resurrected by an automatic retry.
pub async fn enqueue_front_once(
    conn: &DatabaseConnection,
    owner_id: &str,
    item: QueueItemInput,
) -> Result<bool, DbError> {
    if item.id.is_empty() {
        return Err(DbError::Validation(
            "queue item ids must be non-empty".into(),
        ));
    }
    let txn = write_transaction(conn).await?;
    if message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::ItemUid.eq(&item.id))
        .one(&txn)
        .await?
        .is_some()
    {
        txn.commit().await?;
        return Ok(false);
    }
    let rows = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::DeliveryState.is_not_in([SUBMITTED, REMOVED]))
        .order_by_asc(message_queue_item::Column::SortOrder)
        .order_by_asc(message_queue_item::Column::Id)
        .all(&txn)
        .await?;
    let now = Utc::now();
    let mut position = 0i32;
    for row in rows
        .iter()
        .filter(|row| matches!(row.delivery_state.as_str(), CLAIMED | SENDING))
    {
        let mut active: message_queue_item::ActiveModel = row.clone().into();
        active.sort_order = Set(position);
        active.update(&txn).await?;
        position += 1;
    }
    let insert_position = position;
    for row in rows
        .iter()
        .filter(|row| !matches!(row.delivery_state.as_str(), CLAIMED | SENDING))
    {
        let mut active: message_queue_item::ActiveModel = row.clone().into();
        active.sort_order = Set(position + 1);
        active.update(&txn).await?;
        position += 1;
    }
    message_queue_item::ActiveModel {
        id: NotSet,
        owner_id: Set(owner_id.into()),
        item_uid: Set(item.id),
        draft_json: Set(item.draft_json),
        mode_id: Set(item.mode_id),
        adopt_send_time_mode: Set(item.adopt_send_time_mode),
        scheduled_at: Set(None),
        sort_order: Set(insert_position),
        delivery_state: Set(PENDING.into()),
        claim_token: Set(None),
        last_error: Set(None),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;
    txn.commit().await?;
    Ok(true)
}

/// Move one pending or paused item between ordinary and scheduled, keeping its id,
/// body, attachments, mode and pause. Other states (in flight, failed,
/// uncertain, settled or removed) is rejected so the time can never change
/// behind a live claim; `Some(past)` is rejected outright.
pub async fn set_schedule(
    conn: &DatabaseConnection,
    owner_id: &str,
    item_id: &str,
    scheduled_at: Option<DateTime<Utc>>,
) -> Result<(), DbError> {
    if scheduled_at.is_some_and(|at| at <= Utc::now()) {
        return Err(DbError::Validation(
            "a scheduled time must be in the future".into(),
        ));
    }
    let txn = write_transaction(conn).await?;
    let updated = message_queue_item::Entity::update_many()
        .col_expr(
            message_queue_item::Column::ScheduledAt,
            sea_orm::sea_query::Expr::value(scheduled_at),
        )
        .col_expr(
            message_queue_item::Column::UpdatedAt,
            sea_orm::sea_query::Expr::value(Utc::now()),
        )
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::ItemUid.eq(item_id))
        .filter(message_queue_item::Column::DeliveryState.is_in([PENDING, PAUSED]))
        .exec(&txn)
        .await?;
    txn.commit().await?;
    if updated.rows_affected != 1 {
        return Err(DbError::Conflict(
            "only a pending or paused queue item can be rescheduled".into(),
        ));
    }
    Ok(())
}

/// Atomically pause/resume one editable row. Claimed rows cannot be changed;
/// automatic claims skip paused rows without changing the queue-wide hold.
pub async fn set_paused(
    conn: &DatabaseConnection,
    owner_id: &str,
    item_id: &str,
    paused: bool,
) -> Result<(), DbError> {
    let txn = write_transaction(conn).await?;
    let updated = message_queue_item::Entity::update_many()
        .col_expr(
            message_queue_item::Column::DeliveryState,
            sea_orm::sea_query::Expr::value(if paused { PAUSED } else { PENDING }),
        )
        .col_expr(
            message_queue_item::Column::UpdatedAt,
            sea_orm::sea_query::Expr::value(Utc::now()),
        )
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::ItemUid.eq(item_id))
        .filter(message_queue_item::Column::DeliveryState.is_in([PENDING, PAUSED]))
        .exec(&txn)
        .await?;
    txn.commit().await?;
    if updated.rows_affected != 1 {
        return Err(DbError::Conflict(
            "only a pending or paused queue item can change its pause".into(),
        ));
    }
    Ok(())
}

/// Explicit delete for ordinary and scheduled items alike. The row becomes a
/// tombstone (like a submitted watermark) so a stale full save that still
/// lists the id cannot bring it back.
pub async fn remove(
    conn: &DatabaseConnection,
    owner_id: &str,
    item_id: &str,
) -> Result<(), DbError> {
    let txn = write_transaction(conn).await?;
    let updated = message_queue_item::Entity::update_many()
        .col_expr(
            message_queue_item::Column::DeliveryState,
            sea_orm::sea_query::Expr::value(REMOVED),
        )
        .col_expr(
            message_queue_item::Column::ScheduledAt,
            sea_orm::sea_query::Expr::value(None::<DateTime<Utc>>),
        )
        .col_expr(
            message_queue_item::Column::ClaimToken,
            sea_orm::sea_query::Expr::value(None::<String>),
        )
        .col_expr(
            message_queue_item::Column::LastError,
            sea_orm::sea_query::Expr::value(None::<String>),
        )
        .col_expr(
            message_queue_item::Column::UpdatedAt,
            sea_orm::sea_query::Expr::value(Utc::now()),
        )
        .filter(message_queue_item::Column::OwnerId.eq(owner_id))
        .filter(message_queue_item::Column::ItemUid.eq(item_id))
        .filter(
            message_queue_item::Column::DeliveryState.is_in([PENDING, PAUSED, FAILED, UNCERTAIN]),
        )
        .exec(&txn)
        .await?;
    txn.commit().await?;
    if updated.rows_affected != 1 {
        return Err(DbError::Conflict(
            "only a pending, paused, failed or uncertain queue item can be removed".into(),
        ));
    }
    Ok(())
}

/// The earliest schedule that has not arrived yet, across every
/// conversation. Due-but-unclaimed items are excluded: the periodic scan
/// already covers them, and returning them here would wake the drainer in a
/// tight loop while an owner is busy or paused.
pub async fn next_schedule(conn: &DatabaseConnection) -> Result<Option<DateTime<Utc>>, DbError> {
    let row = message_queue_item::Entity::find()
        .filter(message_queue_item::Column::DeliveryState.eq(PENDING))
        .filter(message_queue_item::Column::ScheduledAt.gt(Utc::now()))
        .order_by_asc(message_queue_item::Column::ScheduledAt)
        .one(conn)
        .await?;
    Ok(row.and_then(|row| row.scheduled_at))
}

#[cfg(test)]
#[path = "message_queue_schedule_tests.rs"]
mod schedule_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_helpers;

    #[test]
    fn backend_recovery_items_include_rate_limit_continuations() {
        assert!(is_turn_limit_continuation(
            "system:turn-limit-continue:42:100"
        ));
        assert!(is_turn_limit_continuation(
            "system:rate-limit-continue:42:100"
        ));
        assert!(!is_turn_limit_continuation("user:42:100"));
    }

    fn item(id: &str, text: &str) -> QueueItemInput {
        QueueItemInput {
            id: id.into(),
            draft_json: serde_json::json!({
                "blocks": [{"type": "text", "text": text}], "displayText": text,
            })
            .to_string(),
            mode_id: None,
            adopt_send_time_mode: false,
        }
    }

    #[tokio::test]
    async fn priority_continuation_is_inserted_once_after_active_items_and_survives_stale_save() {
        let db = test_helpers::fresh_in_memory_db().await;
        save(
            &db.conn,
            "42",
            vec![item("a", "A"), item("b", "B"), item("c", "C")],
        )
        .await
        .unwrap();
        let active = claim_next(&db.conn, "42", "claim-a")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(active.item.id, "a");

        let continuation = item("system:turn-limit-continue:42", "继续");
        assert!(enqueue_front_once(&db.conn, "42", continuation.clone())
            .await
            .unwrap());
        assert!(!enqueue_front_once(&db.conn, "42", continuation)
            .await
            .unwrap());

        let items = list(&db.conn, "42").await.unwrap();
        assert_eq!(
            items
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "system:turn-limit-continue:42", "b", "c"]
        );
        assert_eq!(items[0].delivery_state.as_deref(), Some("claimed"));

        // A stale client sends the old whole-queue snapshot after the backend
        // has inserted its recovery prompt. The system row must not disappear.
        let saved = save(&db.conn, "42", vec![item("b", "B"), item("c", "C")])
            .await
            .unwrap();
        assert_eq!(
            saved
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "system:turn-limit-continue:42", "b", "c"]
        );
    }

    #[tokio::test]
    async fn submitted_ids_cannot_be_resurrected_by_a_stale_client_save() {
        let db = test_helpers::fresh_in_memory_db().await;
        save(&db.conn, "42", vec![item("a", "A"), item("b", "B")])
            .await
            .unwrap();
        let claim = claim_next(&db.conn, "42", "claim-a")
            .await
            .unwrap()
            .unwrap();
        acknowledge(&db.conn, &claim).await.unwrap();
        save(
            &db.conn,
            "42",
            vec![item("a", "A"), item("b", "B"), item("c", "C")],
        )
        .await
        .unwrap();
        let queue = list(&db.conn, "42").await.unwrap();
        assert_eq!(
            queue.iter().map(|q| q.id.as_str()).collect::<Vec<_>>(),
            ["b", "c"]
        );
    }

    #[tokio::test]
    async fn claiming_is_atomic_and_keeps_the_payload_until_acceptance() {
        let db = test_helpers::fresh_in_memory_db().await;
        save(&db.conn, "42", vec![item("a", "A"), item("b", "B")])
            .await
            .unwrap();
        let (first, second) = tokio::join!(
            claim_next(&db.conn, "42", "first"),
            claim_next(&db.conn, "42", "second"),
        );
        assert_eq!(
            usize::from(first.unwrap().is_some()) + usize::from(second.unwrap().is_some()),
            1
        );
        let queue = list(&db.conn, "42").await.unwrap();
        assert_eq!(
            queue.len(),
            2,
            "claimed content stays recoverable until admission succeeds"
        );
        assert_eq!(queue[0].delivery_state.as_deref(), Some("claimed"));
    }

    #[tokio::test]
    async fn client_edits_cannot_replace_or_drop_an_in_flight_claim() {
        let db = test_helpers::fresh_in_memory_db().await;
        save(&db.conn, "42", vec![item("a", "A"), item("b", "B")])
            .await
            .unwrap();
        let claim = claim_next(&db.conn, "42", "claim-a")
            .await
            .unwrap()
            .unwrap();
        save(&db.conn, "42", vec![item("b", "edited B"), item("c", "C")])
            .await
            .unwrap();
        let queue = list(&db.conn, "42").await.unwrap();
        assert_eq!(
            queue.iter().map(|q| q.id.as_str()).collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        release(&db.conn, &claim, Some("turn busy")).await.unwrap();
        assert!(list(&db.conn, "42").await.unwrap()[1]
            .draft_json
            .contains("edited B"));
        assert!(claim_next(&db.conn, "42", "second")
            .await
            .unwrap()
            .is_some());
    }

    #[tokio::test]
    async fn rerouted_draft_replacement_is_atomic_and_requires_the_current_claim() {
        let db = test_helpers::fresh_in_memory_db().await;
        save(&db.conn, "42", vec![item("a", "approved"), item("b", "B")])
            .await
            .unwrap();
        let claim = claim_next(&db.conn, "42", "first").await.unwrap().unwrap();
        mark_sending(&db.conn, &claim).await.unwrap();
        let replacement = item("a", "fresh approval").draft_json;
        release_with_draft(&db.conn, &claim, &replacement, Some("rerouted"))
            .await
            .unwrap();
        let rows = list(&db.conn, "42").await.unwrap();
        assert_eq!(rows[0].draft_json, replacement);
        assert_eq!(rows[0].delivery_state, None);
        assert_eq!(rows[0].last_error.as_deref(), Some("rerouted"));
        assert!(rows[1].draft_json.contains("B"));
        let next = claim_next(&db.conn, "42", "second").await.unwrap().unwrap();
        assert!(matches!(
            fail_with_draft(&db.conn, &claim, &item("a", "stale").draft_json, "denied").await,
            Err(DbError::Conflict(_))
        ));
        assert_eq!(list(&db.conn, "42").await.unwrap()[0].draft_json, replacement);
        fail_with_draft(&db.conn, &next, &item("a", "original").draft_json, "denied")
            .await
            .unwrap();
        let rows = list(&db.conn, "42").await.unwrap();
        assert_eq!(rows[0].delivery_state.as_deref(), Some("failed"));
        assert!(rows[0].draft_json.contains("original"));
        assert!(claim_next(&db.conn, "42", "third").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn failed_head_is_retained_and_blocks_fifo_until_edited_or_retried() {
        let db = test_helpers::fresh_in_memory_db().await;
        save(&db.conn, "42", vec![item("a", "A"), item("b", "B")])
            .await
            .unwrap();
        let claim = claim_next(&db.conn, "42", "claim-a")
            .await
            .unwrap()
            .unwrap();
        fail(&db.conn, &claim, "invalid draft").await.unwrap();
        assert!(claim_next(&db.conn, "42", "second")
            .await
            .unwrap()
            .is_none());
        let failed = list(&db.conn, "42").await.unwrap();
        assert_eq!(failed[0].last_error.as_deref(), Some("invalid draft"));
        save(&db.conn, "42", vec![item("a", "A"), item("b", "B")])
            .await
            .unwrap();
        assert!(
            claim_next(&db.conn, "42", "third").await.unwrap().is_none(),
            "an unrelated stale save cannot retry a failed send"
        );
        save(&db.conn, "42", vec![item("a", "fixed A"), item("b", "B")])
            .await
            .unwrap();
        assert!(claim_next(&db.conn, "42", "fixed").await.unwrap().is_some());
    }

    #[tokio::test]
    async fn restart_preserves_ambiguous_delivery_without_automatic_resend() {
        let db = test_helpers::fresh_in_memory_db().await;
        save(&db.conn, "42", vec![item("a", "A")]).await.unwrap();
        let claim = claim_next(&db.conn, "42", "before-crash")
            .await
            .unwrap()
            .unwrap();
        mark_sending(&db.conn, &claim).await.unwrap();
        recover_abandoned_claims(&db.conn).await.unwrap();
        assert!(claim_next(&db.conn, "42", "after-restart")
            .await
            .unwrap()
            .is_none());
        let queue = list(&db.conn, "42").await.unwrap();
        assert_eq!(queue[0].delivery_state.as_deref(), Some("uncertain"));
        assert!(queue[0].draft_json.contains('A'));
        retry(&db.conn, "42", "a").await.unwrap();
        assert!(claim_next(&db.conn, "42", "confirmed-retry")
            .await
            .unwrap()
            .is_some());
    }

    #[tokio::test]
    async fn scan_lists_persisted_pending_owners_without_any_live_connection() {
        let db = test_helpers::fresh_in_memory_db().await;
        save(&db.conn, "42", vec![item("a", "A")]).await.unwrap();
        save(&db.conn, "43", vec![item("b", "B")]).await.unwrap();
        assert_eq!(pending_owners(&db.conn).await.unwrap(), ["42", "43"]);
        let claim = claim_next(&db.conn, "42", "claim-a")
            .await
            .unwrap()
            .unwrap();
        acknowledge(&db.conn, &claim).await.unwrap();
        assert_eq!(pending_owners(&db.conn).await.unwrap(), ["43"]);
    }

    #[tokio::test]
    async fn bad_queue_save_rolls_back_without_dropping_existing_content() {
        let db = test_helpers::fresh_in_memory_db().await;
        save(&db.conn, "42", vec![item("a", "A")]).await.unwrap();
        assert!(
            save(&db.conn, "42", vec![item("b", "B"), item("b", "duplicate")])
                .await
                .is_err()
        );
        assert_eq!(list(&db.conn, "42").await.unwrap()[0].id, "a");
    }
}

#[cfg(test)]
#[path = "message_queue_continuation_tests.rs"]
mod continuation_tests;
