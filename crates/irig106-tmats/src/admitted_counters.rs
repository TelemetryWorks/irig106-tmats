//! Atomic retention of physical counter evidence; no identity index or verdict.
use crate::{
    AdmissionPhase, BudgetExhausted, CounterIndexCandidate, CounterIndexSelection,
    CounterIndexSelectionError, IndexToken, ManagedBudget, TmatsDocument,
};
use std::{collections::TryReserveError, fmt, mem::size_of};

/// Every original physical entry and selector/prefix result, in source order.
/// Only the entry Vec owns heap storage; source/parent metadata are borrowed.
/// Charge source/backing and caller-retained roles separately to the SAME ledger.
/// Drop does not refund: release managed_bytes explicitly after actual release.
/// This owner adds no identity index, membership, usable N, readiness, coverage,
/// counter pass or record qualification. Existing lazy scans stay unadmitted.
/// Allocator-private overhead remains uncertainty, not an RSS bound.
pub struct AdmittedCounterIndexCandidates<'a, 'm> {
    entries: Vec<CounterIndexCandidate<'a, 'm>>,
}
impl<'a, 'm> AdmittedCounterIndexCandidates<'a, 'm> {
    pub fn entries(&self) -> &[CounterIndexCandidate<'a, 'm>] {
        &self.entries
    }
    pub fn entry_capacity(&self) -> usize {
        self.entries.capacity()
    }
    /// Inline collection plus actual slot capacity; all nested data is borrowed.
    pub fn managed_bytes(&self) -> Option<usize> {
        charge(self.entries.capacity())
    }
}
impl fmt::Debug for AdmittedCounterIndexCandidates<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedCounterIndexCandidates")
            .field("entry_count", &self.entries.len())
            .finish_non_exhaustive()
    }
}
#[derive(Debug)]
pub enum CounterCandidatesAdmissionError {
    Request(CounterIndexSelectionError),
    Allocation(TryReserveError),
    BudgetExhausted {
        phase: AdmissionPhase,
        limit: usize,
        charged: usize,
        requested: Option<usize>,
        overflowed: bool,
    },
    InconsistentBuild,
}
impl TmatsDocument {
    /// Retain the complete #197 physical scan under one atomic reservation.
    ///
    /// INT-035–040 / reviewed #194 plan, 106-24R1 Ch9 §9.4.2 p.9-2 and
    /// §9.5.1 a pp.9-5–6: all items/errors/duplicates stay in source order.
    /// Marker/query guards precede even empty success. Count without allocation,
    /// reserve inline+slots BEFORE private exact construction, then reconcile
    /// capacity. Per-item selector errors remain entries, not operation failures.
    /// Refusal leaves source, prior owners and ledger unchanged; retry/release
    /// are explicit. Hold any external shared-ledger lock for the whole call.
    /// Pattern/query need not outlive the call; source/parent roles must remain.
    /// No payload copy, buffering, automatic retry, sorting or counter verdict.
    pub fn admit_counter_index_candidates<'a, 'm>(
        &'a self,
        selection: CounterIndexSelection<'_, 'm>,
        requested: &[&IndexToken<'_>],
        budget: &mut ManagedBudget,
    ) -> Result<AdmittedCounterIndexCandidates<'a, 'm>, CounterCandidatesAdmissionError> {
        let scan = self
            .counter_index_candidates(selection, requested)
            .map_err(CounterCandidatesAdmissionError::Request)?;
        let mut count = 0usize;
        for _ in scan {
            count = count.checked_add(1).ok_or_else(|| {
                overflow(
                    AdmissionPhase::Preflight,
                    (budget.limit(), budget.charged()),
                )
            })?;
        }
        admit_with_builder(count, budget, |count| {
            let scan = self
                .counter_index_candidates(selection, requested)
                .map_err(CounterCandidatesAdmissionError::Request)?;
            build_entries(count, scan, count)
        })
    }
}
fn charge(capacity: usize) -> Option<usize> {
    charge_parts(
        capacity,
        size_of::<CounterIndexCandidate<'_, '_>>(),
        size_of::<AdmittedCounterIndexCandidates<'_, '_>>(),
    )
}
// Integer-only layout seam: production always supplies the actual Rust sizes.
fn charge_parts(capacity: usize, slot_bytes: usize, inline: usize) -> Option<usize> {
    capacity.checked_mul(slot_bytes)?.checked_add(inline)
}
fn refusal(error: BudgetExhausted, phase: AdmissionPhase) -> CounterCandidatesAdmissionError {
    CounterCandidatesAdmissionError::BudgetExhausted {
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
) -> CounterCandidatesAdmissionError {
    CounterCandidatesAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
// Production reserves the measured count. Only tests inject a different request
// into the real fallible reserve, without provoking actual allocator OOM.
pub(crate) fn build_entries<'a, 'm>(
    count: usize,
    scan: impl Iterator<Item = CounterIndexCandidate<'a, 'm>>,
    reserve_request: usize,
) -> Result<Vec<CounterIndexCandidate<'a, 'm>>, CounterCandidatesAdmissionError> {
    let mut entries = Vec::new();
    entries
        .try_reserve_exact(reserve_request)
        .map_err(CounterCandidatesAdmissionError::Allocation)?;
    for entry in scan {
        if entries.len() == count {
            return Err(CounterCandidatesAdmissionError::InconsistentBuild);
        }
        entries.push(entry);
    }
    Ok(entries)
}
// All immutable-input counts/builders stay private; no alternate public path.
fn admit_with_builder<'a, 'm>(
    count: usize,
    budget: &mut ManagedBudget,
    build: impl FnOnce(
        usize,
    )
        -> Result<Vec<CounterIndexCandidate<'a, 'm>>, CounterCandidatesAdmissionError>,
) -> Result<AdmittedCounterIndexCandidates<'a, 'm>, CounterCandidatesAdmissionError> {
    let planned = charge(count).ok_or_else(|| {
        overflow(
            AdmissionPhase::Preflight,
            (budget.limit(), budget.charged()),
        )
    })?;
    let reservation = budget
        .reserve(planned)
        .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
    let entries = build(count)?;
    if entries.len() != count {
        return Err(CounterCandidatesAdmissionError::InconsistentBuild);
    }
    let actual = charge(entries.capacity())
        .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    reservation
        .commit(actual)
        .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
    Ok(AdmittedCounterIndexCandidates { entries })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AsciiIndexPosition, CounterIndexCandidates, CounterIndexRead, Group, NamePartPattern,
        NamePattern, ProjectionError,
    };
    fn fixture() -> TmatsDocument {
        TmatsDocument::copy_source(b";D-1\\WP-1-1-1-2:a;D-1\\WP-1-1-1-2:a;").unwrap()
    }
    fn parts() -> [NamePartPattern<'static>; 1] {
        [NamePartPattern::new(b"WP", 4).unwrap()]
    }
    fn scan<'a, 'p>(
        doc: &'a TmatsDocument,
        parts: &'p [NamePartPattern<'p>],
    ) -> CounterIndexCandidates<'a, 'p, 'static, 'static> {
        let pattern = NamePattern::new(Group::D, true, parts).unwrap();
        let selection = CounterIndexSelection::new(
            pattern,
            &[],
            AsciiIndexPosition::PartIndex { part: 0, index: 3 },
        )
        .unwrap();
        doc.counter_index_candidates(selection, &[]).unwrap()
    }
    #[test]
    fn preflight_requires_both_components_before_build_and_overflow_never_builds() {
        let count = 3;
        let slots = count * size_of::<CounterIndexCandidate<'_, '_>>();
        let inline = size_of::<AdmittedCounterIndexCandidates<'_, '_>>();
        for allowance in [slots, inline] {
            let mut budget = ManagedBudget::new(7 + allowance);
            budget.try_add(7).unwrap();
            assert!(
                matches!(admit_with_builder(count,&mut budget,|_|panic!("build before credit")),
                Err(CounterCandidatesAdmissionError::BudgetExhausted { phase:AdmissionPhase::Preflight,limit,charged:7,requested:Some(n),overflowed:false }) if n==slots+inline && limit==7+allowance)
            );
            assert_eq!(budget.charged(), 7);
        }
        let mut budget = ManagedBudget::new(usize::MAX);
        budget.try_add(7).unwrap();
        let count = usize::MAX / size_of::<CounterIndexCandidate<'_, '_>>() + 1;
        assert!(matches!(
            admit_with_builder(count, &mut budget, |_| panic!("overflow reached build")),
            Err(CounterCandidatesAdmissionError::BudgetExhausted {
                phase: AdmissionPhase::Preflight,
                charged: 7,
                requested: None,
                overflowed: true,
                ..
            })
        ));
        assert_eq!(budget.charged(), 7);
        // Synthetic layout exercises additive overflow even if actual slot size
        // leaves more than inline bytes below MAX on this pointer width.
        assert_eq!(charge_parts(usize::MAX, 2, 0), None);
        assert_eq!(charge_parts(1, usize::MAX, 1), None);
        assert_eq!(charge_parts(1, usize::MAX - 1, 1), Some(usize::MAX));
        assert_eq!(charge_parts(0, usize::MAX, inline), Some(inline));
        println!(
            "counter admission pointer_bits={} entry_bytes={} overflow_cases=2",
            usize::BITS,
            size_of::<CounterIndexCandidate<'_, '_>>()
        );
    }
    #[test]
    fn reserve_failure_short_excess_and_request_failure_roll_back_without_growth() {
        let doc = fixture();
        let parts = parts();
        let mut budget = ManagedBudget::new(65536);
        budget.try_add(7).unwrap();
        let error = admit_with_builder(3, &mut budget, |n| {
            build_entries(n, scan(&doc, &parts), usize::MAX)
        })
        .unwrap_err();
        let CounterCandidatesAdmissionError::Allocation(error) = error else {
            panic!("expected fallible reserve error")
        };
        let mut reference = Vec::<CounterIndexCandidate<'_, '_>>::new();
        assert_eq!(
            error.to_string(),
            reference
                .try_reserve_exact(usize::MAX)
                .unwrap_err()
                .to_string()
        );
        assert_eq!(budget.charged(), 7);
        for count in [0, 1, 2] {
            assert!(matches!(
                admit_with_builder(count, &mut budget, |n| {
                    let excess = scan(&doc, &parts).take(n + 1).chain(std::iter::from_fn(|| {
                        panic!("pulled past first excess entry")
                    }));
                    build_entries(n, excess, n)
                }),
                Err(CounterCandidatesAdmissionError::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        }
        assert!(matches!(
            admit_with_builder(3, &mut budget, |n| build_entries(
                n,
                scan(&doc, &parts).take(2),
                n
            )),
            Err(CounterCandidatesAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
        let error = CounterIndexSelectionError::Projection(ProjectionError::OutOfBounds);
        assert!(
            matches!(admit_with_builder(3,&mut budget,|_|Err(CounterCandidatesAdmissionError::Request(error))),Err(CounterCandidatesAdmissionError::Request(e)) if e==error)
        );
        assert_eq!(budget.charged(), 7);
        assert_eq!(doc.source_bytes(), b";D-1\\WP-1-1-1-2:a;D-1\\WP-1-1-1-2:a;");
    }
    #[test]
    fn per_item_refusal_is_retained_and_later_entries_are_published() {
        let doc = fixture();
        let parts = parts();
        let error = CounterIndexSelectionError::Projection(ProjectionError::OutOfBounds);
        let mut budget = ManagedBudget::new(65536);
        budget.try_add(7).unwrap();
        let owner = admit_with_builder(3, &mut budget, |n| {
            let scan = scan(&doc, &parts).enumerate().map(|(i, entry)| {
                if i == 1 {
                    entry.with_test_read_error(error)
                } else {
                    entry
                }
            });
            build_entries(n, scan, n)
        })
        .unwrap();
        assert_eq!(owner.entries().len(), 3);
        assert_eq!(owner.entries()[1].read().err(), Some(&error));
        assert_eq!(owner.entries()[1].physical_ordinal(), 1);
        assert_eq!(
            owner.entries()[1].raw_item().raw_bytes().as_ptr(),
            doc.source_bytes()[1..].as_ptr()
        );
        assert_eq!(owner.entries()[2].physical_ordinal(), 2);
        assert!(matches!(
            owner.entries()[2].read(),
            Ok(CounterIndexRead::Aligned(_))
        ));
        assert_eq!(budget.charged(), 7 + owner.managed_bytes().unwrap());
    }
    #[test]
    fn spare_capacity_refuses_at_actual_then_retry_reconciles_without_double_charge() {
        let doc = fixture();
        let parts = parts();
        let mut budget = ManagedBudget::new(7 + charge(3).unwrap());
        budget.try_add(7).unwrap();
        assert!(
            matches!(admit_with_builder(3,&mut budget,|n|build_entries(n,scan(&doc,&parts),8)),
            Err(CounterCandidatesAdmissionError::BudgetExhausted {phase:AdmissionPhase::ActualCapacity,charged:7,requested:Some(n),overflowed:false,..}) if n==charge(8).unwrap())
        );
        assert_eq!(budget.charged(), 7);
        budget.try_set_limit(7 + charge(8).unwrap()).unwrap();
        let owner = admit_with_builder(3, &mut budget, |n| build_entries(n, scan(&doc, &parts), 8))
            .unwrap();
        assert_eq!(owner.entries().len(), 3);
        assert_eq!(owner.entry_capacity(), 8);
        assert_eq!(owner.managed_bytes(), charge(8));
        assert_eq!(budget.charged(), 7 + charge(8).unwrap());
        let charged = budget.charged();
        let bytes = owner.managed_bytes().unwrap();
        drop(owner);
        assert_eq!(budget.charged(), charged);
        budget.try_release(bytes).unwrap();
        assert_eq!(budget.charged(), 7);
    }
}
