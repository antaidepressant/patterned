use super::Error;
use crate::{
    Value as _,
    euro::Euro,
    format::{Decode, Encode},
};

#[derive(Clone, Copy, Debug, Default)]
pub struct WholeEuros;

impl Decode<Euro> for WholeEuros {
    type Error = Error;
    type Raw = i64;

    fn decode(&self, raw: i64) -> Result<Euro, Error> {
        let cents = raw.checked_mul(100).ok_or(Error::Range)?;
        let Ok(euro) = Euro::new(cents);
        Ok(euro)
    }
}

impl Encode<Euro> for WholeEuros {
    type Error = Error;
    type Raw<'a> = i64;

    fn encode(&self, value: &Euro) -> Result<i64, Error> {
        let cents = *value.get();
        if cents % 100 == 0 {
            Ok(cents / 100)
        } else {
            Err(Error::Precision)
        }
    }
}
