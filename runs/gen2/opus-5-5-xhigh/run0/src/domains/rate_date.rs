use std::convert::Infallible;

use jiff::civil::Date;

use super::Value;

/// The day of a set of exchange rates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RateDate(Date);

impl Value for RateDate {
    type Error = Infallible;
    type Inner = Date;

    fn get(&self) -> &Date {
        &self.0
    }

    fn new(inner: Date) -> Result<Self, Infallible> {
        Ok(Self(inner))
    }
}
