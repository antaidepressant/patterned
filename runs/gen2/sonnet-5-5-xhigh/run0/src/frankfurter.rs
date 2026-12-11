use std::{fmt, sync::Arc};

use clients_http::Client;

use crate::domains::{ExchangeRates, RatesResponse};

// REVIEW 12: the date of the request is a fixed part of this URL of the API `v1`, which the API has marked as deprecated, and it is no `Date`.
const URL: &str = "https://api.frankfurter.dev/v1/2025-12-31";

#[derive(Debug)]
pub(crate) enum Error {
    Client(clients_http::Error),
    Response(serde_json::Error),
}

/// The Frankfurter API for exchange rates.
pub(crate) struct Frankfurter {
    client: Arc<Client>,
}

impl Frankfurter {
    /// Fetches the exchange rates for 2025-12-31.
    pub(crate) fn fetch_rates(&self) -> Result<ExchangeRates, Error> {
        let body = self.client.get_text(URL)?;
        Ok(serde_json::from_str::<RatesResponse>(&body)?.into())
    }

    pub(crate) fn new(client: Arc<Client>) -> Self {
        Self { client }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Client(error) => write!(formatter, "cannot fetch the rates: {error}"),
            Self::Response(error) => {
                write!(formatter, "cannot read the response of the server: {error}")
            }
        }
    }
}

impl std::error::Error for Error {}

impl From<clients_http::Error> for Error {
    fn from(error: clients_http::Error) -> Self {
        Self::Client(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Response(error)
    }
}
