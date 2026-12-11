use std::{fmt, marker::PhantomData};

#[cfg(feature = "hint-subtle")]
use subtle::{Choice, ConstantTimeEq};
use zeroize::ZeroizeOnDrop;

pub trait Classification {
    const NAME: &'static str;
}

pub struct Confidential<T: ZeroizeOnDrop, C: Classification> {
    classification: PhantomData<C>,
    value: T,
}

// HINT: example classifications; the project defines its own
pub struct Pii;

// HINT: example classifications; the project defines its own
pub struct Secret;

impl<T: ZeroizeOnDrop, C: Classification> Confidential<T, C> {
    pub fn as_confidential_inner(&self) -> &T {
        &self.value
    }

    pub fn into_confidential_inner(self) -> T {
        self.value
    }

    pub fn new(value: T) -> Self {
        Self {
            classification: PhantomData,
            value,
        }
    }
}

// HINT: the impls of the example classifications; each classification of the project has its own impl
impl Classification for Pii {
    const NAME: &'static str = "pii";
}

// HINT: the impls of the example classifications; each classification of the project has its own impl
impl Classification for Secret {
    const NAME: &'static str = "secret";
}

impl<T: Clone + ZeroizeOnDrop, C: Classification> Clone for Confidential<T, C> {
    fn clone(&self) -> Self {
        Self {
            classification: PhantomData,
            value: self.value.clone(),
        }
    }
}

#[cfg(feature = "hint-subtle")]
impl<T: AsRef<[u8]> + ZeroizeOnDrop> ConstantTimeEq for Confidential<T, Secret> {
    fn ct_eq(&self, other: &Self) -> Choice {
        self.as_confidential_inner()
            .as_ref()
            .ct_eq(other.as_confidential_inner().as_ref())
    }
}

impl<T: ZeroizeOnDrop, C: Classification> fmt::Debug for Confidential<T, C> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "[redacted: {}]", C::NAME)
    }
}

impl<T: fmt::Display + ZeroizeOnDrop, C: Classification> fmt::Display for Confidential<T, C> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "[redacted: {}]", C::NAME)
    }
}

impl<T: ZeroizeOnDrop, C: Classification> From<T> for Confidential<T, C> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

// HINT: equality for the example classification `Pii`
impl<T: PartialEq + ZeroizeOnDrop> PartialEq for Confidential<T, Pii> {
    fn eq(&self, other: &Self) -> bool {
        self.as_confidential_inner() == other.as_confidential_inner()
    }
}

#[cfg(feature = "hint-subtle")]
impl<T: AsRef<[u8]> + ZeroizeOnDrop> PartialEq for Confidential<T, Secret> {
    fn eq(&self, other: &Self) -> bool {
        self.ct_eq(other).into()
    }
}
