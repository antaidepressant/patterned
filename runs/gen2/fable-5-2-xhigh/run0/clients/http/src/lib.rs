//! The HTTP client of the application.

#![expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the clients layer builds each client"
)]

use std::time::Duration;

pub use reqwest::Error;

/// An HTTP client with the HTTP policy of the application. Each clone uses the same connection pool.
#[derive(Clone, Debug)]
pub struct Client(reqwest::Client);

/// A request of a [`Client`].
#[derive(Debug)]
pub struct RequestBuilder(reqwest::RequestBuilder);

impl Client {
    // REVIEW 4: Each request has a time limit of 30 seconds, from its start to the end of the response body.
    const TIMEOUT: Duration = Duration::from_secs(30);

    /// Starts a GET request to `url`.
    pub fn get(&self, url: &str) -> RequestBuilder {
        RequestBuilder(self.0.get(url))
    }

    /// Builds the client.
    pub fn new() -> Result<Self, Error> {
        reqwest::Client::builder()
            // REVIEW 5: The client sends each request only through HTTPS.
            .https_only(true)
            .timeout(Self::TIMEOUT)
            .build()
            .map(Self)
    }
}

impl RequestBuilder {
    /// Sends the request.
    pub async fn send(self) -> Result<reqwest::Response, Error> {
        self.0.send().await
    }
}
