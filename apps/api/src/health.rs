//! `GET /health` (M0 wave contract): 200 when PostgreSQL and Neo4j answer, otherwise 503
//! with the same shape, `"status":"degraded"` and `"error"` for each failing check.

use std::{collections::BTreeMap, time::Duration};

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use utoipa::ToSchema;

use crate::state::AppState;

/// How long each database check may take before it counts as failed.
pub const CHECK_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    /// `ok` when every check passes, otherwise `degraded`.
    #[schema(example = "ok")]
    pub status: HealthStatus,
    /// The api's version.
    #[schema(example = "0.1.0")]
    pub version: String,
    /// Each dependency and its state.
    pub checks: BTreeMap<String, CheckStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Ok,
    Degraded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Ok,
    Error,
}

/// Reports whether the api and its databases are working.
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Every dependency answers", body = HealthResponse),
        (status = 503, description = "At least one dependency doesn't answer", body = HealthResponse),
    )
)]
pub async fn health(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let (pg, neo) = tokio::join!(check_postgres(&state), check_neo4j(&state));
    let checks = BTreeMap::from([("postgres".to_string(), pg), ("neo4j".to_string(), neo)]);
    let healthy = checks.values().all(|c| *c == CheckStatus::Ok);
    let body = HealthResponse {
        status: if healthy {
            HealthStatus::Ok
        } else {
            HealthStatus::Degraded
        },
        version: env!("CARGO_PKG_VERSION").to_string(),
        checks,
    };
    let code = if healthy {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (code, Json(body))
}

async fn check_postgres(state: &AppState) -> CheckStatus {
    let query = sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(&state.pg);
    match tokio::time::timeout(CHECK_TIMEOUT, query).await {
        Ok(Ok(1)) => CheckStatus::Ok,
        Ok(Ok(other)) => {
            tracing::warn!(
                value = other,
                "postgres health check returned an unexpected value"
            );
            CheckStatus::Error
        }
        Ok(Err(e)) => {
            tracing::warn!(error = %e, "postgres health check failed");
            CheckStatus::Error
        }
        Err(_) => {
            tracing::warn!("postgres health check timed out");
            CheckStatus::Error
        }
    }
}

async fn check_neo4j(state: &AppState) -> CheckStatus {
    match tokio::time::timeout(CHECK_TIMEOUT, state.neo4j.ping()).await {
        Ok(Ok(())) => CheckStatus::Ok,
        Ok(Err(e)) => {
            tracing::warn!(error = %e, "neo4j health check failed");
            CheckStatus::Error
        }
        Err(_) => {
            tracing::warn!("neo4j health check timed out");
            state.neo4j.reset().await;
            CheckStatus::Error
        }
    }
}
