mod decimal;
mod print;
mod truncated;
mod whole_euros;

use std::{convert::Infallible, fmt};

pub use self::{decimal::Decimal, print::Print, truncated::Truncated, whole_euros::WholeEuros};
use super::Encode;
use crate::euro::Euro;

// HINT: plain error enum; the error choice of the project replaces it
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Precision,
    Range,
    Syntax,
}

#[derive(Clone, Copy, Debug)]
pub enum RuntimeFormat {
    Print(Print),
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

impl Encode<Euro> for RuntimeFormat {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &Euro) -> Result<String, Infallible> {
        match self {
            Self::Print(format) => format.encode(value),
            Self::Truncated(format) => format.encode(value),
        }
    }
}

impl std::error::Error for Error {}
