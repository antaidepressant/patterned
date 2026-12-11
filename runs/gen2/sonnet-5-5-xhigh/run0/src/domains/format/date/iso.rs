use super::Error;
use crate::domains::{Value as _, date::Date, format::Decode};

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::domains) struct Iso;

impl Decode<Date> for Iso {
    type Error = Error;
    type Raw = String;

    fn decode(&self, raw: String) -> Result<Date, Error> {
        // REVIEW 7: the ISO format accepts only the canonical text `YYYY-MM-DD` of an existing day, and normalizes nothing.
        let date: jiff::civil::Date = raw.parse().map_err(|_| Error::Syntax)?;
        if date.to_string() != raw {
            return Err(Error::Syntax);
        }
        let Ok(date) = Date::new(date);
        Ok(date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_iso_decode() {
        let Ok(date) = Date::new(jiff::civil::date(2025, 12, 31));
        assert_eq!(Iso.decode("2025-12-31".to_owned()), Ok(date));
        assert_eq!(Iso.decode("2025-02-30".to_owned()), Err(Error::Syntax));
        assert_eq!(
            Iso.decode("2025-12-31T00:00".to_owned()),
            Err(Error::Syntax)
        );
        assert_eq!(Iso.decode("20251231".to_owned()), Err(Error::Syntax));
    }
}
