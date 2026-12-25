//! Tests for the crate.

extern crate std;

/// `millis` milliseconds, which the test expects not to be zero.
fn millis(millis: u64) -> super::NonZeroDuration {
    super::NonZeroDuration::from_millis(millis).expect("non-zero duration")
}

/// `number`, which the test expects not to be zero.
fn nonzero_u32(number: u32) -> core::num::NonZeroU32 {
    core::num::NonZeroU32::new(number).expect("non-zero")
}

#[test]
fn new_rejects_zero() {
    assert_eq!(
        super::NonZeroDuration::new(core::time::Duration::ZERO),
        None
    );
}

#[test]
fn new_accepts_positive_duration() {
    let value = super::NonZeroDuration::new(core::time::Duration::from_millis(1));
    assert_eq!(
        value.map(super::NonZeroDuration::get),
        Some(core::time::Duration::from_millis(1))
    );
}

#[test]
fn min_is_one_nanosecond() {
    assert_eq!(
        super::NonZeroDuration::MIN.get(),
        core::time::Duration::from_nanos(1)
    );
}

#[test]
fn max_is_the_largest_duration() {
    assert_eq!(super::NonZeroDuration::MAX.get(), core::time::Duration::MAX);
}

#[test]
fn builds_in_const_context() {
    const TIMEOUT: super::NonZeroDuration = super::NonZeroDuration::from_secs(30).unwrap();
    assert_eq!(TIMEOUT.get(), core::time::Duration::from_secs(30));
}

#[test]
fn from_parts_builders_preserve_invariant() {
    assert_eq!(super::NonZeroDuration::from_secs(0), None);
    assert_eq!(super::NonZeroDuration::from_millis(0), None);
    assert_eq!(super::NonZeroDuration::from_micros(0), None);
    assert_eq!(super::NonZeroDuration::from_nanos(0), None);

    assert_eq!(
        super::NonZeroDuration::from_secs(2).map(super::NonZeroDuration::get),
        Some(core::time::Duration::from_secs(2))
    );
    assert_eq!(
        super::NonZeroDuration::from_millis(2).map(super::NonZeroDuration::get),
        Some(core::time::Duration::from_millis(2))
    );
    assert_eq!(
        super::NonZeroDuration::from_micros(2).map(super::NonZeroDuration::get),
        Some(core::time::Duration::from_micros(2))
    );
    assert_eq!(
        super::NonZeroDuration::from_nanos(2).map(super::NonZeroDuration::get),
        Some(core::time::Duration::from_nanos(2))
    );
}

#[test]
fn nonzero_numeric_builders_are_infallible() {
    let secs = core::num::NonZeroU64::new(2).expect("non-zero");
    let millis = core::num::NonZeroU64::new(3).expect("non-zero");
    let micros = core::num::NonZeroU64::new(4).expect("non-zero");
    let nanos = core::num::NonZeroU64::new(5).expect("non-zero");

    assert_eq!(
        super::NonZeroDuration::from_nonzero_secs(secs).get(),
        core::time::Duration::from_secs(2)
    );
    assert_eq!(
        super::NonZeroDuration::from_nonzero_millis(millis).get(),
        core::time::Duration::from_millis(3)
    );
    assert_eq!(
        super::NonZeroDuration::from_nonzero_micros(micros).get(),
        core::time::Duration::from_micros(4)
    );
    assert_eq!(
        super::NonZeroDuration::from_nonzero_nanos(nanos).get(),
        core::time::Duration::from_nanos(5)
    );
}

#[test]
fn try_from_duration() {
    assert_eq!(
        super::NonZeroDuration::try_from(core::time::Duration::from_secs(1)),
        Ok(super::NonZeroDuration(core::time::Duration::from_secs(1)))
    );
    assert_eq!(
        super::NonZeroDuration::try_from(core::time::Duration::ZERO),
        Err(super::ZeroError)
    );
}

#[test]
fn converts_back_to_duration() {
    assert_eq!(
        core::time::Duration::from(millis(5)),
        core::time::Duration::from_millis(5)
    );
    assert_eq!(
        AsRef::<core::time::Duration>::as_ref(&millis(5)),
        &core::time::Duration::from_millis(5)
    );
}

