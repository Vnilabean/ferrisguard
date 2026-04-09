use serde_json::Value;
use std::fmt;

/// Reasons the input guardrail may reject a payload.
#[derive(Debug)]
pub enum GuardrailError {
    Rejected(String),
}

impl fmt::Display for GuardrailError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GuardrailError::Rejected(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for GuardrailError {}

/// Inspect the decoded JSON body before it is forwarded upstream.
///
/// TODO: Implement prompt-injection heuristics (patterns, nested `messages`, etc.).
pub fn analyze_incoming_json(value: &Value) -> Result<(), GuardrailError> {
    let _ = value;
    Ok(())
}
