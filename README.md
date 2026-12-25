# nonzero-duration

A duration that is never zero.

`NonZeroDuration` is to `core::time::Duration` what `core::num::NonZeroU64` is
to `u64`: the value goes through the check once, where it is built, and
the code that receives it has no zero case to handle. A timeout, an interval
or a backoff step that must not be zero says so in its type.

```rust
const TIMEOUT: nonzero_duration::NonZeroDuration =
    nonzero_duration::NonZeroDuration::from_secs(30).unwrap();

assert_eq!(TIMEOUT.get(), core::time::Duration::from_secs(30));
assert_eq!(nonzero_duration::NonZeroDuration::from_secs(0), None);
```

- Every constructor is a `const fn`, so a constant is checked at compile time.
- Addition, and multiplication by a non-zero integer, keep the type; there
  are checked and saturating forms of both.
- It compares with a plain `Duration` and converts back into one at no cost.
- The crate is `no_std` and has no `unsafe` code.

## Features

All of them are off by default.

| Feature | What it adds |
| --- | --- |
| `serde` | `Serialize` and `Deserialize`, in the form `Duration` has; a zero duration fails to deserialize |
| `schemars` | `JsonSchema`: the schema of `Duration`, narrowed to the non-zero values |
| `arbitrary` | `Arbitrary` |

## Minimum supported Rust version

Rust 1.85.

## License

[MIT](LICENSE)