#[test]
fn as_units_match_duration() {
    let value = millis(1500);
    assert_eq!(value.as_secs(), 1);
    assert_eq!(value.as_millis(), 1500);
    assert_eq!(value.as_micros(), 1_500_000);
    assert_eq!(value.as_nanos(), 1_500_000_000);
    assert_eq!(value.as_secs_f64().to_bits(), 1.5_f64.to_bits());
    assert_eq!(value.as_secs_f32().to_bits(), 1.5_f32.to_bits());
}

#[test]
fn checked_add_keeps_nonzero_result() {
    let out = millis(5)
        .checked_add(core::time::Duration::from_millis(10))
        .expect("no overflow");
    assert_eq!(out.get(), core::time::Duration::from_millis(15));
}

#[test]
fn checked_add_rejects_overflow() {
    assert_eq!(
        super::NonZeroDuration::MAX.checked_add(core::time::Duration::from_nanos(1)),
        None
    );
}

#[test]
fn saturating_add_stops_at_max() {
    assert_eq!(
        super::NonZeroDuration::MAX.saturating_add(core::time::Duration::from_nanos(1)),
        super::NonZeroDuration::MAX
    );
}

#[test]
fn checked_mul_rejects_overflow() {
    assert_eq!(
        super::NonZeroDuration::MAX.checked_mul(nonzero_u32(2)),
        None
    );
}

#[test]
fn checked_mul_keeps_nonzero_result() {
    let out = millis(5).checked_mul(nonzero_u32(3)).expect("no overflow");
    assert_eq!(out.get(), core::time::Duration::from_millis(15));
}

#[test]
fn saturating_mul_keeps_nonzero_result() {
    let out = millis(5).saturating_mul(nonzero_u32(3));
    assert_eq!(out.get(), core::time::Duration::from_millis(15));
}

#[test]
fn saturating_mul_stops_at_max() {
    assert_eq!(
        super::NonZeroDuration::MAX.saturating_mul(nonzero_u32(2)),
        super::NonZeroDuration::MAX
    );
}

#[test]
fn add_duration_preserves_nonzero() {
    let out = millis(5) + core::time::Duration::from_millis(10);
    assert_eq!(out.get(), core::time::Duration::from_millis(15));
}

#[test]
fn add_nonzero_duration_preserves_nonzero() {
    let out = millis(5) + millis(10);
    assert_eq!(out.get(), core::time::Duration::from_millis(15));
}

#[test]
fn add_to_duration_preserves_nonzero() {
    let out = core::time::Duration::ZERO + millis(10);
    assert_eq!(out, millis(10));
}

#[test]
fn add_assign_preserves_nonzero() {
    let mut out = millis(5);
    out += core::time::Duration::from_millis(10);
    out += millis(1);
    assert_eq!(out, millis(16));
}

#[test]
fn mul_by_nonzero_number_preserves_nonzero() {
    assert_eq!(millis(5) * nonzero_u32(3), millis(15));
}

#[cfg(feature = "serde")]
#[test]
fn serde_matches_duration() {
    let value = millis(1500);
    let json = serde_json::to_string(&value).expect("serializes");
    assert_eq!(
        json,
        serde_json::to_string(&value.get()).expect("serializes")
    );
    assert_eq!(
        serde_json::from_str::<super::NonZeroDuration>(&json).expect("deserializes"),
        value
    );
}

#[cfg(feature = "serde")]
#[test]
fn serde_rejects_zero() {
    let json = serde_json::to_string(&core::time::Duration::ZERO).expect("serializes");
    use std::string::ToString as _;

    let error = serde_json::from_str::<super::NonZeroDuration>(&json).expect_err("zero duration");
    assert!(error.to_string().contains("duration must be non-zero"));
}

#[test]
fn compares_with_duration() {
    assert_eq!(millis(5), core::time::Duration::from_millis(5));
    assert_eq!(core::time::Duration::from_millis(5), millis(5));
    assert!(millis(5) > core::time::Duration::ZERO);
    assert!(core::time::Duration::from_millis(4) < millis(5));
}

#[test]
fn borrows_as_duration() {
    assert_eq!(
        core::borrow::Borrow::<core::time::Duration>::borrow(&millis(5)),
        &core::time::Duration::from_millis(5)
    );
}

