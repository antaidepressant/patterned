use std::convert::Infallible;

use crate::{Value as _, euro::Euro, format::Encode};

#[derive(Clone, Copy, Debug, Default)]
pub struct Truncated;

// HINT: an example text for a person; the locale of the project decides the place of the sign
impl Encode<Euro> for Truncated {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &Euro) -> Result<String, Infallible> {
        Ok(format!("{} €", value.get() / 100))
    }
}
