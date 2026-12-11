//! Fetches the euro foreign exchange reference rates for 2025-12-31 from the
//! Frankfurter API and prints them using German number and date conventions
//! (`31.12.2025`, `1.696,94`).

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Duration;

use serde::Deserialize;

const URL: &str = "https://api.frankfurter.dev/v1/2025-12-31";

/// Rates are shown with at least this many decimals, so the columns line up.
const MIN_DECIMALS: usize = 4;

#[derive(Debug, Deserialize)]
struct RatesResponse {
    base: String,
    /// ISO date (`YYYY-MM-DD`) the rates are valid for.
    date: String,
    /// Currency code -> units of that currency per one unit of `base`.
    /// A `BTreeMap` keeps the output sorted by currency code.
    rates: BTreeMap<String, f64>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Fehler: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let response = fetch_rates()?;
    print!("{}", render(&response)?);
    Ok(())
}

fn fetch_rates() -> Result<RatesResponse, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .into();

    let body = agent
        .get(URL)
        .call()
        .map_err(|e| format!("Abruf von {URL} fehlgeschlagen: {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Antwort von {URL} konnte nicht gelesen werden: {e}"))?;

    let response: RatesResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Antwort von {URL} ist kein gültiges JSON-Format: {e}"))?;

    if response.rates.is_empty() {
        return Err(format!("Antwort von {URL} enthält keine Wechselkurse"));
    }
    Ok(response)
}

/// Builds the complete text output: a header line followed by one line per currency.
fn render(response: &RatesResponse) -> Result<String, String> {
    let date = format_german_date(&response.date)?;

    let formatted: Vec<(&str, String)> = response
        .rates
        .iter()
        .map(|(code, rate)| (code.as_str(), format_german_number(*rate, MIN_DECIMALS)))
        .collect();
    let width = formatted
        .iter()
        .map(|(_, rate)| rate.chars().count())
        .max()
        .unwrap_or(0);

    let mut out = format!("Wechselkurse vom {date} (1 {} =)\n", response.base);
    for (code, rate) in &formatted {
        out.push_str(&format!("{code}  {rate:>width$}\n"));
    }
    Ok(out)
}

/// Converts an ISO date (`2025-12-31`) to the German format (`31.12.2025`).
fn format_german_date(iso: &str) -> Result<String, String> {
    let invalid = || format!("Ungültiges Datum in der Antwort: {iso:?}");

    let mut parts = iso.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(invalid());
    };

    let is_digits = |s: &str, len: usize| s.len() == len && s.bytes().all(|b| b.is_ascii_digit());
    if !(is_digits(year, 4) && is_digits(month, 2) && is_digits(day, 2)) {
        return Err(invalid());
    }
    Ok(format!("{day}.{month}.{year}"))
}

/// Formats a number the German way: `.` as thousands separator and `,` as
/// decimal separator, with at least `min_decimals` decimals.
///
/// The value's shortest round-trip decimal representation is used, so the
/// digits delivered by the API are reproduced exactly (no rounding).
fn format_german_number(value: f64, min_decimals: usize) -> String {
    let plain = value.to_string(); // never in scientific notation
    let (sign, unsigned) = match plain.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", plain.as_str()),
    };
    let (int_part, frac_part) = unsigned.split_once('.').unwrap_or((unsigned, ""));

    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (i, digit) in int_part.chars().enumerate() {
        if i > 0 && (int_part.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(digit);
    }

    format!("{sign}{grouped},{frac_part:0<min_decimals$}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_use_german_separators() {
        assert_eq!(format_german_number(1.175, 4), "1,1750");
        assert_eq!(format_german_number(0.8726, 4), "0,8726");
        assert_eq!(format_german_number(385.15, 4), "385,1500");
        assert_eq!(format_german_number(1696.94, 4), "1.696,9400");
        assert_eq!(format_german_number(19640.83, 4), "19.640,8300");
        assert_eq!(format_german_number(1234567.0, 2), "1.234.567,00");
        assert_eq!(format_german_number(-1234.5, 2), "-1.234,50");
    }

    #[test]
    fn extra_decimals_are_not_rounded() {
        assert_eq!(format_german_number(105.5965, 4), "105,5965");
        assert_eq!(format_german_number(1.123456, 4), "1,123456");
    }

    #[test]
    fn dates_use_german_format() {
        assert_eq!(format_german_date("2025-12-31").unwrap(), "31.12.2025");
        assert!(format_german_date("2025-12").is_err());
        assert!(format_german_date("2025-12-31-01").is_err());
        assert!(format_german_date("31.12.2025").is_err());
        assert!(format_german_date("").is_err());
    }

    #[test]
    fn renders_aligned_table() {
        let response: RatesResponse = serde_json::from_str(
            r#"{"amount":1.0,"base":"EUR","date":"2025-12-31",
                "rates":{"USD":1.175,"JPY":184.09,"IDR":19640.83}}"#,
        )
        .unwrap();
        assert_eq!(
            render(&response).unwrap(),
            "Wechselkurse vom 31.12.2025 (1 EUR =)\n\
             IDR  19.640,8300\n\
             JPY     184,0900\n\
             USD       1,1750\n"
        );
    }
}
