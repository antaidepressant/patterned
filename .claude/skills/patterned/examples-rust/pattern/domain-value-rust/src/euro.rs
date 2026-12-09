use std::convert::Infallible;

use crate::Value;

// HINT: an example domain value without invariants; the project defines its own domain values
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Euro(i64);

impl Value for Euro {
    type Error = Infallible;
    type Inner = i64;

    fn get(&self) -> &i64 {
        &self.0
    }

    fn new(inner: i64) -> Result<Self, Infallible> {
        Ok(Self(inner))
    }
}
