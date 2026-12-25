//! Sessions and the `Auth` extractor (J-01 wave contract, plan #60, Sessions).
//!
//! A session is a random token the client holds: in the `fs_session` cookie (web) or sent as
//! `Authorization: Bearer` (app). The database keeps only its SHA-256 hash. Sessions expire
//! `SESSION_TTL_DAYS` after they were last used (sliding expiry). Cookie-authenticated unsafe
//! requests must carry `X-CSRF: 1`.

use std::sync::{Arc, Mutex};

use axum::{
    extract::{FromRequestParts, Request},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header, request::Parts},
    middleware::Next,
    response::Response,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{Executor, Postgres};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{config::Config, error::ApiError, state::AppState};

/// The web session cookie.
pub const COOKIE_NAME: &str = "fs_session";
/// The header cookie-authenticated unsafe requests must carry, with the value `1`.
pub const CSRF_HEADER: &str = "x-csrf";

/// How the client holds its session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum SessionKind {
    /// The `fs_session` cookie (httpOnly, SameSite=Lax): web.
    Cookie,
    /// A token returned in the body and sent as `Authorization: Bearer`: app.
    Token,
}

impl SessionKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Cookie => "cookie",
            Self::Token => "token",
        }
    }
}

/// An account as clients see it.
#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
pub struct Account {
    /// UUIDv7.
    #[schema(value_type = String, example = "01939d6e-7f3a-7c2b-9d4e-5f6a7b8c9d0e")]
    pub id: Uuid,
    #[schema(example = "ada@example.com")]
    pub email: String,
    #[schema(example = "Ada")]
    pub display_name: String,
}

/// A new session token: 32 random bytes, hex-encoded.
pub fn new_token() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    Ok(hex(&bytes))
}

/// The SHA-256 of a token, as stored in `sessions.token_hash`.
pub fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// Lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Starts a session for `account_id` and returns its token.
pub async fn create_session<'e>(
    db: impl Executor<'e, Database = Postgres>,
    account_id: Uuid,
    kind: SessionKind,
    ttl_days: u32,
) -> Result<String, ApiError> {
    let token = new_token().map_err(|e| ApiError::internal_from("no randomness for a token", e))?;
    sqlx::query(
        "INSERT INTO sessions (token_hash, account_id, client_kind, expires_at)
         VALUES ($1, $2, $3, now() + make_interval(days => $4))",
    )
    .bind(token_hash(&token))
    .bind(account_id)
    .bind(kind.as_str())
    .bind(ttl_days as i32)
    .execute(db)
    .await
    .map_err(|e| ApiError::internal_from("could not create a session", e))?;
    Ok(token)
}

/// `Set-Cookie` value that stores `token` in the session cookie for the session lifetime.
pub fn session_cookie(config: &Config, token: &str) -> HeaderValue {
    let max_age = u64::from(config.session_ttl_days) * 24 * 60 * 60;
    cookie_header(config, token, max_age)
}

/// `Set-Cookie` value that removes the session cookie.
pub fn clear_cookie(config: &Config) -> HeaderValue {
    cookie_header(config, "", 0)
}

fn cookie_header(config: &Config, value: &str, max_age: u64) -> HeaderValue {
    let secure = if config.cookie_secure { "; Secure" } else { "" };
    let cookie =
        format!("{COOKIE_NAME}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}");
    HeaderValue::from_str(&cookie).expect("tokens are hex, so the cookie is a valid header")
}

/// The value of the session cookie in the request's `Cookie` headers, if any.
fn cookie_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE_NAME)
        .map(|(_, value)| value.trim())
        .filter(|value| !value.is_empty())
}

/// The signed-in account. Accepts `Authorization: Bearer <token>` (used when present) or the
/// `fs_session` cookie; with the cookie, unsafe methods also need `X-CSRF: 1`.
/// Rejects with 401 `unauthenticated` or 403 `csrf_required`.
#[derive(Debug, Clone)]
pub struct Auth {
    pub account: Account,
    /// How this request was authenticated.
    pub kind: SessionKind,
    /// The SHA-256 of this request's session token.
    pub token_hash: Vec<u8>,
}

impl FromRequestParts<AppState> for Auth {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let (token, kind) = match parts.headers.get(header::AUTHORIZATION) {
            Some(value) => {
                let token = value
                    .to_str()
                    .ok()
                    .and_then(|v| v.strip_prefix("Bearer "))
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .ok_or_else(ApiError::unauthenticated)?;
                (token.to_string(), SessionKind::Token)
            }
            None => {
                let token = cookie_token(&parts.headers).ok_or_else(ApiError::unauthenticated)?;
                (token.to_string(), SessionKind::Cookie)
            }
        };

