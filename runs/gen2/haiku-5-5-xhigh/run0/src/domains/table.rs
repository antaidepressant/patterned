use std::collections::BTreeMap;

use serde::Deserialize;
use serde_with::serde_as;

use super::{
    currency::CurrencyCode,
    date::{IsoDate, RateDate},
    format::{Canonical, Serde},
    rate::Rate,
};

/// The rates of one base currency on one day.
#[derive(Debug)]
pub(crate) struct RateTable {
    pub(crate) base: CurrencyCode,
    pub(crate) date: RateDate,
    pub(crate) rates: BTreeMap<CurrencyCode, Rate>,
}

// REVIEW 4: The DTO reads the base, the date and the rates of the API, and ignores the amount field.
#[serde_as]
#[derive(Deserialize)]
struct Response {
    #[serde_as(as = "Serde<Canonical>")]
    base: CurrencyCode,
    #[serde_as(as = "Serde<IsoDate>")]
    date: RateDate,
    #[serde_as(as = "BTreeMap<Serde<Canonical>, Serde<Canonical>>")]
    rates: BTreeMap<CurrencyCode, Rate>,
}

impl RateTable {
    pub(crate) fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str::<Response>(text).map(Self::from)
    }
}

impl From<Response> for RateTable {
    fn from(response: Response) -> Self {
        Self {
            base: response.base,
            date: response.date,
            rates: response.rates,
        }
    }
}
