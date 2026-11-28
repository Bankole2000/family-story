//! `X-Request-Id` on every request and response (M0 wave contract): the caller's value if
//! it sent a usable one, otherwise a new UUID. The id is in scope for the whole request,
//! so logs and error bodies include it.

use std::time::Instant;

use axum::{
    extract::Request,
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use tracing::Instrument;

pub const HEADER: HeaderName = HeaderName::from_static("x-request-id");
const MAX_LEN: usize = 128;

tokio::task_local! {
    static REQUEST_ID: String;
}

/// The current request's id, when called while handling a request.
pub fn current() -> Option<String> {
    REQUEST_ID.try_with(Clone::clone).ok()
}

/// Accepts a caller's id only when it is short, visible ASCII, so it is safe in logs and headers.
fn usable(value: &HeaderValue) -> Option<String> {
    let s = value.to_str().ok()?.trim();
    let ok = !s.is_empty() && s.len() <= MAX_LEN && s.bytes().all(|b| b.is_ascii_graphic());
    ok.then(|| s.to_string())
}

pub async fn middleware(mut req: Request, next: Next) -> Response {
    let id = req
        .headers()
        .get(&HEADER)
        .and_then(usable)
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let header = HeaderValue::from_str(&id).expect("request id is visible ASCII");
    req.headers_mut().insert(HEADER, header.clone());

    let span = tracing::info_span!(
        "request",
        request_id = %id,
        method = %req.method(),
        path = %req.uri().path(),
    );
    let started = Instant::now();
    let mut res = REQUEST_ID
        .scope(id, next.run(req))
        .instrument(span.clone())
        .await;
    span.in_scope(|| {
        tracing::info!(
            status = res.status().as_u16(),
            elapsed_ms = started.elapsed().as_millis() as u64,
            "request finished"
        );
    });
    res.headers_mut().insert(HEADER, header);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_short_visible_ids_only() {
        assert_eq!(
            usable(&HeaderValue::from_static("abc")).as_deref(),
            Some("abc")
        );
        assert_eq!(usable(&HeaderValue::from_static("  ")), None);
        assert_eq!(usable(&HeaderValue::from_static("a b")), None);
        assert_eq!(
            usable(&HeaderValue::from_str(&"x".repeat(129)).unwrap()),
            None
        );
    }
}