#[cfg(feature = "arbitrary")]
#[test]
fn arbitrary_never_gives_zero() {
    use arbitrary::Arbitrary as _;

    let mut zeroes = arbitrary::Unstructured::new(&[0; 32]);
    assert_eq!(
        core::time::Duration::arbitrary(&mut zeroes),
        Ok(core::time::Duration::ZERO)
    );

    let mut zeroes = arbitrary::Unstructured::new(&[0; 32]);
    assert_eq!(
        super::NonZeroDuration::arbitrary(&mut zeroes),
        Ok(super::NonZeroDuration::MIN)
    );
}

#[cfg(feature = "arbitrary")]
#[test]
fn arbitrary_matches_duration_otherwise() {
    use arbitrary::Arbitrary as _;

    let bytes: [u8; 32] = core::array::from_fn(|index| u8::try_from(index).expect("small") + 1);
    let duration = core::time::Duration::arbitrary(&mut arbitrary::Unstructured::new(&bytes))
        .expect("enough bytes");
    let value = super::NonZeroDuration::arbitrary(&mut arbitrary::Unstructured::new(&bytes))
        .expect("enough bytes");
    assert_eq!(value, duration);
}

#[cfg(feature = "schemars")]
#[test]
fn schema_is_the_duration_schema_narrowed() {
    let mut schema =
        schemars::SchemaGenerator::default().into_root_schema_for::<super::NonZeroDuration>();
    let duration_schema =
        schemars::SchemaGenerator::default().into_root_schema_for::<core::time::Duration>();

    let narrowing = schema.remove("anyOf").expect("narrowed");
    assert_eq!(
        narrowing,
        serde_json::json!([
            { "properties": { "secs": { "minimum": 1 } } },
            { "properties": { "nanos": { "minimum": 1 } } },
        ])
    );

    assert_eq!(
        schema.insert("title".into(), "Duration".into()),
        Some("NonZeroDuration".into())
    );
    assert_eq!(schema, duration_schema);
}

#[test]
fn min_is_the_smallest_value() {
    assert_eq!(
        super::NonZeroDuration::new(core::time::Duration::from_nanos(1)),
        Some(super::NonZeroDuration::MIN)
    );
    assert!(super::NonZeroDuration::MIN < millis(1));
    assert!(super::NonZeroDuration::MIN < super::NonZeroDuration::MAX);
    assert_eq!(super::NonZeroDuration::MIN.as_secs(), 0);
    assert_eq!(super::NonZeroDuration::MIN.as_millis(), 0);
    assert_eq!(super::NonZeroDuration::MIN.as_micros(), 0);
    assert_eq!(super::NonZeroDuration::MIN.as_nanos(), 1);
}

#[test]
fn nonzero_numeric_builders_take_the_largest_number() {
    let largest = core::num::NonZeroU64::MAX;
    assert_eq!(
        super::NonZeroDuration::from_nonzero_secs(largest).get(),
        core::time::Duration::from_secs(u64::MAX)
    );
    assert_eq!(
        super::NonZeroDuration::from_nonzero_nanos(largest).get(),
        core::time::Duration::from_nanos(u64::MAX)
    );
}

#[test]
fn every_const_fn_runs_in_const_context() {
    const THREE: core::num::NonZeroU32 = core::num::NonZeroU32::new(3).unwrap();
    const TWO: core::num::NonZeroU64 = core::num::NonZeroU64::new(2).unwrap();
    const BASE: super::NonZeroDuration =
        super::NonZeroDuration::new(core::time::Duration::from_millis(1500)).unwrap();
    const BUILT: [super::NonZeroDuration; 8] = [
        super::NonZeroDuration::from_secs(2).unwrap(),
        super::NonZeroDuration::from_millis(2).unwrap(),
        super::NonZeroDuration::from_micros(2).unwrap(),
        super::NonZeroDuration::from_nanos(2).unwrap(),
        super::NonZeroDuration::from_nonzero_secs(TWO),
        super::NonZeroDuration::from_nonzero_millis(TWO),
        super::NonZeroDuration::from_nonzero_micros(TWO),
        super::NonZeroDuration::from_nonzero_nanos(TWO),
    ];
    const SUM: super::NonZeroDuration = BASE.checked_add(BASE.get()).unwrap();
    const CAPPED_SUM: super::NonZeroDuration =
        super::NonZeroDuration::MAX.saturating_add(BASE.get());
    const PRODUCT: super::NonZeroDuration = BASE.checked_mul(THREE).unwrap();
    const CAPPED_PRODUCT: super::NonZeroDuration =
        super::NonZeroDuration::MAX.saturating_mul(THREE);
    const UNITS: (u64, u128, u128, u128, f64, f32) = (
        BASE.as_secs(),
        BASE.as_millis(),
        BASE.as_micros(),
        BASE.as_nanos(),
        BASE.as_secs_f64(),
        BASE.as_secs_f32(),
    );

    assert_eq!(BUILT[0], BUILT[4]);
    assert_eq!(BUILT[1], BUILT[5]);
    assert_eq!(BUILT[2], BUILT[6]);
    assert_eq!(BUILT[3], BUILT[7]);
    assert_eq!(SUM, millis(3000));
    assert_eq!(CAPPED_SUM, super::NonZeroDuration::MAX);
    assert_eq!(PRODUCT, millis(4500));
    assert_eq!(CAPPED_PRODUCT, super::NonZeroDuration::MAX);
    assert_eq!(UNITS.0, 1);
    assert_eq!(UNITS.1, 1500);
    assert_eq!(UNITS.2, 1_500_000);
    assert_eq!(UNITS.3, 1_500_000_000);
    assert_eq!(UNITS.4.to_bits(), 1.5_f64.to_bits());
    assert_eq!(UNITS.5.to_bits(), 1.5_f32.to_bits());
}

