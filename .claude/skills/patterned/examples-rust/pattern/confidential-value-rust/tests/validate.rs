#[cfg(feature = "hint-serde")]
use confidential_value_rust::account::AccountRow;
use confidential_value_rust::{account::Account, confidential::Confidential};

#[cfg(feature = "hint-serde")]
const JSON: &str = r#"{"api_key":"sk-123","email":"ada@example.com","id":7,"phone":null}"#;

fn account() -> Account {
    Account {
        api_key: Confidential::new("sk-123".to_owned()),
        email: Confidential::new("ada@example.com".to_owned()),
        id: 7,
        phone: Confidential::new(Some("+49 30 1234567".to_owned())),
    }
}

#[test]
fn debug_prints_placeholders() {
    assert_eq!(
        format!("{:?}", account()),
        "Account { api_key: [redacted: secret], email: [redacted: pii], id: 7, phone: [redacted: pii] }"
    );
}

#[cfg(feature = "hint-serde")]
#[test]
fn deserialize_error_hides_value() {
    let json = r#"{"api_key":4111111111111111,"email":"ada@example.com","id":7,"phone":null}"#;
    let error = serde_json::from_str::<Account>(json).unwrap_err();

    assert_eq!(
        error.to_string(),
        "invalid value: [redacted: secret], expected alloc::string::String at line 1 column 27"
    );
}

#[cfg(feature = "hint-serde")]
#[test]
fn deserialize_reads_values() {
    let account: Account = serde_json::from_str(JSON).unwrap();

    assert_eq!(account.api_key.as_confidential_inner(), "sk-123");
    assert_eq!(account.phone.as_confidential_inner(), &None);
}

#[test]
fn display_prints_placeholder() {
    assert_eq!(account().email.to_string(), "[redacted: pii]");
}

#[cfg(feature = "hint-subtle")]
#[test]
fn secrets_compare_in_constant_time() {
    let account = account();

    assert!(account.api_key == Confidential::new("sk-123".to_owned()));
    assert!(account.api_key != Confidential::new("sk-124".to_owned()));
}

#[cfg(feature = "hint-serde")]
#[test]
fn serialize_writes_output_type() {
    assert_eq!(
        serde_json::to_string(&AccountRow::from(&account())).unwrap(),
        r#"{"email":"ada@example.com","id":7,"phone":"+49 30 1234567"}"#
    );
}
