//! INT-039 findings and explicit INT-048 facet accumulation for a host-bound record.
use crate::{
    AdmittedNameCandidates, NameCandidate, NameMatch, PresenceRecordEvidence, RecordAmbiguity, Span,
};
use std::{
    fmt,
    iter::{Enumerate, FusedIterator},
    slice,
};

/// Caller-reviewed cardinality of the exact definition/pattern used to build
/// this collection. Never infer SingleEntry from missing indices or name shape.
/// This does not activate a registry definition or classify a field's value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DefinitionCardinality {
    SingleEntry,
    OrderedCollection,
    Unreviewed,
}
/// No scalar finding scan is available, distinct from an empty successful scan.
/// Raw entries/multiplicity and independently applicable findings remain visible.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScalarDuplicateRefusal {
    UnreviewedCardinality,
    OrderedCollection,
}
/// A full canonical scalar key occurs at least twice. Under INT-039 its singular
/// value is ambiguous regardless of value equality/validity. No winner/effective
/// value, inferred completeness/eligibility, severity/wire code or integrity verdict.
pub struct ScalarDuplicate<'c, 'd> {
    entries: &'c [NameCandidate<'d>],
    key: &'c NameMatch<'d>,
}
impl<'c, 'd> ScalarDuplicate<'c, 'd> {
    /// INT-048: this established scalar ambiguity forces the record ambiguity
    /// facet, preserving completeness and EVERY retained-cut flag unchanged.
    ///
    /// The host MUST bind this proof and prior facets to the same record/revision.
    /// This accumulates findings, not authenticated source/closure classification.
    /// No equality/digest exception, lost-cut repair, semantic opt-in, governance
    /// or integrity/stamping verdict. Original members/findings remain accessible.
    pub fn apply_record_ambiguity(
        &self,
        mut prior: PresenceRecordEvidence,
    ) -> PresenceRecordEvidence {
        prior.ambiguity = RecordAmbiguity::Ambiguous;
        prior
    }

    /// Every original occurrence in input order; equal repeats are never merged.
    pub fn members(&self) -> impl FusedIterator<Item = &'c NameCandidate<'d>> + 'c {
        let key = self.key;
        self.entries
            .iter()
            .filter(move |entry| entry.matched_name().is_ok_and(|name| name == key))
    }
    /// Exact original whole-name spans; never an envelope spanning unrelated data.
    pub fn locations(&self) -> impl FusedIterator<Item = Span> + 'c {
        self.members()
            .filter_map(|entry| entry.matched_name().ok().map(NameMatch::raw_name_span))
    }
}
/// Borrowing findings, each emitted once at its key's first original occurrence.
/// No findings is NOT proof of unique usable values or sufficient damage coverage.
pub struct ScalarDuplicates<'c, 'd> {
    entries: &'c [NameCandidate<'d>],
    remaining: Enumerate<slice::Iter<'c, NameCandidate<'d>>>,
}
impl AdmittedNameCandidates<'_> {
    /// Accumulate known scalar ambiguity for the SAME host-bound record/revision.
    /// Metadata must describe this collection's reviewed definition/basis. A fresh
    /// gated scan uses its first proved duplicate; one is sufficient under INT-048.
    /// No finding returns prior UNCHANGED, never infers NonAmbiguous or Complete.
    /// Unreviewed/ordered cardinality refuses even on empty/error-only scans.
    ///
    /// Original entries/errors and all groups remain available through independent
    /// scans. This does not claim complete discovery, bind/authenticate a record ID,
    /// choose a follower, classify assembly/consistency or select an effective value.
    /// Allocation-free with unchanged ledger/source; retained context/backing remain
    /// in the host's aggregate accounting domain. Existing scan complexity applies.
    pub fn record_evidence_with_scalar_duplicates(
        &self,
        cardinality: DefinitionCardinality,
        prior: PresenceRecordEvidence,
    ) -> Result<PresenceRecordEvidence, ScalarDuplicateRefusal> {
        Ok(match self.scalar_duplicates(cardinality)?.next() {
            Some(proof) => proof.apply_record_ambiguity(prior),
            None => prior,
        })
    }

    /// INT-039; 106-24R1 Ch9 §9.4.2 p.9-2 and the supplied reviewed definition
    /// establish scalar slots. The caller MUST bind cardinality to this exact
    /// collection's definition/basis. Unknown/ordered cardinality refuses before
    /// iteration, never silently assumes scalar or proves no duplicates.
    ///
    /// Full canonical identity uses INT-036/038, including all ordered indices;
    /// values never select candidates. Name errors stay in entries(), not keys.
    /// Standalone COMMENT has no structural NameMatch here and is not classified
    /// by this API; group COM is distinct and uses its reviewed scalar metadata.
    ///
    /// Allocation-free over existing admitted storage, with no ledger mutation.
    /// Retained groups/control/backing need host aggregate accounting. Worst-case
    /// quadratic key comparisons (plus name length), linear member traversal; no
    /// throughput/RSS claim. No registry discovery, field/record authorization,
    /// inferred NonAmbiguous facts, defaults or integrity/stamping permission.
    pub fn scalar_duplicates(
        &self,
        cardinality: DefinitionCardinality,
    ) -> Result<ScalarDuplicates<'_, '_>, ScalarDuplicateRefusal> {
        match cardinality {
            DefinitionCardinality::Unreviewed => {
                return Err(ScalarDuplicateRefusal::UnreviewedCardinality);
            }
            DefinitionCardinality::OrderedCollection => {
                return Err(ScalarDuplicateRefusal::OrderedCollection);
            }
            DefinitionCardinality::SingleEntry => {}
        }
        Ok(ScalarDuplicates {
            entries: self.entries(),
            remaining: self.entries().iter().enumerate(),
        })
    }
}
impl<'c, 'd> Iterator for ScalarDuplicates<'c, 'd> {
    type Item = ScalarDuplicate<'c, 'd>;
    fn next(&mut self) -> Option<Self::Item> {
        for (position, entry) in self.remaining.by_ref() {
            let Ok(key) = entry.matched_name() else {
                continue;
            };
            if self
                .entries
                .iter()
                .take(position)
                .any(|prior| prior.matched_name().is_ok_and(|name| name == key))
            {
                continue;
            }
            if self
                .entries
                .iter()
                .skip(position)
                .skip(1)
                .any(|other| other.matched_name().is_ok_and(|name| name == key))
            {
                return Some(ScalarDuplicate {
                    entries: self.entries,
                    key,
                });
            }
        }
        None
    }
}
impl FusedIterator for ScalarDuplicates<'_, '_> {}
impl fmt::Debug for ScalarDuplicates<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScalarDuplicates").finish_non_exhaustive()
    }
}
impl fmt::Debug for ScalarDuplicate<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScalarDuplicate").finish_non_exhaustive()
    }
}
