use rust_decimal::Decimal;
use serde_json::Number;

use super::Error;
use crate::domains::{Value as _, format::Decode, rate::Rate};

/// A rate as a JSON number.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::domains) struct JsonNumber;

impl Decode<Rate> for JsonNumber {
    type Error = Error;
    type Raw = Number;

    fn decode(&self, raw: Number) -> Result<Rate, Error> {
        // REVIEW 8: The guard accepts only a number that a `Decimal` holds exactly: at most 28 decimal places, and no exponent.
        let decimal = Decimal::from_str_exact(raw.as_str()).map_err(|_| Error::Decimal)?;
        Rate::new(decimal).map_err(Error::Invariant)
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::JsonNumber;
    use crate::domains::{
        Value as _,
        format::{Decode as _, rate::Error},
        rate::{self, Rate},
    };

    #[test]
    fn verbatim_json_number_decode() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            JsonNumber.decode("1.175".parse()?),
            Ok(Rate::new(Decimal::new(1175, 3))?)
        );
        assert_eq!(
            JsonNumber.decode("0.0000000000000000000000000001".parse()?),
            Ok(Rate::new(Decimal::new(1, 28))?)
        );
        assert_eq!(
            JsonNumber.decode("0.00000000000000000000000000001".parse()?),
            Err(Error::Decimal)
        );
        assert_eq!(JsonNumber.decode("1e3".parse()?), Err(Error::Decimal));
        assert_eq!(
            JsonNumber.decode("0".parse()?),
            Err(Error::Invariant(rate::Error::NotPositive))
        );
        Ok(())
    }
}
