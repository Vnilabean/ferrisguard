use axum::body::Body;
use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::response::Response;
use bytes::Bytes;
use serde_json::Value;

use crate::error::AppError;
use crate::guardrail;
use crate::sanitize;
use crate::state::AppState;
use crate::upstream;

/// Reverse-proxy handler: parse JSON → guardrail → upstream → sanitize → response.
///
/// TODO: Support streaming responses (`text/event-stream`) and incremental sanitization.
pub async fn ollama_proxy(
    State(state): State<AppState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let value: Value = serde_json::from_slice(&body)?;
    guardrail::analyze_incoming_json(&value)?;

    let upstream_resp = upstream::forward(&state, &uri, &method, &headers, body).await?;

    let status = upstream_resp.status();
    let content_type = upstream_resp.headers().get(CONTENT_TYPE).cloned();

    let body_bytes = upstream_resp
        .bytes()
        .await
        .map_err(AppError::UpstreamBody)?;

    let text = String::from_utf8(body_bytes.to_vec()).map_err(AppError::InvalidUtf8)?;
    let sanitized = sanitize::sanitize_response_text(&text);

    let status =
        StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

    let mut res = Response::new(Body::from(sanitized));
    *res.status_mut() = status;
    if let Some(ct) = content_type {
        if let Ok(v) = HeaderValue::from_bytes(ct.as_bytes()) {
            res.headers_mut().insert(CONTENT_TYPE, v);
        }
    }

    Ok(res)
}
