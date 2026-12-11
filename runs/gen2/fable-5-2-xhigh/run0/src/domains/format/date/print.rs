use std::convert::Infallible;

use crate::domains::{Value as _, date::Date, format::Encode};

/// The German text of a date for a person, for example `31.12.2025`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Print;

impl Encode<Date> for Print {
    type Error = Infallible;
    type Raw<'a> = String;

    // REVIEW 19: The German form of a date is `DD.MM.YYYY`, not the ISO form that DIN 5008 also permits.
    fn encode(&self, value: &Date) -> Result<String, Infallible> {
        let date = value.get();
        let (day, month, year) = (date.day(), u8::from(date.month()), date.year());
        Ok(format!("{day:02}.{month:02}.{year:04}"))
    }
}

#[cfg(test)]
#[rustfmt::skip::macros(date)]
mod tests {
    use time::macros::date;

    use super::*;

    #[test]
    fn verbatim_print_encode() {
        let Ok(date) = Date::new(date!(2025-02-03));
        assert_eq!(Print.encode(&date), Ok("03.02.2025".to_owned()));
    }
}
