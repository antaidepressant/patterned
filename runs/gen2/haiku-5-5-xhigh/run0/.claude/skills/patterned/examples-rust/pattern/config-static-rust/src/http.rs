pub mod config;

pub struct Server {
    config: config::Config,
}

impl Server {
    pub fn new(config: impl Into<config::Config>) -> Self {
        Self {
            config: config.into(),
        }
    }
}
