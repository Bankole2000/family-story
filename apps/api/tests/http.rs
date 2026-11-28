//! Integration tests for the M0 wave contract: `/health`, request ids, the error body and
//! CORS. They run the full router in-process. The `/health` tests need the local databases
//! (`just db-up`); a database that is "down" is simulated with an unreachable port.

use api::{config::Config, state::AppState};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
    response::Response,
    routing::get,
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

/// An address nothing listens on, standing in for a database that is down.
const DOWN_PG: &str = "postgres://postgres@127.0.0.1:1/family_story";
const DOWN_NEO4J: &str = "bolt://127.0.0.1:1";

fn config(overrides: &[(&str, &str)]) -> Config {
    let overrides: Vec<(String, String)> = overrides
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    Config::from_lookup(|name| {
        overrides
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .or_else(|| std::env::var(name).ok())
    })
    .unwrap()
}

fn app_from(config: &Config, routes: Router<AppState>) -> Router {
    let state = AppState::new(config).unwrap();
    api::app_with(routes, state, config)
}

fn app(overrides: &[(&str, &str)]) -> Router {
    let c = config(overrides);
    app_from(&c, api::routes())
}

async fn send(app: Router, req: Request<Body>) -> Response {
    app.oneshot(req).await.unwrap()
}

fn get_req(path: &str) -> Request<Body> {
    Request::get(path).body(Body::empty()).unwrap()
}

async fn json(res: Response) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn health_is_ok_when_both_databases_answer() {
    let res = send(app(&[]), get_req("/health")).await;
    assert_eq!(res.status(), StatusCode::OK, "is `just db-up` running?");
    let body = json(res).await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["checks"]["postgres"], "ok");
    assert_eq!(body["checks"]["neo4j"], "ok");
}

#[tokio::test]
async fn health_is_degraded_when_neo4j_is_down_and_the_api_keeps_serving() {
    let app = app(&[("NEO4J_URI", DOWN_NEO4J)]);
    let res = send(app.clone(), get_req("/health")).await;
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = json(res).await;
    assert_eq!(body["status"], "degraded");
    assert_eq!(body["checks"]["neo4j"], "error");
    assert_eq!(body["checks"]["postgres"], "ok", "is `just db-up` running?");

    // The same app still answers the next request.
    let again = send(app, get_req("/health")).await;
    assert_eq!(again.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn health_is_degraded_when_postgres_is_down() {
    let res = send(app(&[("DATABASE_URL", DOWN_PG)]), get_req("/health")).await;
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = json(res).await;
    assert_eq!(body["checks"]["postgres"], "error");
    assert_eq!(body["checks"]["neo4j"], "ok", "is `just db-up` running?");
}

#[tokio::test]
async fn request_id_is_echoed_or_generated() {
    let down = [("DATABASE_URL", DOWN_PG), ("NEO4J_URI", DOWN_NEO4J)];
    let req = Request::get("/nope")
        .header("x-request-id", "abc")
        .body(Body::empty())
        .unwrap();
    let res = send(app(&down), req).await;
    assert_eq!(res.headers()["x-request-id"], "abc");

    let res = send(app(&down), get_req("/nope")).await;
    let id = res.headers()["x-request-id"].to_str().unwrap().to_string();
    assert!(
        uuid::Uuid::parse_str(&id).is_ok(),
        "expected a UUID, got {id}"
    );

    // An unusable id (spaces) is replaced rather than echoed.
    let req = Request::get("/nope")
        .header("x-request-id", "a b")
        .body(Body::empty())
        .unwrap();
    let res = send(app(&down), req).await;
    assert!(uuid::Uuid::parse_str(res.headers()["x-request-id"].to_str().unwrap()).is_ok());
}

#[tokio::test]
async fn unknown_path_returns_the_standard_error_body() {
    let req = Request::get("/no/such/path")
        .header("x-request-id", "req-404")
        .body(Body::empty())
        .unwrap();
    let res = send(
        app(&[("DATABASE_URL", DOWN_PG), ("NEO4J_URI", DOWN_NEO4J)]),
        req,
    )
    .await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "application/json");
    let body = json(res).await;
    assert_eq!(body["error"]["code"], "not_found");
    assert_eq!(body["error"]["request_id"], "req-404");
    assert!(
        body["error"]["message"]
            .as_str()
            .is_some_and(|m| !m.is_empty())
    );
}

#[tokio::test]
async fn a_panic_returns_the_standard_500_body() {
    let c = config(&[("DATABASE_URL", DOWN_PG), ("NEO4J_URI", DOWN_NEO4J)]);
    let routes = api::routes().route("/boom", get(|| async { panic!("test panic") }));
    let req = Request::get("/boom")
        .header("x-request-id", "req-500")
        .body(Body::empty())
        .unwrap();
    let res = send(app_from(&c, routes), req).await;
    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(res.headers()["x-request-id"], "req-500");
    let body = json(res).await;
    assert_eq!(body["error"]["code"], "internal_error");
    assert_eq!(body["error"]["request_id"], "req-500");
    assert!(
        !body.to_string().contains("test panic"),
        "panic details must not reach users"
    );
}

fn preflight(origin: &str) -> Request<Body> {
    Request::options("/health")
        .header(header::ORIGIN, origin)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
        .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "x-request-id")
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn cors_allows_configured_origins_only() {
    let down = [("DATABASE_URL", DOWN_PG), ("NEO4J_URI", DOWN_NEO4J)];
    let res = send(app(&down), preflight("http://127.0.0.1:15177")).await;
    assert_eq!(
        res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://127.0.0.1:15177"
    );

    for origin in [
        "http://127.0.0.1:11424",
        "tauri://localhost",
        "http://tauri.localhost",
    ] {
        let res = send(app(&down), preflight(origin)).await;
        assert_eq!(res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], origin);
    }

    let res = send(app(&down), preflight("http://evil.test")).await;
    assert!(
        res.headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );

    // The list comes from API_CORS_ORIGINS.
    let custom = [down[0], down[1], ("API_CORS_ORIGINS", "http://only.test")];
    let res = send(app(&custom), preflight("http://127.0.0.1:15177")).await;
    assert!(
        res.headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
    let res = send(app(&custom), preflight("http://only.test")).await;
    assert_eq!(
        res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://only.test"
    );
}

#[test]
fn openapi_documents_health() {
    use utoipa::OpenApi;
    let spec = serde_json::to_value(api::ApiDoc::openapi()).unwrap();
    assert!(spec["paths"]["/health"]["get"].is_object());
    assert!(spec["components"]["schemas"]["HealthResponse"].is_object());
    assert!(spec["components"]["schemas"]["ErrorBody"].is_object());
}
