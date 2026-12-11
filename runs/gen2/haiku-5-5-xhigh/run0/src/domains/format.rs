use std::{convert::Infallible, marker::PhantomData};

use serde::{Deserialize, Deserializer, de};
use serde_with::DeserializeAs;

use super::Value;

/// The raw form of a value is the inner value itself.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Canonical;

pub(super) trait Decode<T> {
    type Error: std::error::Error;
    type Raw;

    fn decode(&self, raw: Self::Raw) -> Result<T, Self::Error>;
}

pub(crate) trait Encode<T> {
    type Error: std::error::Error;
    type Raw<'a>
    where
        T: 'a;

    fn encode<'a>(&self, value: &'a T) -> Result<Self::Raw<'a>, Self::Error>;
}

pub(super) struct Serde<F>(PhantomData<F>);

impl<T: Value> Decode<T> for Canonical {
    type Error = T::Error;
    type Raw = T::Inner;

    fn decode(&self, raw: T::Inner) -> Result<T, T::Error> {
        T::new(raw)
    }
}

impl<'de, T, F: Default + Decode<T>> DeserializeAs<'de, T> for Serde<F>
where
    F::Raw: Deserialize<'de>,
{
    fn deserialize_as<D: Deserializer<'de>>(deserializer: D) -> Result<T, D::Error> {
        F::default()
            .decode(F::Raw::deserialize(deserializer)?)
            .map_err(de::Error::custom)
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
    use super::{Canonical, Decode, Encode};
    use crate::domains::currency::CurrencyCode;

    #[test]
    fn round_trip_canonical() {
        let code: CurrencyCode = Canonical.decode("EUR".to_owned()).unwrap();
        let Ok(text) = Canonical.encode(&code);
        assert_eq!(text, "EUR");
    }
}
