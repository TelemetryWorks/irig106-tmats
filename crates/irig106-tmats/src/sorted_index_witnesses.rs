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
