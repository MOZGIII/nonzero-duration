//! [`schemars::JsonSchema`] for [`crate::NonZeroDuration`].

#![cfg(feature = "schemars")]

extern crate alloc;

/// The schema of [`core::time::Duration`], narrowed to the values that have
/// a non-zero part.
impl schemars::JsonSchema for crate::NonZeroDuration {
    fn schema_name() -> alloc::borrow::Cow<'static, str> {
        "NonZeroDuration".into()
    }

    fn schema_id() -> alloc::borrow::Cow<'static, str> {
        "nonzero_duration::NonZeroDuration".into()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let mut schema = core::time::Duration::json_schema(generator);
        schema.insert(
            alloc::borrow::ToOwned::to_owned("anyOf"),
            serde_json::json!([
                { "properties": { "secs": { "minimum": 1 } } },
                { "properties": { "nanos": { "minimum": 1 } } },
            ]),
        );
        schema
    }
}
