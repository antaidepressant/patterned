use confidential_value_rust::{
    account::{Account, Address},
    confidential::{Confidential, Pii},
};
use static_assertions::assert_not_impl_any;
use zeroize::Zeroizing;

assert_not_impl_any!(Address: std::fmt::Debug, zeroize::Zeroize);
assert_not_impl_any!(Confidential<Zeroizing<String>, Pii>: std::fmt::Display);

fn account() -> Account {
    Account {
        address: Confidential::new(Address {
            city: "Berlin".to_owned(),
            street: "Unter den Linden 1".to_owned(),
        }),
        api_key: Confidential::new(Zeroizing::new("sk-123".to_owned())),
        email: Confidential::new(Zeroizing::new("ada@example.com".to_owned())),
        id: 7,
        phone: Confidential::new(Zeroizing::new(Some("+49 30 1234567".to_owned()))),
    }
}

#[test]
fn change_email_error_hides_value() {
    let error = account()
        .change_email(Confidential::new(Zeroizing::new(
            "ada.example.com".to_owned(),
        )))
        .unwrap_err();

    assert_eq!(error.to_string(), "not an e-mail address: [redacted: pii]");
    assert_eq!(format!("{error:?}"), "Email([redacted: pii])");
}

#[test]
fn debug_prints_placeholders() {
    assert_eq!(
        format!("{:?}", account()),
        "Account { address: [redacted: pii], api_key: [redacted: secret], email: [redacted: pii], id: 7, phone: [redacted: pii] }"
    );
}

#[cfg(feature = "hint-subtle")]
#[test]
fn secrets_compare_in_constant_time() {
    let account = account();

    assert!(account.api_key == Confidential::new(Zeroizing::new("sk-123".to_owned())));
    assert!(account.api_key != Confidential::new(Zeroizing::new("sk-124".to_owned())));
}
