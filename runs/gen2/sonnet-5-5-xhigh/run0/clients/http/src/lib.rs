#![expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the clients layer builds each client"
)]

use std::{fmt, sync::Arc, time::Duration};

const TIMEOUT: Duration = Duration::from_secs(30);

/// The HTTP client of the application.
pub struct Client {
    agent: ureq::Agent,
}

/// The error of a request.
#[derive(Debug)]
pub enum Error {
    Status(u16),
    Transport(String),
}

impl Client {
    /// Fetches `url` with a GET request, and returns the body as text.
    pub fn get_text(&self, url: &str) -> Result<String, Error> {
        Ok(self.agent.get(url).call()?.into_body().read_to_string()?)
    }

    /// Builds a client that allows HTTPS only and stops each request after 30 seconds.
    pub fn new() -> Arc<Self> {
        // REVIEW 1: the policy of the transport is HTTPS only, the default roots of `ureq` and a global timeout of 30 seconds, without a middleware.
        let config = ureq::Agent::config_builder()
            .https_only(true)
            .timeout_global(Some(TIMEOUT))
            .build();
        Arc::new(Self {
            agent: ureq::Agent::new_with_config(config),
        })
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Status(code) => write!(formatter, "the server answered with the status {code}"),
            Self::Transport(message) => write!(formatter, "the request failed: {message}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<ureq::Error> for Error {
    fn from(error: ureq::Error) -> Self {
        match error {
            ureq::Error::StatusCode(code) => Self::Status(code),
            other => Self::Transport(other.to_string()),
        }
    }
}
