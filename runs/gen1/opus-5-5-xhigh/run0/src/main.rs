//! Ruft die Wechselkurse zum 31.12.2025 von der Frankfurter-API ab und gibt
//! sie im deutschen Standardformat aus (Datum `TT.MM.JJJJ`, Dezimalkomma,
//! Punkt als Tausendertrennzeichen).

use std::collections::BTreeMap;
use std::process::ExitCode;

use serde::Deserialize;

const API_BASE: &str = "https://api.frankfurter.dev/v1";
const DATE: &str = "2025-12-31";

#[derive(Debug, Deserialize)]
struct RatesResponse {
    amount: f64,
    base: String,
    date: String,
    rates: BTreeMap<String, f64>,
}

fn main() -> ExitCode {
    if std::env::args_os().len() > 1 {
        eprintln!("Fehler: Dieses Programm erwartet keine Argumente.");
        return ExitCode::FAILURE;
    }

    match fetch_rates() {
        Ok(response) => {
            print!("{}", render(&response));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Fehler beim Abrufen der Wechselkurse: {err}");
            ExitCode::FAILURE
        }
    }
}

fn fetch_rates() -> Result<RatesResponse, ureq::Error> {
    let url = format!("{API_BASE}/{DATE}");
    ureq::get(&url).call()?.body_mut().read_json()
}

fn render(response: &RatesResponse) -> String {
    let mut out = format!(
        "Wechselkurse vom {}\nBasis: {} {}\n",
        format_date_de(&response.date),
        format_number_de(response.amount),
        response.base,
    );

    // The API falls back to the previous business day if there is no data
    // for the requested date; make that visible instead of hiding it.
    if response.date != DATE {
        out.push_str(&format!(
            "Hinweis: Für den {} liegen keine Kurse vor, angezeigt werden die Kurse vom {}.\n",
            format_date_de(DATE),
            format_date_de(&response.date),
        ));
    }
    out.push('\n');

    let formatted: Vec<(&str, String)> = response
        .rates
        .iter()
        .map(|(code, rate)| (code.as_str(), format_number_de(*rate)))
        .collect();

    // Align the values on the decimal comma.
    let int_width = formatted
        .iter()
        .map(|(_, value)| integer_part(value).chars().count())
        .max()
        .unwrap_or(0);

    for (code, value) in &formatted {
        let pad = int_width - integer_part(value).chars().count();
        out.push_str(&format!("{code}  {:pad$}{value}\n", ""));
    }

    out
}

fn integer_part(formatted: &str) -> &str {
    formatted.split(',').next().unwrap_or(formatted)
}

/// Converts an ISO date (`JJJJ-MM-TT`) to German notation (`TT.MM.JJJJ`).
/// Anything that doesn't look like an ISO date is returned unchanged.
fn format_date_de(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    match parts.as_slice() {
        [year, month, day] => format!("{day}.{month}.{year}"),
        _ => iso.to_string(),
    }
}

/// Formats a number in German notation: `.` groups thousands, `,` separates
/// the decimals. All decimal places delivered by the API are kept, because
/// Rust prints `f64` with the shortest representation that round-trips.
fn format_number_de(value: f64) -> String {
    let plain = value.abs().to_string();
    let (int_digits, frac_digits) = plain.split_once('.').unwrap_or((&plain, ""));

    let mut grouped = String::with_capacity(int_digits.len() + int_digits.len() / 3);
    for (i, digit) in int_digits.chars().enumerate() {
        if i > 0 && (int_digits.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(digit);
    }

    let sign = if value.is_sign_negative() && value != 0.0 {
        "-"
    } else {
        ""
    };
    if frac_digits.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped},{frac_digits}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers_in_german_notation() {
        assert_eq!(format_number_de(1.0), "1");
        assert_eq!(format_number_de(1.175), "1,175");
        assert_eq!(format_number_de(0.8726), "0,8726");
        assert_eq!(format_number_de(385.15), "385,15");
        assert_eq!(format_number_de(1696.94), "1.696,94");
        assert_eq!(format_number_de(19640.83), "19.640,83");
        assert_eq!(format_number_de(1234567.5), "1.234.567,5");
        assert_eq!(format_number_de(-1234.5), "-1.234,5");
        assert_eq!(format_number_de(0.0001), "0,0001");
    }

    #[test]
    fn formats_dates_in_german_notation() {
        assert_eq!(format_date_de("2025-12-31"), "31.12.2025");
        assert_eq!(format_date_de("kein Datum"), "kein Datum");
    }

    #[test]
    fn renders_aligned_table() {
        let response = RatesResponse {
            amount: 1.0,
            base: "EUR".into(),
            date: DATE.into(),
            rates: BTreeMap::from([("IDR".into(), 19640.83), ("USD".into(), 1.175)]),
        };
        assert_eq!(
            render(&response),
            "Wechselkurse vom 31.12.2025\n\
             Basis: 1 EUR\n\
             \n\
             IDR  19.640,83\n\
             USD       1,175\n"
        );
    }

    #[test]
    fn notes_fallback_date() {
        let response = RatesResponse {
            amount: 1.0,
            base: "EUR".into(),
            date: "2025-12-30".into(),
            rates: BTreeMap::new(),
        };
        assert!(render(&response).contains(
            "Hinweis: Für den 31.12.2025 liegen keine Kurse vor, angezeigt werden die Kurse vom 30.12.2025."
        ));
    }
}
