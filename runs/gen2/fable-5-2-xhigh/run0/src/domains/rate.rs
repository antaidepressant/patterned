use std::fmt;

use rust_decimal::Decimal;

use crate::domains::Value;

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Error {
    Sign,
    TrailingZeros,
}

/// An exchange rate: the price of one unit of the base currency in a second currency.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Rate(Decimal);

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Sign => "an exchange rate is more than zero",
            Self::TrailingZeros => "the fraction of an exchange rate has no trailing zero",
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

    // REVIEW 16: The invariants of an exchange rate: more than zero, and no trailing zero in the fraction.
    fn new(inner: Decimal) -> Result<Self, Error> {
        if inner <= Decimal::ZERO {
            return Err(Error::Sign);
        }
        if inner.normalize().scale() != inner.scale() {
            return Err(Error::TrailingZeros);
        }
        Ok(Self(inner))
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::dec;

    use super::*;

    #[test]
    fn verbatim_error_fmt() {
        assert_eq!(
            Error::Sign.to_string(),
            "an exchange rate is more than zero"
        );
        assert_eq!(
            Error::TrailingZeros.to_string(),
            "the fraction of an exchange rate has no trailing zero"
        );
    }

    #[test]
    fn verbatim_rate_get() {
        assert_eq!(Rate(dec!(1.175)).get(), &dec!(1.175));
    }

    #[test]
    fn verbatim_rate_new() {
        assert_eq!(Rate::new(dec!(1.175)), Ok(Rate(dec!(1.175))));
        assert_eq!(Rate::new(dec!(0)), Err(Error::Sign));
        assert_eq!(Rate::new(dec!(1.1750)), Err(Error::TrailingZeros));
    }
}
