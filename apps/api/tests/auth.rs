//! Integration tests for accounts, sessions and `/v1/meta` (TASK-012; J-01 wave contract,
//! plan #60). They run the full router in-process against the local PostgreSQL
//! (`just db-up`) and apply the migrations first. Every test uses its own email addresses.

use api::{config::Config, state::AppState};
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tokio::sync::OnceCell;
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery";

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

/// The app and its database pool, with the migrations applied once per test run.
async fn setup(overrides: &[(&str, &str)]) -> (Router, PgPool) {
    static MIGRATED: OnceCell<()> = OnceCell::const_new();
    let c = config(overrides);
    let state = AppState::new(&c).unwrap();
    let pg = state.pg.clone();
    MIGRATED
        .get_or_init(|| async {
            sqlx::migrate!("./migrations")
                .run(&pg)
                .await
                .expect("migrations apply; is `just db-up` running?");
        })
        .await;
    (api::app_with(api::routes(), state, &c), pg)
}

fn unique_email(label: &str) -> String {
    format!("{label}-{}@example.test", uuid::Uuid::new_v4().simple())
}

async fn send(app: &Router, req: Request<Body>) -> Response {
    app.clone().oneshot(req).await.unwrap()
}

async fn json_body(res: Response) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    if bytes.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(&bytes).unwrap()
}

fn post_json(path: &str, body: Value) -> Request<Body> {
    Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn with_bearer(method: Method, path: &str, token: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap()
}

fn with_cookie(method: Method, path: &str, cookie: &str, csrf: Option<&str>) -> Request<Body> {
    let mut b = Request::builder()
        .method(method)
        .uri(path)
        .header(header::COOKIE, format!("theme=dark; {cookie}"));
    if let Some(v) = csrf {
        b = b.header("x-csrf", v);
    }
    b.body(Body::empty()).unwrap()
}

/// The `fs_session=<token>` pair from a response's `Set-Cookie`, and the whole header.
fn session_cookie(res: &Response) -> (String, String) {
    let header = res
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap().to_string())
        .find(|v| v.starts_with("fs_session="))
        .expect("an fs_session cookie");
    let pair = header.split(';').next().unwrap().to_string();
    (pair, header)
}

async fn signup(app: &Router, email: &str, session: &str) -> Response {
    send(
        app,
        post_json(
            "/v1/auth/signup",
            json!({"email": email, "password": PASSWORD, "display_name": "Ada", "session": session}),
        ),
    )
    .await
}

async fn signin(app: &Router, email: &str, password: &str, session: &str) -> Response {
    send(
        app,
        post_json(
            "/v1/auth/signin",
            json!({"email": email, "password": password, "session": session}),
        ),
    )
    .await
}

async fn signup_token(app: &Router, email: &str) -> (String, Value) {
    let res = signup(app, email, "token").await;
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = json_body(res).await;
    (
        body["token"].as_str().unwrap().to_string(),
        body["account"].clone(),
    )
}

