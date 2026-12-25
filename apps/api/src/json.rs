//! `ApiJson`: axum's `Json` body extractor with its rejections turned into the standard error
//! body (422 `validation_failed`, naming the field where it can).

use std::collections::BTreeMap;

use axum::{
    Json,
    extract::{FromRequest, Request, rejection::JsonRejection},
};
use serde::de::DeserializeOwned;

use crate::error::ApiError;

pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, ApiError> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(rejection_error(&rejection)),
        }
    }
}

fn rejection_error(rejection: &JsonRejection) -> ApiError {
    let mut fields = BTreeMap::new();
    if let JsonRejection::JsonDataError(e) = rejection
        && let Some((field, message)) = field_error(&e.body_text())
    {
        fields.insert(field, message.to_string());
    }
    let mut err = ApiError::validation(fields);
    if err.fields.as_ref().is_some_and(BTreeMap::is_empty) {
        err.fields = None;
        err.message = match rejection {
            JsonRejection::MissingJsonContentType(_) => {
                "Send the body as JSON (Content-Type: application/json).".to_string()
            }
            JsonRejection::JsonSyntaxError(_) => "The body is not valid JSON.".to_string(),
            _ => "The body doesn't have the expected fields.".to_string(),
        };
    }
    err
}

/// The field a serde data error is about, from axum's text
/// ("…target type: <path>: <message> at line 1 column 2" or "…: missing field `x` at …").
fn field_error(text: &str) -> Option<(String, &'static str)> {
    let detail = text.split_once("target type: ").map_or(text, |(_, d)| d);
    if let Some(rest) = detail.split_once("missing field `").map(|(_, r)| r) {
        let name = rest.split('`').next()?;
        return Some((name.to_string(), "Required."));
    }
    let (path, _) = detail.split_once(": ")?;
    let valid = !path.is_empty()
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.');
    valid.then(|| (path.to_string(), "Invalid value."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_field_from_serde_errors() {
        assert_eq!(
            field_error(
                "Failed to deserialize the JSON body into the target type: missing field `email` at line 1 column 2"
            ),
            Some(("email".to_string(), "Required."))
        );
        assert_eq!(
            field_error(
                "Failed to deserialize the JSON body into the target type: session: unknown variant `x`, expected `cookie` or `token` at line 1 column 15"
            ),
            Some(("session".to_string(), "Invalid value."))
        );
        assert_eq!(
            field_error(
                "Failed to deserialize the JSON body into the target type: invalid type: integer `1`, expected a map at line 1 column 1"
            ),
            None
        );
    }
}
