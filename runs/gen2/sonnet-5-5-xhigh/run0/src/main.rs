mod domains;
mod frankfurter;

use std::process::ExitCode;

use clients_http::Client;

use crate::frankfurter::Frankfurter;

fn main() -> ExitCode {
    match Frankfurter::new(Client::new()).fetch_rates() {
        Ok(rates) => {
            println!("{rates}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
