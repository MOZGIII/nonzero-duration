//! A duration that is never zero.
//!
//! [`NonZeroDuration`] is to [`core::time::Duration`] what
//! [`core::num::NonZeroU64`] is to `u64`: a value that went through the check
//! once, where it was built, so that the code receiving it has no zero case
//! to handle.
//!
//! ```
//! const TIMEOUT: nonzero_duration::NonZeroDuration =
//!     nonzero_duration::NonZeroDuration::from_secs(30).unwrap();
//!
//! assert_eq!(TIMEOUT.get(), core::time::Duration::from_secs(30));
//! assert_eq!(nonzero_duration::NonZeroDuration::from_secs(0), None);
//! ```
//!
//! # Features
//!
//! All of them are off by default.
//!
//! - `arbitrary`: [`NonZeroDuration`] implements `arbitrary::Arbitrary`.
//! - `schemars`: [`NonZeroDuration`] implements `schemars::JsonSchema`, with
//!   the schema of the form the `serde` feature reads and writes.
//! - `serde`: [`NonZeroDuration`] serializes as the
//!   [`core::time::Duration`] it wraps, and a zero duration fails to
//!   deserialize.

#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod arbitrary;
mod schemars;
#[cfg(test)]
mod tests;

/// A [`core::time::Duration`] guaranteed to be strictly greater than zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(try_from = "core::time::Duration", into = "core::time::Duration")
)]
#[repr(transparent)]
pub struct NonZeroDuration(
    /// Never [`core::time::Duration::ZERO`].
    core::time::Duration,
);

impl NonZeroDuration {
    /// The smallest non-zero duration, one nanosecond.
    pub const MIN: Self = Self(core::time::Duration::from_nanos(1));

    /// The largest duration.
    pub const MAX: Self = Self(core::time::Duration::MAX);

    /// Returns `None` when `duration` is zero.
    #[must_use]
    pub const fn new(duration: core::time::Duration) -> Option<Self> {
        if duration.is_zero() {
            None
        } else {
            Some(Self(duration))
        }
    }

    /// Returns `None` when `secs` is zero.
    #[must_use]
    pub const fn from_secs(secs: u64) -> Option<Self> {
        Self::new(core::time::Duration::from_secs(secs))
    }

    /// Whole seconds that are known not to be zero.
    #[must_use]
    pub const fn from_nonzero_secs(secs: core::num::NonZeroU64) -> Self {
        Self(core::time::Duration::from_secs(secs.get()))
    }

    /// Returns `None` when `millis` is zero.
    #[must_use]
    pub const fn from_millis(millis: u64) -> Option<Self> {
        Self::new(core::time::Duration::from_millis(millis))
    }

    /// Whole milliseconds that are known not to be zero.
    #[must_use]
    pub const fn from_nonzero_millis(millis: core::num::NonZeroU64) -> Self {
        Self(core::time::Duration::from_millis(millis.get()))
    }

    /// Returns `None` when `micros` is zero.
    #[must_use]
    pub const fn from_micros(micros: u64) -> Option<Self> {
        Self::new(core::time::Duration::from_micros(micros))
    }

    /// Whole microseconds that are known not to be zero.
    #[must_use]
    pub const fn from_nonzero_micros(micros: core::num::NonZeroU64) -> Self {
        Self(core::time::Duration::from_micros(micros.get()))
    }

    /// Returns `None` when `nanos` is zero.
    #[must_use]
    pub const fn from_nanos(nanos: u64) -> Option<Self> {
        Self::new(core::time::Duration::from_nanos(nanos))
    }

    /// Whole nanoseconds that are known not to be zero.
    #[must_use]
    pub const fn from_nonzero_nanos(nanos: core::num::NonZeroU64) -> Self {
        Self(core::time::Duration::from_nanos(nanos.get()))
    }

    /// The wrapped [`core::time::Duration`].
    #[must_use]
    pub const fn get(self) -> core::time::Duration {
        self.0
    }

    /// The whole seconds in this duration; zero for a duration under a second.
    #[must_use]
    pub const fn as_secs(self) -> u64 {
        self.0.as_secs()
    }

    /// The whole milliseconds in this duration; zero for a duration under a
    /// millisecond.
    #[must_use]
    pub const fn as_millis(self) -> u128 {
        self.0.as_millis()
    }

    /// The whole microseconds in this duration; zero for a duration under a
    /// microsecond.
    #[must_use]
    pub const fn as_micros(self) -> u128 {
        self.0.as_micros()
    }

    /// The nanoseconds in this duration, which are never zero.
    #[must_use]
    pub const fn as_nanos(self) -> u128 {
        self.0.as_nanos()
    }

