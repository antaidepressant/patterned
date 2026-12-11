//! The HTTP client of the application.

#![expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the clients layer builds each client"
)]

use std::{fmt, sync::Arc, time::Duration};

use ureq::Agent;

/// An error of a request.
#[derive(Debug)]
pub struct Error(ureq::Error);

/// The HTTP client with the policy of the application.
#[derive(Debug)]
pub struct HttpClient {
    agent: Agent,
}

impl HttpClient {
    /// Sends a GET request, and returns the body of the response.
    ///
    /// A response with an error status gives an [`Error`].
    pub fn get(&self, url: &str) -> Result<Vec<u8>, Error> {
        let mut response = self.agent.get(url).call().map_err(Error)?;
        response.body_mut().read_to_vec().map_err(Error)
    }

    /// Builds the client.
    #[must_use]
    pub fn new() -> Arc<Self> {
        // REVIEW 2: The policy of the transport: HTTPS only, a global timeout of 30 seconds, and the defaults of ureq for each other setting.
        let agent = Agent::config_builder()
            .https_only(true)
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .into();
        Arc::new(Self { agent })
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::error::Error for Error {}
