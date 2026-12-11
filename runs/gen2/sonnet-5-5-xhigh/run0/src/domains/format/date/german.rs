use std::convert::Infallible;

use crate::domains::{Value as _, date::Date, format::Encode};

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::domains) struct German;

// REVIEW 8: the German format of a date is `TT.MM.JJJJ` with a leading zero, as in DIN 5008.
impl Encode<Date> for German {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &Date) -> Result<String, Infallible> {
        let date = value.get();
        Ok(format!(
            "{:02}.{:02}.{:04}",
            date.day(),
            date.month(),
            date.year()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_german_encode() {
        let Ok(date) = Date::new(jiff::civil::date(2025, 12, 31));
        assert_eq!(German.encode(&date), Ok("31.12.2025".to_owned()));
        let Ok(date) = Date::new(jiff::civil::date(2025, 1, 5));
        assert_eq!(German.encode(&date), Ok("05.01.2025".to_owned()));
    }
}
