use std::convert::Infallible;

use crate::{
    Value as _,
    format::{Decode, Encode},
    iban::{Error, Iban},
};

#[derive(Clone, Copy, Debug, Default)]
pub struct Print;

impl Decode<Iban> for Print {
    type Error = Error;
    type Raw = String;

    fn decode(&self, raw: String) -> Result<Iban, Error> {
        Iban::new(
            raw.chars()
                .filter(|character| !character.is_whitespace())
                .map(|character| character.to_ascii_uppercase())
                .collect(),
        )
    }
}

impl Encode<Iban> for Print {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &Iban) -> Result<String, Infallible> {
        let text = value.get();
        let mut grouped = String::with_capacity(text.len() + text.len() / 4);
        for (index, character) in text.chars().enumerate() {
            if index > 0 && index % 4 == 0 {
                grouped.push(' ');
            }
            grouped.push(character);
        }
        Ok(grouped)
    }
}
