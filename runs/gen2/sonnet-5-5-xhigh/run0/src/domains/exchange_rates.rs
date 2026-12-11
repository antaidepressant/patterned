use std::{collections::BTreeMap, fmt};

use super::{
    currency::Currency,
    date::Date,
    format::{self, Canonical, Viewable},
    rate::Rate,
};

/// The exchange rates of one day: for each currency, the amount that one unit of the base currency buys.
pub(crate) struct ExchangeRates {
    pub(super) base: Currency,
    pub(super) date: Date,
    pub(super) rates: BTreeMap<Currency, Rate>,
}

impl fmt::Display for ExchangeRates {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // REVIEW 11: the report has a German heading with the date, and then one line `1 <base> = <rate> <currency>` for each currency in the order of the codes.
        write!(
            formatter,
            "Wechselkurse vom {}",
            self.date.view(format::date::German)
        )?;
        for (currency, rate) in &self.rates {
            write!(
                formatter,
                "\n1 {} = {} {}",
                self.base.view(Canonical),
                rate.view(format::rate::German),
                currency.view(Canonical)
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::RatesResponse;

    #[test]
    fn verbatim_exchange_rates_fmt() {
        let response: RatesResponse = serde_json::from_str(
            r#"{"amount":1.0,"base":"EUR","date":"2025-12-31","rates":{"IDR":19640.83,"JPY":184.09,"USD":1.175}}"#,
        )
        .unwrap();
        assert_eq!(
            ExchangeRates::from(response).to_string(),
            "Wechselkurse vom 31.12.2025\n1 EUR = 19.640,83 IDR\n1 EUR = 184,09 JPY\n1 EUR = 1,175 USD"
        );
    }
}
