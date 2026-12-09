// HINT: `api`, `euro` and `iban` are example modules; an application declares its own modules
#[cfg(feature = "hint-serde")]
pub mod api;
pub mod euro;
pub mod format;
pub mod iban;

pub trait ExposeValue: Value {
    fn into_inner(self) -> Self::Inner;
}

pub trait Value: Sized {
    type Error: std::error::Error;
    type Inner;

    fn get(&self) -> &Self::Inner;

    fn new(inner: Self::Inner) -> Result<Self, Self::Error>;
}

impl<T: Copy + Value> ExposeValue for T
where
    T::Inner: Copy,
{
    fn into_inner(self) -> T::Inner {
        *self.get()
    }
}
