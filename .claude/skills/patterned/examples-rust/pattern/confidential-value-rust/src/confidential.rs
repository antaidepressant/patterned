use std::{fmt, marker::PhantomData};

#[cfg(feature = "hint-serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};
#[cfg(feature = "hint-subtle")]
use subtle::{Choice, ConstantTimeEq};
use zeroize::{Zeroize, Zeroizing};

pub trait Classification {
    const NAME: &'static str;
}

pub struct Confidential<T: Zeroize, C: Classification> {
    classification: PhantomData<C>,
    value: Zeroizing<T>,
}

// HINT: example classifications; the project defines one unit struct for each reason of confidentiality
pub struct Pii;

// HINT: example classifications; the project defines one unit struct for each reason of confidentiality
pub struct Secret;

impl<T: Zeroize, C: Classification> Confidential<T, C> {
    pub fn as_confidential_inner(&self) -> &T {
        &self.value
    }

    pub fn into_confidential_inner(self) -> Zeroizing<T> {
        self.value
    }

    pub fn new(value: T) -> Self {
        Self {
            classification: PhantomData,
            value: Zeroizing::new(value),
        }
    }

    #[cfg(feature = "hint-serde")]
    pub fn serialize_confidential_inner<S: Serializer>(
        value: &Self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        T: Serialize,
    {
        value.as_confidential_inner().serialize(serializer)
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

impl<T: Clone + Zeroize, C: Classification> Clone for Confidential<T, C> {
    fn clone(&self) -> Self {
        Self {
            classification: PhantomData,
            value: self.value.clone(),
        }
    }
}

#[cfg(feature = "hint-subtle")]
impl<T: AsRef<[u8]> + Zeroize> ConstantTimeEq for Confidential<T, Secret> {
    fn ct_eq(&self, other: &Self) -> Choice {
        self.as_confidential_inner()
            .as_ref()
            .ct_eq(other.as_confidential_inner().as_ref())
    }
}

impl<T: Zeroize, C: Classification> fmt::Debug for Confidential<T, C> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "[redacted: {}]", C::NAME)
    }
}

#[cfg(feature = "hint-serde")]
impl<'de, T: Deserialize<'de> + Zeroize, C: Classification> Deserialize<'de>
    for Confidential<T, C>
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::new).map_err(|_| {
            serde::de::Error::custom(format_args!(
                "invalid value: [redacted: {}], expected {}",
                C::NAME,
                std::any::type_name::<T>()
            ))
        })
    }
}

impl<T: fmt::Display + Zeroize, C: Classification> fmt::Display for Confidential<T, C> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "[redacted: {}]", C::NAME)
    }
}

impl<T: Zeroize, C: Classification> From<T> for Confidential<T, C> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

// HINT: equality for the example classification `Pii` only; a project could implement it for each classification that needs no constant-time comparison
impl<T: PartialEq + Zeroize> PartialEq for Confidential<T, Pii> {
    fn eq(&self, other: &Self) -> bool {
        self.as_confidential_inner() == other.as_confidential_inner()
    }
}

#[cfg(feature = "hint-subtle")]
impl<T: AsRef<[u8]> + Zeroize> PartialEq for Confidential<T, Secret> {
    fn eq(&self, other: &Self) -> bool {
        self.ct_eq(other).into()
    }
}
