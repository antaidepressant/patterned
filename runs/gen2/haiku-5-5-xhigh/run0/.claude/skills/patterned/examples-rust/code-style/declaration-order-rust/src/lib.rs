pub mod report {
    use std::fmt::Write;

    use crate::Entry;

    pub fn lines(entries: &[Entry]) -> String {
        let mut lines = String::new();
        for entry in entries {
            writeln!(lines, "{} {}", entry.amount, entry.currency)
                .expect("a String takes each line");
        }
        lines
    }
}

pub mod rules {
    pub const MAX_ENTRIES: usize = 1000;
}

use std::fmt;
use std::ops::Add;

#[macro_export]
macro_rules! cents {
    ($amount:expr) => {
        $crate::Money::new($amount)
    };
}

#[macro_export]
macro_rules! euros {
    ($amount:expr) => {
        $crate::Money::new($amount * 100)
    };
}

pub const DEFAULT_CURRENCY: Currency = Currency::Eur;
pub static LEDGER_NAME: &str = "main";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Currency {
    Chf,
    Eur,
    Usd,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Entry {
    pub amount: Money,
    pub currency: Currency,
    pub state: State,
}

pub trait Ledger {
    const LIMIT: usize;
    type Error;
    fn book(&mut self, entry: Entry) -> Result<(), Self::Error>;
    fn total(&self) -> Money;
}

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Money {
    cents: i64,
}

#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "the derived Ord ranks the states in the order of their life cycle"
)]
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum State {
    Open,
    Booked,
    Closed,
}

impl Entry {
    pub fn is_open(&self) -> bool {
        self.state == State::Open
    }

    pub fn new(amount: Money, currency: Currency) -> Self {
        Self {
            amount,
            currency,
            state: State::Open,
        }
    }
}

impl Money {
    pub const ZERO: Self = Self::new(0);

    pub fn cents(&self) -> i64 {
        self.cents
    }

    pub const fn new(cents: i64) -> Self {
        Self { cents }
    }
}

impl Add for Money {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.cents + other.cents)
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = match self {
            Self::Chf => "CHF",
            Self::Eur => "EUR",
            Self::Usd => "USD",
        };
        f.write_str(code)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let cents = self.cents.unsigned_abs();
        write!(f, "{sign}{}.{:02}", cents / 100, cents % 100)
    }
}

impl From<i64> for Money {
    fn from(cents: i64) -> Self {
        Self::new(cents)
    }
}

pub fn balance(entries: &[Entry]) -> Money {
    entries
        .iter()
        .map(|entry| entry.amount)
        .fold(Money::ZERO, Add::add)
}

pub fn open(entries: &[Entry]) -> impl Iterator<Item = &Entry> {
    entries.iter().filter(|entry| entry.is_open())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balance_adds_the_amounts() {
        let entries = [
            Entry::new(cents!(150), Currency::Eur),
            Entry::new(euros!(2), Currency::Eur),
        ];
        assert_eq!(balance(&entries), Money::new(350));
    }

    #[test]
    fn money_shows_two_decimals() {
        assert_eq!(Money::new(1205).to_string(), "12.05");
        assert_eq!(Money::new(-5).to_string(), "-0.05");
    }
}
