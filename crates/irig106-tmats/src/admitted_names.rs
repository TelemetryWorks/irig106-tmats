//! Atomic retention of one document's diagnostic name scan, not field resolution.
use crate::{
    AdmissionPhase, BudgetExhausted, ManagedBudget, NameCandidate, NameMatchError, NamePattern,
    TmatsDocument, UnsupportedEncodingMarker,
};
use std::{collections::TryReserveError, fmt, mem::size_of};

/// Immutable source-ordered matches/errors borrowing a single document.
///
/// Source/backing storage remains separate. No record qualification, registry
/// selection, scalar duplicate winner or semantic absence is established.
/// Drop does not refund: after release, explicitly release the reported managed
/// bytes. Existing streaming lookups remain unbudgeted. No RSS bound follows.
pub struct AdmittedNameCandidates<'a> {
    entries: Vec<NameCandidate<'a>>,
}
impl<'a> AdmittedNameCandidates<'a> {
    pub fn entries(&self) -> &[NameCandidate<'a>] {
        &self.entries
    }
    pub fn storage_inventory(&self) -> NameCandidatesStorage {
        let mut matched = 0;
        let mut heap = Some(0usize);
        for entry in &self.entries {
            if let Ok(name) = entry.matched_name() {
                matched += 1;
                let inventory = name.storage_inventory();
                heap = heap.and_then(|total| {
                    total
                        .checked_add(inventory.segment_capacity_bytes()?)?
                        .checked_add(inventory.path_index_capacity_bytes()?)
                });
            }
        }
        NameCandidatesStorage {
            entries: self.entries.len(),
            matched,
            capacity: self.entries.capacity(),
            heap,
        }
    }
}
impl fmt::Debug for AdmittedNameCandidates<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedNameCandidates")
            .field("entry_count", &self.entries.len())
            .field("matched_count", &self.storage_inventory().matched_count())
            .finish_non_exhaustive()
    }
}
/// Actual owned capacities; embedded capture inline bytes are already in slots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NameCandidatesStorage {
    entries: usize,
    matched: usize,
    capacity: usize,
    heap: Option<usize>,
}
impl NameCandidatesStorage {
    pub fn entry_count(self) -> usize {
        self.entries
    }
    pub fn matched_count(self) -> usize {
        self.matched
    }
    pub fn entry_capacity(self) -> usize {
        self.capacity
    }
    pub fn capture_heap_bytes(self) -> Option<usize> {
        self.heap
    }
    pub fn managed_collection_bytes(self) -> Option<usize> {
        planned_bytes(self.capacity, 1, self.heap)
    }
}
/// Operational refusal; projection diagnostics remain entries instead.
#[derive(Debug)]
pub enum NameCandidatesAdmissionError {
    DocumentEncodingMarker(UnsupportedEncodingMarker),
    BudgetExhausted {
        phase: AdmissionPhase,
        limit: usize,
        charged: usize,
        requested: Option<usize>,
        overflowed: bool,
    },
    Allocation(TryReserveError),
    Construction {
        physical_ordinal: usize,
        error: NameMatchError,
    },
    InconsistentBuild,
}
fn refusal(error: BudgetExhausted, phase: AdmissionPhase) -> NameCandidatesAdmissionError {
    NameCandidatesAdmissionError::BudgetExhausted {
        phase,
        limit: error.limit(),
        charged: error.charged(),
        requested: Some(error.requested()),
        overflowed: error.overflowed(),
    }
}
fn overflow(
    phase: AdmissionPhase,
    (limit, charged): (usize, usize),
) -> NameCandidatesAdmissionError {
    NameCandidatesAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
fn planned_bytes(entries: usize, matched: usize, heap: Option<usize>) -> Option<usize> {
    entries
        .checked_mul(size_of::<NameCandidate<'_>>())?
        .checked_add(matched.checked_mul(heap?)?)?
        .checked_add(size_of::<AdmittedNameCandidates<'_>>())
}
// Production counts immutable source first; unit tests inject counts/builders.
fn admit_with_builder<'a>(
    budget: &mut ManagedBudget,
    entries: usize,
    matched: usize,
    heap: Option<usize>,
    build: impl FnOnce(usize) -> Result<AdmittedNameCandidates<'a>, NameCandidatesAdmissionError>,
) -> Result<AdmittedNameCandidates<'a>, NameCandidatesAdmissionError> {
    let planned = planned_bytes(entries, matched, heap).ok_or_else(|| {
        overflow(
            AdmissionPhase::Preflight,
            (budget.limit(), budget.charged()),
        )
    })?;
    let reservation = budget
        .reserve(planned)
        .map_err(|error| refusal(error, AdmissionPhase::Preflight))?;
    let collection = build(entries)?;
    let inventory = collection.storage_inventory();
    if inventory.entry_count() != entries || inventory.matched_count() != matched {
        return Err(NameCandidatesAdmissionError::InconsistentBuild);
    }
    let actual = inventory
        .managed_collection_bytes()
        .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    reservation
        .commit(actual)
        .map_err(|error| refusal(error, AdmissionPhase::ActualCapacity))?;
    Ok(collection)
}
impl TmatsDocument {
    /// Collect one diagnostic pattern scan with atomic managed admission.
    ///
    /// INT-036/037/038/039 and Ch9 106-24R1 section 9.4.2, p. 9-2 supply
    /// existing projection/identity/order rules. Foreign-name projection errors
    /// remain scan diagnostics, not erroneous values of the requested definition.
    /// Probe without allocation, reserve all slots/nested heaps, privately build
    /// with exact reservations and reconcile actual capacities before return.
    /// Refusal leaves the ledger/source/prior collections unchanged. No prefix,
    /// buffering, automatic retry or run termination. Hold one external ledger
    /// lock throughout; release/retry explicitly after actual capacity relief.
    pub fn admit_name_candidates(
        &self,
        pattern: NamePattern<'_>,
        budget: &mut ManagedBudget,
    ) -> Result<AdmittedNameCandidates<'_>, NameCandidatesAdmissionError> {
        self.check_leading_encoding_marker()
            .map_err(NameCandidatesAdmissionError::DocumentEncodingMarker)?;
        let mut entries = 0usize;
        let mut matched = 0usize;
        for (ordinal, item) in self.raw_items().enumerate() {
            match item.probe_name_match(&pattern) {
                Ok(false) => continue,
                Ok(true) => {
                    matched = matched.checked_add(1).ok_or_else(|| {
                        overflow(
                            AdmissionPhase::Preflight,
                            (budget.limit(), budget.charged()),
                        )
                    })?;
                }
                Err(NameMatchError::Projection(_)) => (),
                Err(error) => {
                    return Err(NameCandidatesAdmissionError::Construction {
                        physical_ordinal: ordinal,
                        error,
                    });
                }
            }
            entries = entries.checked_add(1).ok_or_else(|| {
                overflow(
                    AdmissionPhase::Preflight,
                    (budget.limit(), budget.charged()),
                )
            })?;
        }
        // No successful capture means no capture vectors, even for hostile arity.
        let heap = if matched == 0 {
            Some(0)
        } else {
            pattern.capture_heap_plan()
        };
        admit_with_builder(budget, entries, matched, heap, |count| {
            self.build_name_candidates(&pattern, count)
        })
    }
    fn build_name_candidates(
        &self,
        pattern: &NamePattern<'_>,
        count: usize,
    ) -> Result<AdmittedNameCandidates<'_>, NameCandidatesAdmissionError> {
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count)
            .map_err(NameCandidatesAdmissionError::Allocation)?;
        for (ordinal, item) in self.raw_items().enumerate() {
            let matched = match item.capture_name_exact(pattern) {
                Ok(None) => continue,
                Ok(Some(name)) => Ok(name),
                Err(error @ NameMatchError::Projection(_)) => Err(error),
                Err(error) => {
                    return Err(NameCandidatesAdmissionError::Construction {
                        physical_ordinal: ordinal,
                        error,
                    });
                }
            };
            if entries.len() == count {
                return Err(NameCandidatesAdmissionError::InconsistentBuild);
            }
            entries.push(NameCandidate::from_parts(ordinal, item, matched));
        }
        Ok(AdmittedNameCandidates { entries })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Group, NamePartPattern};
    fn parts() -> [NamePartPattern<'static>; 1] {
        // 106-24R1 Table 9-4 R-x\TK1-n p. 9-48.
        [NamePartPattern::new(b"TK1", 1).unwrap()]
    }
    #[test]
    fn overflow_and_preflight_refuse_before_build() {
        let slot = size_of::<NameCandidate<'_>>();
        let near = usize::MAX / slot;
        let cases = [
            (near + 1, 0, Some(0)),
            (0, 2, Some(usize::MAX)),
            (near, 1, Some(slot)),
            (near, 1, Some(usize::MAX % slot)),
            (0, 0, None),
        ];
        // The fourth case reaches MAX exactly before the inline add.
        for (entries, matched, heap) in cases {
            let mut budget = ManagedBudget::new(usize::MAX);
            budget.try_add(7).unwrap();
            let error = admit_with_builder(&mut budget, entries, matched, heap, |_| {
                panic!("overflow must not build")
            })
            .unwrap_err();
            assert!(matches!(
                error,
                NameCandidatesAdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                }
            ));
            assert_eq!(budget.charged(), 7);
        }
        let planned = planned_bytes(0, 0, Some(0)).unwrap();
        let mut budget = ManagedBudget::new(7 + planned - 1);
        budget.try_add(7).unwrap();
        assert!(
            matches!(admit_with_builder(&mut budget, 0, 0, Some(0), |_| panic!("refusal must not build")), Err(NameCandidatesAdmissionError::BudgetExhausted { requested: Some(n), .. }) if n == planned)
        );
        assert_eq!(budget.charged(), 7);
        println!(
            "pointer_bits={} candidate_slot_bytes={slot} injected_cases=5",
            usize::BITS
        );
    }
    #[test]
    fn allocation_and_count_disagreement_restore_prior_state() {
        let document = TmatsDocument::copy_source(b"R-1\\TK1-3:a;").unwrap();
        let parts = parts();
        let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
        let mut budget = ManagedBudget::new(usize::MAX);
        budget.try_add(7).unwrap();
        let error = admit_with_builder(&mut budget, 0, 0, Some(0), |_| {
            let error = Vec::<u8>::new().try_reserve(usize::MAX).unwrap_err();
            Err(NameCandidatesAdmissionError::Allocation(error))
        })
        .unwrap_err();
        assert!(matches!(error, NameCandidatesAdmissionError::Allocation(_)));
        assert_eq!(budget.charged(), 7);
        assert!(matches!(
            admit_with_builder(&mut budget, 1, 1, pattern.capture_heap_plan(), |_| Ok(
                AdmittedNameCandidates {
                    entries: Vec::new()
                }
            )),
            Err(NameCandidatesAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
        assert!(matches!(
            admit_with_builder(&mut budget, 1, 0, Some(0), |count| document
                .build_name_candidates(&pattern, count)),
            Err(NameCandidatesAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
        // No infallible entry growth even if private count disagrees.
        assert!(matches!(
            document.build_name_candidates(&pattern, 0),
            Err(NameCandidatesAdmissionError::InconsistentBuild)
        ));
        assert_eq!(document.source_bytes(), b"R-1\\TK1-3:a;");
    }
    #[test]
    fn actual_spare_capacities_refuse_atomically_then_reconcile_once() {
        let document = TmatsDocument::copy_source(b"R-1\\TK1-3:a;").unwrap();
        let parts = parts();
        let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
        for extra_child in [false, true] {
            let build = |_| {
                let item = document.raw_items().next().unwrap();
                let mut name = item.capture_name_exact(&pattern).unwrap().unwrap();
                if extra_child {
                    name.reserve_spare_for_test().unwrap();
                }
                let mut entries = Vec::new();
                entries
                    .try_reserve_exact(if extra_child { 1 } else { 5 })
                    .unwrap();
                entries.push(NameCandidate::from_parts(0, item, Ok(name)));
                Ok(AdmittedNameCandidates { entries })
            };
            let planned = planned_bytes(1, 1, pattern.capture_heap_plan()).unwrap();
            let sample = build(1).unwrap();
            // Direct private capacity oracle; standalone inline must NOT be added.
            let capture = sample.entries[0]
                .matched_name()
                .unwrap()
                .storage_inventory();
            let actual = size_of::<AdmittedNameCandidates<'_>>()
                + sample.entries.capacity() * size_of::<NameCandidate<'_>>()
                + capture.segment_capacity_bytes().unwrap()
                + capture.path_index_capacity_bytes().unwrap();
            assert!(actual > planned);
            assert_eq!(
                sample.storage_inventory().managed_collection_bytes(),
                Some(actual)
            );
            drop(sample);
            let mut budget = ManagedBudget::new(7 + planned);
            budget.try_add(7).unwrap();
            assert!(
                matches!(admit_with_builder(&mut budget, 1, 1, pattern.capture_heap_plan(), build), Err(NameCandidatesAdmissionError::BudgetExhausted { phase: AdmissionPhase::ActualCapacity, charged: 7, requested: Some(n), .. }) if n == actual)
            );
            assert_eq!(budget.charged(), 7);
            budget.try_set_limit(7 + actual).unwrap();
            let collection =
                admit_with_builder(&mut budget, 1, 1, pattern.capture_heap_plan(), build).unwrap();
            assert_eq!(budget.charged(), 7 + actual);
            drop(collection);
            assert_eq!(budget.charged(), 7 + actual);
            budget.try_release(actual).unwrap();
            assert_eq!(budget.charged(), 7);
        }
    }
}
