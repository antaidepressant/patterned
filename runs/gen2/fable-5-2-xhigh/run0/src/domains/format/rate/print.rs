use std::convert::Infallible;

use crate::domains::{Value as _, format::Encode, rate::Rate};

/// The German text of an exchange rate for a person, for example `19.640,83`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Print;

impl Encode<Rate> for Print {
    type Error = Infallible;
    type Raw<'a> = String;

    // REVIEW 18: The German form of a number: a comma before the fraction, a point between groups of three digits, and each digit of the fraction.
    fn encode(&self, value: &Rate) -> Result<String, Infallible> {
        let text = value.get().to_string();
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let mut print = String::with_capacity(text.len() + whole.len() / 3);
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index).is_multiple_of(3) {
                print.push('.');
            }
            print.push(digit);
        }
        if !fraction.is_empty() {
            print.push(',');
            print.push_str(fraction);
        }
        Ok(print)
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::dec;

    use super::*;

    #[test]
    fn verbatim_print_encode() {
        let encode = |rate| Print.encode(&Rate::new(rate).unwrap());
        assert_eq!(encode(dec!(0.8726)), Ok("0,8726".to_owned()));
        assert_eq!(encode(dec!(184)), Ok("184".to_owned()));
        assert_eq!(encode(dec!(1234567.5)), Ok("1.234.567,5".to_owned()));
    }
}