#[test]
fn checked_add_of_zero_changes_nothing() {
    assert_eq!(
        millis(5).checked_add(core::time::Duration::ZERO),
        Some(millis(5))
    );
    assert_eq!(
        super::NonZeroDuration::MAX.checked_add(core::time::Duration::ZERO),
        Some(super::NonZeroDuration::MAX)
    );
}

#[test]
fn saturating_add_keeps_nonzero_result() {
    assert_eq!(
        millis(5).saturating_add(core::time::Duration::from_millis(10)),
        millis(15)
    );
    assert_eq!(
        millis(5).saturating_add(core::time::Duration::ZERO),
        millis(5)
    );
}

#[test]
fn mul_by_one_changes_nothing() {
    let one = nonzero_u32(1);
    let max = super::NonZeroDuration::MAX;
    assert_eq!(max.checked_mul(one), Some(max));
    assert_eq!(max.saturating_mul(one), max);
    assert_eq!(max * one, max);
    assert_eq!(
        super::NonZeroDuration::MIN * one,
        super::NonZeroDuration::MIN
    );
}

#[test]
#[should_panic]
fn add_duration_panics_on_overflow() {
    let _ = super::NonZeroDuration::MAX + core::time::Duration::from_nanos(1);
}

#[test]
#[should_panic]
fn add_nonzero_duration_panics_on_overflow() {
    let _ = super::NonZeroDuration::MAX + super::NonZeroDuration::MIN;
}

#[test]
#[should_panic]
fn add_to_duration_panics_on_overflow() {
    let _ = core::time::Duration::MAX + super::NonZeroDuration::MIN;
}

#[test]
#[should_panic]
fn add_assign_duration_panics_on_overflow() {
    let mut value = super::NonZeroDuration::MAX;
    value += core::time::Duration::from_nanos(1);
}

#[test]
#[should_panic]
fn add_assign_nonzero_duration_panics_on_overflow() {
    let mut value = super::NonZeroDuration::MAX;
    value += super::NonZeroDuration::MIN;
}

#[test]
#[should_panic]
fn mul_panics_on_overflow() {
    let _ = super::NonZeroDuration::MAX * nonzero_u32(2);
}

#[test]
fn duration_round_trips() {
    for duration in [
        core::time::Duration::from_nanos(1),
        core::time::Duration::from_millis(1500),
        core::time::Duration::MAX,
    ] {
        let value = super::NonZeroDuration::try_from(duration).expect("non-zero duration");
        assert_eq!(core::time::Duration::from(value), duration);
        assert_eq!(value.get(), duration);
    }
}

#[test]
fn zero_error_is_an_error_with_a_message() {
    use std::string::ToString as _;

    let error: &dyn core::error::Error = &super::ZeroError;
    assert_eq!(error.to_string(), "duration must be non-zero");
    assert!(error.source().is_none());
}

#[test]
fn orders_as_duration_does() {
    let mut values = [
        millis(30),
        super::NonZeroDuration::MAX,
        millis(2),
        super::NonZeroDuration::MIN,
    ];
    let mut durations = values.map(super::NonZeroDuration::get);
    values.sort();
    durations.sort();
    assert_eq!(values.map(super::NonZeroDuration::get), durations);
}

