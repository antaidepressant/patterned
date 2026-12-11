#[derive(Debug)]
#[cfg_attr(test, derive(Default))]
pub struct Config {
    pub database_schema: Option<DatabaseSchema>,
    pub database_url: DatabaseUrl,
    pub port: Option<Port>,
    pub public_url: Option<PublicUrl>,
}

// HINT: each newtype here has no check and no accessor; an invariant of the newtype or the validation of its type checks a value, and the visibility choice of the project decides how a subsystem reads it
#[derive(Clone, Debug)]
pub struct DatabaseSchema(String);

#[derive(Clone, Debug)]
pub struct DatabaseUrl(String);

// HINT: plain error enum; the loader of the project defines its variants
#[derive(Debug)]
pub enum Error {}

#[derive(Clone, Copy, Debug)]
pub struct Port(u16);

#[derive(Clone, Debug)]
pub struct PublicUrl(String);

impl Config {
    pub fn load() -> Result<Self, Error> {
        // HINT: plain values in place of a loader; the loader of the project replaces them
        Ok(Self {
            database_schema: None,
            database_url: DatabaseUrl("postgres://localhost/app".to_owned()),
            port: None,
            public_url: Some(PublicUrl("https://example.com".to_owned())),
        })
    }
}

impl Default for DatabaseSchema {
    fn default() -> Self {
        Self("app".to_owned())
    }
}

#[cfg(test)]
impl Default for DatabaseUrl {
    fn default() -> Self {
        Self("postgres://localhost/test".to_owned())
    }
}

impl Default for Port {
    fn default() -> Self {
        Self(8080)
    }
}
