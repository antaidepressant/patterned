mod german;
mod json_number;

use std::fmt;

pub(crate) use self::german::German;
pub(in crate::domains) use self::json_number::JsonNumber;
use crate::domains::rate;

/// An error of a format of [`rate::Rate`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Error {
    Decimal,
    Invariant(rate::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decimal => formatter.write_str(
                "an exchange rate is a decimal number with at most 28 decimal places and no exponent",
            ),
            Self::Invariant(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for Error {}