        if kind == SessionKind::Cookie && !is_safe(&parts.method) {
            let csrf = parts.headers.get(CSRF_HEADER).map(HeaderValue::as_bytes);
            if csrf != Some(b"1") {
                return Err(ApiError::new(
                    StatusCode::FORBIDDEN,
                    "csrf_required",
                    "This request needs the X-CSRF: 1 header.",
                ));
            }
        }

        let hash = token_hash(&token);
        // Sliding expiry: every use of a live session pushes its expiry out again.
        let account = sqlx::query_as::<_, Account>(
            "WITH s AS (
                 UPDATE sessions
                 SET last_seen_at = now(), expires_at = now() + make_interval(days => $2)
                 WHERE token_hash = $1 AND expires_at > now()
                 RETURNING account_id
             )
             SELECT a.id, a.email, a.display_name FROM accounts a JOIN s ON s.account_id = a.id",
        )
        .bind(&hash)
        .bind(state.config.session_ttl_days as i32)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| ApiError::internal_from("could not look up a session", e))?
        .ok_or_else(ApiError::unauthenticated)?;

        if kind == SessionKind::Cookie
            && let Some(refresh) = parts.extensions.get::<CookieRefresh>()
        {
            *refresh.0.lock().expect("cookie refresh lock") =
                Some(session_cookie(&state.config, &token));
        }

        Ok(Self {
            account,
            kind,
            token_hash: hash,
        })
    }
}

fn is_safe(method: &Method) -> bool {
    matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS)
}

/// Where `Auth` leaves a renewed session cookie for `refresh_cookie` to send.
#[derive(Clone, Default)]
struct CookieRefresh(Arc<Mutex<Option<HeaderValue>>>);

/// Middleware: when a request was authenticated by cookie, sends the cookie again with a
/// fresh `Max-Age`, so the browser keeps it as long as the session's sliding expiry. A
/// handler that sets the cookie itself (sign-out) takes precedence.
pub async fn refresh_cookie(mut req: Request, next: Next) -> Response {
    let refresh = CookieRefresh::default();
    req.extensions_mut().insert(refresh.clone());
    let mut res = next.run(req).await;
    let renewed = refresh.0.lock().expect("cookie refresh lock").take();
    if let Some(cookie) = renewed {
        let prefix = format!("{COOKIE_NAME}=");
        let already_set = res
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .any(|v| v.as_bytes().starts_with(prefix.as_bytes()));
        if !already_set && res.status().is_success() {
            res.headers_mut().append(header::SET_COOKIE, cookie);
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_random_hex_of_32_bytes() {
        let a = new_token().unwrap();
        let b = new_token().unwrap();
        assert_eq!(a.len(), 64);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn token_hash_is_sha256() {
        // SHA-256("abc"), FIPS 180-2 test vector.
        assert_eq!(
            hex(&token_hash("abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(token_hash("abc").len(), 32);
    }

    #[test]
    fn reads_the_session_cookie_among_others() {
        let mut h = HeaderMap::new();
        h.append(
            header::COOKIE,
            HeaderValue::from_static("a=1; fs_session=tok; b=2"),
        );
        assert_eq!(cookie_token(&h), Some("tok"));

        let mut h = HeaderMap::new();
        h.append(header::COOKIE, HeaderValue::from_static("a=1"));
        h.append(header::COOKIE, HeaderValue::from_static("fs_session=two"));
        assert_eq!(cookie_token(&h), Some("two"));

        let mut h = HeaderMap::new();
        h.append(
            header::COOKIE,
            HeaderValue::from_static("fs_session=; x_fs_session=no"),
        );
        assert_eq!(cookie_token(&h), None);
    }

    #[test]
    fn cookie_attributes_follow_the_contract() {
        let mut c = Config::from_lookup(|_| None).unwrap();
        let v = session_cookie(&c, "abc");
        assert_eq!(
            v.to_str().unwrap(),
            "fs_session=abc; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000"
        );
        c.cookie_secure = true;
        assert!(
            session_cookie(&c, "abc")
                .to_str()
                .unwrap()
                .ends_with("; Secure")
        );
        assert!(clear_cookie(&c).to_str().unwrap().contains("Max-Age=0"));
    }
}
