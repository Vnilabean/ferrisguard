mod proxy;

use crate::state::AppState;
use axum::Router;
use axum::routing::post;

/// Build the application router with Ollama-shaped API routes.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/{*rest}", post(proxy::ollama_proxy))
        .with_state(state)
}
