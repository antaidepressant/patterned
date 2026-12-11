// REVIEW 3: each part of this module is a type or a format, sits at the right place, and uses only the light dependencies `jiff`, `serde` and `serde_with`.
mod currency;
mod date;
mod exchange_rates;
mod format;
mod rate;
mod response;

pub(crate) use self::{exchange_rates::ExchangeRates, response::RatesResponse};

trait Value: Sized {
    type Error: std::error::Error;
    type Inner;

    fn get(&self) -> &Self::Inner;

    fn new(inner: Self::Inner) -> Result<Self, Self::Error>;
}
