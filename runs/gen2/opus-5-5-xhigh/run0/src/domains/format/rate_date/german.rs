use std::convert::Infallible;

use crate::domains::{Value as _, format::Encode, rate_date::RateDate};

/// A date in the German standard format, for example `31.12.2025`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct German;

impl Encode<RateDate> for German {
    type Error = Infallible;
    type Raw<'a> = String;

    fn encode(&self, value: &RateDate) -> Result<String, Infallible> {
        // REVIEW 13: The German standard format of a date is DD.MM.YYYY, with leading zeros.
        Ok(value.get().strftime("%d.%m.%Y").to_string())
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil;

    use super::German;
    use crate::domains::{Value as _, format::Encode as _, rate_date::RateDate};

    #[test]
    fn verbatim_german_encode() {
        let Ok(date) = RateDate::new(civil::date(2025, 1, 2));
        assert_eq!(German.encode(&date), Ok("02.01.2025".to_owned()));
    }
}
