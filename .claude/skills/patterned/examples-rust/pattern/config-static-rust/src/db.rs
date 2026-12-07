pub mod config;

// HINT: the example does not read this constant; an application reads it in the subsystem
const MAX_CONNECTIONS: u32 = 10;

pub struct Pool {
    config: config::Config,
}

impl Pool {
    pub fn new(config: impl Into<config::Config>) -> Self {
        Self {
            config: config.into(),
        }
    }
}
