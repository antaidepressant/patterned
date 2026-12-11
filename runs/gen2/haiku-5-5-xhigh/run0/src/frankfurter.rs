use std::{fmt, time::Duration};

use crate::domains::{
    date::{GermanDate, IsoDate, RateDate},
    format::Encode,
    table::RateTable,
};

const BASE_URL: &str = "https://api.frankfurter.dev/v1";
const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug)]
pub(super) enum FetchError {
    Date {
        actual: RateDate,
        expected: RateDate,
    },
    Http(ureq::Error),
    Json(serde_json::Error),
}

/// Fetches the rates of one day from the Frankfurter API.
pub(super) struct Frankfurter {
    agent: ureq::Agent,
}

impl Frankfurter {
    // REVIEW 6: The 10-second timeout is transport policy, but one request does not justify the clients-rust layer.
    pub(super) fn new() -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build();
        Self {
            agent: ureq::Agent::new_with_config(config),
        }
    }

    pub(super) fn rates(&self, date: &RateDate) -> Result<RateTable, FetchError> {
        let Ok(day) = IsoDate.encode(date);
        let url = format!("{BASE_URL}/{day}");
        let mut response = self.agent.get(&url).call().map_err(FetchError::Http)?;
        let body = response
            .body_mut()
            .read_to_string()
            .map_err(FetchError::Http)?;
        let table = RateTable::from_json(&body).map_err(FetchError::Json)?;
        // REVIEW 7: A response with another date than requested is an error here, because the API answers with an earlier business day.
        if table.date != *date {
            return Err(FetchError::Date {
                actual: table.date,
                expected: *date,
            });
        }
        Ok(table)
    }
}

impl fmt::Display for FetchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Date { actual, expected } => {
                let Ok(actual) = GermanDate.encode(actual);
                let Ok(expected) = GermanDate.encode(expected);
                write!(
                    formatter,
                    "the API returned the rates of {actual}, not of {expected}"
                )
            }
            Self::Http(error) => write!(formatter, "the HTTP request failed: {error}"),
            Self::Json(error) => write!(formatter, "the response is not valid JSON: {error}"),
        }
    }
}

impl std::error::Error for FetchError {}
