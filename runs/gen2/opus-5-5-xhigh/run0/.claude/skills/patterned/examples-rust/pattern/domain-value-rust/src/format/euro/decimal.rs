use std::convert::Infallible;

use super::Error;
use crate::{
    Value as _,
    euro::Euro,
    format::{Decode, Encode},
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Decimal;

impl Decode<Euro> for Decimal {
    type Error = Error;
    type Raw = String;

    fn decode(&self, raw: String) -> Result<Euro, Error> {
        let (whole, fraction) = raw.split_once('.').unwrap_or((&raw, "0"));
        let digits = whole.strip_prefix('-').unwrap_or(whole);
        if digits.is_empty()
            || fraction.is_empty()
            || !digits
                .bytes()
                .chain(fraction.bytes())
                .all(|byte| byte.is_ascii_digit())
        {
            return Err(Error::Syntax);
        }
        if fraction.len() > 2 {
            return Err(Error::Precision);
        }
        let cents = format!("{whole}{fraction:0<2}")
            .parse()
            .map_err(|_| Error::Range)?;
        let Ok(euro) = Euro::new(cents);
        Ok(euro)
    }
}

impl Encode<Euro> for Decimal {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &Euro) -> Result<String, Infallible> {
        let cents = *value.get();
        let sign = if cents < 0 { "-" } else { "" };
        let (whole, fraction) = (cents.unsigned_abs() / 100, cents.unsigned_abs() % 100);
        Ok(format!("{sign}{whole}.{fraction:02}"))
    }
}
