//! Integration tests for Google sign-in (TASK-013; J-01 wave contract, plan #60). Tokens are
//! signed with throwaway test keys (tests/fixtures) and the keys are served as a JWKS by a local
//! server, through `GOOGLE_JWKS_URL`: nothing here calls Google. Needs `just db-up`.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use api::{
    config::Config,
    google::{GoogleError, GoogleKeys},
    state::AppState,
};
use axum::{
    Json, Router,
    body::Body,
    http::{Request, StatusCode, header},
    response::Response,
    routing::get,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use http_body_util::BodyExt;
use ring::{
    rand::SystemRandom,
    signature::{RSA_PKCS1_SHA256, RsaKeyPair, RsaPublicKeyComponents},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::OnceCell;
use tower::ServiceExt;
use uuid::Uuid;

const KEY_A: &[u8] = include_bytes!("fixtures/google-test-key-a.pk8");
const KEY_B: &[u8] = include_bytes!("fixtures/google-test-key-b.pk8");
const WEB_CLIENT: &str = "web-client.apps.googleusercontent.com";
const ANDROID_CLIENT: &str = "android-client.apps.googleusercontent.com";

struct TestKey {
    kid: &'static str,
    pair: RsaKeyPair,
}

impl TestKey {
    fn new(kid: &'static str, der: &[u8]) -> Self {
        Self {
            kid,
            pair: RsaKeyPair::from_pkcs8(der).unwrap(),
        }
    }

    fn jwk(&self) -> Value {
        let c: RsaPublicKeyComponents<Vec<u8>> = self.pair.public().into();
        json!({"kty": "RSA", "alg": "RS256", "use": "sig", "kid": self.kid,
               "n": URL_SAFE_NO_PAD.encode(&c.n), "e": URL_SAFE_NO_PAD.encode(&c.e)})
    }

    /// A signed JWT with these claims, naming `kid` in its header.
    fn sign_as(&self, kid: &str, claims: &Value) -> String {
        let header =
            URL_SAFE_NO_PAD.encode(json!({"alg": "RS256", "typ": "JWT", "kid": kid}).to_string());
        let payload = URL_SAFE_NO_PAD.encode(claims.to_string());
        let input = format!("{header}.{payload}");
        let mut sig = vec![0; self.pair.public().modulus_len()];
        self.pair
            .sign(
                &RSA_PKCS1_SHA256,
                &SystemRandom::new(),
                input.as_bytes(),
                &mut sig,
            )
            .unwrap();
        format!("{input}.{}", URL_SAFE_NO_PAD.encode(sig))
    }

    fn sign(&self, claims: &Value) -> String {
        self.sign_as(self.kid, claims)
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// Valid claims for a fresh Google account.
fn claims(sub: &str, email: &str) -> Value {
    json!({"iss": "https://accounts.google.com", "aud": WEB_CLIENT, "sub": sub, "email": email,
           "email_verified": true, "name": "Grace Hopper", "iat": now(), "exp": now() + 3600})
}

/// A local JWKS server; the keys it serves can change during a test. Returns its URL.
async fn jwks_server(keys: Arc<Mutex<Vec<Value>>>) -> String {
    let app = Router::new().route(
        "/certs",
        get(move || {
            let keys = keys.lock().unwrap().clone();
            async move { Json(json!({"keys": keys})) }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}/certs")
}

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

async fn setup_with(overrides: &[(&str, &str)]) -> (Router, PgPool) {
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

/// The app with both client IDs and a JWKS serving key A.
async fn setup(extra: &[(&str, &str)]) -> (Router, PgPool, TestKey) {
    let key = TestKey::new("key-a", KEY_A);
    let url = jwks_server(Arc::new(Mutex::new(vec![key.jwk()]))).await;
    let mut overrides = vec![
        ("GOOGLE_CLIENT_ID_WEB", WEB_CLIENT),
        ("GOOGLE_CLIENT_ID_ANDROID", ANDROID_CLIENT),
        ("GOOGLE_JWKS_URL", url.as_str()),
    ];
    overrides.extend_from_slice(extra);
    let (app, pg) = setup_with(&overrides).await;
    (app, pg, key)
}

async fn send(app: &Router, req: Request<Body>) -> Response {
    app.clone().oneshot(req).await.unwrap()
}

async fn json_body(res: Response) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

fn post_json(path: &str, body: Value) -> Request<Body> {
    Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

async fn google(app: &Router, id_token: &str, session: &str) -> Response {
    send(
        app,
        post_json(
            "/v1/auth/google",
            json!({"id_token": id_token, "session": session}),
        ),
    )
    .await
}

fn unique(label: &str) -> (String, String) {
    let id = Uuid::new_v4().simple().to_string();
    (format!("sub-{id}"), format!("{label}-{id}@example.test"))
}

async fn google_sub_of(pg: &PgPool, account_id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT google_sub FROM accounts WHERE id = $1")
        .bind(Uuid::parse_str(account_id).unwrap())
        .fetch_one(pg)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_new_google_account_gets_an_account_and_signing_in_again_reuses_it() {
    let (app, pg, key) = setup(&[]).await;
    let (sub, email) = unique("grace");

    let res = google(&app, &key.sign(&claims(&sub, &email)), "token").await;
    assert_eq!(res.status(), StatusCode::OK);
    let first = json_body(res).await;
    assert_eq!(first["account"]["email"], email.as_str());
    assert_eq!(first["account"]["display_name"], "Grace Hopper");
    let token = first["token"].as_str().unwrap();
    let id = first["account"]["id"].as_str().unwrap();
    assert_eq!(google_sub_of(&pg, id).await.as_deref(), Some(sub.as_str()));
    let hash: Option<String> =
        sqlx::query_scalar("SELECT password_hash FROM accounts WHERE id = $1")
            .bind(Uuid::parse_str(id).unwrap())
            .fetch_one(&pg)
            .await
            .unwrap();
    assert_eq!(hash, None, "a Google-only account has no password");

    // The session works.
    let me = send(
        &app,
        Request::get("/v1/me")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(me.status(), StatusCode::OK);

    // Again, with the Android client and a changed email: the same account (matched by `sub`).
    let mut again = claims(&sub, &format!("renamed-{email}"));
    again["aud"] = json!(ANDROID_CLIENT);
    let second = json_body(google(&app, &key.sign(&again), "token").await).await;
    assert_eq!(second["account"]["id"], first["account"]["id"]);
    assert_ne!(second["token"], first["token"]);
}

#[tokio::test]
async fn cookie_sessions_get_the_session_cookie() {
    let (app, _, key) = setup(&[]).await;
    let (sub, email) = unique("cookie");
    let res = google(&app, &key.sign(&claims(&sub, &email)), "cookie").await;
    assert_eq!(res.status(), StatusCode::OK);
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_string();
    assert!(cookie.starts_with("fs_session=") && cookie.contains("HttpOnly"));
    assert_eq!(json_body(res).await.get("token"), None);
}

#[tokio::test]
async fn bad_tokens_are_refused() {
    let (app, pg, key) = setup(&[]).await;
    let other = TestKey::new("key-a", KEY_B); // claims key A's id, but isn't key A
    let (sub, email) = unique("bad");
    let good = claims(&sub, &email);
    let with = |field: &str, value: Value| {
        let mut c = good.clone();
        c[field] = value;
        c
    };
    let mut tampered = key.sign(&good);
    let parts: Vec<&str> = tampered.split('.').collect();
    tampered = format!(
        "{}.{}.{}",
        parts[0],
        URL_SAFE_NO_PAD.encode(with("sub", json!("someone-else")).to_string()),
        parts[2]
    );

    let cases = [
        (
            "wrong audience",
            key.sign(&with("aud", json!("someone-elses-client"))),
        ),
        (
            "wrong issuer",
            key.sign(&with("iss", json!("https://evil.example"))),
        ),
        ("expired", key.sign(&with("exp", json!(now() - 3600)))),
        (
            "email not verified",
            key.sign(&with("email_verified", json!(false))),
        ),
        (
            "no email_verified",
            key.sign(&{
                let mut c = good.clone();
                c.as_object_mut().unwrap().remove("email_verified");
                c
            }),
        ),
        ("signed by another key", other.sign(&good)),
        ("unknown key id", key.sign_as("key-z", &good)),
        ("tampered claims", tampered),
        ("not a JWT", "not-a-token".to_string()),
    ];
    for (what, token) in cases {
        let res = google(&app, &token, "token").await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{what}");
        assert_eq!(
            json_body(res).await["error"]["code"],
            "invalid_google_token",
            "{what}"
        );
    }
    let created: i64 =
        sqlx::query_scalar("SELECT count(*) FROM accounts WHERE lower(email) = lower($1)")
            .bind(&email)
            .fetch_one(&pg)
            .await
            .unwrap();
    assert_eq!(created, 0, "no refused token made an account");
}

async fn password_account(app: &Router, email: &str) -> String {
    let res = send(
        app,
        post_json("/v1/auth/signup", json!({"email": email, "password": "correct horse battery", "display_name": "Ada", "session": "token"})),
    )
    .await;
    assert_eq!(res.status(), StatusCode::CREATED);
    json_body(res).await["account"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn a_matching_password_account_is_signed_in_to_and_linked() {
    let (app, pg, key) = setup(&[]).await;
    let (sub, email) = unique("ada");
    let id = password_account(&app, &email).await;

    // Different case in Google's email: still the same address.
    let res = google(
        &app,
        &key.sign(&claims(&sub, &email.to_uppercase())),
        "token",
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    let body = json_body(res).await;
    assert_eq!(body["account"]["id"], id.as_str());
    assert_eq!(
        body["account"]["display_name"], "Ada",
        "the account keeps its name"
    );
    assert_eq!(google_sub_of(&pg, &id).await.as_deref(), Some(sub.as_str()));

    // A different Google account with the same email can't take it over.
    let (other_sub, _) = unique("other");
    let res = google(&app, &key.sign(&claims(&other_sub, &email)), "token").await;
    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(json_body(res).await["error"]["code"], "account_exists");
    assert_eq!(google_sub_of(&pg, &id).await.as_deref(), Some(sub.as_str()));
}

#[tokio::test]
async fn without_linking_by_email_a_matching_account_answers_account_exists() {
    let (app, pg, key) = setup(&[("GOOGLE_LINK_BY_EMAIL", "false")]).await;
    let (sub, email) = unique("nolink");
    let id = password_account(&app, &email).await;
    let res = google(&app, &key.sign(&claims(&sub, &email)), "token").await;
    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(json_body(res).await["error"]["code"], "account_exists");
    assert_eq!(google_sub_of(&pg, &id).await, None, "nothing was linked");
}

#[tokio::test]
async fn without_client_ids_google_sign_in_is_disabled() {
    let (app, _) = setup_with(&[
        ("GOOGLE_CLIENT_ID_WEB", ""),
        ("GOOGLE_CLIENT_ID_ANDROID", ""),
    ])
    .await;
    let key = TestKey::new("key-a", KEY_A);
    let res = google(&app, &key.sign(&claims("s", "x@example.test")), "token").await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_eq!(json_body(res).await["error"]["code"], "google_disabled");
}

#[tokio::test]
async fn when_googles_keys_cant_be_fetched_it_answers_google_unavailable() {
    let (app, _) = setup_with(&[
        ("GOOGLE_CLIENT_ID_WEB", WEB_CLIENT),
        ("GOOGLE_JWKS_URL", "http://127.0.0.1:1/certs"),
        ("GOOGLE_JWKS_TIMEOUT_MS", "500"),
    ])
    .await;
    let key = TestKey::new("key-a", KEY_A);
    let res = google(&app, &key.sign(&claims("s", "x@example.test")), "token").await;
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(json_body(res).await["error"]["code"], "google_unavailable");
}

#[tokio::test]
async fn keys_are_cached_and_fetched_again_for_an_unknown_key_id() {
    let a = TestKey::new("key-a", KEY_A);
    let b = TestKey::new("key-b", KEY_B);
    let served = Arc::new(Mutex::new(vec![a.jwk()]));
    let url = jwks_server(served.clone()).await;
    let keys = GoogleKeys::new(url, Duration::from_secs(2)).with_min_refresh(Duration::ZERO);
    let (sub, email) = unique("rotate");
    let c = claims(&sub, &email);

    assert!(keys.verify(&a.sign(&c), &[WEB_CLIENT], now()).await.is_ok());
    // Google rotates: key B appears. A token signed with it makes the api fetch again.
    served.lock().unwrap().push(b.jwk());
    assert!(keys.verify(&b.sign(&c), &[WEB_CLIENT], now()).await.is_ok());
    // Key A is still cached after the server stops serving anything.
    served.lock().unwrap().clear();
    assert!(keys.verify(&a.sign(&c), &[WEB_CLIENT], now()).await.is_ok());

    // With the default interval, a token naming an unknown key right after a fetch is refused
    // without fetching again.
    let url = jwks_server(Arc::new(Mutex::new(vec![a.jwk()]))).await;
    let keys = GoogleKeys::new(url, Duration::from_secs(2));
    assert!(keys.verify(&a.sign(&c), &[WEB_CLIENT], now()).await.is_ok());
    assert_eq!(
        keys.verify(&b.sign(&c), &[WEB_CLIENT], now()).await,
        Err(GoogleError::Invalid("unknown key id"))
    );
}
