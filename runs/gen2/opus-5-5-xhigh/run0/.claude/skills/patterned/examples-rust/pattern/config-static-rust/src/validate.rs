use crate::config::{Config, DatabaseSchema, Port};

#[test]
fn a_config_of_a_subsystem_has_a_default_in_tests() {
    let _ = crate::db::config::Config::default();
    let _ = crate::http::config::Config::default();
}

#[test]
fn an_absent_optional_value_gives_the_default_of_its_newtype() {
    let config = Config::default();
    let db = crate::db::config::Config::from(&config);
    let http = crate::http::config::Config::from(&config);

    assert_eq!(
        format!("{:?}", db.schema),
        format!("{:?}", DatabaseSchema::default())
    );
    assert_eq!(format!("{:?}", http.port), format!("{:?}", Port::default()));
}
