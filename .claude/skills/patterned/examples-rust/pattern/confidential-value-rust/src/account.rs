// HINT: an example type; an application has its own types
use std::fmt;

use zeroize::{ZeroizeOnDrop, Zeroizing};

use crate::confidential::{Confidential, Pii, Secret};

#[derive(Debug)]
pub struct Account {
    pub address: Confidential<Address, Pii>,
    pub api_key: Confidential<Zeroizing<String>, Secret>,
    pub email: Confidential<Zeroizing<String>, Pii>,
    pub id: u64,
    pub phone: Confidential<Zeroizing<Option<String>>, Pii>,
}

// HINT: an example type of the crate; an application has its own types
#[derive(Clone, ZeroizeOnDrop)]
pub struct Address {
    pub city: String,
    pub street: String,
}

// HINT: plain error enum; the error choice of the project replaces it
#[derive(Debug)]
pub enum Error {
    Email(Confidential<Zeroizing<String>, Pii>),
}

impl Account {
    // HINT: an example business function
    pub fn change_email(
        &mut self,
        email: Confidential<Zeroizing<String>, Pii>,
    ) -> Result<(), Error> {
        if !email.as_confidential_inner().contains('@') {
            return Err(Error::Email(email));
        }
        self.email = email;
        Ok(())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Email(email) => write!(formatter, "not an e-mail address: {email:?}"),
        }
    }
}

impl std::error::Error for Error {}
