use rust_decimal::Decimal;

use crate::domains::{
    Value as _,
    format::Decode,
    rate::{Error, Rate},
};

/// The decimal number of an exchange rate, for example `1.175`.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::domains) struct Number;

impl Decode<Rate> for Number {
    type Error = Error;
    type Raw = Decimal;

    // REVIEW 17: `decode` deletes each trailing zero of the fraction, so `147.20` and `147.2` give the same rate.
    fn decode(&self, raw: Decimal) -> Result<Rate, Error> {
        Rate::new(raw.normalize())
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::dec;

    use super::*;

    #[test]
    fn verbatim_number_decode() {
        assert_eq!(Number.decode(dec!(1.175)), Rate::new(dec!(1.175)));
        assert_eq!(Number.decode(dec!(147.20)), Rate::new(dec!(147.2)));
        assert_eq!(Number.decode(dec!(0.0)), Err(Error::Sign));
    }
}