#[tokio::test]
async fn token_sessions_sign_up_out_and_in_again() {
    let (app, _) = setup(&[]).await;
    let email = unique_email("token");

    let res = signup(&app, &email, "token").await;
    assert_eq!(res.status(), StatusCode::CREATED);
    assert!(
        res.headers().get(header::SET_COOKIE).is_none(),
        "no cookie for token sessions"
    );
    let body = json_body(res).await;
    let token = body["token"].as_str().unwrap().to_string();
    let account = body["account"].clone();
    assert_eq!(account["email"], email);
    assert_eq!(account["display_name"], "Ada");
    let id = uuid::Uuid::parse_str(account["id"].as_str().unwrap()).unwrap();
    assert_eq!(id.get_version_num(), 7, "account ids are UUIDv7");
    assert_eq!(
        account.as_object().unwrap().len(),
        3,
        "an account has exactly id, email and display_name"
    );

    let res = send(&app, with_bearer(Method::GET, "/v1/me", &token)).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(json_body(res).await, json!({"account": account}));

    // Bearer requests need no X-CSRF.
    let res = send(&app, with_bearer(Method::POST, "/v1/auth/signout", &token)).await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);

    let res = send(&app, with_bearer(Method::GET, "/v1/me", &token)).await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(json_body(res).await["error"]["code"], "unauthenticated");

    let res = signin(&app, &email, PASSWORD, "token").await;
    assert_eq!(res.status(), StatusCode::OK);
    let body = json_body(res).await;
    assert_eq!(body["account"], account);
    let again = body["token"].as_str().unwrap();
    assert_ne!(again, token);
    let res = send(&app, with_bearer(Method::GET, "/v1/me", again)).await;
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn cookie_sessions_sign_up_out_and_in_again() {
    let (app, _) = setup(&[]).await;
    let email = unique_email("cookie");

    let res = signup(&app, &email, "cookie").await;
    assert_eq!(res.status(), StatusCode::CREATED);
    let (cookie, header) = session_cookie(&res);
    assert!(header.contains("HttpOnly"), "{header}");
    assert!(header.contains("SameSite=Lax"), "{header}");
    assert!(header.contains("Path=/"), "{header}");
    assert!(header.contains("Max-Age=2592000"), "30 days: {header}");
    assert!(
        !header.contains("Secure"),
        "local default is not Secure: {header}"
    );
    let body = json_body(res).await;
    assert!(
        body.get("token").is_none(),
        "no token in the body for cookie sessions"
    );
    assert_eq!(body["account"]["email"], email);

    // A GET with the cookie needs no X-CSRF.
    let res = send(&app, with_cookie(Method::GET, "/v1/me", &cookie, None)).await;
    assert_eq!(res.status(), StatusCode::OK);
    // The cookie is sent again with a fresh Max-Age (sliding expiry).
    let (renewed, _) = session_cookie(&res);
    assert_eq!(renewed, cookie);
    assert_eq!(json_body(res).await["account"], body["account"]);

    let res = send(
        &app,
        with_cookie(Method::POST, "/v1/auth/signout", &cookie, Some("1")),
    )
    .await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let (cleared, header) = session_cookie(&res);
    assert_eq!(cleared, "fs_session=");
    assert!(header.contains("Max-Age=0"), "{header}");

    let res = send(&app, with_cookie(Method::GET, "/v1/me", &cookie, None)).await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert!(res.headers().get(header::SET_COOKIE).is_none());

    let res = signin(&app, &email.to_uppercase(), PASSWORD, "cookie").await;
    assert_eq!(
        res.status(),
        StatusCode::OK,
        "emails match regardless of case"
    );
    let (cookie, _) = session_cookie(&res);
    let res = send(&app, with_cookie(Method::GET, "/v1/me", &cookie, None)).await;
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn secure_cookie_when_configured() {
    let (app, _) = setup(&[("API_COOKIE_SECURE", "true"), ("SESSION_TTL_DAYS", "2")]).await;
    let res = signup(&app, &unique_email("secure"), "cookie").await;
    let (_, header) = session_cookie(&res);
    assert!(header.ends_with("; Secure"), "{header}");
    assert!(header.contains("Max-Age=172800"), "{header}");
}

#[tokio::test]
async fn signing_out_ends_only_the_current_session() {
    let (app, _) = setup(&[]).await;
    let email = unique_email("two");
    let (first, _) = signup_token(&app, &email).await;
    let res = signin(&app, &email, PASSWORD, "cookie").await;
    let (cookie, _) = session_cookie(&res);
    let res = signin(&app, &email, PASSWORD, "token").await;
    let second = json_body(res).await["token"].as_str().unwrap().to_string();

    let res = send(&app, with_bearer(Method::POST, "/v1/auth/signout", &first)).await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);

    let res = send(&app, with_bearer(Method::GET, "/v1/me", &first)).await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    let res = send(&app, with_bearer(Method::GET, "/v1/me", &second)).await;
    assert_eq!(res.status(), StatusCode::OK);
    let res = send(&app, with_cookie(Method::GET, "/v1/me", &cookie, None)).await;
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn cookie_posts_need_the_csrf_header() {
    let (app, _) = setup(&[]).await;
    let res = signup(&app, &unique_email("csrf"), "cookie").await;
    let (cookie, _) = session_cookie(&res);

    for csrf in [None, Some("0"), Some("true")] {
        let res = send(
            &app,
            with_cookie(Method::POST, "/v1/auth/signout", &cookie, csrf),
        )
        .await;
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "X-CSRF: {csrf:?}");
        assert!(res.headers().get(header::SET_COOKIE).is_none());
        let body = json_body(res).await;
        assert_eq!(body["error"]["code"], "csrf_required");
    }

    // The refused requests didn't end the session.
    let res = send(&app, with_cookie(Method::GET, "/v1/me", &cookie, None)).await;
    assert_eq!(res.status(), StatusCode::OK);
    let res = send(
        &app,
        with_cookie(Method::POST, "/v1/auth/signout", &cookie, Some("1")),
    )
    .await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn wrong_password_and_unknown_email_get_the_same_answer() {
    let (app, _) = setup(&[]).await;
    let email = unique_email("creds");
    signup_token(&app, &email).await;

    let mut bodies = Vec::new();
    for (email, password) in [
        (email.as_str(), "wrong password!"),
        ("nobody-at-all@example.test", PASSWORD),
    ] {
        let mut req = post_json(
            "/v1/auth/signin",
            json!({"email": email, "password": password, "session": "token"}),
        );
        req.headers_mut()
            .insert("x-request-id", "same-id".parse().unwrap());
        let res = send(&app, req).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        assert!(res.headers().get(header::SET_COOKIE).is_none());
        bodies.push(json_body(res).await);
    }
    assert_eq!(bodies[0], bodies[1]);
    assert_eq!(bodies[0]["error"]["code"], "invalid_credentials");
}

#[tokio::test]
async fn stores_only_argon2id_password_hashes_and_sha256_token_hashes() {
    let (app, pg) = setup(&[]).await;
    let email = unique_email("hashes");
    let (token, account) = signup_token(&app, &email).await;
    let id = uuid::Uuid::parse_str(account["id"].as_str().unwrap()).unwrap();

    let (stored_email, hash): (String, Option<String>) =
        sqlx::query_as("SELECT email, password_hash FROM accounts WHERE id = $1")
            .bind(id)
            .fetch_one(&pg)
            .await
            .unwrap();
    assert_eq!(stored_email, email);
    let hash = hash.unwrap();
    assert!(
        hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
        "not an argon2id hash with OWASP parameters: {hash}"
    );
    assert!(!hash.contains(PASSWORD));

    let rows: Vec<(Vec<u8>, String)> =
        sqlx::query_as("SELECT token_hash, client_kind FROM sessions WHERE account_id = $1")
            .bind(id)
            .fetch_all(&pg)
            .await
            .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, Sha256::digest(token.as_bytes()).to_vec());
    assert_eq!(rows[0].1, "token");
    // Nothing in the sessions table holds the token itself.
    let plain: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sessions WHERE encode(token_hash, 'hex') = $1 OR token_hash = convert_to($1, 'UTF8')",
    )
    .bind(&token)
    .fetch_one(&pg)
    .await
    .unwrap();
    assert_eq!(plain, 0);
}

