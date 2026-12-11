use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Write;
use std::process::ExitCode;

use serde::Deserialize;

const RATES_URL: &str = "https://api.frankfurter.dev/v1/2025-12-31";

#[derive(Deserialize)]
struct RatesResponse {
    base: String,
    date: String,
    rates: BTreeMap<String, f64>,
}

fn main() -> ExitCode {
    if std::env::args_os().len() > 1 {
        eprintln!("usage: frankfurter-rates (takes no arguments)");
        return ExitCode::from(2);
    }

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let response: RatesResponse = ureq::get(RATES_URL).call()?.body_mut().read_json()?;
    print!("{}", render(&response));
    Ok(())
}

fn render(response: &RatesResponse) -> String {
    let mut out = String::new();
    writeln!(
        out,
        "Exchange rates for {} (base: {})",
        german_date(&response.date),
        response.base
    )
    .unwrap();
    for (code, rate) in &response.rates {
        writeln!(
            out,
            "1 {} = {} {}",
            response.base,
            format_german(*rate),
            code
        )
        .unwrap();
    }
    out
}

/// Formats a number the German way: "." separates thousands, "," separates decimals.
fn format_german(value: f64) -> String {
    // `to_string` on an f64 gives the shortest round-tripping form and never uses exponents.
    let plain = value.to_string();
    let (sign, unsigned) = match plain.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", plain.as_str()),
    };
    let (int_part, frac_part) = match unsigned.split_once('.') {
        Some((int, frac)) => (int, Some(frac)),
        None => (unsigned, None),
    };

    let mut grouped = String::new();
    for (i, ch) in int_part.chars().enumerate() {
        if i > 0 && (int_part.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }

    match frac_part {
        Some(frac) => format!("{sign}{grouped},{frac}"),
        None => format!("{sign}{grouped}"),
    }
}

/// Converts an ISO date ("2025-12-31") to the German form ("31.12.2025").
fn german_date(iso: &str) -> String {
    match iso.split('-').collect::<Vec<_>>().as_slice() {
        [year, month, day] => format!("{day}.{month}.{year}"),
        _ => iso.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_decimal_comma_and_thousands_dot() {
        assert_eq!(format_german(1.175), "1,175");
        assert_eq!(format_german(184.09), "184,09");
        assert_eq!(format_german(1696.94), "1.696,94");
        assert_eq!(format_german(19640.83), "19.640,83");
        assert_eq!(format_german(1234567.5), "1.234.567,5");
        assert_eq!(format_german(-1234.5), "-1.234,5");
        assert_eq!(format_german(0.9314), "0,9314");
    }

    #[test]
    fn formats_german_date() {
        assert_eq!(german_date("2025-12-31"), "31.12.2025");
        assert_eq!(german_date("not-a-date-at-all"), "not-a-date-at-all");
    }

    #[test]
    fn renders_rates_sorted_in_german_format() {
        let response = RatesResponse {
            base: "EUR".to_string(),
            date: "2025-12-31".to_string(),
            rates: BTreeMap::from([
                ("USD".to_string(), 1.175),
                ("JPY".to_string(), 184.09),
                ("IDR".to_string(), 19640.83),
            ]),
        };
        assert_eq!(
            render(&response),
            "Exchange rates for 31.12.2025 (base: EUR)\n\
             1 EUR = 19.640,83 IDR\n\
             1 EUR = 184,09 JPY\n\
             1 EUR = 1,175 USD\n"
        );
    }
}
