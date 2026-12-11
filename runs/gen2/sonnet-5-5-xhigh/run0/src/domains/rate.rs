use std::fmt;

use super::Value;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Error {
    Range,
}

/// An exchange rate: the amount of a currency that one unit of the base currency buys.
// REVIEW 5: the inner value of a rate is an `f64`, which is exact enough because the application does no arithmetic with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rate(f64);

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Range => "a rate is a finite number above zero",
        })
    }
}

impl std::error::Error for Error {}

impl Value for Rate {
    type Error = Error;
    type Inner = f64;

    fn get(&self) -> &f64 {
        &self.0
    }

    fn new(inner: f64) -> Result<Self, Error> {
        // REVIEW 6: the invariant of a rate is a finite number above zero.
        if inner.is_finite() && inner > 0.0 {
            Ok(Self(inner))
        } else {
            Err(Error::Range)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_rate_new() {
        assert_eq!(Rate::new(1.175), Ok(Rate(1.175)));
        assert_eq!(Rate::new(0.0), Err(Error::Range));
        assert_eq!(Rate::new(f64::NAN), Err(Error::Range));
    }
}