    /// The seconds in this duration, with the fraction.
    #[must_use]
    pub const fn as_secs_f64(self) -> f64 {
        self.0.as_secs_f64()
    }

    /// The seconds in this duration, with the fraction.
    #[must_use]
    pub const fn as_secs_f32(self) -> f32 {
        self.0.as_secs_f32()
    }

    /// Returns `None` on overflow.
    #[must_use]
    pub const fn checked_add(self, rhs: core::time::Duration) -> Option<Self> {
        match self.0.checked_add(rhs) {
            Some(sum) => Some(Self(sum)),
            None => None,
        }
    }

    /// Stops at [`Self::MAX`] on overflow.
    #[must_use]
    pub const fn saturating_add(self, rhs: core::time::Duration) -> Self {
        Self(self.0.saturating_add(rhs))
    }

    /// Returns `None` on overflow.
    #[must_use]
    pub const fn checked_mul(self, rhs: core::num::NonZeroU32) -> Option<Self> {
        match self.0.checked_mul(rhs.get()) {
            Some(product) => Some(Self(product)),
            None => None,
        }
    }

    /// Stops at [`Self::MAX`] on overflow.
    #[must_use]
    pub const fn saturating_mul(self, rhs: core::num::NonZeroU32) -> Self {
        Self(self.0.saturating_mul(rhs.get()))
    }
}

impl TryFrom<core::time::Duration> for NonZeroDuration {
    type Error = ZeroError;

    fn try_from(value: core::time::Duration) -> Result<Self, Self::Error> {
        Self::new(value).ok_or(ZeroError)
    }
}

impl From<NonZeroDuration> for core::time::Duration {
    fn from(value: NonZeroDuration) -> Self {
        value.0
    }
}

impl AsRef<core::time::Duration> for NonZeroDuration {
    fn as_ref(&self) -> &core::time::Duration {
        &self.0
    }
}

impl core::borrow::Borrow<core::time::Duration> for NonZeroDuration {
    fn borrow(&self) -> &core::time::Duration {
        &self.0
    }
}

impl PartialEq<core::time::Duration> for NonZeroDuration {
    fn eq(&self, other: &core::time::Duration) -> bool {
        self.0 == *other
    }
}

impl PartialEq<NonZeroDuration> for core::time::Duration {
    fn eq(&self, other: &NonZeroDuration) -> bool {
        *self == other.0
    }
}

impl PartialOrd<core::time::Duration> for NonZeroDuration {
    fn partial_cmp(&self, other: &core::time::Duration) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(other)
    }
}

impl PartialOrd<NonZeroDuration> for core::time::Duration {
    fn partial_cmp(&self, other: &NonZeroDuration) -> Option<core::cmp::Ordering> {
        self.partial_cmp(&other.0)
    }
}

/// Panics on overflow, as the addition of [`core::time::Duration`] does.
impl core::ops::Add<core::time::Duration> for NonZeroDuration {
    type Output = NonZeroDuration;

    fn add(self, rhs: core::time::Duration) -> Self::Output {
        NonZeroDuration(self.0 + rhs)
    }
}

/// Panics on overflow, as the addition of [`core::time::Duration`] does.
impl core::ops::Add<NonZeroDuration> for NonZeroDuration {
    type Output = NonZeroDuration;

    fn add(self, rhs: NonZeroDuration) -> Self::Output {
        NonZeroDuration(self.0 + rhs.0)
    }
}

/// Panics on overflow, as the addition of [`core::time::Duration`] does.
impl core::ops::Add<NonZeroDuration> for core::time::Duration {
    type Output = NonZeroDuration;

    fn add(self, rhs: NonZeroDuration) -> Self::Output {
        NonZeroDuration(self + rhs.0)
    }
}

/// Panics on overflow, as the addition of [`core::time::Duration`] does.
impl core::ops::AddAssign<core::time::Duration> for NonZeroDuration {
    fn add_assign(&mut self, rhs: core::time::Duration) {
        self.0 += rhs;
    }
}

/// Panics on overflow, as the addition of [`core::time::Duration`] does.
impl core::ops::AddAssign<NonZeroDuration> for NonZeroDuration {
    fn add_assign(&mut self, rhs: NonZeroDuration) {
        self.0 += rhs.0;
    }
}

/// Panics on overflow, as the multiplication of [`core::time::Duration`] does.
impl core::ops::Mul<core::num::NonZeroU32> for NonZeroDuration {
    type Output = NonZeroDuration;

    fn mul(self, rhs: core::num::NonZeroU32) -> Self::Output {
        NonZeroDuration(self.0 * rhs.get())
    }
}

/// The duration is zero where a [`NonZeroDuration`] is required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("duration must be non-zero")]
pub struct ZeroError;
