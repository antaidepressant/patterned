use std::collections::BTreeMap;

use serde::Deserialize;
use serde_with::serde_as;

use super::{
    currency::Currency,
    exchange_rates::ExchangeRates,
    format::{Canonical, Serde, rate::JsonNumber, rate_date::Iso},
    rate::Rate,
    rate_date::RateDate,
};

// REVIEW 9: The DTO reads `base` and the keys of `rates` as canonical codes, `date` as ISO 8601 and each rate as an exact JSON number; it does not read `amount`, because the request sets no amount, and the API then gives the rates for 1 unit of `base`.
/// A response of the endpoint `/v1/<date>` of the Frankfurter API.
#[serde_as]
#[derive(Deserialize)]
pub(crate) struct RatesResponse {
    #[serde_as(as = "Serde<Canonical>")]
    base: Currency,
    #[serde_as(as = "Serde<Iso>")]
    date: RateDate,
    #[serde_as(as = "BTreeMap<Serde<Canonical>, Serde<JsonNumber>>")]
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

#[cfg(test)]
mod tests {
    use super::RatesResponse;
    use crate::domains::exchange_rates::ExchangeRates;

    #[test]
    fn verbatim_exchange_rates_from() -> Result<(), serde_json::Error> {
        let response: RatesResponse = serde_json::from_str(
            r#"{"amount":1.0,"base":"EUR","date":"2025-12-31","rates":{"USD":1.175,"IDR":19640.83}}"#,
        )?;
        assert_eq!(
            format!("{:?}", ExchangeRates::from(response)),
            r#"ExchangeRates { base: Currency("EUR"), date: RateDate(2025-12-31), rates: {Currency("IDR"): Rate(19640.83), Currency("USD"): Rate(1.175)} }"#
        );
        Ok(())
    }
}
