pub(crate) mod currency;
pub(crate) mod date;
pub(crate) mod format;
pub(crate) mod rate;
pub(crate) mod table;

/// A business value: a newtype whose `new` checks its invariants.
pub(crate) trait Value: Sized {
    type Error: std::error::Error;
    type Inner;

    fn get(&self) -> &Self::Inner;

    fn new(inner: Self::Inner) -> Result<Self, Self::Error>;
}
