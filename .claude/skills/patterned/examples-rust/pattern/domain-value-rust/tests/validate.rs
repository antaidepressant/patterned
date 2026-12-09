#[cfg(feature = "hint-serde")]
mod serde {
    use domain_value_rust::{
        Value as _,
        api::{Payment, PaymentRequest, PaymentResponse, PaymentResponseView},
        euro::Euro,
        format::{
            Canonical, Encode, Serde, Viewable,
            euro::{Decimal, RuntimeFormat, Truncated},
            iban::Print,
        },
        iban::Iban,
    };
    use static_assertions::assert_not_impl_any;

    assert_not_impl_any!(Euro: serde::Serialize, serde::Deserialize<'static>);
    assert_not_impl_any!(&Euro: serde::Serialize);
    assert_not_impl_any!(Iban: serde::Serialize, serde::Deserialize<'static>);
    assert_not_impl_any!(&Iban: serde::Serialize);

    #[serde_with::serde_as]
    #[derive(serde::Serialize)]
    struct Fee {
        #[serde_as(as = "Serde<Decimal>")]
        amount: Euro,
    }

    struct Tip;

    impl Encode<Tip> for Decimal {
        type Error = std::convert::Infallible;
        type Raw<'a> = &'static str;

        fn encode(&self, _: &Tip) -> Result<&'static str, std::convert::Infallible> {
            Ok("tip")
        }
    }

    #[test]
    fn a_payment_flows_from_a_request_to_a_response_and_a_text() {
        let request =
            r#"{"amount":"1250.5","fees":["2","0.5"],"iban":"de89 3704 0044 0532 0130 00"}"#;
        let payment = Payment::from(serde_json::from_str::<PaymentRequest>(request).unwrap());

        let response =
            r#"{"amount":"1250.50","fees":["2.00","0.50"],"iban":"DE89370400440532013000"}"#;
        assert_eq!(
            serde_json::to_string(&PaymentResponseView::from(&payment)).unwrap(),
            response
        );

        assert_eq!(
            payment.iban.view(Print).to_string(),
            "DE89 3704 0044 0532 0130 00"
        );

        for (format, text) in [
            (RuntimeFormat::Decimal(Decimal), "1250.50"),
            (RuntimeFormat::Truncated(Truncated), "1250"),
        ] {
            assert_eq!(payment.amount.view(format).to_string(), text);
        }

        assert_eq!(
            serde_json::to_string(&PaymentResponse::from(payment)).unwrap(),
            response
        );
    }

    #[test]
    fn format_writes_the_json_of_its_variant() {
        let Ok(euro) = Euro::new(125_050);
        let json = |format| serde_json::to_string(&euro.view(format)).unwrap();
        assert_eq!(
            json(RuntimeFormat::Canonical(Canonical)),
            serde_json::to_string(&euro.view(Canonical)).unwrap()
        );
        assert_eq!(
            json(RuntimeFormat::Decimal(Decimal)),
            serde_json::to_string(&euro.view(Decimal)).unwrap()
        );
        assert_eq!(
            json(RuntimeFormat::Truncated(Truncated)),
            serde_json::to_string(&euro.view(Truncated)).unwrap()
        );
    }

    // This test proves that `Serde<F>` writes through a format with two `Encode` impls, here `Decimal` for `Euro` and for `Tip`.
    // With the direct bound `for<'a> F::Raw<'a>: Serialize`, the compiler rejects the field with E0277: "a known limitation of the trait solver" of Rust 1.98.1.
    // The helper trait `SerializeEncoded<'a, T>` takes the lifetime as a parameter of the trait, and so avoids the limitation.
    #[test]
    fn serde_writes_through_a_format_with_two_encode_impls() {
        let Ok(amount) = Euro::new(1250);
        assert_eq!(
            serde_json::to_string(&Fee { amount }).unwrap(),
            r#"{"amount":"12.50"}"#
        );
        assert_eq!(Decimal.encode(&Tip), Ok("tip"));
    }
}

use std::{fmt::Display, ops::Deref, str::FromStr};

use domain_value_rust::{
    Value as _,
    euro::Euro,
    format::{
        Canonical, Decode, Encode, View, Viewable,
        euro::{Decimal, Error, RuntimeFormat, Truncated, WholeEuros},
        iban::Print,
    },
    iban::{self, Iban},
};
use static_assertions::{assert_impl_all, assert_not_impl_any};

assert_impl_all!(View<'static, Iban, Print>: Clone, Copy);
assert_not_impl_any!(Euro: AsRef<i64>, Default, Deref, Display, From<i64>, FromStr, ToString, TryFrom<i64>);
assert_not_impl_any!(&Euro: AsRef<i64>, Display, ToString);
assert_not_impl_any!(Iban: AsRef<str>, Default, Deref, Display, From<String>, FromStr, ToString, TryFrom<String>);
assert_not_impl_any!(&Iban: AsRef<str>, Display, ToString);
assert_not_impl_any!(i64: From<Euro>);
assert_not_impl_any!(String: From<Iban>);
assert_not_impl_any!(Truncated: Decode<Euro>);
assert_not_impl_any!(RuntimeFormat: Default);

const IBAN: &str = "DE89370400440532013000";

#[test]
fn canonical_guards_the_invariants() {
    let decoded: Result<Iban, _> = Canonical.decode(IBAN.to_lowercase());
    assert_eq!(decoded, Err(iban::Error::Characters));
}

#[test]
fn decimal_decode_guards_the_precision() {
    let Ok(cent) = Euro::new(1);
    assert_eq!(Decimal.decode("0.01".to_owned()), Ok(cent));
    assert_eq!(Decimal.decode("0.001".to_owned()), Err(Error::Precision));
}

#[test]
fn decimal_decode_guards_the_range() {
    let Ok(max) = Euro::new(i64::MAX);
    assert_eq!(Decimal.decode("92233720368547758.07".to_owned()), Ok(max));
    assert_eq!(
        Decimal.decode("92233720368547758.08".to_owned()),
        Err(Error::Range)
    );
}

#[test]
fn decimal_decode_normalizes_the_input() {
    let Ok(euro) = Euro::new(1250);
    assert_eq!(Decimal.decode("12.5".to_owned()), Ok(euro));
    let Ok(whole) = Euro::new(1200);
    assert_eq!(Decimal.decode("12".to_owned()), Ok(whole));
}

#[test]
fn format_writes_the_text_of_its_variant() {
    let Ok(euro) = Euro::new(125_050);
    assert_eq!(
        euro.view(RuntimeFormat::Canonical(Canonical)).to_string(),
        euro.view(Canonical).to_string()
    );
    assert_eq!(
        euro.view(RuntimeFormat::Decimal(Decimal)).to_string(),
        euro.view(Decimal).to_string()
    );
    assert_eq!(
        euro.view(RuntimeFormat::Truncated(Truncated)).to_string(),
        euro.view(Truncated).to_string()
    );
}

#[test]
fn print_decode_guards_the_invariants() {
    assert_eq!(
        Print.decode("de89 3704 0044 0532 0130 01".to_owned()),
        Err(iban::Error::Checksum)
    );
}

#[test]
fn print_decode_normalizes_the_input() {
    assert_eq!(
        Print.decode("de89 3704 0044 0532 0130 00".to_owned()),
        Iban::new(IBAN.to_owned())
    );
}

#[test]
fn round_trip_of_each_format() {
    let Ok(euro) = Euro::new(-1250);
    let Ok(cents) = Canonical.encode(&euro);
    assert_eq!(Canonical.decode(*cents), Ok(euro));
    let Ok(text) = Decimal.encode(&euro);
    assert_eq!(Decimal.decode(text), Ok(euro));
    let Ok(whole) = Euro::new(-1200);
    let euros = WholeEuros.encode(&whole).unwrap();
    assert_eq!(WholeEuros.decode(euros), Ok(whole));
    let iban = Iban::new(IBAN.to_owned()).unwrap();
    let Ok(text) = Canonical.encode(&iban);
    assert_eq!(Canonical.decode(text.clone()), Ok(iban.clone()));
    let Ok(text) = Print.encode(&iban);
    assert_eq!(Print.decode(text), Ok(iban));
}

// This test proves that `Display` of `View` ignores the flags of the caller, here a width and a precision.
// If `Display` passed the formatter on to the raw form, the precision `.4` would cut the text to its first four characters.
#[test]
fn view_ignores_the_flags_of_the_caller() {
    let iban = Iban::new(IBAN.to_owned()).unwrap();
    assert_eq!(
        format!("{:>30.4}", iban.view(Print)),
        "DE89 3704 0044 0532 0130 00"
    );
}

#[test]
fn whole_euros_decode_guards_the_range() {
    let Ok(max) = Euro::new(i64::MAX / 100 * 100);
    assert_eq!(WholeEuros.decode(i64::MAX / 100), Ok(max));
    assert_eq!(WholeEuros.decode(i64::MAX / 100 + 1), Err(Error::Range));
}

#[test]
fn whole_euros_encode_guards_the_precision() {
    let Ok(whole) = Euro::new(1200);
    assert_eq!(WholeEuros.encode(&whole), Ok(12));
    let Ok(cents) = Euro::new(1201);
    assert_eq!(WholeEuros.encode(&cents), Err(Error::Precision));
}
