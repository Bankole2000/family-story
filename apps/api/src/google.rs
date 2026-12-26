//! Sign in with Google (TASK-013; J-01 wave contract, plan #60, Sessions; owner decisions of
//! 2026-11-29 and 2026-12-11): `POST /v1/auth/google {id_token, session}`.
//!
//! The client gets a Google ID token (TASK-024, TASK-025) and sends it here. The api checks the
//! token itself: an RS256 signature by one of Google's keys (fetched from `GOOGLE_JWKS_URL`,
//! cached, and fetched again when a token names a key the cache doesn't have), the issuer, the
//! expiry, an audience that is one of our client IDs, and a verified email. Then it signs in like
//! a password sign-in: the account with this Google subject, or the password account with this
//! email (linked now, when `GOOGLE_LINK_BY_EMAIL`), or a new account.

use std::{
    collections::HashMap,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{extract::State, http::StatusCode, response::Response};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::signature::{RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents};
use serde::Deserialize;
use tokio::sync::{Mutex, RwLock};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    accounts::{self, MAX_DISPLAY_NAME_LENGTH},
    auth::{self, Account, SessionKind},
    error::{ApiError, ErrorBody},
    json::ApiJson,
    state::AppState,
};

/// The issuers Google uses in ID tokens.
const ISSUERS: [&str; 2] = ["accounts.google.com", "https://accounts.google.com"];
/// Clock difference allowed when checking `exp`, in seconds.
const EXPIRY_LEEWAY_SECONDS: u64 = 60;
/// Shortest time between two fetches of the keys, so tokens naming unknown keys can't make the
/// api fetch on every request.
const MIN_REFRESH_INTERVAL: Duration = Duration::from_secs(30);
/// Longest ID token accepted, in bytes (Google's are about 1 KB).
const MAX_TOKEN_LENGTH: usize = 8192;

#[derive(Debug, Deserialize, ToSchema)]
pub struct GoogleSigninRequest {
    /// The ID token from Google Sign-In (a JWT).
    pub id_token: String,
    pub session: SessionKind,
}

/// Why a token was refused, for the logs; the client only sees `invalid_google_token`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoogleError {
    Invalid(&'static str),
    /// Google's keys couldn't be fetched.
    Unavailable(String),
}

/// Who Google says signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleIdentity {
    /// Google's stable account ID.
    pub sub: String,
    pub email: String,
    pub name: Option<String>,
}

/// One RSA public key from the JWKS.
#[derive(Debug, Clone)]
struct RsaKey {
    n: Vec<u8>,
    e: Vec<u8>,
}

#[derive(Default)]
struct KeyCache {
    keys: HashMap<String, RsaKey>,
    fetched_at: Option<Instant>,
}

/// Google's signing keys: fetched on first use and again for an unknown key ID.
pub struct GoogleKeys {
    url: String,
    timeout: Duration,
    cache: RwLock<KeyCache>,
    min_refresh: Duration,
    /// One fetch at a time.
    fetching: Mutex<()>,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Jwk {
    kty: String,
    kid: Option<String>,
    n: Option<String>,
    e: Option<String>,
}

#[derive(Deserialize)]
struct Header {
    alg: String,
    kid: Option<String>,
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    aud: String,
    exp: u64,
    sub: String,
    email: Option<String>,
    /// Google sends a boolean; older tokens used the string "true".
    #[serde(default)]
    email_verified: Option<serde_json::Value>,
    name: Option<String>,
}

impl GoogleKeys {
    pub fn new(url: String, timeout: Duration) -> Self {
        Self {
            url,
            timeout,
            cache: RwLock::default(),
            min_refresh: MIN_REFRESH_INTERVAL,
            fetching: Mutex::new(()),
        }
    }

    /// The same, with another shortest time between fetches (tests use zero).
    pub fn with_min_refresh(mut self, interval: Duration) -> Self {
        self.min_refresh = interval;
        self
    }

