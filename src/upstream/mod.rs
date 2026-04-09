use bytes::Bytes;
use http::header::HeaderMap;
use http::{Method, Uri};
use reqwest::Url;

use crate::error::AppError;
use crate::state::AppState;

/// Merge request path and query from the client `Uri` onto the configured upstream base.
pub fn upstream_request_url(base: &Url, req_uri: &Uri) -> Result<Url, AppError> {
    let mut dest = base.clone();
    dest.set_path(req_uri.path());
    dest.set_query(req_uri.query());
    Ok(dest)
}

/// Forward headers that are safe to pass to the local upstream (no hop-by-hop).
fn copy_forwardable_headers(incoming: &HeaderMap) -> reqwest::header::HeaderMap {
    let mut out = reqwest::header::HeaderMap::new();
    for name in ["content-type", "accept", "authorization", "user-agent"] {
        if let Some(val) = incoming.get(name) {
            if let Ok(hname) = reqwest::header::HeaderName::from_bytes(name.as_bytes()) {
                out.insert(hname, val.clone());
            }
        }
    }
    out
}

/// Forward the request to the upstream server and return the raw [`reqwest::Response`].
///
/// TODO: Tune forwarded headers (e.g. strip `Connection`), timeouts, and streaming.
pub async fn forward(
    state: &AppState,
    req_uri: &Uri,
    method: &Method,
    headers: &HeaderMap,
    body: Bytes,
) -> Result<reqwest::Response, AppError> {
    let url = upstream_request_url(&state.upstream, req_uri)?;
    let req_headers = copy_forwardable_headers(headers);

    state
        .client
        .request(method.clone(), url)
        .headers(req_headers)
        .body(body)
        .send()
        .await
        .map_err(AppError::UpstreamRequest)
}