#[test]
fn compares_with_duration_in_every_order() {
    let smaller = core::time::Duration::from_millis(4);
    let same = core::time::Duration::from_millis(5);
    let larger = core::time::Duration::from_millis(6);
    let value = millis(5);

    assert_eq!(
        value.partial_cmp(&smaller),
        Some(core::cmp::Ordering::Greater)
    );
    assert_eq!(value.partial_cmp(&same), Some(core::cmp::Ordering::Equal));
    assert_eq!(value.partial_cmp(&larger), Some(core::cmp::Ordering::Less));
    assert_eq!(smaller.partial_cmp(&value), Some(core::cmp::Ordering::Less));
    assert_eq!(same.partial_cmp(&value), Some(core::cmp::Ordering::Equal));
    assert_eq!(
        larger.partial_cmp(&value),
        Some(core::cmp::Ordering::Greater)
    );
    assert_ne!(value, smaller);
    assert_ne!(larger, value);
}

/// [`core::borrow::Borrow`] requires the borrowed form to hash and compare
/// as the owned one, which the lookups below rely on.
#[test]
fn looks_up_by_duration_in_collections() {
    let hashed = std::collections::HashSet::from([millis(5), super::NonZeroDuration::MAX]);
    assert!(hashed.contains(&core::time::Duration::from_millis(5)));
    assert!(hashed.contains(&core::time::Duration::MAX));
    assert!(!hashed.contains(&core::time::Duration::from_millis(6)));
    assert!(!hashed.contains(&core::time::Duration::ZERO));

    let ordered = std::collections::BTreeSet::from([millis(5), super::NonZeroDuration::MAX]);
    assert!(ordered.contains(&core::time::Duration::from_millis(5)));
    assert!(!ordered.contains(&core::time::Duration::from_millis(6)));
}

#[test]
fn hashes_as_duration_does() {
    use core::hash::BuildHasher as _;

    let state = std::hash::RandomState::new();
    for value in [
        super::NonZeroDuration::MIN,
        millis(1500),
        super::NonZeroDuration::MAX,
    ] {
        assert_eq!(state.hash_one(value), state.hash_one(value.get()));
    }
}

#[test]
fn debug_names_the_type() {
    assert_eq!(std::format!("{:?}", millis(1500)), "NonZeroDuration(1.5s)");
}

#[test]
fn is_as_shareable_as_duration() {
    /// Compiles only for a type that has the auto traits of
    /// [`core::time::Duration`].
    fn assert_auto_traits<
        Value: Copy + Send + Sync + Unpin + core::panic::UnwindSafe + core::panic::RefUnwindSafe + 'static,
    >() {
    }

    assert_auto_traits::<super::NonZeroDuration>();
    assert_auto_traits::<super::ZeroError>();
}

#[test]
fn has_the_layout_of_duration() {
    assert_eq!(
        size_of::<super::NonZeroDuration>(),
        size_of::<core::time::Duration>()
    );
    assert_eq!(
        align_of::<super::NonZeroDuration>(),
        align_of::<core::time::Duration>()
    );
}

