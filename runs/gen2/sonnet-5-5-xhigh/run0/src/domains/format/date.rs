mod german;
mod iso;

use std::fmt;

pub(in crate::domains) use self::{german::German, iso::Iso};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::domains) enum Error {
    Syntax,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Syntax => "the text is not a date in the form YYYY-MM-DD",
        })
    }
}

impl std::error::Error for Error {}
