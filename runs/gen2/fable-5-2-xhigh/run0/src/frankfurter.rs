use std::fmt;

use clients_http::Client;

use crate::domains::{
    date::Date,
    format::{Viewable as _, date::Iso},
    frankfurter::RatesResponse,
    rates::Rates,
};

#[derive(Debug)]
pub(crate) enum Error {
    Decode(serde_json::Error),
    Http(clients_http::Error),
}

/// A client of the Frankfurter API.
pub(crate) struct Frankfurter {
    client: Client,
}

impl Frankfurter {
    const BASE_URL: &str = "https://api.frankfurter.dev/v1";

    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    // REVIEW 10: The function does not compare the date of the response with `date`, and the API gives the rates of the last day with rates when `date` has none.
    /// Fetches the exchange rates of `date`.
    pub(crate) async fn rates(&self, date: &Date) -> Result<Rates, Error> {
        let response = self.client.get(&Self::url(date)).send().await?;
        // REVIEW 11: Each status that is not a success is an error, and the error does not show the message of the API.
        let body = response.error_for_status()?.bytes().await?;
        Ok(serde_json::from_slice::<RatesResponse>(&body)?.into())
    }

    fn url(date: &Date) -> String {
        format!("{}/{}", Self::BASE_URL, date.view(Iso))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Decode(_) => "the response of the Frankfurter API has an unknown form",
            Self::Http(_) => "the request to the Frankfurter API failed",
        })
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            Self::Http(error) => Some(error),
        }
    }
}

impl From<clients_http::Error> for Error {
    fn from(error: clients_http::Error) -> Self {
        Self::Http(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Decode(error)
    }
}

#[cfg(test)]
#[rustfmt::skip::macros(date)]
mod tests {
    use time::macros::date;

    use super::*;
    use crate::domains::Value as _;

    #[test]
    fn verbatim_frankfurter_url() {
        let Ok(date) = Date::new(date!(2025-12-31));
        assert_eq!(
            Frankfurter::url(&date),
            "https://api.frankfurter.dev/v1/2025-12-31"
        );
    }
}