#[tokio::test]
async fn expired_sessions_are_refused_and_use_slides_the_expiry() {
    let (app, pg) = setup(&[]).await;
    let (token, _) = signup_token(&app, &unique_email("expiry")).await;
    let hash = Sha256::digest(token.as_bytes()).to_vec();

    // Close to expiring: a use pushes the expiry back out to 30 days.
    sqlx::query("UPDATE sessions SET expires_at = now() + interval '1 hour' WHERE token_hash = $1")
        .bind(&hash)
        .execute(&pg)
        .await
        .unwrap();
    let res = send(&app, with_bearer(Method::GET, "/v1/me", &token)).await;
    assert_eq!(res.status(), StatusCode::OK);
    let days_left: f64 = sqlx::query_scalar(
        "SELECT (extract(epoch FROM expires_at - now()) / 86400)::float8 FROM sessions WHERE token_hash = $1",
    )
    .bind(&hash)
    .fetch_one(&pg)
    .await
    .unwrap();
    assert!((29.9..=30.0).contains(&days_left), "{days_left} days left");

    sqlx::query(
        "UPDATE sessions SET expires_at = now() - interval '1 second' WHERE token_hash = $1",
    )
    .bind(&hash)
    .execute(&pg)
    .await
    .unwrap();
    let res = send(&app, with_bearer(Method::GET, "/v1/me", &token)).await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(json_body(res).await["error"]["code"], "unauthenticated");
}

