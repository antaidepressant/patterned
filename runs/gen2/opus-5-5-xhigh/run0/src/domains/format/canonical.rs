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
    use super::Canonical;
    use crate::domains::{
        Value as _,
        currency::Currency,
        format::{Decode as _, Encode as _},
    };

    #[test]
    fn canonical_round_trip() -> Result<(), Box<dyn std::error::Error>> {
        let currency = Currency::new("USD".to_owned())?;
        let Ok(raw) = Canonical.encode(&currency);
        assert_eq!(Canonical.decode(raw.clone()), Ok(currency));
        Ok(())
    }
}
