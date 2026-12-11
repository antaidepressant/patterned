use std::convert::Infallible;

use crate::domains::{Value as _, format::Encode, rate::Rate};

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::domains) struct German;

// REVIEW 9: the German format of a rate has a point between the thousands and a comma before the decimals, and it keeps the digits that the API sent.
impl Encode<Rate> for German {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &Rate) -> Result<String, Infallible> {
        // NOTE: `Display` of an `f64` never uses an exponent, so the text holds digits and at most one point.
        let text = value.get().to_string();
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let mut grouped = String::with_capacity(text.len() + whole.len() / 3);
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index) % 3 == 0 {
                grouped.push('.');
            }
            grouped.push(digit);
        }
        if !fraction.is_empty() {
            grouped.push(',');
            grouped.push_str(fraction);
        }
        Ok(grouped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_german_encode() {
        let encode = |value: f64| German.encode(&Rate::new(value).unwrap()).unwrap();
        assert_eq!(encode(1.175), "1,175");
        assert_eq!(encode(385.15), "385,15");
        assert_eq!(encode(19640.83), "19.640,83");
        assert_eq!(encode(1_000_000.0), "1.000.000");
    }
}
