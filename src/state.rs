use reqwest::Client;
use url::Url;

/// Shared application state: HTTP client and upstream base URL.
#[derive(Clone)]
pub struct AppState {
    pub client: Client,
    pub upstream: Url,
}

impl AppState {
    pub fn new(upstream: Url) -> Result<Self, reqwest::Error> {
        let client = Client::builder().build()?;
        Ok(Self { client, upstream })
    }
}