    /// Checks `token` and returns who it names. `audiences` are our client IDs; `now` is in
    /// seconds since the Unix epoch.
    pub async fn verify(
        &self,
        token: &str,
        audiences: &[&str],
        now: u64,
    ) -> Result<GoogleIdentity, GoogleError> {
        use GoogleError::Invalid;
        if token.len() > MAX_TOKEN_LENGTH {
            return Err(Invalid("token too long"));
        }
        let mut parts = token.split('.');
        let (Some(h), Some(p), Some(s), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(Invalid("not a JWT"));
        };
        let header: Header = decode_json(h).ok_or(Invalid("unreadable header"))?;
        if header.alg != "RS256" {
            return Err(Invalid("algorithm is not RS256"));
        }
        let kid = header.kid.ok_or(Invalid("no key id"))?;
        let signature = URL_SAFE_NO_PAD
            .decode(s)
            .map_err(|_| Invalid("unreadable signature"))?;

        let key = self.key(&kid).await?.ok_or(Invalid("unknown key id"))?;
        RsaPublicKeyComponents {
            n: &key.n,
            e: &key.e,
        }
        .verify(
            &RSA_PKCS1_2048_8192_SHA256,
            format!("{h}.{p}").as_bytes(),
            &signature,
        )
        .map_err(|_| Invalid("bad signature"))?;

        let claims: Claims = decode_json(p).ok_or(Invalid("unreadable claims"))?;
        if !ISSUERS.contains(&claims.iss.as_str()) {
            return Err(Invalid("wrong issuer"));
        }
        if !audiences.contains(&claims.aud.as_str()) {
            return Err(Invalid("wrong audience"));
        }
        if claims.exp + EXPIRY_LEEWAY_SECONDS < now {
            return Err(Invalid("expired"));
        }
        let verified = matches!(&claims.email_verified, Some(serde_json::Value::Bool(true)))
            || matches!(&claims.email_verified, Some(serde_json::Value::String(v)) if v == "true");
        if !verified {
            return Err(Invalid("email not verified"));
        }
        let email = claims
            .email
            .filter(|e| !e.trim().is_empty())
            .ok_or(Invalid("no email"))?;
        if claims.sub.is_empty() {
            return Err(Invalid("no subject"));
        }
        Ok(GoogleIdentity {
            sub: claims.sub,
            email: email.trim().to_string(),
            name: claims.name,
        })
    }

    /// The key with this ID: from the cache, or after fetching the keys again (at most once every
    /// `MIN_REFRESH_INTERVAL`). `Ok(None)` when Google doesn't have it.
    async fn key(&self, kid: &str) -> Result<Option<RsaKey>, GoogleError> {
        if let Some(k) = self.cache.read().await.keys.get(kid) {
            return Ok(Some(k.clone()));
        }
        let _one_at_a_time = self.fetching.lock().await;
        {
            let cache = self.cache.read().await;
            // Another request may have fetched while this one waited.
            if let Some(k) = cache.keys.get(kid) {
                return Ok(Some(k.clone()));
            }
            if cache
                .fetched_at
                .is_some_and(|t| t.elapsed() < self.min_refresh)
            {
                return Ok(None);
            }
        }
        let keys = self.fetch().await?;
        let mut cache = self.cache.write().await;
        cache.keys = keys;
        cache.fetched_at = Some(Instant::now());
        Ok(cache.keys.get(kid).cloned())
    }

