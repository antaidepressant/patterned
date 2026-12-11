mod domains;
mod frankfurter;
mod report;

use std::{
    error::Error,
    io::{self, Write as _},
};

use clients_http::Client;
use time::macros::date;

use crate::{
    domains::{Value as _, date::Date},
    frankfurter::Frankfurter,
    report::Report,
};

#[rustfmt::skip::macros(date)]
const DATE: time::Date = date!(2025-12-31);

// REVIEW 8: `main` prints an error in its `Debug` form and exits with the code 1, because the project has no choice for errors.
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    // REVIEW 9: `new` takes the constant `DATE` without a format, and the macro `date!` checks this constant at compile time.
    let Ok(date) = Date::new(DATE);
    let rates = Frankfurter::new(Client::new()?).rates(&date).await?;
    write!(io::stdout().lock(), "{}", Report(&rates))?;
    Ok(())
}
