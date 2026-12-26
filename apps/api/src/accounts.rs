//! Email and password accounts and sessions (J-01 wave contract, plan #60, Sessions):
//! `POST /v1/auth/signup`, `POST /v1/auth/signin`, `POST /v1/auth/signout` and `GET /v1/me`.

use std::collections::BTreeMap;

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    auth::{self, Account, Auth, SessionKind},
    config::MAX_PASSWORD_LENGTH,
    error::{ApiError, ErrorBody},
    json::ApiJson,
    password,
    state::AppState,
};

/// Longest display name, in characters.
pub const MAX_DISPLAY_NAME_LENGTH: usize = 100;
/// Longest email address (RFC 5321 path limit).
const MAX_EMAIL_LENGTH: usize = 254;

#[derive(Debug, Deserialize, ToSchema)]
pub struct SignupRequest {
    #[schema(example = "ada@example.com")]
    pub email: String,
    /// At least `PASSWORD_MIN_LENGTH` characters (10 by default).
    pub password: String,
    #[schema(example = "Ada")]
    pub display_name: String,
    pub session: SessionKind,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SigninRequest {
    #[schema(example = "ada@example.com")]
    pub email: String,
    pub password: String,
    pub session: SessionKind,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub account: Account,
    /// The session token, only when `session` was `token`; send it as
    /// `Authorization: Bearer <token>`. With `cookie`, the session is in `fs_session`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub token: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MeResponse {
    pub account: Account,
}

/// Creates an account with an email and password, and signs it in.
#[utoipa::path(
    post,
    path = "/v1/auth/signup",
    tag = "auth",
    request_body = SignupRequest,
    responses(
        (status = 201, description = "Account created and signed in; with `session: cookie` the response sets `fs_session`", body = AuthResponse),
        (status = 409, description = "`email_taken`: an account already uses this email", body = ErrorBody),
        (status = 422, description = "`validation_failed`, with `fields`", body = ErrorBody),
    )
)]
pub async fn signup(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<SignupRequest>,
) -> Result<Response, ApiError> {
    let email = req.email.trim().to_string();
    let display_name = req.display_name.trim().to_string();

    let mut fields = BTreeMap::new();
    if !is_email(&email) {
        fields.insert("email".into(), "Enter a valid email address.".into());
    }
    let name_length = display_name.chars().count();
    if name_length == 0 || name_length > MAX_DISPLAY_NAME_LENGTH {
        fields.insert(
            "display_name".into(),
            format!("Enter a name of 1 to {MAX_DISPLAY_NAME_LENGTH} characters."),
        );
    }
    if let Some(problem) = password::policy_error(&req.password, state.config.password_min_length) {
        fields.insert("password".into(), problem);
    }
    if !fields.is_empty() {
        return Err(ApiError::validation(fields));
    }

    let plain = req.password;
    let hash = tokio::task::spawn_blocking(move || password::hash(&plain))
        .await
        .map_err(|e| ApiError::internal_from("password hashing task failed", e))?
        .map_err(|e| ApiError::internal_from("could not hash a password", e))?;

    let mut tx = state
        .pg
        .begin()
        .await
        .map_err(|e| ApiError::internal_from("could not start a transaction", e))?;
    let account = sqlx::query_as::<_, Account>(
        "INSERT INTO accounts (id, email, display_name, password_hash)
         VALUES ($1, $2, $3, $4)
         RETURNING id, email, display_name",
    )
    .bind(Uuid::now_v7())
    .bind(&email)
    .bind(&display_name)
    .bind(&hash)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        if is_unique_violation(&e, "accounts_email_lower_key") {
            ApiError::new(
                StatusCode::CONFLICT,
                "email_taken",
                "An account already uses this email address.",
            )
        } else {
            ApiError::internal_from("could not create an account", e)
        }
    })?;
    let token = auth::create_session(
        &mut *tx,
        account.id,
        req.session,
        state.config.session_ttl_days,
    )
    .await?;
    tx.commit()
        .await
        .map_err(|e| ApiError::internal_from("could not commit a new account", e))?;

    tracing::info!(account_id = %account.id, "account created");
    Ok(signed_in(
        &state,
        StatusCode::CREATED,
        account,
        req.session,
        token,
    ))
}

