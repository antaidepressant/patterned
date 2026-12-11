use std::collections::BTreeMap;

use crate::domains::{currency::Currency, date::Date, rate::Rate};

/// The exchange rates of one date: the rate of each currency for the base currency.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Rates {
    pub(crate) base: Currency,
    pub(crate) date: Date,
    pub(crate) rates: BTreeMap<Currency, Rate>,
}
