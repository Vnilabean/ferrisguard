# FerrisGuard

FerrisGuard is a small Rust reverse proxy that sits in front of an Ollama-compatible upstream.
It gives you one place to enforce request guardrails and sanitize model output before returning data to clients.

## What It Does

- Accepts `POST` requests on `/api/*`
- Parses incoming JSON and runs guardrail checks before forwarding
- Forwards requests to an upstream base URL (default: `http://127.0.0.1:11434`)
- Reads upstream responses, sanitizes response text, and returns the original status/content type

Current state:

- Guardrail analysis is wired in but currently permissive
- Response sanitization is wired in but currently pass-through
- Streaming responses are not implemented yet

## Documentation

- [Roadmap](docs/ROADMAP.md) — phased priorities and principles
- [Architecture](docs/ARCHITECTURE.md) — how the proxy is structured and how requests flow

Use issues for concrete tasks and milestones.

## Requirements

- Rust (stable toolchain)
- A running Ollama-compatible upstream service

## Configuration

Environment variables:

- `FERRISGUARD_BIND` (default: `0.0.0.0:8080`)
- `FERRISGUARD_UPSTREAM` (default: `http://127.0.0.1:11434`)

Example:

```bash
export FERRISGUARD_BIND=127.0.0.1:8080
export FERRISGUARD_UPSTREAM=http://127.0.0.1:11434
```

## Run

```bash
cargo run
```

The server listens on `http://<FERRISGUARD_BIND>`.

## Example Request

```bash
curl -sS http://127.0.0.1:8080/api/generate \
  -H 'content-type: application/json' \
  -d '{
    "model": "llama3",
    "prompt": "Explain Rust ownership in one paragraph.",
    "stream": false
  }'
```

## Notes for Development

- Implement request checks in `src/guardrail/mod.rs`
- Implement redaction logic in `src/sanitize/mod.rs`
- Route handling lives in `src/routes/proxy.rs`
- Upstream forwarding logic lives in `src/upstream/mod.rs`
