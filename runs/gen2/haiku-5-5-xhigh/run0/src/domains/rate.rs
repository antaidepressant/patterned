use std::{convert::Infallible, fmt};

use super::{Value, format::Encode};

/// A rate in the German text format, with a comma as decimal separator.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DecimalComma;

/// An exchange rate: the amount of a currency for one unit of the base currency.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rate(f64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RateError {
    NotFinite,
    NotPositive,
}

impl fmt::Display for RateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotFinite => "A rate is not finite.",
            Self::NotPositive => "A rate is not positive.",
        })
    }
}

impl Encode<Rate> for DecimalComma {
    type Error = Infallible;
    type Raw<'a> = String;

    // REVIEW 3: The rate text keeps the digits of the API without fixed decimals, and groups the integer part with dots.
    fn encode(&self, value: &Rate) -> Result<String, Infallible> {
        let plain = value.get().to_string();
        let (whole, fraction) = plain.split_once('.').unwrap_or((plain.as_str(), ""));
        let mut text = String::new();
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index) % 3 == 0 {
                text.push('.');
            }
            text.push(digit);
        }
        if !fraction.is_empty() {
            text.push(',');
            text.push_str(fraction);
        }
        Ok(text)
    }
}

impl std::error::Error for RateError {}

impl Value for Rate {
    type Error = RateError;
    type Inner = f64;

    fn get(&self) -> &f64 {
        &self.0
    }

    // REVIEW 2: A rate must be finite and positive, which is the only guard against a bad value from the API.
    fn new(inner: f64) -> Result<Self, RateError> {
        if !inner.is_finite() {
            Err(RateError::NotFinite)
        } else if inner <= 0.0 {
            Err(RateError::NotPositive)
        } else {
            Ok(Self(inner))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DecimalComma, Rate, RateError};
    use crate::domains::{Value, format::Encode};

    #[test]
    fn verbatim_decimal_comma_encode() {
        assert_eq!(DecimalComma.encode(&Rate(1.175)), Ok("1,175".to_owned()));
        assert_eq!(
            DecimalComma.encode(&Rate(19640.83)),
            Ok("19.640,83".to_owned())
        );
        assert_eq!(DecimalComma.encode(&Rate(1.0)), Ok("1".to_owned()));
    }

    #[test]
    fn verbatim_rate_new() {
        assert_eq!(Rate::new(1.175), Ok(Rate(1.175)));
        assert_eq!(Rate::new(0.0), Err(RateError::NotPositive));
        assert_eq!(Rate::new(f64::NAN), Err(RateError::NotFinite));
    }
}
