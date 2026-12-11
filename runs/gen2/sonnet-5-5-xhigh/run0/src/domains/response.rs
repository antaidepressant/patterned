use std::collections::BTreeMap;

use serde::Deserialize;
use serde_with::serde_as;

use super::{
    currency::Currency,
    date::Date,
    exchange_rates::ExchangeRates,
    format::{Canonical, Serde, date::Iso},
    rate::Rate,
};

/// The response of the Frankfurter API for the rates of one day.
// REVIEW 10: the formats of the fields are the raw forms of the Frankfurter API: a code as text, the date as ISO text and a rate as a JSON number.
#[serde_as]
#[derive(Deserialize)]
pub(crate) struct RatesResponse {
    #[serde_as(as = "Serde<Canonical>")]
    base: Currency,
    #[serde_as(as = "Serde<Iso>")]
    date: Date,
    #[serde_as(as = "BTreeMap<Serde<Canonical>, Serde<Canonical>>")]
    rates: BTreeMap<Currency, Rate>,
}

impl From<RatesResponse> for ExchangeRates {
    fn from(response: RatesResponse) -> Self {
        Self {
            base: response.base,
            date: response.date,
            rates: response.rates,
        }
    }
}
