use std::convert::Infallible;

use super::{Decode, Encode};
use crate::domains::Value;

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::domains) struct Canonical;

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
