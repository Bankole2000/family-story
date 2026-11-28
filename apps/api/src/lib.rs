//! Family Story api (ADR-006): axum and tokio, PostgreSQL through sqlx (ADR-007) and
//! Neo4j over Bolt (ADR-004).

pub mod config;
pub mod error;
pub mod health;
pub mod request_id;
pub mod state;

use axum::{
    Router,
    http::{HeaderName, HeaderValue, Method, header},
    middleware,
    routing::get,
};
use tower_http::{catch_panic::CatchPanicLayer, cors::CorsLayer};
use utoipa::OpenApi;

use crate::{config::Config, state::AppState};

/// The OpenAPI description, written to `packages/api-contract/openapi.json` by the
/// `openapi` binary.
#[derive(OpenApi)]
#[openapi(
    info(title = "Family Story api", description = "The api for the Family Story web and app clients."),
    paths(health::health),
    components(schemas(health::HealthResponse, health::HealthStatus, health::CheckStatus, error::ErrorBody, error::ErrorDetail)),
    tags((name = "health", description = "Whether the api and its databases are working"))
)]
pub struct ApiDoc;

/// The api's routes, without middleware.
pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(health::health))
}

/// The full application: `routes()` with the standard middleware.
pub fn app(state: AppState, config: &Config) -> Router {
    app_with(routes(), state, config)
}

/// Wraps any routes in the standard middleware. Tests use it to add routes.
pub fn app_with(routes: Router<AppState>, state: AppState, config: &Config) -> Router {
    routes
        .fallback(error::not_found)
        .with_state(state)
        // Innermost first: panics become the standard 500 body while the request id is
        // still in scope; CORS answers preflights; the request id wraps everything.
        .layer(CatchPanicLayer::custom(error::panic_response))
        .layer(cors(config))
        .layer(middleware::from_fn(request_id::middleware))
}

fn cors(config: &Config) -> CorsLayer {
    let origins: Vec<HeaderValue> = config
        .cors_origins
        .iter()
        .filter_map(|o| match HeaderValue::from_str(o) {
            Ok(v) => Some(v),
            Err(_) => {
                tracing::warn!(origin = %o, "ignoring an API_CORS_ORIGINS entry that isn't a valid header value");
                None
            }
        })
        .collect();
    let request_id = HeaderName::from_static("x-request-id");
    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
            request_id.clone(),
        ])
        .expose_headers([request_id])
}
