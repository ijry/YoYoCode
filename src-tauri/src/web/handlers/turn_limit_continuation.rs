//! HTTP mirror of `commands::turn_limit_continuation` settings endpoints.

use std::sync::Arc;

use axum::{extract::Extension, Json};
use serde::Deserialize;

use crate::app_error::AppCommandError;
use crate::app_state::AppState;
use crate::commands::turn_limit_continuation::{
    load_rate_limit_settings, load_settings, load_stream_disconnect_settings, set_rate_limit_settings_core,
    set_settings_core, set_stream_disconnect_settings_core, RateLimitContinuationSettings,
    StreamDisconnectContinuationSettings, TurnLimitContinuationSettings,
};

pub async fn get_turn_limit_continuation_settings(
    Extension(state): Extension<Arc<AppState>>,
) -> Result<Json<TurnLimitContinuationSettings>, AppCommandError> {
    Ok(Json(load_settings(&state.db.conn).await))
}

#[derive(Deserialize)]
pub struct SetTurnLimitContinuationSettingsParams {
    pub settings: TurnLimitContinuationSettings,
}

pub async fn set_turn_limit_continuation_settings(
    Extension(state): Extension<Arc<AppState>>,
    Json(params): Json<SetTurnLimitContinuationSettingsParams>,
) -> Result<Json<TurnLimitContinuationSettings>, AppCommandError> {
    let saved = set_settings_core(
        &state.db.conn,
        &state.turn_limit_continuation_config,
        &state.emitter,
        params.settings,
    )
    .await?;
    Ok(Json(saved))
}

pub async fn get_stream_disconnect_settings(
    Extension(state): Extension<Arc<AppState>>,
) -> Result<Json<StreamDisconnectContinuationSettings>, AppCommandError> {
    Ok(Json(load_stream_disconnect_settings(&state.db.conn).await))
}

#[derive(Deserialize)]
pub struct SetStreamDisconnectSettingsParams {
    pub settings: StreamDisconnectContinuationSettings,
}

pub async fn set_stream_disconnect_settings(
    Extension(state): Extension<Arc<AppState>>,
    Json(params): Json<SetStreamDisconnectSettingsParams>,
) -> Result<Json<StreamDisconnectContinuationSettings>, AppCommandError> {
    let saved = set_stream_disconnect_settings_core(
        &state.db.conn,
        &state.turn_limit_continuation_config,
        &state.emitter,
        params.settings,
    )
    .await?;
    Ok(Json(saved))
}

pub async fn get_rate_limit_settings(
    Extension(state): Extension<Arc<AppState>>,
) -> Result<Json<RateLimitContinuationSettings>, AppCommandError> {
    Ok(Json(load_rate_limit_settings(&state.db.conn).await))
}

#[derive(Deserialize)]
pub struct SetRateLimitSettingsParams {
    pub settings: RateLimitContinuationSettings,
}

pub async fn set_rate_limit_settings(
    Extension(state): Extension<Arc<AppState>>,
    Json(params): Json<SetRateLimitSettingsParams>,
) -> Result<Json<RateLimitContinuationSettings>, AppCommandError> {
    let saved = set_rate_limit_settings_core(
        &state.db.conn,
        &state.turn_limit_continuation_config,
        &state.emitter,
        params.settings,
    )
    .await?;
    Ok(Json(saved))
}