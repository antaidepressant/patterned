use crate::config::{Port, PublicUrl};

#[derive(Debug)]
#[cfg_attr(test, derive(Default))]
pub struct Config {
    pub port: Port,
    pub public_url: Option<PublicUrl>,
}

impl From<&crate::config::Config> for Config {
    fn from(config: &crate::config::Config) -> Self {
        Self {
            port: config.port.unwrap_or_default(),
            public_url: config.public_url.clone(),
        }
    }
}
