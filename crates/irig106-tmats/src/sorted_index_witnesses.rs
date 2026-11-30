use crate::IndexToken;
use std::{fmt, iter::FusedIterator};

/// The first inversion in a caller-supplied witness reference array.
///
/// This is a request error, not a finding about the source text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexWitnessOrderError {
    position: usize,
}

impl IndexWitnessOrderError {
    /// The right-hand array position of the first adjacent numeric inversion.
    /// This is neither a source byte offset nor a physical item ordinal.
    pub fn position(self) -> usize {
        self.position
    }
}

/// A read-only inventory of already numerically ordered index witnesses.
///
/// Identity is INT-038 canonical decimal identity, including arbitrary-length
/// values. Every supplied reference occurrence is retained, including aliases
/// and repeated pointers. This view never sorts or modifies source data.
///
/// The caller must separately establish document/record, reviewed definition,
/// parent and governed-index binding, and damage/coverage evidence before using
/// observations in a counter rule. A distinct count alone proves no valid range,
/// coverage, membership, record eligibility or counter pass; zero and excessive
/// values are retained. Source order is not inferred from reference order.
///
/// No allocation or ledger mutation occurs. Reference storage, tokens and backing
/// bytes remain the caller's aggregate retention responsibility. Work follows
/// supplied witness occurrences and token bytes, never the represented magnitude.
pub struct SortedIndexWitnesses<'a, 't, 's> {
    witnesses: &'a [&'t IndexToken<'s>],
}

impl<'a, 't, 's> SortedIndexWitnesses<'a, 't, 's> {
    /// Validate the entire reference array before exposing any grouped view.
    /// Empty/singleton input and canonical-equal repeats are accepted.
    pub fn new(witnesses: &'a [&'t IndexToken<'s>]) -> Result<Self, IndexWitnessOrderError> {
        for ((position, current), previous) in witnesses.iter().enumerate().skip(1).zip(witnesses) {
            if previous.cmp_numeric(current).is_gt() {
                return Err(IndexWitnessOrderError { position });
            }
        }
        Ok(Self { witnesses })
    }

    /// The original complete reference slice, with every supplied occurrence.
    pub fn witnesses(&self) -> &'a [&'t IndexToken<'s>] {
        self.witnesses
    }

    /// Fresh, fused, nonempty canonical-equal groups, preserving reference order.
    /// Each group borrows the original slice; no representative replaces members.
    pub fn groups(&self) -> impl FusedIterator<Item = &'a [&'t IndexToken<'s>]> + 'a {
        self.witnesses.chunk_by(|left, right| *left == *right)
    }

    /// Mathematical holes strictly between consecutive observed identities.
    ///
    /// Each nonempty interval has explicit inclusive lower/upper digit views and
    /// retains both complete boundary witness groups. Equal aliases and adjacent
    /// identities create no gap. No leading/trailing domain is inferred: empty
    /// output never proves a counter pass, document coverage or semantic absence.
    /// Zero/excess observations stay retained; record/rule/parent binding and all
    /// damage/coverage qualification remain the caller's responsibility.
    ///
    /// Fresh fused borrowed traversal; no allocation, ledger mutation, sorting or
    /// work sized by a represented value. Collecting gap views/digits elsewhere
    /// is additional caller retention in the aggregate managed-capacity domain.
    pub fn interior_gaps(&self) -> impl FusedIterator<Item = ObservedIndexGap<'a, 't, 's>> + 'a {
        self.groups()
            .zip(self.groups().skip(1))
            .filter_map(|(before, after)| {
                // chunk_by groups are nonempty and distinct in validated numeric order.
                let (&left, &right) = (before.first()?, after.first()?);
                if left.successor_digits().eq(right.canonical_digits()) {
                    None
                } else {
                    Some(ObservedIndexGap {
                        before,
                        after,
                        left,
                        right,
                    })
                }
            })
    }

    /// Number of observed canonical identities, not a semantic counter verdict.
    /// This traverses groups anew without retaining an additional index.
    pub fn distinct_count(&self) -> usize {
        self.groups().count()
    }
}

impl fmt::Debug for SortedIndexWitnesses<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SortedIndexWitnesses")
            .field("witness_count", &self.witnesses.len())
            .finish_non_exhaustive()
    }
}

/// One compact mathematical interval absent from a supplied witness inventory.
///
/// Bounds are inclusive: the previous observed identity plus one through the
/// next observed identity minus one. This is not a missing-field finding or a
/// rule-bound gap/domain/coverage verdict. Construction is private and possible
/// only between strictly increasing, non-adjacent canonical groups. No source
/// spelling is repaired and every supplied boundary witness is retained.
///
/// The fixed-size view borrows caller storage and owns no heap. Any retained
/// collection/digits still require aggregate managed-capacity accounting.
pub struct ObservedIndexGap<'a, 't, 's> {
    before: &'a [&'t IndexToken<'s>],
    after: &'a [&'t IndexToken<'s>],
    left: &'t IndexToken<'s>,
    right: &'t IndexToken<'s>,
}

impl<'a, 't, 's> ObservedIndexGap<'a, 't, 's> {
    /// Every supplied occurrence of the preceding identity, in reference order.
    pub fn before_witnesses(&self) -> &'a [&'t IndexToken<'s>] {
        self.before
    }

    /// Every supplied occurrence of the following identity, in reference order.
    pub fn after_witnesses(&self) -> &'a [&'t IndexToken<'s>] {
        self.after
    }

    /// Fresh canonical inclusive lower-bound digits; not a new observed token.
    pub fn lower_digits(&self) -> impl FusedIterator<Item = u8> + '_ {
        self.left.successor_digits()
    }

    /// Fresh canonical inclusive upper-bound digits; not a new observed token.
    pub fn upper_digits(&self) -> impl FusedIterator<Item = u8> + '_ {
        // Private construction proves right > left >= 0, hence right is nonzero
        // and predecessor_digits is Some. Flatten needs no panic or digit copy.
        self.right.predecessor_digits().into_iter().flatten().fuse()
    }
}

impl fmt::Debug for ObservedIndexGap<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ObservedIndexGap").finish_non_exhaustive()
    }
}
