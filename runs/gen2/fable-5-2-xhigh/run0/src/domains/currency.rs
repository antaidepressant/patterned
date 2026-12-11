use std::fmt;

use crate::domains::Value;

/// A currency, as its alphabetic code of ISO 4217.
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Currency(String);

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Error {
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

    // REVIEW 14: The invariant of a currency: exactly 3 upper-case ASCII letters, without a check against the list of ISO 4217.
    fn new(inner: String) -> Result<Self, Error> {
        if !inner.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(Error::Characters);
        }
        if inner.len() != 3 {
            return Err(Error::Length);
        }
        Ok(Self(inner))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_currency_get() {
        assert_eq!(Currency("EUR".to_owned()).get(), "EUR");
    }

    #[test]
    fn verbatim_currency_new() {
        let currency = Currency::new("EUR".to_owned());
        assert_eq!(currency, Ok(Currency("EUR".to_owned())));
        let currency = Currency::new("eur".to_owned());
        assert_eq!(currency, Err(Error::Characters));
        let currency = Currency::new("EURO".to_owned());
        assert_eq!(currency, Err(Error::Length));
    }

    #[test]
    fn verbatim_error_fmt() {
        assert_eq!(
            Error::Characters.to_string(),
            "a currency code holds only upper-case letters"
        );
        assert_eq!(Error::Length.to_string(), "a currency code has 3 letters");
    }
}
