//! FerrisGuard: reverse proxy with input guardrails and output sanitization.

pub mod config;
pub mod error;
pub mod guardrail;
pub mod models;
pub mod routes;
pub mod sanitize;
pub mod state;
pub mod upstream;

pub use error::AppError;

use crate::config::Config;
use crate::routes::router;
use crate::state::AppState;
use axum::serve;
use std::net::SocketAddr;
use tokio::net::TcpListener;

/// Load configuration, bind the listener, and run the Axum server until shutdown.
pub async fn run() -> Result<(), std::io::Error> {
    let config = Config::from_env();
    let addr: SocketAddr = config.bind;
    let state = AppState::new(config.upstream).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("failed to build HTTP client: {e}"),
        )
    })?;

    let app = router(state);
    let listener = TcpListener::bind(addr).await?;
    eprintln!("FerrisGuard listening on http://{addr}");
    serve(listener, app).await
}
