//! Typed JSON models for Ollama-compatible traffic (optional tightening later).

use serde_json::Value;

/// Placeholder alias until concrete request/response structs are added.
pub type JsonBody = Value;

// TODO: Add `serde` structs mirroring Ollama `/api/chat`, `/api/generate`, etc.
