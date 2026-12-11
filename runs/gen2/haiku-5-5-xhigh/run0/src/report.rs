use crate::domains::{
    date::GermanDate,
    format::{Canonical, Encode},
    rate::DecimalComma,
    table::RateTable,
};

impl RateTable {
    // REVIEW 8: The output uses English labels and the line layout `1 EUR = <rate> <code>`, which the reviewer confirms.
    pub(super) fn report(&self) -> String {
        let Ok(date) = GermanDate.encode(&self.date);
        let Ok(base) = Canonical.encode(&self.base);
        let mut text = format!("Exchange rates of {date}\n");
        for (code, rate) in &self.rates {
            let Ok(code) = Canonical.encode(code);
            let Ok(value) = DecimalComma.encode(rate);
            text.push_str(&format!("1 {base} = {value} {code}\n"));
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use crate::domains::table::RateTable;

    #[test]
    fn verbatim_rate_table_report() {
        let table = RateTable::from_json(
            r#"{"base":"EUR","date":"2025-12-31","rates":{"IDR":19640.83,"JPY":184.09,"USD":1.175}}"#,
        )
        .unwrap();
        assert_eq!(
            table.report(),
            "Exchange rates of 31.12.2025\n1 EUR = 19.640,83 IDR\n1 EUR = 184,09 JPY\n1 EUR = 1,175 USD\n"
        );
    }
}
