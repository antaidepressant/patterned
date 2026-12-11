mod iso;
mod print;

use std::fmt;

pub(crate) use self::{iso::Iso, print::Print};

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Error {
    Syntax,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Syntax => "the text is not a calendar date of the form `YYYY-MM-DD`",
        })
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_error_fmt() {
        assert_eq!(
            Error::Syntax.to_string(),
            "the text is not a calendar date of the form `YYYY-MM-DD`"
        );
    }
}
