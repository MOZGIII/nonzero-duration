//! [`arbitrary::Arbitrary`] for [`crate::NonZeroDuration`].

#![cfg(feature = "arbitrary")]

/// The zero duration, the one value [`core::time::Duration`] has and this
/// type lacks, becomes [`crate::NonZeroDuration::MIN`].
impl<'a> arbitrary::Arbitrary<'a> for crate::NonZeroDuration {
    fn arbitrary(unstructured: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let duration = core::time::Duration::arbitrary(unstructured)?;
        Ok(Self::new(duration).unwrap_or(Self::MIN))
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        core::time::Duration::size_hint(depth)
    }
}
