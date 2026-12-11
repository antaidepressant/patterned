mod domains;
mod frankfurter;
mod report;

use std::process::ExitCode;

use chrono::NaiveDate;

use crate::{
    domains::{Value as _, date::RateDate},
    frankfurter::Frankfurter,
};

fn main() -> ExitCode {
    // REVIEW 5: The request date is a constant, so no input reaches the domain value.
    let Ok(date) =
        RateDate::new(NaiveDate::from_ymd_opt(2025, 12, 31).expect("2025-12-31 is a valid date"));
    match Frankfurter::new().rates(&date) {
        Ok(table) => {
            print!("{}", table.report());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
