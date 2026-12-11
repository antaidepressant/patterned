use std::convert::Infallible;

use super::{Decode, Encode};
use crate::domains::Value;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Canonical;

impl<T: Value> Decode<T> for Canonical {
    type Error = T::Error;
    type Raw = T::Inner;

    fn decode(&self, raw: T::Inner) -> Result<T, T::Error> {
        T::new(raw)
    }
}

impl<T: Value> Encode<T> for Canonical {
    type Error = Infallible;
    type Raw<'a>
        = &'a T::Inner
    where
        T: 'a;

    fn encode<'a>(&self, value: &'a T) -> Result<&'a T::Inner, Infallible> {
        Ok(value.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::currency::{Currency, Error};

    #[test]
    fn verbatim_canonical_decode() {
        let currency: Result<Currency, _> = Canonical.decode("EUR".to_owned());
        assert_eq!(currency, Currency::new("EUR".to_owned()));
        let currency: Result<Currency, _> = Canonical.decode("eur".to_owned());
        assert_eq!(currency, Err(Error::Characters));
    }

    #[test]
    fn verbatim_canonical_encode() {
        let currency = Currency::new("EUR".to_owned()).unwrap();
        assert_eq!(Canonical.encode(&currency), Ok(&"EUR".to_owned()));
    }
}
