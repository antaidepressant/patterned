use std::fmt;

use crate::domains::{
    exchange_rates::ExchangeRates,
    format::{Canonical, Viewable as _, rate, rate_date},
};

/// The exchange rates as a text in the German standard format.
pub(crate) struct Report<'a> {
    rates: &'a ExchangeRates,
}

impl<'a> Report<'a> {
    pub(crate) fn new(rates: &'a ExchangeRates) -> Self {
        Self { rates }
    }
}

impl fmt::Display for Report<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // REVIEW 14: The report has a German heading with the date and the base currency, then one line for each currency in alphabetical order, with the rates aligned on the right.
        writeln!(
            formatter,
            "Wechselkurse vom {} für 1 {}",
            self.rates.date.view(rate_date::German),
            self.rates.base.view(Canonical)
        )?;
        let lines: Vec<_> = self
            .rates
            .rates
            .iter()
            .map(|(currency, rate)| (currency, rate.view(rate::German).to_string()))
            .collect();
        let width = lines.iter().map(|(_, rate)| rate.len()).max().unwrap_or(0);
        for (currency, rate) in lines {
            writeln!(formatter, "{} {rate:>width$}", currency.view(Canonical))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use jiff::civil;
    use rust_decimal::Decimal;

    use super::Report;
    use crate::domains::{
        Value as _, currency::Currency, exchange_rates::ExchangeRates, rate::Rate,
        rate_date::RateDate,
    };

    #[test]
    fn verbatim_report_fmt() -> Result<(), Box<dyn std::error::Error>> {
        let rates = ExchangeRates {
            base: Currency::new("EUR".to_owned())?,
            date: RateDate::new(civil::date(2025, 12, 31))?,
            rates: BTreeMap::from([
                (
                    Currency::new("USD".to_owned())?,
                    Rate::new(Decimal::new(1175, 3))?,
                ),
                (
                    Currency::new("IDR".to_owned())?,
                    Rate::new(Decimal::new(1964083, 2))?,
                ),
            ]),
        };
        assert_eq!(
            Report::new(&rates).to_string(),
            "Wechselkurse vom 31.12.2025 für 1 EUR\nIDR 19.640,83\nUSD     1,175\n"
        );
        Ok(())
    }
}
