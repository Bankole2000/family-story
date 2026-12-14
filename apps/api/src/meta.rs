//! `GET /v1/meta` (J-01 wave contract, plan #60): public values clients read at start-up,
//! including the app's minimum-version check.

use axum::{Json, extract::State};
use serde::Serialize;
use utoipa::ToSchema;

use crate::state::AppState;

#[derive(Debug, Serialize, ToSchema)]
pub struct MetaResponse {
    /// The api's version.
    #[schema(example = "0.1.0")]
    pub api_version: String,
    /// The oldest app version the api supports (`MIN_APP_VERSION`); older apps ask the
    /// user to update.
    #[schema(example = "0.0.0")]
    pub min_app_version: String,
    pub google_client_ids: GoogleClientIds,
}

/// Google OAuth client IDs for Google sign-in; `null` while not configured.
#[derive(Debug, Serialize, ToSchema)]
pub struct GoogleClientIds {
    /// `GOOGLE_CLIENT_ID_WEB`.
    #[schema(required = true)]
    pub web: Option<String>,
    /// `GOOGLE_CLIENT_ID_ANDROID`.
    #[schema(required = true)]
    pub android: Option<String>,
}

/// Public settings clients need before signing in. No authentication.
#[utoipa::path(
    get,
    path = "/v1/meta",
    tag = "meta",
    responses((status = 200, description = "The api's public settings", body = MetaResponse))
)]
pub async fn meta(State(state): State<AppState>) -> Json<MetaResponse> {
    let c = &state.config;
    Json(MetaResponse {
        api_version: env!("CARGO_PKG_VERSION").to_string(),
        min_app_version: c.min_app_version.clone(),
        google_client_ids: GoogleClientIds {
            web: c.google_client_id_web.clone(),
            android: c.google_client_id_android.clone(),
        },
    })
}
