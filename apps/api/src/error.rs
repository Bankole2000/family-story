//! The standard error body (M0 wave contract):
//! `{"error":{"code":"<snake_case>","message":"<safe text>","request_id":"<id>"}}`.

use std::collections::BTreeMap;

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::request_id;

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    pub error: ErrorDetail,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorDetail {
    /// Stable machine-readable code, in snake_case.
    #[schema(example = "not_found")]
    pub code: String,
    /// Text safe to show to users; never contains internal details.
    #[schema(example = "No route matches this path.")]
    pub message: String,
    /// The request's `X-Request-Id`, to find it in the logs.
    pub request_id: String,
    /// For validation errors: what is wrong with each field, by field name.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub fields: Option<BTreeMap<String, String>>,
}

/// An error a handler returns; it renders as the standard error body.
#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    pub fields: Option<BTreeMap<String, String>>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            fields: None,
        }
    }

    /// 422 `validation_failed`, with a message for each invalid field.
    pub fn validation(fields: BTreeMap<String, String>) -> Self {
        Self {
            fields: Some(fields),
            ..Self::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                "Some fields are missing or invalid.",
            )
        }
    }

    /// 401 `unauthenticated`: no session, or one that has ended.
    pub fn unauthenticated() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "unauthenticated",
            "Sign in to continue.",
        )
    }

    /// Logs an unexpected failure (with the request id, from the span) and returns a 500.
    pub fn internal_from(context: &str, err: impl std::fmt::Display) -> Self {
        tracing::error!(error = %err, "{context}");
        Self::internal()
    }

    pub fn not_found() -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "No route matches this path.",
        )
    }

    /// 404 `not_found` for a resource the caller can't see. A tree the caller isn't a member of,
    /// and anything in it, gets this same answer as one that doesn't exist (BR-001).
    pub fn not_found_resource() -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "This doesn't exist, or you don't have access to it.",
        )
    }

    /// 403 `forbidden`: a member whose role doesn't allow this.
    pub fn forbidden() -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "Your role in this tree doesn't allow this.",
        )
    }

    pub fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal_error",
            "Something went wrong on our side.",
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            error: ErrorDetail {
                code: self.code.to_string(),
                message: self.message,
                request_id: request_id::current().unwrap_or_default(),
                fields: self.fields,
            },
        };
        (self.status, Json(body)).into_response()
    }
}

/// Fallback for unknown paths.
pub async fn not_found() -> ApiError {
    ApiError::not_found()
}

/// Turns a panic inside a handler into the standard 500 body; the panic itself is logged.
pub fn panic_response(err: Box<dyn std::any::Any + Send + 'static>) -> Response {
    let detail = err
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| err.downcast_ref::<&str>().copied())
        .unwrap_or("unknown panic");
    tracing::error!(panic = detail, "handler panicked");
    ApiError::internal().into_response()
}