    async fn fetch(&self) -> Result<HashMap<String, RsaKey>, GoogleError> {
        let unavailable = |e: reqwest::Error| GoogleError::Unavailable(e.to_string());
        install_crypto_provider();
        let client = reqwest::Client::builder()
            .timeout(self.timeout)
            .build()
            .map_err(unavailable)?;
        let jwks: Jwks = client
            .get(&self.url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(unavailable)?
            .json()
            .await
            .map_err(unavailable)?;
        let keys: HashMap<String, RsaKey> = jwks
            .keys
            .into_iter()
            .filter(|k| k.kty == "RSA")
            .filter_map(|k| {
                Some((
                    k.kid?,
                    RsaKey {
                        n: URL_SAFE_NO_PAD.decode(k.n?).ok()?,
                        e: URL_SAFE_NO_PAD.decode(k.e?).ok()?,
                    },
                ))
            })
            .collect();
        if keys.is_empty() {
            return Err(GoogleError::Unavailable("the JWKS has no RSA keys".into()));
        }
        Ok(keys)
    }
}

/// rustls needs a process-wide crypto provider; the api uses ring.
// rustls 0.23.49 deprecates its ring provider for having no post-quantum algorithms. Replacing
// it means choosing another crypto library, so that is left as a separate decision.
#[allow(deprecated)]
fn install_crypto_provider() {
    // Already installed (by an earlier call) is fine.
    let _ = rustls::crypto::ring::default_provider().install_default();
}

fn decode_json<T: serde::de::DeserializeOwned>(part: &str) -> Option<T> {
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(part).ok()?).ok()
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Signs in with a Google ID token: to the account linked to this Google account, to the
/// password account with the same email (linking it, when `GOOGLE_LINK_BY_EMAIL` is true), or to
/// a new account without a password.
#[utoipa::path(
    post,
    path = "/v1/auth/google",
    tag = "auth",
    request_body = GoogleSigninRequest,
    responses(
        (status = 200, description = "Signed in; with `session: cookie` the response sets `fs_session`", body = accounts::AuthResponse),
        (status = 401, description = "`invalid_google_token`: wrong signature, issuer, audience or expiry, or the email isn't verified", body = ErrorBody),
        (status = 404, description = "`google_disabled`: no Google client ID is configured", body = ErrorBody),
        (status = 409, description = "`account_exists`: a password account has this email and `GOOGLE_LINK_BY_EMAIL` is false, or it is linked to another Google account", body = ErrorBody),
        (status = 422, description = "`validation_failed`, with `fields`", body = ErrorBody),
        (status = 503, description = "`google_unavailable`: Google's keys couldn't be fetched", body = ErrorBody),
    )
)]
pub async fn google_signin(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<GoogleSigninRequest>,
) -> Result<Response, ApiError> {
    let audiences: Vec<&str> = [
        state.config.google_client_id_web.as_deref(),
        state.config.google_client_id_android.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect();
    if audiences.is_empty() {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "google_disabled",
            "Google sign-in isn't available.",
        ));
    }
    if req.id_token.trim().is_empty() {
        let mut fields = std::collections::BTreeMap::new();
        fields.insert("id_token".into(), "Required.".into());
        return Err(ApiError::validation(fields));
    }

    let identity = match state
        .google
        .verify(req.id_token.trim(), &audiences, now_seconds())
        .await
    {
        Ok(i) => i,
        Err(GoogleError::Invalid(reason)) => {
            // The token itself is never logged.
            tracing::warn!(reason, "Google ID token refused");
            return Err(ApiError::new(
                StatusCode::UNAUTHORIZED,
                "invalid_google_token",
                "Google sign-in didn't work. Try again.",
            ));
        }
        Err(GoogleError::Unavailable(e)) => {
            tracing::error!(error = %e, "could not fetch Google's signing keys");
            return Err(ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "google_unavailable",
                "Google sign-in isn't working right now. Try again soon, or sign in with your password.",
            ));
        }
    };

    // A concurrent first sign-in can create the same account; the second attempt finds it.
    let (account, token) = match sign_in_identity(&state, &identity, req.session).await {
        Err(SignInError::Race) => match sign_in_identity(&state, &identity, req.session).await {
            Ok(r) => r,
            Err(SignInError::Api(e)) => return Err(e),
            Err(SignInError::Race) => {
                return Err(ApiError::internal_from(
                    "Google sign-in kept conflicting",
                    "unique violation",
                ));
            }
        },
        Err(SignInError::Api(e)) => return Err(e),
        Ok(r) => r,
    };
    tracing::info!(account_id = %account.id, "signed in with Google");
    Ok(accounts::signed_in(
        &state,
        StatusCode::OK,
        account,
        req.session,
        token,
    ))
}

enum SignInError {
    Api(ApiError),
    /// Another request created the same account at the same time: match again.
    Race,
}

impl From<ApiError> for SignInError {
    fn from(e: ApiError) -> Self {
        Self::Api(e)
    }
}

