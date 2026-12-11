use std::convert::Infallible;

use crate::domains::{Value as _, format::Encode, rate::Rate};

/// A rate in the German standard format, for example `19.640,83`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct German;

impl Encode<Rate> for German {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &Rate) -> Result<String, Infallible> {
        // REVIEW 12: The German standard format puts a dot between each group of 3 digits of the whole part, and a comma before the fraction; it keeps each digit of the fraction.
        let text = value.get().to_string();
        let (whole, fraction) = match text.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (text.as_str(), None),
        };
        let mut german = String::with_capacity(text.len() + whole.len() / 3);
        for (index, digit) in whole.char_indices() {
            if index > 0 && (whole.len() - index) % 3 == 0 {
                german.push('.');
            }
            german.push(digit);
        }
        if let Some(fraction) = fraction {
            german.push(',');
            german.push_str(fraction);
        }
        Ok(german)
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::German;
    use crate::domains::{
        Value as _,
        format::Encode as _,
        rate::{self, Rate},
    };

    #[test]
    fn verbatim_german_encode() -> Result<(), rate::Error> {
        assert_eq!(
            German.encode(&Rate::new(Decimal::new(8726, 4))?),
            Ok("0,8726".to_owned())
        );
        assert_eq!(
            German.encode(&Rate::new(Decimal::new(1964083, 2))?),
            Ok("19.640,83".to_owned())
        );
        assert_eq!(
            German.encode(&Rate::new(Decimal::new(1234567, 0))?),
            Ok("1.234.567".to_owned())
        );
        Ok(())
    }
}