#[tokio::test]
async fn me_without_a_valid_session_is_unauthenticated() {
    let (app, _) = setup(&[]).await;
    let cases = [
        Request::get("/v1/me").body(Body::empty()).unwrap(),
        with_bearer(Method::GET, "/v1/me", "not-a-token"),
        Request::get("/v1/me")
            .header(header::AUTHORIZATION, "Basic YTpi")
            .body(Body::empty())
            .unwrap(),
        with_cookie(Method::GET, "/v1/me", "fs_session=not-a-token", None),
        Request::post("/v1/auth/signout")
            .body(Body::empty())
            .unwrap(),
    ];
    for req in cases {
        let desc = format!("{} {:?}", req.method(), req.headers());
        let res = send(&app, req).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{desc}");
        assert_eq!(json_body(res).await["error"]["code"], "unauthenticated");
    }
}

#[tokio::test]
async fn an_email_can_have_only_one_account() {
    let (app, _) = setup(&[]).await;
    let email = unique_email("taken");
    signup_token(&app, &email).await;
    let res = signup(&app, &format!("  {}  ", email.to_uppercase()), "token").await;
    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(json_body(res).await["error"]["code"], "email_taken");
}

#[tokio::test]
async fn signup_validates_its_fields() {
    let (app, _) = setup(&[("PASSWORD_MIN_LENGTH", "12")]).await;

    let res = send(
        &app,
        post_json(
            "/v1/auth/signup",
            json!({"email": "not-an-email", "password": "elevenchars", "display_name": "  ", "session": "token"}),
        ),
    )
    .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = json_body(res).await;
    assert_eq!(body["error"]["code"], "validation_failed");
    let fields = body["error"]["fields"].as_object().unwrap();
    assert_eq!(fields["password"], "Use at least 12 characters.");
    assert!(fields.contains_key("email"));
    assert!(fields.contains_key("display_name"));

    let res = send(
        &app,
        post_json(
            "/v1/auth/signup",
            json!({"email": unique_email("v"), "password": PASSWORD, "display_name": "Ada", "session": "carrier pigeon"}),
        ),
    )
    .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = json_body(res).await;
    assert_eq!(body["error"]["fields"]["session"], "Invalid value.");

    let res = send(
        &app,
        post_json(
            "/v1/auth/signup",
            json!({"password": PASSWORD, "display_name": "Ada", "session": "token"}),
        ),
    )
    .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        json_body(res).await["error"]["fields"]["email"],
        "Required."
    );

    let res = send(
        &app,
        Request::post("/v1/auth/signup")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{not json"))
            .unwrap(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = json_body(res).await;
    assert_eq!(body["error"]["code"], "validation_failed");
    assert!(body["error"].get("fields").is_none());

    let res = send(
        &app,
        Request::post("/v1/auth/signin")
            .body(Body::from(r#"{"email":"a@b.co"}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(
        res.status(),
        StatusCode::UNPROCESSABLE_ENTITY,
        "no JSON content type"
    );

    let res = signin(&app, "", "", "token").await;
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let fields = json_body(res).await["error"]["fields"].clone();
    assert_eq!(fields["email"], "Required.");
    assert_eq!(fields["password"], "Required.");
}

#[tokio::test]
async fn meta_is_public_and_reports_the_configured_values() {
    let (app, _) = setup(&[]).await;
    let res = send(&app, Request::get("/v1/meta").body(Body::empty()).unwrap()).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        json_body(res).await,
        json!({
            "api_version": env!("CARGO_PKG_VERSION"),
            "min_app_version": "0.0.0",
            "google_client_ids": {"web": null, "android": null},
        })
    );

    let (app, _) = setup(&[
        ("MIN_APP_VERSION", "1.2.3"),
        ("GOOGLE_CLIENT_ID_WEB", "web.apps.googleusercontent.com"),
        (
            "GOOGLE_CLIENT_ID_ANDROID",
            "android.apps.googleusercontent.com",
        ),
    ])
    .await;
    let res = send(&app, Request::get("/v1/meta").body(Body::empty()).unwrap()).await;
    let body = json_body(res).await;
    assert_eq!(body["min_app_version"], "1.2.3");
    assert_eq!(
        body["google_client_ids"]["web"],
        "web.apps.googleusercontent.com"
    );
    assert_eq!(
        body["google_client_ids"]["android"],
        "android.apps.googleusercontent.com"
    );
}

#[tokio::test]
async fn cors_allows_credentials_and_the_session_headers() {
    let (app, _) = setup(&[]).await;
    let req = Request::options("/v1/auth/signout")
        .header(header::ORIGIN, "http://127.0.0.1:15177")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .header(
            header::ACCESS_CONTROL_REQUEST_HEADERS,
            "x-csrf,authorization,content-type",
        )
        .body(Body::empty())
        .unwrap();
    let res = send(&app, req).await;
    let h = res.headers();
    assert_eq!(
        h[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://127.0.0.1:15177"
    );
    assert_eq!(h[header::ACCESS_CONTROL_ALLOW_CREDENTIALS], "true");
    let allowed = h[header::ACCESS_CONTROL_ALLOW_HEADERS]
        .to_str()
        .unwrap()
        .to_ascii_lowercase();
    for name in ["x-csrf", "authorization", "content-type"] {
        assert!(allowed.contains(name), "{name} not in {allowed}");
    }

    // Actual responses to an allowed origin also allow credentials.
    let req = Request::get("/v1/meta")
        .header(header::ORIGIN, "http://127.0.0.1:15177")
        .body(Body::empty())
        .unwrap();
    let res = send(&app, req).await;
    assert_eq!(
        res.headers()[header::ACCESS_CONTROL_ALLOW_CREDENTIALS],
        "true"
    );

    // Other origins get no CORS headers.
    let req = Request::get("/v1/meta")
        .header(header::ORIGIN, "http://evil.test")
        .body(Body::empty())
        .unwrap();
    let res = send(&app, req).await;
    assert!(
        res.headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
}

#[test]
fn openapi_documents_the_auth_and_meta_operations() {
    use utoipa::OpenApi;
    let spec = serde_json::to_value(api::ApiDoc::openapi()).unwrap();
    for (path, method) in [
        ("/v1/auth/signup", "post"),
        ("/v1/auth/signin", "post"),
        ("/v1/auth/signout", "post"),
        ("/v1/me", "get"),
        ("/v1/meta", "get"),
    ] {
        assert!(spec["paths"][path][method].is_object(), "{method} {path}");
    }
    let schemes = &spec["components"]["securitySchemes"];
    assert!(schemes["session_cookie"].is_object());
    assert!(schemes["bearer"].is_object());
}
