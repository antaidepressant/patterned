use std::{convert::Infallible, fmt};

use chrono::NaiveDate;

use super::{
    Value,
    format::{Decode, Encode},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DateError {
    Syntax,
}

/// The day of a rate table, formatted as DD.MM.YYYY.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GermanDate;

/// The day of a rate table, formatted as YYYY-MM-DD.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct IsoDate;

/// The day of a rate table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RateDate(NaiveDate);

impl Decode<RateDate> for IsoDate {
    type Error = DateError;
    type Raw = String;

    fn decode(&self, raw: String) -> Result<RateDate, DateError> {
        let inner = NaiveDate::parse_from_str(&raw, "%Y-%m-%d").map_err(|_| DateError::Syntax)?;
        let Ok(date) = RateDate::new(inner);
        Ok(date)
    }
}

impl fmt::Display for DateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("A date has the form YYYY-MM-DD.")
    }
}

impl Encode<RateDate> for GermanDate {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &RateDate) -> Result<String, Infallible> {
        Ok(value.get().format("%d.%m.%Y").to_string())
    }
}

impl Encode<RateDate> for IsoDate {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &RateDate) -> Result<String, Infallible> {
        Ok(value.get().format("%Y-%m-%d").to_string())
    }
}

impl std::error::Error for DateError {}

impl Value for RateDate {
    type Error = Infallible;
    type Inner = NaiveDate;

    fn get(&self) -> &NaiveDate {
        &self.0
    }

    fn new(inner: NaiveDate) -> Result<Self, Infallible> {
        Ok(Self(inner))
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::{DateError, GermanDate, IsoDate, RateDate};
    use crate::domains::format::{Decode, Encode};

    #[test]
    fn round_trip_iso_date() {
        let Ok(text) = IsoDate.encode(&IsoDate.decode("2025-12-31".to_owned()).unwrap());
        assert_eq!(text, "2025-12-31");
    }

    #[test]
    fn verbatim_german_date_encode() {
        assert_eq!(
            GermanDate.encode(&RateDate(NaiveDate::from_ymd_opt(2025, 12, 31).unwrap())),
            Ok("31.12.2025".to_owned())
        );
    }

    #[test]
    fn verbatim_iso_date_decode() {
        assert_eq!(
            IsoDate.decode("2025-12-31".to_owned()),
            Ok(RateDate(NaiveDate::from_ymd_opt(2025, 12, 31).unwrap()))
        );
        assert_eq!(
            IsoDate.decode("31.12.2025".to_owned()),
            Err(DateError::Syntax)
        );
    }
}
