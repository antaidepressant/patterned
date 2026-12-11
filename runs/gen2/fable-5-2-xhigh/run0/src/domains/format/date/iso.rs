use std::convert::Infallible;

use time::macros::format_description;

use super::Error;
use crate::domains::{
    Value as _,
    date::Date,
    format::{Decode, Encode},
};

/// The calendar date of ISO 8601, for example `2025-12-31`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Iso;

impl Decode<Date> for Iso {
    type Error = Error;
    type Raw = String;

    fn decode(&self, raw: String) -> Result<Date, Error> {
        let date = time::Date::parse(&raw, format_description!("[year]-[month]-[day]"))
            .map_err(|_| Error::Syntax)?;
        let Ok(date) = Date::new(date);
        Ok(date)
    }
}

impl Encode<Date> for Iso {
    type Error = Infallible;
    type Raw<'a> = String;

    // REVIEW 20: `encode` uses the `Display` form of `time::Date`, which is `YYYY-MM-DD`, and only the test fixes this form.
    fn encode(&self, value: &Date) -> Result<String, Infallible> {
        Ok(value.get().to_string())
    }
}

#[cfg(test)]
#[rustfmt::skip::macros(date)]
mod tests {
    use time::macros::date;

    use super::*;

    #[test]
    fn verbatim_iso_decode() {
        let Ok(date) = Date::new(date!(2025-12-31));
        assert_eq!(Iso.decode("2025-12-31".to_owned()), Ok(date));
        assert_eq!(Iso.decode("2025-02-30".to_owned()), Err(Error::Syntax));
        assert_eq!(Iso.decode("31.12.2025".to_owned()), Err(Error::Syntax));
    }

    #[test]
    fn verbatim_iso_encode() {
        let Ok(date) = Date::new(date!(2025-12-31));
        assert_eq!(Iso.encode(&date), Ok("2025-12-31".to_owned()));
    }
}
