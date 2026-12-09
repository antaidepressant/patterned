mod canonical;
// HINT: `euro` and `iban` hold the formats of the example domain values; an application declares one module for each of its domain values
pub mod euro;
pub mod iban;
#[cfg(feature = "hint-serde")]
mod serde {
    use std::marker::PhantomData;

    use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};
    use serde_with::{DeserializeAs, SerializeAs};

    use super::{Decode, Encode, View};

    pub struct Serde<F>(PhantomData<F>);

    pub trait SerializeEncoded<'a, T: 'a> {
        fn serialize_encoded<S: Serializer>(
            &self,
            value: &'a T,
            serializer: S,
        ) -> Result<S::Ok, S::Error>;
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

    impl<'v, T, F: Encode<T>> Serialize for View<'v, T, F>
    where
        F::Raw<'v>: Serialize,
    {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            self.format
                .encode(self.value)
                .map_err(ser::Error::custom)?
                .serialize(serializer)
        }
    }

    impl<T, F: Default + for<'a> SerializeEncoded<'a, T>> SerializeAs<T> for Serde<F> {
        fn serialize_as<S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
            F::default().serialize_encoded(value, serializer)
        }
    }

    impl<'a, T: 'a, F: Encode<T>> SerializeEncoded<'a, T> for F
    where
        F::Raw<'a>: Serialize,
    {
        fn serialize_encoded<S: Serializer>(
            &self,
            value: &'a T,
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            self.encode(value)
                .map_err(ser::Error::custom)?
                .serialize(serializer)
        }
    }
}

use std::{convert::Infallible, fmt};

pub use self::canonical::Canonical;
#[cfg(feature = "hint-serde")]
pub use self::serde::Serde;
use crate::Value;

pub trait Decode<T> {
    type Error: std::error::Error;
    type Raw;

    fn decode(&self, raw: Self::Raw) -> Result<T, Self::Error>;
}

pub trait Encode<T> {
    type Error: std::error::Error;
    type Raw<'a>
    where
        T: 'a;

    fn encode<'a>(&self, value: &'a T) -> Result<Self::Raw<'a>, Self::Error>;
}

#[derive(Debug)]
pub struct View<'a, T, F> {
    format: F,
    value: &'a T,
}

pub trait Viewable: Sized {
    fn view<F: Encode<Self>>(&self, format: F) -> View<'_, Self, F> {
        View {
            format,
            value: self,
        }
    }
}

impl<T, F: Clone> Clone for View<'_, T, F> {
    fn clone(&self) -> Self {
        Self {
            format: self.format.clone(),
            value: self.value,
        }
    }
}

impl<T, F: Copy> Copy for View<'_, T, F> {}

impl<'v, T, F: Encode<T, Error = Infallible>> fmt::Display for View<'v, T, F>
where
    F::Raw<'v>: fmt::Display,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Ok(raw) = self.format.encode(self.value);
        write!(formatter, "{raw}")
    }
}

impl<T: Value> Viewable for T {}
