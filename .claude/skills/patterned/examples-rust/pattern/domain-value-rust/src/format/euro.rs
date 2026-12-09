mod decimal;
mod truncated;
mod whole_euros;

use std::{convert::Infallible, fmt};

pub use self::{decimal::Decimal, truncated::Truncated, whole_euros::WholeEuros};
use super::{Canonical, Encode};
use crate::euro::Euro;

// HINT: plain error enum; the error choice of the project replaces it
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Precision,
    Range,
    Syntax,
}

#[cfg_attr(feature = "hint-serde", derive(serde::Serialize), serde(untagged))]
pub enum Raw {
    Number(i64),
    Text(String),
}

#[derive(Clone, Copy, Debug)]
pub enum RuntimeFormat {
    Canonical(Canonical),
    Decimal(Decimal),
    // HINT: `RuntimeFormat` would lose precision through this variant
    Truncated(Truncated),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Precision => "the amount needs more precision than the format holds",
            Self::Range => "the amount leaves the range of `Euro`",
            Self::Syntax => "the text is not a decimal amount",
        })
    }
}

impl fmt::Display for Raw {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => write!(formatter, "{number}"),
            Self::Text(text) => formatter.write_str(text),
        }
    }
}

impl Encode<Euro> for RuntimeFormat {
    type Error = Infallible;
    type Raw<'a> = Raw;

    fn encode(&self, value: &Euro) -> Result<Raw, Infallible> {
        Ok(match self {
            Self::Canonical(format) => {
                let Ok(cents) = format.encode(value);
                Raw::Number(*cents)
            }
            Self::Decimal(format) => {
                let Ok(text) = format.encode(value);
                Raw::Text(text)
            }
            Self::Truncated(format) => {
                let Ok(euros) = format.encode(value);
                Raw::Number(euros)
            }
        })
    }
}

impl std::error::Error for Error {}
