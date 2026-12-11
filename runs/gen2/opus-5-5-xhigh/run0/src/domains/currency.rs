use std::fmt;

use super::Value;

/// A currency, by its ISO 4217 code.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Currency(String);

/// An error of [`Currency::new`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Error {
    Length,
    Letters,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Length => "a currency code has 3 letters",
            Self::Letters => "a currency code holds only upper-case letters from A to Z",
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
        // REVIEW 6: A currency code has exactly 3 upper-case ASCII letters; the code does not have to be in the ISO 4217 list.
        if !inner.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(Error::Letters);
        }
        if inner.len() != 3 {
            return Err(Error::Length);
        }
        Ok(Self(inner))
    }
}

#[cfg(test)]
mod tests {
    use super::{Currency, Error};
    use crate::domains::Value as _;

    #[test]
    fn verbatim_currency_new() {
        assert_eq!(
            Currency::new("USD".to_owned()),
            Ok(Currency("USD".to_owned()))
        );
        assert_eq!(Currency::new("usd".to_owned()), Err(Error::Letters));
        assert_eq!(Currency::new("USDT".to_owned()), Err(Error::Length));
    }
}
