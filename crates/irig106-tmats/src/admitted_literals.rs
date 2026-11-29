//! Managed retention of Q5 raw literal scans; no registry or field resolution.
use crate::{
    AdmissionPhase, BudgetExhausted, LiteralNameCandidate, LiteralNameQueryError, ManagedBudget,
    TmatsDocument,
};
use std::{collections::TryReserveError, fmt, mem::size_of};

/// Original source-ordered raw matches and scan errors from one document.
///
/// Borrows the document, not the query; no source bytes or captures are copied.
/// Charge source/backing ownership separately to the SAME aggregate ledger.
/// Drop does not refund: explicitly release managed_bytes after actual release.
/// No scalar state, positive absence, registry readiness, qualification upgrade,
/// duplicate winner or link resolution is established. Allocator overhead stays
/// uncertainty, not RSS. Existing streaming literal lookup remains unbudgeted.
pub struct AdmittedLiteralNameCandidates<'a> {
    entries: Vec<LiteralNameCandidate<'a>>,
}
impl<'a> AdmittedLiteralNameCandidates<'a> {
    pub fn entries(&self) -> &[LiteralNameCandidate<'a>] {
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
impl fmt::Debug for AdmittedLiteralNameCandidates<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedLiteralNameCandidates")
            .field("entry_count", &self.entries.len())
            .finish_non_exhaustive()
    }
}
#[derive(Debug)]
pub enum LiteralCandidatesAdmissionError {
    Query(LiteralNameQueryError),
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
    /// Retain an existing Q5 literal scan under one atomic managed reservation.
    ///
    /// ADR-0038 Q5 / INT-036/037 and 106-24R1 Ch9 §9.4.2 p. 9-2: reuse the
    /// whole projected-name ASCII comparison, without registry/index grammar.
    /// '*' stays literal, digit spellings distinct, foreign projection errors
    /// stay located entries, and every duplicate stays in physical source order.
    /// Query/document encoding guards run before counting or charging.
    ///
    /// Count without allocation, reserve all slots/control, privately build with
    /// exact reservation, reconcile actual capacity before publication. Refusal
    /// keeps source, ledger and prior collections unchanged; retry/release are
    /// explicit. Hold one external shared-ledger lock for the entire call.
    /// The query need not outlive the call. No buffering, automatic retry, run
    /// termination or record-use authorization follows from this diagnostic scan.
    pub fn admit_literal_name_candidates(
        &self,
        query: &[u8],
        budget: &mut ManagedBudget,
    ) -> Result<AdmittedLiteralNameCandidates<'_>, LiteralCandidatesAdmissionError> {
        let scan = self
            .literal_name_candidates(query)
            .map_err(LiteralCandidatesAdmissionError::Query)?;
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
                .literal_name_candidates(query)
                .map_err(LiteralCandidatesAdmissionError::Query)?;
            build_entries(count, scan, count)
        })
    }
}
fn charge(capacity: usize) -> Option<usize> {
    capacity
        .checked_mul(size_of::<LiteralNameCandidate<'_>>())?
        .checked_add(size_of::<AdmittedLiteralNameCandidates<'_>>())
}
fn refusal(error: BudgetExhausted, phase: AdmissionPhase) -> LiteralCandidatesAdmissionError {
    LiteralCandidatesAdmissionError::BudgetExhausted {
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
) -> LiteralCandidatesAdmissionError {
    LiteralCandidatesAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
// Production reserves the measured count. Only tests inject a different request
// into the real fallible reserve, without provoking actual allocator OOM.
fn build_entries<'a>(
    count: usize,
    scan: impl Iterator<Item = LiteralNameCandidate<'a>>,
    reserve_request: usize,
) -> Result<Vec<LiteralNameCandidate<'a>>, LiteralCandidatesAdmissionError> {
    let mut entries = Vec::new();
    entries
        .try_reserve_exact(reserve_request)
        .map_err(LiteralCandidatesAdmissionError::Allocation)?;
    for entry in scan {
        if entries.len() == count {
            return Err(LiteralCandidatesAdmissionError::InconsistentBuild);
        }
        entries.push(entry);
    }
    Ok(entries)
}
// All immutable-input counts/builders stay private; no alternate public path.
fn admit_with_builder<'a>(
    count: usize,
    budget: &mut ManagedBudget,
    build: impl FnOnce(usize) -> Result<Vec<LiteralNameCandidate<'a>>, LiteralCandidatesAdmissionError>,
) -> Result<AdmittedLiteralNameCandidates<'a>, LiteralCandidatesAdmissionError> {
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
        return Err(LiteralCandidatesAdmissionError::InconsistentBuild);
    }
    let actual = charge(entries.capacity())
        .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    reservation
        .commit(actual)
        .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
    Ok(AdmittedLiteralNameCandidates { entries })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preflight_requires_slots_and_inline_before_build_and_overflow_never_builds() {
        let count = 2;
        let slots = count * size_of::<LiteralNameCandidate<'_>>();
        let inline = size_of::<AdmittedLiteralNameCandidates<'_>>();
        for allowance in [slots, inline] {
            let mut budget = ManagedBudget::new(7 + allowance);
            budget.try_add(7).unwrap();
            assert!(
                matches!(admit_with_builder(count, &mut budget, |_| panic!("build before credit")),
                Err(LiteralCandidatesAdmissionError::BudgetExhausted { phase: AdmissionPhase::Preflight, charged: 7, requested: Some(n), .. }) if n == slots + inline)
            );
            assert_eq!(budget.charged(), 7);
        }
        let mut budget = ManagedBudget::new(usize::MAX);
        budget.try_add(7).unwrap();
        let count = usize::MAX / size_of::<LiteralNameCandidate<'_>>() + 1;
        assert!(matches!(
            admit_with_builder(count, &mut budget, |_| panic!("overflow reached build")),
            Err(LiteralCandidatesAdmissionError::BudgetExhausted {
                phase: AdmissionPhase::Preflight,
                charged: 7,
                requested: None,
                overflowed: true,
                ..
            })
        ));
        assert_eq!(budget.charged(), 7);
        println!(
            "pointer_bits={} literal_entry_bytes={}",
            usize::BITS,
            size_of::<LiteralNameCandidate<'_>>()
        );
    }
    #[test]
    fn reserve_failure_and_count_disagreement_roll_back_without_growth_past_the_plan() {
        let document = TmatsDocument::copy_source(b"odd*:a;odd*:a;").unwrap();
        let mut budget = ManagedBudget::new(65536);
        budget.try_add(7).unwrap();
        let error = admit_with_builder(2, &mut budget, |n| {
            build_entries(
                n,
                document.literal_name_candidates(b"odd*").unwrap(),
                usize::MAX,
            )
        })
        .err()
        .unwrap();
        let LiteralCandidatesAdmissionError::Allocation(error) = error else {
            panic!("expected fallible reserve")
        };
        let mut reference = Vec::<LiteralNameCandidate<'_>>::new();
        assert_eq!(
            error.to_string(),
            reference
                .try_reserve_exact(usize::MAX)
                .unwrap_err()
                .to_string()
        );
        assert_eq!(budget.charged(), 7);
        let error = admit_with_builder(1, &mut budget, |n| {
            let scan =
                document
                    .literal_name_candidates(b"odd*")
                    .unwrap()
                    .chain(std::iter::from_fn(|| {
                        panic!("pulled past first excess entry")
                    }));
            build_entries(n, scan, n)
        })
        .err()
        .unwrap();
        assert!(matches!(
            error,
            LiteralCandidatesAdmissionError::InconsistentBuild
        ));
        assert_eq!(budget.charged(), 7);
        assert!(matches!(
            admit_with_builder(2, &mut budget, |n| {
                build_entries(
                    n,
                    document.literal_name_candidates(b"odd*").unwrap().take(1),
                    n,
                )
            }),
            Err(LiteralCandidatesAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
        assert_eq!(document.source_bytes(), b"odd*:a;odd*:a;");
    }
    #[test]
    fn actual_spare_capacity_refuses_then_reconciles_without_double_charge() {
        let document = TmatsDocument::copy_source(b"odd*:a;odd*:a;").unwrap();
        let build = |n| build_entries(n, document.literal_name_candidates(b"odd*").unwrap(), 5);
        let mut budget = ManagedBudget::new(7 + charge(2).unwrap());
        budget.try_add(7).unwrap();
        assert!(matches!(admit_with_builder(2, &mut budget, build),
            Err(LiteralCandidatesAdmissionError::BudgetExhausted { phase: AdmissionPhase::ActualCapacity, charged: 7, requested: Some(n), .. }) if n == charge(5).unwrap()));
        assert_eq!(budget.charged(), 7);
        budget.try_set_limit(7 + charge(5).unwrap()).unwrap();
        let collection = admit_with_builder(2, &mut budget, build).unwrap();
        assert_eq!(collection.entry_capacity(), 5);
        assert_eq!(collection.managed_bytes(), charge(5));
        assert_eq!(budget.charged(), 7 + charge(5).unwrap());
        drop(collection);
        assert_eq!(budget.charged(), 7 + charge(5).unwrap());
        budget.try_release(charge(5).unwrap()).unwrap();
        assert_eq!(budget.charged(), 7);
    }
}
