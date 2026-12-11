// HINT: the example reads no value of the configuration; an application reads them in its subsystems and has no such `expect`
#![expect(dead_code, reason = "the example reads no value of the configuration")]

mod config;
mod db;
mod http;

fn main() -> Result<(), config::Error> {
    let config = config::Config::load()?;

    let _pool = db::Pool::new(&config);
    let _server = http::Server::new(&config);

    Ok(())
}

// HINT: validator of the example; an application has no such module
#[cfg(test)]
mod validate;
