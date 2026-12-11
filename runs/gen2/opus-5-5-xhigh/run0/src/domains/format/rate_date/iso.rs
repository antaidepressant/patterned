use std::convert::Infallible;

use jiff::civil::Date;

use super::Error;
use crate::domains::{
    Value as _,
    format::{Decode, Encode},
    rate_date::RateDate,
};

/// A date in the ISO 8601 format, for example `2025-12-31`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Iso;

impl Decode<RateDate> for Iso {
    type Error = Error;
    type Raw = String;

    fn decode(&self, raw: String) -> Result<RateDate, Error> {
        let date = Date::strptime("%Y-%m-%d", &raw).map_err(|_| Error::Syntax)?;
        let Ok(rate_date) = RateDate::new(date);
        Ok(rate_date)
    }
}

impl Encode<RateDate> for Iso {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &RateDate) -> Result<String, Infallible> {
        Ok(value.get().strftime("%Y-%m-%d").to_string())
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil;

    use super::{Error, Iso};
    use crate::domains::{
        Value as _,
        format::{Decode as _, Encode as _},
        rate_date::RateDate,
    };

    #[test]
    fn iso_round_trip() {
        let Ok(date) = RateDate::new(civil::date(2025, 12, 31));
        let Ok(raw) = Iso.encode(&date);
        assert_eq!(Iso.decode(raw), Ok(date));
    }

    #[test]
    fn verbatim_iso_decode() {
        let Ok(date) = RateDate::new(civil::date(2025, 12, 31));
        assert_eq!(Iso.decode("2025-12-31".to_owned()), Ok(date));
        assert_eq!(Iso.decode("31.12.2025".to_owned()), Err(Error::Syntax));
    }

    #[test]
    fn verbatim_iso_encode() {
        let Ok(date) = RateDate::new(civil::date(2025, 1, 2));
        assert_eq!(Iso.encode(&date), Ok("2025-01-02".to_owned()));
    }
}
