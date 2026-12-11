mod german;
mod iso;

use std::fmt;

pub(crate) use self::{german::German, iso::Iso};

/// An error of a format of [`RateDate`](crate::domains::rate_date::RateDate).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Error {
    Syntax,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Syntax => "a date has the form YYYY-MM-DD",
        })
    }
}

impl std::error::Error for Error {}
