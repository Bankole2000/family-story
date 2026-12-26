//! Family Story api (ADR-006): axum and tokio, PostgreSQL through sqlx (ADR-007) and
//! Neo4j over Bolt (ADR-004).

pub mod accounts;
pub mod auth;
pub mod config;
pub mod error;
pub mod google;
pub mod graph;
pub mod health;
pub mod json;
pub mod meta;
pub mod password;
pub mod permissions;
pub mod request_id;
pub mod state;
pub mod trees;

use axum::{
    Router,
    http::{HeaderName, HeaderValue, Method, header},
    middleware,
    routing::{get, post},
};
use tower_http::{catch_panic::CatchPanicLayer, cors::CorsLayer};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use crate::{config::Config, state::AppState};

/// The OpenAPI description, written to `packages/api-contract/openapi.json` by the
/// `openapi` binary.
#[derive(OpenApi)]
#[openapi(
    info(title = "Family Story api", description = "The api for the Family Story web and app clients."),
    paths(
        health::health,
        accounts::signup,
        accounts::signin,
        accounts::signout,
        google::google_signin,
        accounts::me,
        meta::meta,
        trees::create_tree,
        trees::list_trees,
        trees::get_tree,
    ),
    components(schemas(
        health::HealthResponse,
        health::HealthStatus,
        health::CheckStatus,
        error::ErrorBody,
        error::ErrorDetail,
        auth::Account,
        auth::SessionKind,
        accounts::SignupRequest,
        accounts::SigninRequest,
        google::GoogleSigninRequest,
        accounts::AuthResponse,
        accounts::MeResponse,
        meta::MetaResponse,
        meta::GoogleClientIds,
        permissions::Role,
        trees::CreateTreeRequest,
        trees::Visibility,
        trees::Tree,
        trees::TreeList,
    )),
    modifiers(&SessionSecurity),
    tags(
        (name = "health", description = "Whether the api and its databases are working"),
        (name = "auth", description = "Accounts and sessions. Cookie sessions send `X-CSRF: 1` on unsafe requests"),
        (name = "meta", description = "Public settings clients read before signing in"),
        (name = "trees", description = "Family trees and the caller's role in each. Non-members get 404 for a tree and anything in it"),
    )
)]
pub struct ApiDoc;

/// The two ways a client holds a session: the `fs_session` cookie or a bearer token.
struct SessionSecurity;

impl Modify for SessionSecurity {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "session_cookie",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new(auth::COOKIE_NAME))),
        );
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
        );
    }
}

/// The api's routes, without middleware.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health))
        .nest("/v1", v1())
}

/// Everything under `/v1` (owner, 2026-11-29: additive changes only).
fn v1() -> Router<AppState> {
    Router::new()
        .route("/auth/signup", post(accounts::signup))
        .route("/auth/signin", post(accounts::signin))
        .route("/auth/signout", post(accounts::signout))
        .route("/auth/google", post(google::google_signin))
        .route("/me", get(accounts::me))
        .route("/meta", get(meta::meta))
        .route("/trees", post(trees::create_tree).get(trees::list_trees))
        .route("/trees/{tree_id}", get(trees::get_tree))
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
        // Innermost first: cookie sessions are renewed on the way out; panics become the
        // standard 500 body while the request id is still in scope; CORS answers preflights;
        // the request id wraps everything.
        .layer(middleware::from_fn(auth::refresh_cookie))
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
        // The web client sends the session cookie cross-origin to the api.
        .allow_credentials(true)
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
            HeaderName::from_static(auth::CSRF_HEADER),
            request_id.clone(),
        ])
        .expose_headers([request_id])
}
