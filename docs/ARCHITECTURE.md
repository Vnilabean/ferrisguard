# FerrisGuard architecture

FerrisGuard is a **Rust reverse proxy** built on [Axum](https://github.com/tokio-rs/axum) and [Tokio](https://tokio.rs/). It terminates HTTP from clients, runs **input guardrails** on JSON bodies, forwards to an **Ollama-compatible upstream**, then runs **output sanitization** on the response body before returning it.

For planned features and sequencing, see [ROADMAP.md](ROADMAP.md).

---

## High-level request flow

Non-streaming `POST /api/*` requests today follow this pipeline:

```mermaid
sequenceDiagram
    participant C as Client
    participant P as FerrisGuard
    participant G as guardrail
    participant U as upstream
    participant S as sanitize

    C->>P: POST JSON body to /api route
    Note over P: Parse body to Value. Invalid JSON returns 400 and stops.
    P->>G: analyze_incoming_json
    Note over G: Rejection returns 400 and stops before upstream.
    G-->>P: ok
    P->>U: forward to upstream URL
    Note over P,U: Includes path query body and allowlisted headers.
    U-->>P: HTTP status headers and body
    Note over P: Read full body decode UTF-8. Upstream or encoding errors return 502 or 500.
    P->>S: sanitize_response_text
    S-->>P: sanitized text
    P-->>C: response with upstream status and Content-Type
```

**Notes:** If the upstream request fails or the response body cannot be read, the client gets **502**; if the body is not valid UTF-8 after upstream success, **500**—see `AppError` in `src/error.rs`. Streaming responses (`text/event-stream`) are not implemented yet; buffering the full upstream body simplifies sanitization for the current codebase.

---

## Runtime layout

| Piece | Role |
|--------|------|
| `src/main.rs` | Thin binary entrypoint; calls `ferrisguard::run()`. |
| `src/lib.rs` | Loads `Config`, builds `AppState`, creates the router, binds `TcpListener`, runs `axum::serve`. |
| `src/config.rs` | Environment-driven settings (`FERRISGUARD_BIND`, `FERRISGUARD_UPSTREAM`). |
| `src/state.rs` | `AppState`: shared `reqwest::Client` and upstream base `Url`. |
| `src/routes/` | HTTP routing: `POST /api/{*rest}` → `ollama_proxy`. |
| `src/guardrail/` | Pre-upstream inspection of parsed JSON (`serde_json::Value`). |
| `src/upstream/` | Merge client path/query with upstream base; forward method, selected headers, body. |
| `src/sanitize/` | Post-upstream transformation of response **text** before returning to the client. |
| `src/error.rs` | `AppError` mapping to HTTP responses. |
| `src/models/` | Shared types (evolve as APIs solidify). |

---

## Configuration

- **`FERRISGUARD_BIND`**: Socket address to listen on (default `0.0.0.0:8080`).
- **`FERRISGUARD_UPSTREAM`**: Base URL of the Ollama-compatible service (default `http://127.0.0.1:11434`).

The client’s request path and query string are applied relative to that base when forwarding.

---

## Extension points (current code)

1. **Input**: `guardrail::analyze_incoming_json` — intended place for policy, pattern checks, future structured transforms of the JSON before forward.
2. **Output**: `sanitize::sanitize_response_text` — intended place for redaction, DLP-style rules, and (later) streaming-aware incremental processing.

Keep these boundaries stable as features from the roadmap land (observability, semantic checks, plugins, etc.); new capabilities should compose through or beside them rather than bypassing the pipeline.

---

## Known limitations (intentional today)

- Full response buffering only; **no streaming** through sanitization.
- Guardrail is effectively a **no-op** until rules are implemented.
- Sanitizer is a **pass-through** until redaction is implemented.
- Forwarded headers are a **minimal allowlist**; tuning (timeouts, hop-by-hop stripping) is future work—see `src/upstream/mod.rs`.

---

## Related documentation

- [ROADMAP.md](ROADMAP.md) — phased product direction.
