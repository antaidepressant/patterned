use std::marker::PhantomData;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};
use serde_with::{DeserializeAs, SerializeAs};

use super::{Decode, Encode, View};

pub(in crate::domains) struct Serde<F>(PhantomData<F>);

trait SerializeEncoded<'a, T: 'a> {
    fn serialize_encoded<S: Serializer>(
        &self,
        value: &'a T,
        serializer: S,
    ) -> Result<S::Ok, S::Error>;
}

impl<'de, T, F: Default + Decode<T>> DeserializeAs<'de, T> for Serde<F>
where
    F::Raw: Deserialize<'de>,
{
    fn deserialize_as<D: Deserializer<'de>>(deserializer: D) -> Result<T, D::Error> {
        F::default()
            .decode(F::Raw::deserialize(deserializer)?)
            .map_err(de::Error::custom)
    }
}

impl<'v, T, F: Encode<T>> Serialize for View<'v, T, F>
where
    F::Raw<'v>: Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.format
            .encode(self.value)
            .map_err(ser::Error::custom)?
            .serialize(serializer)
    }
}

impl<T, F: Default + for<'a> SerializeEncoded<'a, T>> SerializeAs<T> for Serde<F> {
    fn serialize_as<S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
        F::default().serialize_encoded(value, serializer)
    }
}

impl<'a, T: 'a, F: Encode<T>> SerializeEncoded<'a, T> for F
where
    F::Raw<'a>: Serialize,
{
    fn serialize_encoded<S: Serializer>(
        &self,
        value: &'a T,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        self.encode(value)
            .map_err(ser::Error::custom)?
            .serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, value};

    use super::*;
    use crate::domains::{
        Value as _,
        currency::Currency,
        format::{Canonical, Viewable as _},
    };

    #[test]
    fn verbatim_serde_deserialize_as() {
        let currency: Result<Currency, _> = Serde::<Canonical>::deserialize_as(json!("EUR"));
        assert_eq!(currency.unwrap(), Currency::new("EUR".to_owned()).unwrap());
        let currency: Result<Currency, _> = Serde::<Canonical>::deserialize_as(json!("EURO"));
        assert_eq!(
            currency.unwrap_err().to_string(),
            "a currency code has 3 letters"
        );
    }

    #[test]
    fn verbatim_serde_serialize_as() {
        let currency = Currency::new("EUR".to_owned()).unwrap();
        let json = Serde::<Canonical>::serialize_as(&currency, value::Serializer);
        assert_eq!(json.unwrap(), json!("EUR"));
    }

    #[test]
    fn verbatim_serialize_encoded_serialize_encoded() {
        let currency = Currency::new("EUR".to_owned()).unwrap();
        let json = Canonical.serialize_encoded(&currency, value::Serializer);
        assert_eq!(json.unwrap(), json!("EUR"));
    }

    #[test]
    fn verbatim_view_serialize() {
        let currency = Currency::new("EUR".to_owned()).unwrap();
        let json = currency.view(Canonical).serialize(value::Serializer);
        assert_eq!(json.unwrap(), json!("EUR"));
    }
}