/// Finds or creates the account for `identity` and starts a session, in one transaction.
async fn sign_in_identity(
    state: &AppState,
    identity: &GoogleIdentity,
    session: SessionKind,
) -> Result<(Account, String), SignInError> {
    let db = |e: sqlx::Error| {
        SignInError::Api(ApiError::internal_from("Google sign-in database error", e))
    };
    {
        let mut tx = state.pg.begin().await.map_err(db)?;

        // 1. The account already linked to this Google account.
        let linked = sqlx::query_as::<_, Account>(
            "SELECT id, email, display_name FROM accounts WHERE google_sub = $1",
        )
        .bind(&identity.sub)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?;

        let account = match linked {
            Some(a) => a,
            None => {
                // 2. An account with the same email.
                let by_email = sqlx::query_as::<_, (Uuid, String, String, Option<String>)>(
                    "SELECT id, email, display_name, google_sub FROM accounts
                     WHERE lower(email) = lower($1) FOR UPDATE",
                )
                .bind(&identity.email)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?;
                match by_email {
                    Some((id, email, display_name, google_sub)) => {
                        if google_sub.is_some() || !state.config.google_link_by_email {
                            return Err(SignInError::Api(ApiError::new(
                                StatusCode::CONFLICT,
                                "account_exists",
                                "An account already uses this email address. Sign in with your password.",
                            )));
                        }
                        // TODO(email-verification): until email verification exists (M4), linking by
                        // email trusts that whoever made the password account controls this address.
                        // Someone who registered another person's email first would get their Google
                        // sign-in. Resolve before launch (docs/TECHNICAL.md, Authentication).
                        sqlx::query("UPDATE accounts SET google_sub = $1 WHERE id = $2")
                            .bind(&identity.sub)
                            .bind(id)
                            .execute(&mut *tx)
                            .await
                            .map_err(db)?;
                        tracing::info!(account_id = %id, "linked a Google account to a password account by email");
                        Account {
                            id,
                            email,
                            display_name,
                        }
                    }
                    // 3. A new account, without a password.
                    None => sqlx::query_as::<_, Account>(
                        "INSERT INTO accounts (id, email, display_name, google_sub)
                         VALUES ($1, $2, $3, $4)
                         RETURNING id, email, display_name",
                    )
                    .bind(Uuid::now_v7())
                    .bind(&identity.email)
                    .bind(display_name(identity))
                    .bind(&identity.sub)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(|e| {
                        if e.as_database_error()
                            .is_some_and(|d| d.is_unique_violation())
                        {
                            SignInError::Race
                        } else {
                            db(e)
                        }
                    })?,
                }
            }
        };
        let token =
            auth::create_session(&mut *tx, account.id, session, state.config.session_ttl_days)
                .await?;
        tx.commit().await.map_err(db)?;
        Ok((account, token))
    }
}

/// The new account's name: Google's `name`, or the part of the email before `@`, cut to the
/// longest display name allowed.
fn display_name(identity: &GoogleIdentity) -> String {
    let name = identity
        .name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| identity.email.split('@').next().unwrap_or("Member"));
    name.chars().take(MAX_DISPLAY_NAME_LENGTH).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(name: Option<&str>, email: &str) -> GoogleIdentity {
        GoogleIdentity {
            sub: "1".into(),
            email: email.into(),
            name: name.map(String::from),
        }
    }

    #[test]
    fn display_names_come_from_the_name_or_the_email() {
        assert_eq!(
            display_name(&identity(Some(" Ada Lovelace "), "ada@example.com")),
            "Ada Lovelace"
        );
        assert_eq!(display_name(&identity(Some(""), "ada@example.com")), "ada");
        assert_eq!(display_name(&identity(None, "grace@example.com")), "grace");
        assert_eq!(
            display_name(&identity(Some(&"x".repeat(150)), "a@b.co"))
                .chars()
                .count(),
            100
        );
    }

    #[tokio::test]
    async fn malformed_tokens_are_refused_before_any_fetch() {
        // An unreachable key URL: none of these may get as far as fetching keys.
        let keys = GoogleKeys::new(
            "http://127.0.0.1:1/certs".into(),
            Duration::from_millis(200),
        );
        for token in ["", "a.b", "a.b.c.d", &"x".repeat(MAX_TOKEN_LENGTH + 1)] {
            assert!(
                matches!(
                    keys.verify(token, &["aud"], 0).await,
                    Err(GoogleError::Invalid(_))
                ),
                "{token:.20}"
            );
        }
        let none_alg = format!(
            "{}.{}.",
            URL_SAFE_NO_PAD.encode(r#"{"alg":"none","kid":"k"}"#),
            URL_SAFE_NO_PAD.encode("{}")
        );
        assert_eq!(
            keys.verify(&none_alg, &["aud"], 0).await,
            Err(GoogleError::Invalid("algorithm is not RS256"))
        );
    }
}
