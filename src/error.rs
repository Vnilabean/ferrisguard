use axum::body::Body;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::guardrail::GuardrailError;

/// Application-level errors with stable HTTP mappings for the client.
#[derive(Debug)]
pub enum AppError {
    InvalidJson(serde_json::Error),
    Guardrail(GuardrailError),
    UpstreamRequest(reqwest::Error),
    UpstreamBody(reqwest::Error),
    InvalidUtf8(std::string::FromUtf8Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::InvalidJson(e) => (
                StatusCode::BAD_REQUEST,
                Body::from(
                    json!({ "error": "invalid JSON body", "details": e.to_string() }).to_string(),
                ),
            )
                .into_response(),
            AppError::Guardrail(e) => (
                StatusCode::BAD_REQUEST,
                Body::from(json!({ "error": "guardrail", "details": e.to_string() }).to_string()),
            )
                .into_response(),
            AppError::UpstreamRequest(e) => (
                StatusCode::BAD_GATEWAY,
                Body::from(
                    json!({ "error": "upstream request failed", "details": e.to_string() })
                        .to_string(),
                ),
            )
                .into_response(),
            AppError::UpstreamBody(e) => (
                StatusCode::BAD_GATEWAY,
                Body::from(
                    json!({ "error": "upstream body read failed", "details": e.to_string() })
                        .to_string(),
                ),
            )
                .into_response(),
            AppError::InvalidUtf8(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Body::from(
                    json!({ "error": "response was not valid UTF-8", "details": e.to_string() })
                        .to_string(),
                ),
            )
                .into_response(),
        }
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::InvalidJson(e)
    }
}

impl From<GuardrailError> for AppError {
    fn from(e: GuardrailError) -> Self {
        AppError::Guardrail(e)
    }
}
