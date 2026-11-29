//! Borrowed INT-038 information groups over one admitted diagnostic scan.
use crate::{AdmittedNameCandidates, IndexSpellingRelation, NameCandidate, NameMatch, Span};
use std::{
    fmt,
    iter::{Enumerate, FusedIterator},
    slice,
};

/// One located information finding for distinct original index-spelling tuples.
///
/// INT-038 / L3-READ-029: members include EVERY occurrence of the complete
/// canonical key, exact repeats included, in source order. No member is a
/// winner, uniqueness proof, effective field or qualified/governing record.
/// Locations are original whole-name spans, not a covering range containing
/// unrelated text. No wire code, rendered wording or report ordering is chosen.
pub struct IndexSpellingCollision<'c, 'd> {
    entries: &'c [NameCandidate<'d>],
    key: &'c NameMatch<'d>,
}
impl<'c, 'd> IndexSpellingCollision<'c, 'd> {
    /// Borrow the original candidates, including raw names, values and ordinals.
    pub fn members(&self) -> impl FusedIterator<Item = &'c NameCandidate<'d>> + 'c {
        let key = self.key;
        self.entries
            .iter()
            .filter(move |entry| entry.matched_name().is_ok_and(|name| name == key))
    }
    pub fn locations(&self) -> impl FusedIterator<Item = Span> + 'c {
        self.members()
            .filter_map(|entry| entry.matched_name().ok().map(NameMatch::raw_name_span))
    }
}
impl fmt::Debug for IndexSpellingCollision<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IndexSpellingCollision")
            .finish_non_exhaustive()
    }
}
/// Lazy information findings; no retained grouping index or payload copies.
pub struct IndexSpellingCollisions<'c, 'd> {
    entries: &'c [NameCandidate<'d>],
    remaining: Enumerate<slice::Iter<'c, NameCandidate<'d>>>,
}
impl AdmittedNameCandidates<'_> {
    /// Find distinct original tuples within each complete canonical key.
    ///
    /// 106-24R1 Ch9 section 9.4.2 p. 9-2 and approved INT-036/038 supply
    /// projection/identity; INT-038's owner-signed group clarification supplies
    /// this information finding. A repeated single tuple, even with differing
    /// case/values, is silent. Scan errors remain in entries(), never keys or
    /// evidence of absence. Existing per-token/character findings stay separate.
    ///
    /// The collection is document-local. This borrows its admitted storage and
    /// allocates nothing; collecting the returned findings elsewhere is separate
    /// caller retention. Worst case is quadratic key/tuple comparisons over the
    /// entry count (plus name length), with a linear scan per member traversal.
    /// No throughput claim, registry selection or scalar/record qualification.
    pub fn index_spelling_collisions(&self) -> IndexSpellingCollisions<'_, '_> {
        IndexSpellingCollisions {
            entries: self.entries(),
            remaining: self.entries().iter().enumerate(),
        }
    }
}
impl<'c, 'd> Iterator for IndexSpellingCollisions<'c, 'd> {
    type Item = IndexSpellingCollision<'c, 'd>;
    fn next(&mut self) -> Option<Self::Item> {
        for (position, entry) in self.remaining.by_ref() {
            let Ok(key) = entry.matched_name() else {
                continue;
            };
            // Emit exactly once, at the first original occurrence of this key.
            if self
                .entries
                .iter()
                .take(position)
                .any(|prior| prior.matched_name().is_ok_and(|name| name == key))
            {
                continue;
            }
            if self.entries.iter().any(|other| {
                other.matched_name().is_ok_and(|name| {
                    key.compare_index_spellings(name) == IndexSpellingRelation::DistinctTuples
                })
            }) {
                return Some(IndexSpellingCollision {
                    entries: self.entries,
                    key,
                });
            }
        }
        None
    }
}
impl FusedIterator for IndexSpellingCollisions<'_, '_> {}
impl fmt::Debug for IndexSpellingCollisions<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IndexSpellingCollisions")
            .finish_non_exhaustive()
    }
}
