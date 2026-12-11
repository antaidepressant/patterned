use crate::config::{DatabaseSchema, DatabaseUrl};

#[derive(Debug)]
#[cfg_attr(test, derive(Default))]
pub struct Config {
    pub schema: DatabaseSchema,
    pub url: DatabaseUrl,
}

impl From<&crate::config::Config> for Config {
    fn from(config: &crate::config::Config) -> Self {
        Self {
            schema: config.database_schema.clone().unwrap_or_default(),
            url: config.database_url.clone(),
        }
    }
}
