use std::{fmt, sync::Arc};

use clients_http::HttpClient;

use crate::domains::{
    exchange_rates::ExchangeRates,
    format::{Viewable as _, rate_date::Iso},
    rate_date::RateDate,
    rates_response::RatesResponse,
};

const BASE_URL: &str = "https://api.frankfurter.dev/v1";

/// An error of a request to the Frankfurter API.
#[derive(Debug)]
pub(crate) enum Error {
    Http(clients_http::Error),
    Json(serde_json::Error),
}

/// The Frankfurter API for the reference rates of the European Central Bank.
pub(crate) struct Frankfurter {
    http: Arc<HttpClient>,
}

impl Frankfurter {
    pub(crate) fn new(http: Arc<HttpClient>) -> Self {
        Self { http }
    }

    /// Gets the exchange rates of a day, with the euro as the base currency.
    pub(crate) fn rates(&self, date: &RateDate) -> Result<ExchangeRates, Error> {
        // REVIEW 11: The application accepts the date of the response also when it differs from `date`, because the API then gives the rates of the last working day before `date`.
        let url = format!("{BASE_URL}/{}", date.view(Iso));
        let body = self.http.get(&url).map_err(Error::Http)?;
        let response: RatesResponse = serde_json::from_slice(&body).map_err(Error::Json)?;
        Ok(response.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http(error) => {
                write!(
                    formatter,
                    "the request to the Frankfurter API failed: {error}"
                )
            }
            Self::Json(error) => {
                write!(
                    formatter,
                    "the response of the Frankfurter API is not valid: {error}"
                )
            }
        }
    }
}

impl std::error::Error for Error {}