/// Signs in with an email and password. An unknown email and a wrong password get the same
/// 401 `invalid_credentials`.
#[utoipa::path(
    post,
    path = "/v1/auth/signin",
    tag = "auth",
    request_body = SigninRequest,
    responses(
        (status = 200, description = "Signed in; with `session: cookie` the response sets `fs_session`", body = AuthResponse),
        (status = 401, description = "`invalid_credentials`", body = ErrorBody),
        (status = 422, description = "`validation_failed`, with `fields`", body = ErrorBody),
    )
)]
pub async fn signin(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<SigninRequest>,
) -> Result<Response, ApiError> {
    let email = req.email.trim().to_string();
    let mut fields = BTreeMap::new();
    if email.is_empty() {
        fields.insert("email".into(), "Required.".into());
    }
    if req.password.is_empty() {
        fields.insert("password".into(), "Required.".into());
    }
    if !fields.is_empty() {
        return Err(ApiError::validation(fields));
    }

    let found = sqlx::query_as::<_, (Uuid, String, String, Option<String>)>(
        "SELECT id, email, display_name, password_hash FROM accounts WHERE lower(email) = lower($1)",
    )
    .bind(&email)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| ApiError::internal_from("could not look up an account", e))?;

    let plain = req.password;
    let stored = found.as_ref().and_then(|(_, _, _, hash)| hash.clone());
    // Over-long passwords are refused without hashing them, so a request can't ask for
    // unbounded work; no account can have one (sign-up caps the length).
    let too_long = plain.chars().count() > MAX_PASSWORD_LENGTH;
    let matches = tokio::task::spawn_blocking(move || match stored {
        Some(stored) if !too_long => password::verify(&plain, &stored),
        _ => {
            if !too_long {
                password::verify_dummy(&plain);
            }
            false
        }
    })
    .await
    .map_err(|e| ApiError::internal_from("password check task failed", e))?;

    let Some((id, email_stored, display_name, _)) = found.filter(|_| matches) else {
        // Never log the password or the email itself; a hash prefix lets repeated failures
        // for one address be grouped.
        tracing::warn!(
            email_sha256 = &auth::hex(&auth::token_hash(&email.to_lowercase()))[..16],
            "sign-in failed"
        );
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "The email or password is wrong.",
        ));
    };

    let account = Account {
        id,
        email: email_stored,
        display_name,
    };
    let token =
        auth::create_session(&state.pg, id, req.session, state.config.session_ttl_days).await?;
    tracing::info!(account_id = %id, "signed in");
    Ok(signed_in(
        &state,
        StatusCode::OK,
        account,
        req.session,
        token,
    ))
}

/// Ends this session only; the account's other sessions keep working.
#[utoipa::path(
    post,
    path = "/v1/auth/signout",
    tag = "auth",
    security(("session_cookie" = []), ("bearer" = [])),
    responses(
        (status = 204, description = "Signed out; a cookie session's `fs_session` is cleared"),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`csrf_required`: a cookie session without `X-CSRF: 1`", body = ErrorBody),
    )
)]
pub async fn signout(State(state): State<AppState>, auth: Auth) -> Result<Response, ApiError> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
        .bind(&auth.token_hash)
        .execute(&state.pg)
        .await
        .map_err(|e| ApiError::internal_from("could not end a session", e))?;
    let mut headers = HeaderMap::new();
    if auth.kind == SessionKind::Cookie {
        headers.insert(header::SET_COOKIE, auth::clear_cookie(&state.config));
    }
    Ok((StatusCode::NO_CONTENT, headers).into_response())
}

/// The signed-in account.
#[utoipa::path(
    get,
    path = "/v1/me",
    tag = "auth",
    security(("session_cookie" = []), ("bearer" = [])),
    responses(
        (status = 200, description = "The signed-in account", body = MeResponse),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
    )
)]
pub async fn me(auth: Auth) -> Json<MeResponse> {
    Json(MeResponse {
        account: auth.account,
    })
}

/// The response for a new session: the account, and the token or the `fs_session` cookie.
pub(crate) fn signed_in(
    state: &AppState,
    status: StatusCode,
    account: Account,
    kind: SessionKind,
    token: String,
) -> Response {
    match kind {
        SessionKind::Cookie => {
            let cookie = auth::session_cookie(&state.config, &token);
            let body = AuthResponse {
                account,
                token: None,
            };
            (status, [(header::SET_COOKIE, cookie)], Json(body)).into_response()
        }
        SessionKind::Token => {
            let body = AuthResponse {
                account,
                token: Some(token),
            };
            (status, Json(body)).into_response()
        }
    }
}

/// A plausible address: one `@`, something before it, a dotted domain after it, no spaces.
/// Delivery is what proves an address; this only catches typing mistakes.
fn is_email(email: &str) -> bool {
    if email.len() > MAX_EMAIL_LENGTH || email.chars().any(char::is_whitespace) {
        return false;
    }
    match email.split_once('@') {
        Some((local, domain)) => {
            !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        }
        None => false,
    }
}

fn is_unique_violation(err: &sqlx::Error, constraint: &str) -> bool {
    err.as_database_error()
        .is_some_and(|e| e.is_unique_violation() && e.constraint() == Some(constraint))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_plausible_emails_only() {
        for ok in ["a@b.co", "Ada.Lovelace+tree@example.org"] {
            assert!(is_email(ok), "{ok}");
        }
        for bad in [
            "",
            "ada",
            "@example.com",
            "ada@",
            "ada@example",
            "ada@@example.com",
            "ada@example.com.",
            "ada lovelace@example.com",
        ] {
            assert!(!is_email(bad), "{bad}");
        }
        assert!(!is_email(&format!("{}@example.com", "a".repeat(250))));
    }
}
