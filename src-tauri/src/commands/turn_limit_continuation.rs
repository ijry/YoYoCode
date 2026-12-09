//! Persistence and command surface for the "what to do when the provider hits
//! the session turn limit" setting. Mirrors `commands::feedback`: one dotted
//! `app_metadata` key, a shared runtime handle, and the same set / apply /
//! broadcast chain for the Tauri command and the web handler.

use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};

use crate::acp::turn_limit_continuation::{
    RateLimitContinuationConfig, StreamDisconnectContinuationConfig, TurnLimitContinuationMode,
    TurnLimitContinuationRuntimeConfig,
};
use crate::app_error::AppCommandError;
use crate::db::service::app_metadata_service;
use crate::web::event_bridge::{
    emit_event, EventEmitter, ERROR_HANDLING_SETTINGS_CHANGED_EVENT,
    TURN_LIMIT_CONTINUATION_SETTINGS_CHANGED_EVENT,
};

/// The current three-way setting.
pub const KEY_AUTO_CONTINUE_ON_TURN_LIMIT_MODE: &str =
    "turn_limit_continuation.auto_continue.mode";
/// Read-only migration source from the earlier on/off toggle.
pub const KEY_AUTO_CONTINUE_ON_TURN_LIMIT: &str =
    "turn_limit_continuation.auto_continue.enabled";

/// Whether an error whose text starts with Codex's stream-disconnect message
/// gets an automatic continuation in the ORIGINAL conversation.
pub const KEY_STREAM_DISCONNECT_AUTO_CONTINUE: &str =
    "error_handling.stream_disconnect.auto_continue";
/// Consecutive stream-disconnect failures allowed before recovery stops.
pub const KEY_STREAM_DISCONNECT_MAX_COUNT: &str =
    "error_handling.stream_disconnect.max_count";

const STREAM_DISCONNECT_DEFAULT_MAX: u32 = 3;
const STREAM_DISCONNECT_MIN_MAX: u32 = 1;
const STREAM_DISCONNECT_MAX_MAX: u32 = 10;

/// Whether a generic upstream rate limit gets an automatic continuation in
/// the ORIGINAL conversation.
pub const KEY_RATE_LIMIT_AUTO_CONTINUE: &str = "error_handling.rate_limit.auto_continue";
/// Consecutive rate-limit failures allowed before recovery stops.
pub const KEY_RATE_LIMIT_MAX_COUNT: &str = "error_handling.rate_limit.max_count";

const RATE_LIMIT_DEFAULT_MAX: u32 = 10;
const RATE_LIMIT_MIN_MAX: u32 = 1;
const RATE_LIMIT_MAX_MAX: u32 = 50;

/// The error-handling settings for Codex's stream-disconnect failure.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StreamDisconnectContinuationSettings {
    pub enabled: bool,
    pub max_count: u32,
}

impl Default for StreamDisconnectContinuationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            max_count: STREAM_DISCONNECT_DEFAULT_MAX,
        }
    }
}

impl StreamDisconnectContinuationSettings {
    fn clamped(mut self) -> Self {
        self.max_count = self.max_count.clamp(STREAM_DISCONNECT_MIN_MAX, STREAM_DISCONNECT_MAX_MAX);
        self
    }
    fn into_config(self) -> StreamDisconnectContinuationConfig {
        StreamDisconnectContinuationConfig {
            enabled: self.enabled,
            max_count: self.max_count,
        }
    }
}

/// The error-handling settings for a generic upstream rate limit.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RateLimitContinuationSettings {
    pub enabled: bool,
    pub max_count: u32,
}

impl Default for RateLimitContinuationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            max_count: RATE_LIMIT_DEFAULT_MAX,
        }
    }
}

