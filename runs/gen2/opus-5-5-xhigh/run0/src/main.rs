//! Prints the exchange rates of the Frankfurter API for 2025-12-31 in the German standard format.

mod domains;
mod frankfurter;
mod report;

use std::process::ExitCode;

use clients_http::HttpClient;
use jiff::civil;

use crate::{
    domains::{Value as _, rate_date::RateDate},
    frankfurter::Frankfurter,
    report::Report,
};

fn main() -> ExitCode {
    // REVIEW 10: The application gets the rates of 2025-12-31, and `new` takes this constant directly.
    let Ok(date) = RateDate::new(civil::date(2025, 12, 31));
    match Frankfurter::new(HttpClient::new()).rates(&date) {
        Ok(rates) => {
            print!("{}", Report::new(&rates));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
