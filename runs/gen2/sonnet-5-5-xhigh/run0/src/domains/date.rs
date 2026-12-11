use std::convert::Infallible;

use super::Value;

/// A calendar date.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Date(jiff::civil::Date);

impl Value for Date {
    type Error = Infallible;
    type Inner = jiff::civil::Date;

    fn get(&self) -> &jiff::civil::Date {
        &self.0
    }

    fn new(inner: jiff::civil::Date) -> Result<Self, Infallible> {
        Ok(Self(inner))
    }
}
