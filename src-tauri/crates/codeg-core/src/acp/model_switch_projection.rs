//! Pure historical projection of model-switch journal records into the
//! conversation timeline. Shared with the ACP runtime so persisted and live
//! switches follow exactly the same placement and deduplication rules.

use std::collections::{BTreeMap, HashSet};

use crate::models::{
    message::{ContentBlock, MessageTurn, TurnRole},
    ModelSwitchInfo,
};

/// Locate a switch after the completed user round it was requested from.
fn slot(turns: &[MessageTurn], record: &ModelSwitchInfo) -> usize {
    let anchor = record
        .after_turn_id
        .as_ref()
        .and_then(|id| {
            turns
                .iter()
                .position(|turn| &turn.id == id || turn.agent_message_id.as_ref() == Some(id))
        })
        .or_else(|| {
            record.after_turn_started_at.and_then(|at| {
                turns.iter().position(|turn| {
                    matches!(turn.role, TurnRole::User)
                        && turn.timestamp >= at
                        && turn.timestamp <= record.created_at
                })
            })
        });
    if let Some(anchor) = anchor {
        return turns
            .iter()
            .enumerate()
            .skip(anchor + 1)
            .find(|(_, turn)| matches!(turn.role, TurnRole::User))
            .map_or(turns.len(), |(index, _)| index);
    }
    turns
        .iter()
        .position(|turn| matches!(turn.role, TurnRole::User) && turn.timestamp > record.created_at)
        .unwrap_or(turns.len())
}

/// The journal records visible before a fork boundary, in timeline order.
pub fn fork_record_ids(turns: &[MessageTurn], boundary: Option<&str>) -> Vec<String> {
    let end = boundary
        .and_then(|id| turns.iter().position(|turn| turn.id == id))
        .map_or(turns.len(), |index| index + 1);
    turns[..end]
        .iter()
        .flat_map(|turn| {
            turn.blocks.iter().filter_map(|block| match block {
                ContentBlock::ModelSwitch { record } => Some(record.id.clone()),
                _ => None,
            })
        })
        .collect()
}

/// Replace transcript-embedded switch markers with journal-backed canonical
/// entries, deduplicated by record ID and ordered by their recorded round.
pub fn inject(turns: &mut Vec<MessageTurn>, records: &[ModelSwitchInfo]) {
    let mut records: Vec<_> = records
        .iter()
        .cloned()
        .chain(turns.iter().flat_map(|turn| {
            turn.blocks.iter().filter_map(|block| match block {
                ContentBlock::ModelSwitch { record } => Some(record.clone()),
                _ => None,
            })
        }))
        .collect();
    turns.retain(|turn| {
        !turn
            .blocks
            .iter()
            .any(|block| matches!(block, ContentBlock::ModelSwitch { .. }))
    });
    records.sort_by(|a, b| {
        (a.created_at, &a.connection_id, a.sequence, &a.id).cmp(&(
            b.created_at,
            &b.connection_id,
            b.sequence,
            &b.id,
        ))
    });
    let mut seen = HashSet::new();
    let mut slots: BTreeMap<usize, Vec<ModelSwitchInfo>> = BTreeMap::new();
    for record in records {
        if seen.insert(record.id.clone()) {
            slots.entry(slot(turns, &record)).or_default().push(record);
        }
    }
    for (index, records) in slots.into_iter().rev() {
        turns.splice(
            index..index,
            records.into_iter().map(|record| MessageTurn {
                id: format!("model-switch-{}", record.id),
                role: TurnRole::System,
                timestamp: record.created_at,
                blocks: vec![ContentBlock::ModelSwitch { record }],
                usage: None,
                duration_ms: None,
                model: None,
                completed_at: None,
                agent_message_id: None,
                send_id: None,
                extension_appended: Vec::new(),
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{DateTime, Utc};

    fn record(id: &str, sequence: u64, created_at: &str) -> ModelSwitchInfo {
        ModelSwitchInfo {
            id: id.into(),
            connection_id: "connection".into(),
            session_id: Some("session".into()),
            sequence,
            config_id: "model".into(),
            previous_model_id: Some("model-a".into()),
            previous_model_name: Some("A".into()),
            model_id: "model-b".into(),
            model_name: Some("B".into()),
            requested_model_id: "model-b".into(),
            status: crate::models::ModelSwitchStatus::Confirmed,
            created_at: DateTime::parse_from_rfc3339(created_at)
                .unwrap()
                .with_timezone(&Utc),
            after_turn_id: Some("answer-1".into()),
            after_turn_started_at: None,
        }
    }

    #[test]
    fn inject_deduplicates_switches_and_places_them_after_their_turn() {
        let switch = record("switch-1", 1, "2026-12-09T00:01:00Z");
        let user_1 = MessageTurn {
            id: "user-1".into(),
            role: TurnRole::User,
            blocks: vec![],
            timestamp: DateTime::parse_from_rfc3339("2026-12-09T00:00:00Z")
                .unwrap()
                .with_timezone(&Utc),
            usage: None,
            duration_ms: None,
            model: None,
            completed_at: None,
            agent_message_id: None,
            send_id: None,
            extension_appended: Vec::new(),
        };
        let answer = MessageTurn {
            id: "answer-1".into(),
            role: TurnRole::Assistant,
            blocks: vec![],
            timestamp: user_1.timestamp,
            usage: None,
            duration_ms: None,
            model: None,
            completed_at: None,
            agent_message_id: None,
            send_id: None,
            extension_appended: Vec::new(),
        };
        let user_2 = MessageTurn {
            id: "user-2".into(),
            role: TurnRole::User,
            blocks: vec![],
            timestamp: switch.created_at,
            usage: None,
            duration_ms: None,
            model: None,
            completed_at: None,
            agent_message_id: None,
            send_id: None,
            extension_appended: Vec::new(),
        };
        let mut turns = vec![user_1, answer, user_2];

        inject(&mut turns, &[switch.clone(), switch]);

        assert_eq!(turns.len(), 4);
        assert_eq!(turns[2].id, "model-switch-switch-1");
        assert_eq!(turns[3].id, "user-2");
    }
}
