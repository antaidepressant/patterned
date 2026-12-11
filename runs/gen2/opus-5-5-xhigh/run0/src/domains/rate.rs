use std::fmt;

use rust_decimal::Decimal;

use super::Value;

/// An error of [`Rate::new`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Error {
    NotPositive,
}

/// The price of one unit of the base currency in another currency.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Rate(Decimal);

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotPositive => "an exchange rate is more than 0",
        })
    }
}

impl std::error::Error for Error {}

impl Value for Rate {
    type Error = Error;
    type Inner = Decimal;

    fn get(&self) -> &Decimal {
        &self.0
    }

    fn new(inner: Decimal) -> Result<Self, Error> {
        // REVIEW 7: A rate is more than 0, and it keeps the scale of its decimal, so that `1.10` stays `1.10` and does not become `1.1`.
        if inner <= Decimal::ZERO {
            return Err(Error::NotPositive);
        }
        Ok(Self(inner))
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::{Error, Rate};
    use crate::domains::Value as _;

    #[test]
    fn verbatim_rate_new() {
        assert_eq!(
            Rate::new(Decimal::new(1175, 3)),
            Ok(Rate(Decimal::new(1175, 3)))
        );
        assert_eq!(Rate::new(Decimal::ZERO), Err(Error::NotPositive));
    }
}
