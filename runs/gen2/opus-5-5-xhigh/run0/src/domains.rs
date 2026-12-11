//! The domain types and the formats of the application.

// REVIEW 5: The layer holds only types and formats: the domain values `Currency`, `Rate` and `RateDate`, their formats, the domain struct `ExchangeRates` and the DTO `RatesResponse`.
pub(crate) mod currency;
pub(crate) mod exchange_rates;
pub(crate) mod format;
pub(crate) mod rate;
pub(crate) mod rate_date;
pub(crate) mod rates_response;

/// A business value with invariants.
pub(crate) trait Value: Sized {
    type Error: std::error::Error;
    type Inner;

    fn get(&self) -> &Self::Inner;

    fn new(inner: Self::Inner) -> Result<Self, Self::Error>;
}
