use std::fmt;

use super::Value;

/// An ISO 4217 currency code, for example `EUR`.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Currency(String);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Error {
    Characters,
    Length,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Characters => "a currency code holds only upper-case letters",
            Self::Length => "a currency code has 3 letters",
        })
    }
}

impl std::error::Error for Error {}

impl Value for Currency {
    type Error = Error;
    type Inner = String;

    fn get(&self) -> &String {
        &self.0
    }

    fn new(inner: String) -> Result<Self, Error> {
        // REVIEW 4: the invariant of a currency is three upper-case ASCII letters, and it does not check that the code exists in ISO 4217.
        if inner.len() != 3 {
            return Err(Error::Length);
        }
        if !inner.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(Error::Characters);
        }
        Ok(Self(inner))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_currency_new() {
        assert_eq!(
            Currency::new("EUR".to_owned()),
            Ok(Currency("EUR".to_owned()))
        );
        assert_eq!(Currency::new("eur".to_owned()), Err(Error::Characters));
        assert_eq!(Currency::new("EURO".to_owned()), Err(Error::Length));
    }
}
