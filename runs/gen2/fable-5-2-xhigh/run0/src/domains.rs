// REVIEW 7: Each part of this module is a type or a format in a submodule of its own, and only this package uses it.
mod currency;
pub(crate) mod date;
pub(crate) mod format;
pub(crate) mod frankfurter;
mod rate;
pub(crate) mod rates;

pub(crate) trait Value: Sized {
    type Error: std::error::Error;
    type Inner;

    fn get(&self) -> &Self::Inner;

    fn new(inner: Self::Inner) -> Result<Self, Self::Error>;
}
