# FerrisGuard roadmap

This document describes **directional priorities**, not commitments or dates. Granular work should live in issues and milestones.

For the current codebase layout and request pipeline, see [ARCHITECTURE.md](ARCHITECTURE.md).

---

## Principles

- **Ship a solid proxy core first** (correct forwarding, streaming parity, observable guardrail and sanitize hooks) before heavy ML or plugin runtimes.
- **Prefer actionable telemetry** over raw log volume: every event should answer what happened, which policy applied, and what changed.
- **Policy changes are operator-visible**: load-shedding, strict mode, or any bypass must be explicit, configurable, and auditable—not silent surprises.

---

## Phase 1 — Core product parity

Goals: match what clients expect from an Ollama-compatible proxy and make guardrails and sanitization real (not placeholders).

| Theme | Notes |
|--------|--------|
| **Streaming responses** | Many clients assume streamed `/api/*` behavior; parity unlocks real-world adoption. |
| **Request guardrails** | Move from permissive checks to configurable, testable rules with clear allow/block/modify outcomes. |
| **Response sanitization** | Move from pass-through to real redaction paths (see Phase 2 for NER and richer DLP). |
| **Policy-as-code** | Versioned, git-friendly configuration (rule packs, reproducible deploys); avoid “only editable in the UI” as the sole source of truth. |

---

## Phase 2 — Observability and output safety

Goals: security intelligence for operators and credible DLP-style output handling.

### Observability and web UI (foundational)

- **Event taxonomy**: classify incidents (e.g., prompt injection patterns, role-play attempts, obfuscation) so the UI is actionable, not a log tail.
- **Drill-down**: show before/after for prompts—original payload, which guardrail matched, and how the request was modified or blocked.
- **Performance visibility**: surface per-stage latency (e.g., regex vs semantic checks) **as measured in your deployment**. Avoid promising “sub-millisecond” globally; targets depend on hardware and rule set.

Optional later in this phase:

- **Threat-oriented visualizations** (e.g., maps or cluster views) once the event model and volume story are clear.

### Response sanitization and PII

- **Redaction**: patterns and pipelines for secrets, financial identifiers, and other sensitive tokens; evolve toward **NER** (lightweight local model or hybrid regex+model) where precision matters.
- **“Hallucination flags” (exploratory)**: treat as **narrow, testable** signals first (e.g., domain-specific factual checks or citation modes)—not vague “certainty” scoring for all prose.

---

## Phase 3 — Semantic guardrails

Goals: catch attacks that regex misses; accept operational cost (embedding + vector store + latency).

| Step | Notes |
|------|--------|
| **Embeddings + similarity** | Integrate a vector store (e.g., Qdrant, Milvus, or managed equivalent). Store embeddings of known malicious or policy-violating prompts; block or escalate on high similarity even when wording differs. |
| **Semantic response cache (later)** | Cache safe responses for repeated queries to reduce upstream load. **Design for abuse**: cache poisoning, personalization leaks, and tenant isolation must be explicit in the threat model before enabling broadly. |

---

## Phase 4 — Red-teaming and assurance

Goals: reproducible adversarial testing tied to the same policies the proxy enforces.

| Step | Notes |
|------|--------|
| **CLI and artifacts first** | Saved fuzz runs, configs, and machine-readable results integrate with CI and git before—or in parallel with—a full dashboard. |
| **Dashboard console** | One-click (or scheduled) multi-turn adversarial runs against the configured upstream. |
| **Reporting** | Markdown or PDF summaries: weak spots, suggested rule changes, links to replay payloads. |

---

## Phase 5 — Scale, plugins, and enterprise-adjacent features

### WASM plugin architecture

- **Why later**: needs a stable internal extension contract, sandboxing, versioning, crash isolation, and a distribution story. Enables user logic (Rust, Go, C++, etc.) at near-native speed without rebuilding the main binary—**after** the core API is stable.

### Circuit breaker and load protection

- **Rate limiting and quotas**: protect GPUs and upstreams from abuse and accidental storms.
- **Backpressure and timeouts**: predictable degradation under load.
- **Strict vs bypass behavior**: **operator-selected** profiles with audit logs—not silent automatic bypass that violates compliance expectations.

### Optional / longer horizon

- **Multi-tenant concerns**: API keys, tenancy-scoped policies, and audit exports if targeting teams or hosted deployments.
- **Supply chain**: SBOMs, signed release artifacts, and reproducible builds as part of security positioning (not necessarily user-facing features).

---

## How to contribute

Open an issue for a concrete slice of work (e.g., “streaming for `/api/generate`”, “event schema for guardrail decisions”). Large themes in this roadmap should break down into those issues before implementation.