impl RateLimitContinuationSettings {
    fn clamped(mut self) -> Self {
        self.max_count = self.max_count.clamp(RATE_LIMIT_MIN_MAX, RATE_LIMIT_MAX_MAX);
        self
    }
    fn into_config(self) -> RateLimitContinuationConfig {
        RateLimitContinuationConfig {
            enabled: self.enabled,
            max_count: self.max_count,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TurnLimitContinuationSettings {
    pub mode: TurnLimitContinuationMode,
}

impl Default for TurnLimitContinuationSettings {
    fn default() -> Self {
        Self {
            mode: TurnLimitContinuationMode::Off,
        }
    }
}

/// Read the persisted key from `app_metadata`. The old boolean key is still
/// read once for users upgrading from the on/off toggle (`true` → new session,
/// `false` → off); a valid new key always wins. Corrupt or missing values fall
/// back to the default instead of failing — corrupt persistence is treated as
/// "no preference yet" (matches the feedback/delegation settings).
pub async fn load_settings(conn: &DatabaseConnection) -> TurnLimitContinuationSettings {
    if let Ok(Some(raw)) =
        app_metadata_service::get_value(conn, KEY_AUTO_CONTINUE_ON_TURN_LIMIT_MODE).await
    {
        if let Ok(settings) = serde_json::from_str::<TurnLimitContinuationSettings>(&raw) {
            return settings;
        }
    }
    if let Ok(Some(raw)) =
        app_metadata_service::get_value(conn, KEY_AUTO_CONTINUE_ON_TURN_LIMIT).await
    {
        if let Ok(enabled) = raw.parse::<bool>() {
            return TurnLimitContinuationSettings {
                mode: if enabled {
                    TurnLimitContinuationMode::NewSession
                } else {
                    TurnLimitContinuationMode::Off
                },
            };
        }
    }
    TurnLimitContinuationSettings::default()
}

/// Load the stream-disconnect settings. Defaults to enabled with a cap of 3;
/// a corrupt or missing value is "not configured yet", never a failure.
pub async fn load_stream_disconnect_settings(
    conn: &DatabaseConnection,
) -> StreamDisconnectContinuationSettings {
    let enabled = app_metadata_service::get_value(conn, KEY_STREAM_DISCONNECT_AUTO_CONTINUE)
        .await
        .ok()
        .flatten()
        .and_then(|raw| raw.parse::<bool>().ok())
        .unwrap_or(true);
    let max_count = app_metadata_service::get_value(conn, KEY_STREAM_DISCONNECT_MAX_COUNT)
        .await
        .ok()
        .flatten()
        .and_then(|raw| raw.trim().parse::<u32>().ok())
        .unwrap_or(STREAM_DISCONNECT_DEFAULT_MAX);
    StreamDisconnectContinuationSettings { enabled, max_count }.clamped()
}

/// Load the rate-limit settings. Enabled with a cap of 10 by default; a
/// corrupt or missing value is "not configured yet", never a failure.
pub async fn load_rate_limit_settings(
    conn: &DatabaseConnection,
) -> RateLimitContinuationSettings {
    let enabled = app_metadata_service::get_value(conn, KEY_RATE_LIMIT_AUTO_CONTINUE)
        .await
        .ok()
        .flatten()
        .and_then(|raw| raw.parse::<bool>().ok())
        .unwrap_or(true);
    let max_count = app_metadata_service::get_value(conn, KEY_RATE_LIMIT_MAX_COUNT)
        .await
        .ok()
        .flatten()
        .and_then(|raw| raw.trim().parse::<u32>().ok())
        .unwrap_or(RATE_LIMIT_DEFAULT_MAX);
    RateLimitContinuationSettings { enabled, max_count }.clamped()
}

/// Push the persisted value onto the shared runtime handle. Idempotent — safe
/// on startup, after a save, or after any external write to `app_metadata`.
pub async fn apply_persisted_config(
    conn: &DatabaseConnection,
    config: &TurnLimitContinuationRuntimeConfig,
) {
    let settings = load_settings(conn).await;
    let stream_disconnect = load_stream_disconnect_settings(conn).await;
    let rate_limit = load_rate_limit_settings(conn).await;
    let mut next = config.snapshot().await;
    next.mode = settings.mode;
    next.stream_disconnect = stream_disconnect.into_config();
    next.rate_limit = rate_limit.into_config();
    config.set(next).await;
}

/// Persist + apply + broadcast, shared by the Tauri command and HTTP handler.
/// The legacy key is deleted on save so a later config snapshot cannot bring
/// the old on/off value back.
pub async fn set_settings_core(
    conn: &DatabaseConnection,
    config: &TurnLimitContinuationRuntimeConfig,
    emitter: &EventEmitter,
    desired: TurnLimitContinuationSettings,
) -> Result<TurnLimitContinuationSettings, AppCommandError> {
    let serialized = serde_json::to_string(&desired)
        .map_err(|e| AppCommandError::configuration_invalid(e.to_string()))?;
    app_metadata_service::upsert_value(
        conn,
        KEY_AUTO_CONTINUE_ON_TURN_LIMIT_MODE,
        &serialized,
    )
    .await
    .map_err(AppCommandError::from)?;
    let _ = app_metadata_service::delete_value(conn, KEY_AUTO_CONTINUE_ON_TURN_LIMIT).await;
    let mut next = config.snapshot().await;
    next.mode = desired.mode;
    config.set(next).await;
    emit_event(
        emitter,
        TURN_LIMIT_CONTINUATION_SETTINGS_CHANGED_EVENT,
        &desired,
    );
    Ok(desired)
}

/// Persist + apply + broadcast the stream-disconnect settings. The other half
/// of the runtime config is preserved so saving one form cannot erase it.
pub async fn set_stream_disconnect_settings_core(
    conn: &DatabaseConnection,
    config: &TurnLimitContinuationRuntimeConfig,
    emitter: &EventEmitter,
    desired: StreamDisconnectContinuationSettings,
) -> Result<StreamDisconnectContinuationSettings, AppCommandError> {
    let desired = desired.clamped();
    app_metadata_service::upsert_value(
        conn,
        KEY_STREAM_DISCONNECT_AUTO_CONTINUE,
        &desired.enabled.to_string(),
    )
    .await
    .map_err(AppCommandError::from)?;
    app_metadata_service::upsert_value(
        conn,
        KEY_STREAM_DISCONNECT_MAX_COUNT,
        &desired.max_count.to_string(),
    )
    .await
    .map_err(AppCommandError::from)?;
    let mut next = config.snapshot().await;
    next.stream_disconnect = desired.clone().into_config();
    config.set(next).await;
    emit_event(emitter, ERROR_HANDLING_SETTINGS_CHANGED_EVENT, &desired);
    Ok(desired)
}

/// Persist + apply + broadcast the rate-limit settings. The other halves of
/// the runtime config are preserved so saving one form cannot erase them.
pub async fn set_rate_limit_settings_core(
    conn: &DatabaseConnection,
    config: &TurnLimitContinuationRuntimeConfig,
    emitter: &EventEmitter,
    desired: RateLimitContinuationSettings,
) -> Result<RateLimitContinuationSettings, AppCommandError> {
    let desired = desired.clamped();
    app_metadata_service::upsert_value(
        conn,
        KEY_RATE_LIMIT_AUTO_CONTINUE,
        &desired.enabled.to_string(),
    )
    .await
    .map_err(AppCommandError::from)?;
    app_metadata_service::upsert_value(conn, KEY_RATE_LIMIT_MAX_COUNT, &desired.max_count.to_string())
        .await
        .map_err(AppCommandError::from)?;
    let mut next = config.snapshot().await;
    next.rate_limit = desired.clone().into_config();
    config.set(next).await;
    emit_event(emitter, ERROR_HANDLING_SETTINGS_CHANGED_EVENT, &desired);
    Ok(desired)
}

#[cfg_attr(feature = "tauri-runtime", tauri::command)]
pub async fn get_turn_limit_continuation_settings(
    #[cfg(feature = "tauri-runtime")] db: tauri::State<'_, crate::db::AppDatabase>,
) -> Result<TurnLimitContinuationSettings, AppCommandError> {
    #[cfg(feature = "tauri-runtime")]
    {
        Ok(load_settings(&db.conn).await)
    }
    #[cfg(not(feature = "tauri-runtime"))]
    {
        Err(AppCommandError::configuration_invalid("tauri-only command"))
    }
}

#[cfg_attr(feature = "tauri-runtime", tauri::command)]
pub async fn set_turn_limit_continuation_settings(
    #[cfg(feature = "tauri-runtime")] app: tauri::AppHandle,
    #[cfg(feature = "tauri-runtime")] db: tauri::State<'_, crate::db::AppDatabase>,
    #[cfg(feature = "tauri-runtime")] config: tauri::State<
        '_,
        TurnLimitContinuationRuntimeConfig,
    >,
    settings: TurnLimitContinuationSettings,
) -> Result<TurnLimitContinuationSettings, AppCommandError> {
    #[cfg(feature = "tauri-runtime")]
    {
        let emitter = EventEmitter::from_app(&app);
        set_settings_core(&db.conn, &config, &emitter, settings).await
    }
    #[cfg(not(feature = "tauri-runtime"))]
    {
        let _ = settings;
        Err(AppCommandError::configuration_invalid("tauri-only command"))
    }
}

#[cfg_attr(feature = "tauri-runtime", tauri::command)]
pub async fn get_stream_disconnect_settings(
    #[cfg(feature = "tauri-runtime")] db: tauri::State<'_, crate::db::AppDatabase>,
) -> Result<StreamDisconnectContinuationSettings, AppCommandError> {
    #[cfg(feature = "tauri-runtime")]
    {
        Ok(load_stream_disconnect_settings(&db.conn).await)
    }
    #[cfg(not(feature = "tauri-runtime"))]
    {
        Err(AppCommandError::configuration_invalid("tauri-only command"))
    }
}

#[cfg_attr(feature = "tauri-runtime", tauri::command)]
pub async fn set_stream_disconnect_settings(
    #[cfg(feature = "tauri-runtime")] app: tauri::AppHandle,
    #[cfg(feature = "tauri-runtime")] db: tauri::State<'_, crate::db::AppDatabase>,
    #[cfg(feature = "tauri-runtime")] config: tauri::State<'_, TurnLimitContinuationRuntimeConfig>,
    settings: StreamDisconnectContinuationSettings,
) -> Result<StreamDisconnectContinuationSettings, AppCommandError> {
    #[cfg(feature = "tauri-runtime")]
    {
        let emitter = EventEmitter::from_app(&app);
        set_stream_disconnect_settings_core(&db.conn, &config, &emitter, settings).await
    }
    #[cfg(not(feature = "tauri-runtime"))]
    {
        let _ = settings;
        Err(AppCommandError::configuration_invalid("tauri-only command"))
    }
}

#[cfg_attr(feature = "tauri-runtime", tauri::command)]
pub async fn get_rate_limit_settings(
    #[cfg(feature = "tauri-runtime")] db: tauri::State<'_, crate::db::AppDatabase>,
) -> Result<RateLimitContinuationSettings, AppCommandError> {
    #[cfg(feature = "tauri-runtime")]
    {
        Ok(load_rate_limit_settings(&db.conn).await)
    }
    #[cfg(not(feature = "tauri-runtime"))]
    {
        Err(AppCommandError::configuration_invalid("tauri-only command"))
    }
}

#[cfg_attr(feature = "tauri-runtime", tauri::command)]
pub async fn set_rate_limit_settings(
    #[cfg(feature = "tauri-runtime")] app: tauri::AppHandle,
    #[cfg(feature = "tauri-runtime")] db: tauri::State<'_, crate::db::AppDatabase>,
    #[cfg(feature = "tauri-runtime")] config: tauri::State<'_, TurnLimitContinuationRuntimeConfig>,
    settings: RateLimitContinuationSettings,
) -> Result<RateLimitContinuationSettings, AppCommandError> {
    #[cfg(feature = "tauri-runtime")]
    {
        let emitter = EventEmitter::from_app(&app);
        set_rate_limit_settings_core(&db.conn, &config, &emitter, settings).await
    }
    #[cfg(not(feature = "tauri-runtime"))]
    {
        let _ = settings;
        Err(AppCommandError::configuration_invalid("tauri-only command"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn default_is_off_and_round_trips_through_app_metadata() {
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        let config = TurnLimitContinuationRuntimeConfig::new();
        assert_eq!(load_settings(&db.conn).await.mode, TurnLimitContinuationMode::Off);
        apply_persisted_config(&db.conn, &config).await;
        assert_eq!(config.mode().await, TurnLimitContinuationMode::Off);

        let saved = set_settings_core(
            &db.conn,
            &config,
            &EventEmitter::Noop,
            TurnLimitContinuationSettings {
                mode: TurnLimitContinuationMode::Compact,
            },
        )
        .await
        .unwrap();
        assert_eq!(saved.mode, TurnLimitContinuationMode::Compact);
        assert_eq!(load_settings(&db.conn).await.mode, TurnLimitContinuationMode::Compact);
        assert_eq!(config.mode().await, TurnLimitContinuationMode::Compact);
        assert!(app_metadata_service::get_value(&db.conn, KEY_AUTO_CONTINUE_ON_TURN_LIMIT)
            .await
            .unwrap()
            .is_none());
    }

    #[tokio::test]
    async fn invalid_settings_default_to_off() {
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        for raw in ["not json", r#"{"mode":"unknown"}"#] {
            app_metadata_service::upsert_value(
                &db.conn,
                KEY_AUTO_CONTINUE_ON_TURN_LIMIT_MODE,
                raw,
            )
            .await
            .unwrap();
            assert_eq!(
                load_settings(&db.conn).await.mode,
                TurnLimitContinuationMode::Off
            );
        }
    }

    #[tokio::test]
    async fn legacy_boolean_key_migrates_and_new_key_wins() {
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        app_metadata_service::upsert_value(&db.conn, KEY_AUTO_CONTINUE_ON_TURN_LIMIT, "false")
            .await
            .unwrap();
        assert_eq!(load_settings(&db.conn).await.mode, TurnLimitContinuationMode::Off);
        app_metadata_service::upsert_value(&db.conn, KEY_AUTO_CONTINUE_ON_TURN_LIMIT, "true")
            .await
            .unwrap();
        assert_eq!(load_settings(&db.conn).await.mode, TurnLimitContinuationMode::NewSession);

        app_metadata_service::upsert_value(
            &db.conn,
            KEY_AUTO_CONTINUE_ON_TURN_LIMIT_MODE,
            r#"{"mode":"compact"}"#,
        )
        .await
        .unwrap();
        assert_eq!(load_settings(&db.conn).await.mode, TurnLimitContinuationMode::Compact);
    }

    #[tokio::test]
    async fn stream_disconnect_settings_default_on_and_survive_a_turn_limit_save() {
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        let config = TurnLimitContinuationRuntimeConfig::new();
        apply_persisted_config(&db.conn, &config).await;
        assert_eq!(config.mode().await, TurnLimitContinuationMode::Off);
        assert!(config.stream_disconnect().await.enabled);
        assert_eq!(config.stream_disconnect().await.max_count, 3);

        let saved = set_stream_disconnect_settings_core(
            &db.conn,
            &config,
            &EventEmitter::Noop,
            StreamDisconnectContinuationSettings {
                enabled: false,
                max_count: 7,
            },
        )
        .await
        .unwrap();
        assert_eq!(saved.max_count, 7);
        assert_eq!(load_stream_disconnect_settings(&db.conn).await.max_count, 7);
        assert!(!config.stream_disconnect().await.enabled);

        set_settings_core(
            &db.conn,
            &config,
            &EventEmitter::Noop,
            TurnLimitContinuationSettings {
                mode: TurnLimitContinuationMode::Compact,
            },
        )
        .await
        .unwrap();
        assert_eq!(config.mode().await, TurnLimitContinuationMode::Compact);
        assert_eq!(
            config.stream_disconnect().await.max_count, 7,
            "saving the turn-limit form must not wipe stream-disconnect settings"
        );
    }

    #[tokio::test]
    async fn stream_disconnect_max_count_is_clamped() {
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        app_metadata_service::upsert_value(&db.conn, KEY_STREAM_DISCONNECT_MAX_COUNT, "99")
            .await
            .unwrap();
        assert_eq!(load_stream_disconnect_settings(&db.conn).await.max_count, 10);
        app_metadata_service::upsert_value(&db.conn, KEY_STREAM_DISCONNECT_MAX_COUNT, "0")
            .await
            .unwrap();
        assert_eq!(load_stream_disconnect_settings(&db.conn).await.max_count, 1);
    }

    #[tokio::test]
    async fn rate_limit_settings_default_on_and_survive_other_saves() {
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        let config = TurnLimitContinuationRuntimeConfig::new();
        apply_persisted_config(&db.conn, &config).await;
        assert!(config.rate_limit().await.enabled);
        assert_eq!(config.rate_limit().await.max_count, 10);

        let saved = set_rate_limit_settings_core(
            &db.conn,
            &config,
            &EventEmitter::Noop,
            RateLimitContinuationSettings {
                enabled: false,
                max_count: 25,
            },
        )
        .await
        .unwrap();
        assert_eq!(saved.max_count, 25);
        assert_eq!(load_rate_limit_settings(&db.conn).await.max_count, 25);
        assert!(!config.rate_limit().await.enabled);

        set_settings_core(
            &db.conn,
            &config,
            &EventEmitter::Noop,
            TurnLimitContinuationSettings {
                mode: TurnLimitContinuationMode::Compact,
            },
        )
        .await
        .unwrap();
        set_stream_disconnect_settings_core(
            &db.conn,
            &config,
            &EventEmitter::Noop,
            StreamDisconnectContinuationSettings::default(),
        )
        .await
        .unwrap();
        assert_eq!(
            config.rate_limit().await.max_count, 25,
            "saving another form must not wipe rate-limit settings"
        );
    }

    #[tokio::test]
    async fn rate_limit_max_count_is_clamped_to_1_and_50() {
        let db = crate::db::test_helpers::fresh_in_memory_db().await;
        app_metadata_service::upsert_value(&db.conn, KEY_RATE_LIMIT_MAX_COUNT, "99")
            .await
            .unwrap();
        assert_eq!(load_rate_limit_settings(&db.conn).await.max_count, 50);
        app_metadata_service::upsert_value(&db.conn, KEY_RATE_LIMIT_MAX_COUNT, "0")
            .await
            .unwrap();
        assert_eq!(load_rate_limit_settings(&db.conn).await.max_count, 1);
        let saved = set_rate_limit_settings_core(
            &db.conn,
            &TurnLimitContinuationRuntimeConfig::new(),
            &EventEmitter::Noop,
            RateLimitContinuationSettings {
                enabled: true,
                max_count: 99,
            },
        )
        .await
        .unwrap();
        assert_eq!(saved.max_count, 50);
    }
}
