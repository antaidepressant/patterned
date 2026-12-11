use std::marker::PhantomData;

use serde::{Deserialize, Deserializer, de};
use serde_with::DeserializeAs;

use super::Decode;

pub(in crate::domains) struct Serde<F>(PhantomData<F>);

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
