use std::convert::Infallible;

use super::Decimal;
use crate::{euro::Euro, format::Encode};

#[derive(Clone, Copy, Debug, Default)]
pub struct Print;

// HINT: an example text for a person; the locale of the project decides the separators and the place of the sign
impl Encode<Euro> for Print {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &Euro) -> Result<String, Infallible> {
        let Ok(text) = Decimal.encode(value);
        Ok(format!("{text} €"))
    }
}
