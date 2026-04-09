//! Response-body sanitization (PII / secrets redaction).

// TODO: Replace pass-through with `regex::Regex` / `RegexSet`-based redaction.

/// Redact simulated sensitive content from model output before returning to the client.
pub fn sanitize_response_text(text: &str) -> String {
    text.to_owned()
}
