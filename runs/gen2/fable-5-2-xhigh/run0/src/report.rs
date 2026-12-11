use std::fmt;

use crate::domains::{
    format::{Canonical, Viewable as _, date, rate},
    rates::Rates,
};

/// The text of the exchange rates of one date in the German format.
pub(crate) struct Report<'a>(pub(crate) &'a Rates);

// REVIEW 12: The layout of the text: one line with the date, then one line for each rate, sorted by the currency code.
impl fmt::Display for Report<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Rates { base, date, rates } = self.0;
        writeln!(formatter, "{}", date.view(date::Print))?;
        for (currency, rate) in rates {
            // REVIEW 13: The amount `1` of the base currency is a literal, because the request sets no amount, and the API then uses 1.
            writeln!(
                formatter,
                "1 {} = {} {}",
                base.view(Canonical),
                rate.view(rate::Print),
                currency.view(Canonical)
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::frankfurter::RatesResponse;

    #[test]
    fn verbatim_report_fmt() {
        let response = r#"{"base":"EUR","date":"2025-12-31","rates":{"IDR":19640.83,"USD":1.175}}"#;
        let response: RatesResponse = serde_json::from_str(response).unwrap();
        assert_eq!(
            Report(&Rates::from(response)).to_string(),
            "31.12.2025\n1 EUR = 19.640,83 IDR\n1 EUR = 1,175 USD\n"
        );
    }
}
