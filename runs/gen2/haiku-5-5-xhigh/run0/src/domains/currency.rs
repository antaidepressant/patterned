use std::fmt;

use super::Value;

/// A currency code, such as EUR.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct CurrencyCode(String);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CurrencyError {
    Syntax,
}

impl fmt::Display for CurrencyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("A currency code has three uppercase letters.")
    }
}

impl std::error::Error for CurrencyError {}

impl Value for CurrencyCode {
    type Error = CurrencyError;
    type Inner = String;

    fn get(&self) -> &String {
        &self.0
    }

    // REVIEW 1: A currency code is three uppercase ASCII letters, and the check does not test the ISO 4217 list.
    fn new(inner: String) -> Result<Self, CurrencyError> {
        if inner.len() == 3 && inner.bytes().all(|byte| byte.is_ascii_uppercase()) {
            Ok(Self(inner))
        } else {
            Err(CurrencyError::Syntax)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CurrencyCode, CurrencyError};
    use crate::domains::Value;

    #[test]
    fn verbatim_currency_code_new() {
        assert_eq!(
            CurrencyCode::new("EUR".to_owned()),
            Ok(CurrencyCode("EUR".to_owned()))
        );
        assert_eq!(
            CurrencyCode::new("eur".to_owned()),
            Err(CurrencyError::Syntax)
        );
        assert_eq!(
            CurrencyCode::new("EURO".to_owned()),
            Err(CurrencyError::Syntax)
        );
    }
}
