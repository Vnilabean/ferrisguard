use std::net::SocketAddr;
use url::Url;

/// Runtime configuration: bind address and upstream Ollama base URL.
#[derive(Debug, Clone)]
pub struct Config {
    pub bind: SocketAddr,
    pub upstream: Url,
}

impl Config {
    /// Load from environment, falling back to defaults.
    ///
    /// - `FERRISGUARD_BIND` — e.g. `127.0.0.1:8080` (default `0.0.0.0:8080`)
    /// - `FERRISGUARD_UPSTREAM` — e.g. `http://127.0.0.1:11434` (default)
    pub fn from_env() -> Self {
        let bind = std::env::var("FERRISGUARD_BIND")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| "0.0.0.0:8080".parse().expect("valid default bind"));

        let upstream = std::env::var("FERRISGUARD_UPSTREAM")
            .ok()
            .and_then(|s| Url::parse(&s).ok())
            .unwrap_or_else(|| {
                Url::parse("http://127.0.0.1:11434").expect("valid default upstream")
            });

        Self { bind, upstream }
    }
}
