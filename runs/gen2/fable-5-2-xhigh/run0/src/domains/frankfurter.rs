use std::collections::BTreeMap;

use serde::Deserialize;
use serde_with::serde_as;

use crate::domains::{
    currency::Currency,
    date::Date,
    format::{Canonical, Serde, date::Iso, rate::Number},
    rate::Rate,
    rates::Rates,
};

/// The response of the Frankfurter API with the exchange rates of one date.
// REVIEW 21: The format of each field is the raw form that the Frankfurter API writes, and the DTO does not read the field `amount`.
#[serde_as]
#[derive(Deserialize)]
pub(crate) struct RatesResponse {
    #[serde_as(as = "Serde<Canonical>")]
    base: Currency,
    #[serde_as(as = "Serde<Iso>")]
    date: Date,
    #[serde_as(as = "BTreeMap<Serde<Canonical>, Serde<Number>>")]
    rates: BTreeMap<Currency, Rate>,
}

impl From<RatesResponse> for Rates {
    fn from(response: RatesResponse) -> Self {
        Self {
            base: response.base,
            date: response.date,
            rates: response.rates,
        }
    }
}

#[cfg(test)]
#[rustfmt::skip::macros(date)]
mod tests {
    use rust_decimal::dec;
    use time::macros::date;

    use super::*;
    use crate::domains::Value as _;

    #[test]
    fn verbatim_rates_from() {
        let response = r#"{"amount":1.0,"base":"EUR","date":"2025-12-31","rates":{"ISK":147.20,"USD":1.00000000000000000001}}"#;
        let response: RatesResponse = serde_json::from_str(response).unwrap();
        let currency = |code: &str| Currency::new(code.to_owned()).unwrap();
        let Ok(date) = Date::new(date!(2025-12-31));
        let rates = Rates {
            base: currency("EUR"),
            date,
            rates: BTreeMap::from([
                (currency("ISK"), Rate::new(dec!(147.2)).unwrap()),
                (
                    currency("USD"),
                    Rate::new(dec!(1.00000000000000000001)).unwrap(),
                ),
            ]),
        };
        assert_eq!(Rates::from(response), rates);
    }
}
