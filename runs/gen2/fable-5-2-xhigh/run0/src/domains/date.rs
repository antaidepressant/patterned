use std::convert::Infallible;

use crate::domains::Value;

/// A calendar date.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Date(time::Date);

impl Value for Date {
    type Error = Infallible;
    type Inner = time::Date;

    fn get(&self) -> &time::Date {
        &self.0
    }

    // REVIEW 15: A date has no invariant of its own, because each `time::Date` is a date of the calendar.
    fn new(inner: time::Date) -> Result<Self, Infallible> {
        Ok(Self(inner))
    }
}

#[cfg(test)]
#[rustfmt::skip::macros(date)]
mod tests {
    use time::macros::date;

    use super::*;

    #[test]
    fn verbatim_date_get() {
        assert_eq!(Date(date!(2025-12-31)).get(), &date!(2025-12-31));
    }

    #[test]
    fn verbatim_date_new() {
        assert_eq!(Date::new(date!(2025-12-31)), Ok(Date(date!(2025-12-31))));
    }
}
