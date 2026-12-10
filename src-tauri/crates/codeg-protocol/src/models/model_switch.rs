use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelSwitchStatus {
    Confirmed,
    Accepted,
}

/// A model selection and the correlated agent response that confirmed it.
/// Nullable values deliberately remain explicit in this shared wire record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSwitchInfo {
    pub id: String,
    pub connection_id: String,
    pub session_id: Option<String>,
    pub sequence: u64,
    pub config_id: String,
    pub previous_model_id: Option<String>,
    pub previous_model_name: Option<String>,
    pub model_id: String,
    pub model_name: Option<String>,
    pub requested_model_id: String,
    pub status: ModelSwitchStatus,
    pub created_at: DateTime<Utc>,
    pub after_turn_id: Option<String>,
    pub after_turn_started_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_switch_wire_record_keeps_nullable_fields_explicit() {
        let record = ModelSwitchInfo {
            id: "switch-1".into(),
            connection_id: "connection-1".into(),
            session_id: None,
            sequence: 1,
            config_id: "model".into(),
            previous_model_id: None,
            previous_model_name: None,
            model_id: "model-b".into(),
            model_name: None,
            requested_model_id: "model-b".into(),
            status: ModelSwitchStatus::Accepted,
            created_at: DateTime::parse_from_rfc3339("2026-12-09T00:00:00Z")
                .unwrap()
                .with_timezone(&Utc),
            after_turn_id: None,
            after_turn_started_at: None,
        };

        let value = serde_json::to_value(record).unwrap();
        assert_eq!(value["status"], "accepted");
        assert!(value["session_id"].is_null());
        assert!(value["previous_model_id"].is_null());
        assert!(value["after_turn_started_at"].is_null());
    }
}
