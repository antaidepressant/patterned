// HINT: an example type; an application has its own types
use crate::confidential::{Confidential, Pii, Secret};

#[derive(Debug)]
#[cfg_attr(feature = "hint-serde", derive(serde::Deserialize))]
pub struct Account {
    pub api_key: Confidential<String, Secret>,
    pub email: Confidential<String, Pii>,
    pub id: u64,
    pub phone: Confidential<Option<String>, Pii>,
}

// HINT: an example output type; an application has its own output types
#[cfg(feature = "hint-serde")]
#[derive(serde::Serialize)]
pub struct AccountRow {
    #[serde(serialize_with = "crate::confidential::Confidential::serialize_confidential_inner")]
    pub email: Confidential<String, Pii>,
    pub id: u64,
    #[serde(serialize_with = "crate::confidential::Confidential::serialize_confidential_inner")]
    pub phone: Confidential<Option<String>, Pii>,
}

#[cfg(feature = "hint-serde")]
impl From<&Account> for AccountRow {
    fn from(account: &Account) -> Self {
        Self {
            email: account.email.clone(),
            id: account.id,
            phone: account.phone.clone(),
        }
    }
}
