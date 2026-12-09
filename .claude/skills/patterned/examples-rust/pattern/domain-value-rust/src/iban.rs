use std::fmt;

use crate::Value;

// HINT: plain error enum; the error choice of the project replaces it
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Characters,
    Checksum,
    Length,
    Prefix,
}

// HINT: an example domain value with simplified invariants; the project defines its own domain values and their invariants
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Iban(String);

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Characters => "an IBAN holds only upper-case letters and digits",
            Self::Checksum => "the check digits of the IBAN do not match",
            Self::Length => "an IBAN has 15 to 34 characters",
            Self::Prefix => "an IBAN starts with two letters and two digits",
        })
    }
}

impl std::error::Error for Error {}

impl Value for Iban {
    type Error = Error;
    type Inner = String;

    fn get(&self) -> &String {
        &self.0
    }

    fn new(inner: String) -> Result<Self, Error> {
        if !inner
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
        {
            return Err(Error::Characters);
        }
        if !(15..=34).contains(&inner.len()) {
            return Err(Error::Length);
        }
        if !(inner[..2].bytes().all(|byte| byte.is_ascii_uppercase())
            && inner[2..4].bytes().all(|byte| byte.is_ascii_digit()))
        {
            return Err(Error::Prefix);
        }
        let checksum = |value: &str| {
            let (head, tail) = value.split_at(4);
            tail.bytes().chain(head.bytes()).fold(0, |remainder, byte| {
                if byte.is_ascii_digit() {
                    (remainder * 10 + u32::from(byte - b'0')) % 97
                } else {
                    (remainder * 100 + u32::from(byte - b'A' + 10)) % 97
                }
            })
        };
        if checksum(&inner) != 1 {
            return Err(Error::Checksum);
        }
        Ok(Self(inner))
    }
}