#[cfg(feature = "serde")]
#[test]
fn serde_round_trips_the_extremes() {
    for value in [super::NonZeroDuration::MIN, super::NonZeroDuration::MAX] {
        let json = serde_json::to_string(&value).expect("serializes");
        assert_eq!(
            serde_json::from_str::<super::NonZeroDuration>(&json).expect("deserializes"),
            value
        );
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_reads_what_duration_reads() {
    for (json, duration) in [
        (
            r#"{"secs":0,"nanos":1}"#,
            core::time::Duration::from_nanos(1),
        ),
        (
            r#"{"secs":1,"nanos":0}"#,
            core::time::Duration::from_secs(1),
        ),
        (r#"{"nanos":5,"secs":2}"#, core::time::Duration::new(2, 5)),
        // More than a second of nanoseconds carries over into the seconds.
        (
            r#"{"secs":0,"nanos":1000000000}"#,
            core::time::Duration::from_secs(1),
        ),
        // The sequence form.
        ("[2,5]", core::time::Duration::new(2, 5)),
    ] {
        assert_eq!(
            serde_json::from_str::<core::time::Duration>(json).expect("deserializes"),
            duration
        );
        assert_eq!(
            serde_json::from_str::<super::NonZeroDuration>(json).expect("deserializes"),
            duration
        );
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_rejects_zero_in_every_form() {
    use std::string::ToString as _;

    for json in [
        r#"{"secs":0,"nanos":0}"#,
        r#"{"nanos":0,"secs":0}"#,
        "[0,0]",
    ] {
        assert_eq!(
            serde_json::from_str::<core::time::Duration>(json).expect("deserializes"),
            core::time::Duration::ZERO
        );
        let error =
            serde_json::from_str::<super::NonZeroDuration>(json).expect_err("zero duration");
        assert!(error.is_data());
        assert!(error.to_string().contains("duration must be non-zero"));
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_rejects_what_duration_rejects() {
    for json in [
        "5",
        r#""5s""#,
        "null",
        r#"{"secs":1}"#,
        r#"{"nanos":1}"#,
        r#"{"secs":-1,"nanos":0}"#,
        r#"{"secs":18446744073709551615,"nanos":1000000000}"#,
    ] {
        assert!(serde_json::from_str::<core::time::Duration>(json).is_err());
        assert!(serde_json::from_str::<super::NonZeroDuration>(json).is_err());
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_reads_an_absent_value_as_none() {
    assert_eq!(
        serde_json::from_str::<Option<super::NonZeroDuration>>("null").expect("deserializes"),
        None
    );
}

#[cfg(feature = "arbitrary")]
#[test]
fn arbitrary_follows_duration_for_any_input() {
    use arbitrary::Arbitrary as _;

    let mut seed = 0x9e37_79b9_u32;
    for length in 0..64_usize {
        let bytes: std::vec::Vec<u8> = core::iter::repeat_with(|| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed.to_be_bytes()[0]
        })
        .take(length)
        .collect();

        let duration = core::time::Duration::arbitrary(&mut arbitrary::Unstructured::new(&bytes))
            .expect("arbitrary duration");
        let value = super::NonZeroDuration::arbitrary(&mut arbitrary::Unstructured::new(&bytes))
            .expect("arbitrary non-zero duration");
        if duration.is_zero() {
            assert_eq!(value, super::NonZeroDuration::MIN);
        } else {
            assert_eq!(value, duration);
        }
    }
}

#[cfg(feature = "arbitrary")]
#[test]
fn arbitrary_takes_as_many_bytes_as_duration() {
    use arbitrary::Arbitrary as _;

    assert_eq!(
        super::NonZeroDuration::size_hint(0),
        core::time::Duration::size_hint(0)
    );

    let bytes = [7; 32];
    let mut for_duration = arbitrary::Unstructured::new(&bytes);
    let mut for_value = arbitrary::Unstructured::new(&bytes);
    core::time::Duration::arbitrary(&mut for_duration).expect("enough bytes");
    super::NonZeroDuration::arbitrary(&mut for_value).expect("enough bytes");
    assert_eq!(for_value.len(), for_duration.len());
}

#[cfg(feature = "schemars")]
#[test]
fn schema_has_its_own_name() {
    use schemars::JsonSchema as _;

    assert_eq!(super::NonZeroDuration::schema_name(), "NonZeroDuration");
    assert_eq!(
        super::NonZeroDuration::schema_id(),
        "nonzero_duration::NonZeroDuration"
    );
    assert_ne!(
        super::NonZeroDuration::schema_id(),
        core::time::Duration::schema_id()
    );
    assert!(!super::NonZeroDuration::inline_schema());
}

#[cfg(feature = "schemars")]
#[test]
fn schema_is_a_definition_next_to_duration() {
    /// A type that holds both kinds of duration.
    struct Both;

    impl schemars::JsonSchema for Both {
        fn schema_name() -> std::borrow::Cow<'static, str> {
            "Both".into()
        }

        fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
            schemars::json_schema!({
                "type": "object",
                "properties": {
                    "plain": generator.subschema_for::<core::time::Duration>(),
                    "non_zero": generator.subschema_for::<super::NonZeroDuration>(),
                },
            })
        }
    }

    let schema = schemars::SchemaGenerator::default().into_root_schema_for::<Both>();
    let definitions = schema
        .get("$defs")
        .and_then(serde_json::Value::as_object)
        .expect("definitions");
    assert!(definitions.contains_key("Duration"));
    assert!(definitions["NonZeroDuration"].get("anyOf").is_some());
    assert!(definitions["Duration"].get("anyOf").is_none());
}
