use std::convert::Infallible;

use crate::{Value as _, euro::Euro, format::Encode};

#[derive(Clone, Copy, Debug, Default)]
pub struct Truncated;

impl Encode<Euro> for Truncated {
    type Error = Infallible;
    type Raw<'a> = i64;

    fn encode(&self, value: &Euro) -> Result<i64, Infallible> {
        Ok(value.get() / 100)
    }
}
