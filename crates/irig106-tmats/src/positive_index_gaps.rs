//! Compact mathematical missing runs, not qualified counter validation.
use crate::{
    IndexDomainRelation, IndexDomainRequestError, IndexToken, RawDecimalToken, SortedIndexWitnesses,
};
use std::{fmt, iter::FusedIterator};

#[derive(Clone, Copy)]
pub(crate) enum Boundary<'q, 's> {
    Fixed(&'q [u8]),
    Successor(&'q IndexToken<'s>),
    Predecessor(&'q IndexToken<'s>),
}
impl Boundary<'_, '_> {
    pub(crate) fn digits(&self) -> impl FusedIterator<Item = u8> + '_ {
        let (fixed, after, before) = match *self {
            Self::Fixed(bytes) => (bytes, None, None),
            Self::Successor(index) => (&[][..], Some(index), None),
            Self::Predecessor(index) => (&[][..], None, Some(index)),
        };
        fixed
            .iter()
            .copied()
            .chain(after.into_iter().flat_map(|index| index.successor_digits()))
            .chain(before.into_iter().flat_map(|index| {
                // Private construction uses only positive Within identities.
                index.predecessor_digits().into_iter().flatten()
            }))
            .fuse()
    }
}

// Shared pure inclusive-bound test. Canonical endpoints are created only by
// guarded positive-domain traversals; no source span or missing item is invented.
pub(crate) fn bounds_are_empty(lower: Boundary<'_, '_>, upper: Boundary<'_, '_>) -> bool {
    lower
        .digits()
        .count()
        .cmp(&upper.digits().count())
        .then_with(|| lower.digits().cmp(upper.digits()))
        .is_gt()
}

/// One inclusive missing interval within a supplied mathematical positive domain.
///
/// This is not semantic absence, a missing-field finding, membership coverage or
/// a counter result. Both complete neighboring Within groups remain borrowed;
/// None explicitly denotes a domain edge, never a fabricated witness. Zero/Above
/// groups stay in the original inventory and its separate domain observations.
///
/// The fixed-size view owns no heap and borrows original witness/upper digits.
/// The host must retain counter token/warnings/basis separately for qualified
/// reporting. Collecting views/digits remains aggregate managed retention.
pub struct PositiveIndexGap<'q, 's> {
    before: Option<&'q [&'q IndexToken<'s>]>,
    after: Option<&'q [&'q IndexToken<'s>]>,
    lower: Boundary<'q, 's>,
    upper: Boundary<'q, 's>,
}
impl<'q, 's> PositiveIndexGap<'q, 's> {
    /// All occurrences of the preceding Within identity; None at the lower edge.
    pub fn before_witnesses(&self) -> Option<&'q [&'q IndexToken<'s>]> {
        self.before
    }
    /// All occurrences of the following Within identity; None at the upper edge.
    pub fn after_witnesses(&self) -> Option<&'q [&'q IndexToken<'s>]> {
        self.after
    }
    /// Fresh canonical inclusive lower-bound digits, not an observed member.
    pub fn lower_digits(&self) -> impl FusedIterator<Item = u8> + '_ {
        self.lower.digits()
    }
    /// Fresh canonical inclusive upper-bound digits, not an observed member.
    pub fn upper_digits(&self) -> impl FusedIterator<Item = u8> + '_ {
        self.upper.digits()
    }
    fn is_empty(&self) -> bool {
        bounds_are_empty(self.lower, self.upper)
    }
}
impl fmt::Debug for PositiveIndexGap<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PositiveIndexGap").finish_non_exhaustive()
    }
}
impl<'a, 't, 's> SortedIndexWitnesses<'a, 't, 's> {
    /// Compact mathematical missing runs in 1..=N relative to supplied witnesses.
    ///
    /// Includes leading/trailing intervals and `[1,N]` if no Within group exists;
    /// N=0 gives no intervals. Bounds are canonical and inclusive. All neighboring
    /// Within witnesses are retained, with None for a domain edge. Zero/excess
    /// observations never fill a required positive position and stay separately
    /// available in the original inventory/domain groups. Empty output alone is
    /// never a pass: cardinality/domain and required damage/coverage remain separate.
    ///
    /// Reuses the DecimalInteger upper-tag request guard even on empty/N=0 input.
    /// No usable counter, applicability, record/rule/parent scope, membership or
    /// complete coverage is authenticated. No semantic absence or field finding
    /// is emitted; the host must retain the qualified counter basis independently.
    ///
    /// Fresh fused traversal with fixed inline borrowed controls, no allocation,
    /// ledger mutation, source sorting or integer conversion. Work follows input
    /// witnesses/bytes and compact endpoints, never N or the missing-run magnitude.
    /// Collected views/digits/backing still require aggregate host accounting.
    pub fn positive_domain_gaps<'q>(
        &self,
        upper: &'q RawDecimalToken<'_>,
    ) -> Result<impl FusedIterator<Item = PositiveIndexGap<'q, 's>> + 'q, IndexDomainRequestError>
    where
        'a: 'q,
    {
        let left = self.positive_domain_groups(upper)?;
        let right = self.positive_domain_groups(upper)?;
        let before = std::iter::once(None).chain(
            left.filter(|group| group.relation() == IndexDomainRelation::Within)
                .map(|group| Some(group.witnesses())),
        );
        let after = right
            .filter(|group| group.relation() == IndexDomainRelation::Within)
            .map(|group| Some(group.witnesses()))
            .chain(std::iter::once(None));
        Ok(before.zip(after).filter_map(move |(before, after)| {
            let before: Option<&'q [&'q IndexToken<'s>]> = before;
            let after: Option<&'q [&'q IndexToken<'s>]> = after;
            let lower = match before.and_then(|group| group.first().copied()) {
                Some(index) => Boundary::Successor(index),
                None => Boundary::Fixed(b"1"),
            };
            let upper = match after.and_then(|group| group.first().copied()) {
                Some(index) => Boundary::Predecessor(index),
                None => Boundary::Fixed(upper.canonical_digits()),
            };
            let gap = PositiveIndexGap {
                before,
                after,
                lower,
                upper,
            };
            (!gap.is_empty()).then_some(gap)
        }))
    }
}
