mod canonical;
pub(super) mod date;
pub(super) mod rate;
mod serde;

use std::{convert::Infallible, fmt};

pub(super) use self::{canonical::Canonical, serde::Serde};
use super::Value;

trait Decode<T> {
    type Error: std::error::Error;
    type Raw;

    fn decode(&self, raw: Self::Raw) -> Result<T, Self::Error>;
}

pub(super) trait Encode<T> {
    type Error: std::error::Error;
    type Raw<'a>
    where
        T: 'a;

    fn encode<'a>(&self, value: &'a T) -> Result<Self::Raw<'a>, Self::Error>;
}

#[derive(Debug)]
pub(super) struct View<'a, T, F> {
    format: F,
    value: &'a T,
}

pub(super) trait Viewable: Sized {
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
