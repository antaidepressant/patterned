use std::collections::BTreeMap;

use super::{currency::Currency, rate::Rate, rate_date::RateDate};

/// The exchange rates of one day for one base currency.
#[derive(Debug)]
pub(crate) struct ExchangeRates {
    pub(crate) base: Currency,
    pub(crate) date: RateDate,
    pub(crate) rates: BTreeMap<Currency, Rate>,
}
