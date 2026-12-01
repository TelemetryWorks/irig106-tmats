//! Atomic retention of the reviewed fresh scoped operand scan, without value resolution.
use crate::{
    AdmissionPhase, AdmittedScopedCounterUnion, BudgetExhausted, CounterOperandBinding,
    CounterOperandCandidate, CounterOperandSourceError, ManagedBudget,
};
use std::{collections::TryReserveError, fmt, mem::size_of};

/// Complete physical source/name inventory, borrowing the actual scoped owner
/// and original descriptor even when empty. No source, tuple or value copy.
/// Embedded candidate controls have no nested heap: inventory is enclosing
/// inline + Vec capacity × candidate size. Source/scoped owner/metadata backing
/// stay separately charged to the SAME aggregate ledger. Drop does not refund;
/// release this complete owner's managed_bytes explicitly after actual release.
/// No default, usable N, resolver, membership, coverage or pass is produced.
/// Allocator-private overhead remains uncertainty rather than an RSS guarantee.
pub struct AdmittedCounterOperandCandidates<'i, 'd, 'p, 'b> {
    // Immutable covariance reborrows the scoped metadata/query lifetimes to 'i;
    // this is the actual original object, never a reconstructed scoped owner.
    scoped: &'i AdmittedScopedCounterUnion<'d, 'i, 'i, 'i, 'i>,
    binding: CounterOperandBinding<'p, 'b>,
    entries: Vec<CounterOperandCandidate<'i, 'd, 'p, 'b>>,
}
impl<'i, 'd, 'p, 'b> AdmittedCounterOperandCandidates<'i, 'd, 'p, 'b> {
    pub fn scoped_owner(&self) -> &'i AdmittedScopedCounterUnion<'d, 'i, 'i, 'i, 'i> {
        self.scoped
    }
    pub fn binding(&self) -> CounterOperandBinding<'p, 'b> {
        self.binding
    }
    pub fn entries(&self) -> &[CounterOperandCandidate<'i, 'd, 'p, 'b>] {
        &self.entries
    }
    pub fn entry_capacity(&self) -> usize {
        self.entries.capacity()
    }
    /// Complete owner only; the separately admitted scoped owner is not refunded here.
    pub fn managed_bytes(&self) -> Option<usize> {
        charge(self.entries.capacity())
    }
}
impl fmt::Debug for AdmittedCounterOperandCandidates<'_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedCounterOperandCandidates")
            .field("entry_count", &self.entries.len())
            .finish_non_exhaustive()
    }
}
#[derive(Debug)]
pub enum CounterOperandAdmissionError {
    Request(CounterOperandSourceError),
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
impl<'d, 's, 'mp, 'm, 'q> AdmittedScopedCounterUnion<'d, 's, 'mp, 'm, 'q> {
    /// #210 stage 3: retain EVERY fresh physical candidate with one reservation.
    /// Marker and actual query-arity guards precede counting/debit. Reserve the
    /// complete enclosing header and all slots before private exact construction,
    /// then validate original input identities and commit actual capacity.
    /// Per-item errors remain entries; an operation refusal publishes nothing,
    /// preserves prior owners/source/ledger, and requires explicit retry/relief.
    /// Hold any external ledger lock for the complete operation. Existing lazy
    /// scans remain unadmitted. No sorting, buffering, automatic retry or values.
    pub fn admit_counter_operand_candidates<'i, 'p: 'i, 'b: 'i>(
        &'i self,
        binding: CounterOperandBinding<'p, 'b>,
        budget: &mut ManagedBudget,
    ) -> Result<AdmittedCounterOperandCandidates<'i, 'd, 'p, 'b>, CounterOperandAdmissionError>
    {
        let scan = self
            .counter_operand_candidates(binding)
            .map_err(CounterOperandAdmissionError::Request)?;
        let mut count = 0usize;
        for _ in scan {
            count = count.checked_add(1).ok_or_else(|| {
                overflow(
                    AdmissionPhase::Preflight,
                    (budget.limit(), budget.charged()),
                )
            })?;
        }
        admit_with_builder(self, binding, count, budget, |n| {
            let scan = self
                .counter_operand_candidates(binding)
                .map_err(CounterOperandAdmissionError::Request)?;
            build_entries(n, scan, n)
        })
    }
}
fn charge(capacity: usize) -> Option<usize> {
    charge_parts(
        capacity,
        size_of::<CounterOperandCandidate<'_, '_, '_, '_>>(),
        size_of::<AdmittedCounterOperandCandidates<'_, '_, '_, '_>>(),
    )
}
fn charge_parts(capacity: usize, slot: usize, inline: usize) -> Option<usize> {
    capacity.checked_mul(slot)?.checked_add(inline)
}
fn refusal(error: BudgetExhausted, phase: AdmissionPhase) -> CounterOperandAdmissionError {
    CounterOperandAdmissionError::BudgetExhausted {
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
) -> CounterOperandAdmissionError {
    CounterOperandAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
// Production always supplies the measured count. Tests inject bounded capacity
// mismatches or usize::MAX (real CapacityOverflow, never allocator OOM).
fn build_entries<'i, 'd, 'p, 'b>(
    count: usize,
    scan: impl Iterator<Item = CounterOperandCandidate<'i, 'd, 'p, 'b>>,
    reserve_request: usize,
) -> Result<Vec<CounterOperandCandidate<'i, 'd, 'p, 'b>>, CounterOperandAdmissionError> {
    let mut entries = Vec::new();
    entries
        .try_reserve_exact(reserve_request)
        .map_err(CounterOperandAdmissionError::Allocation)?;
    for entry in scan {
        if entries.len() == count || entries.len() == entries.capacity() {
            return Err(CounterOperandAdmissionError::InconsistentBuild);
        }
        entries.push(entry);
    }
    Ok(entries)
}
fn admit_with_builder<'i, 'd, 'p: 'i, 'b: 'i>(
    scoped: &'i AdmittedScopedCounterUnion<'d, 'i, 'i, 'i, 'i>,
    binding: CounterOperandBinding<'p, 'b>,
    count: usize,
    budget: &mut ManagedBudget,
    build: impl FnOnce(
        usize,
    ) -> Result<
        Vec<CounterOperandCandidate<'i, 'd, 'p, 'b>>,
        CounterOperandAdmissionError,
    >,
) -> Result<AdmittedCounterOperandCandidates<'i, 'd, 'p, 'b>, CounterOperandAdmissionError> {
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
        return Err(CounterOperandAdmissionError::InconsistentBuild);
    }
    validate_origins(scoped, binding, &entries)?;
    let actual = charge(entries.capacity())
        .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    reservation
        .commit(actual)
        .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
    Ok(AdmittedCounterOperandCandidates {
        scoped,
        binding,
        entries,
    })
}
// Inputs have already been counted from this immutable scope, so count+final
// length prove completeness. Zip only checks each original physical association;
// it is never a source of slot/parent alignment or candidate membership.
fn validate_origins(
    scoped: &AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>,
    binding: CounterOperandBinding<'_, '_>,
    entries: &[CounterOperandCandidate<'_, '_, '_, '_>],
) -> Result<(), CounterOperandAdmissionError> {
    for (item, entry) in scoped.union().physical_items().iter().zip(entries) {
        let actual = entry.binding();
        let expected_pattern = binding.pattern();
        let actual_pattern = actual.pattern();
        if !std::ptr::eq(item, entry.physical_item())
            || !std::ptr::eq(scoped.document(), entry.document())
            || !std::ptr::eq(scoped.requested_parents(), entry.requested_parents())
            || !std::ptr::eq(binding.mappings(), actual.mappings())
            || binding.logical_parent_arity() != actual.logical_parent_arity()
            || expected_pattern.group() != actual_pattern.group()
            || expected_pattern.has_occurrence() != actual_pattern.has_occurrence()
            || !std::ptr::eq(
                expected_pattern.diagnostic_parts(),
                actual_pattern.diagnostic_parts(),
            )
        {
            return Err(CounterOperandAdmissionError::InconsistentBuild);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AsciiIndexPosition as P, CounterIndexSelection, CounterPropertySet, Group, NamePartPattern,
        NamePattern, ProjectionError, TmatsDocument,
    };
    fn fixture(
        f: impl FnOnce(
            AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>,
            CounterOperandBinding<'_, 'static>,
        ),
    ) {
        let mut source_budget = ManagedBudget::new(65536);
        let document =
            TmatsDocument::admit_source(b"G\\106:24;G\\106:24;", &mut source_budget).unwrap();
        let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
        let selections = [CounterIndexSelection::new(
            NamePattern::new(Group::D, true, &parts).unwrap(),
            &[],
            P::PartIndex { part: 0, index: 3 },
        )
        .unwrap()];
        let set = CounterPropertySet::new(Group::D, 0, &selections).unwrap();
        let scoped = document
            .admit_scoped_counter_union(set, &[], &mut source_budget)
            .unwrap();
        let target = [NamePartPattern::new(b"106", 0).unwrap()];
        let binding =
            CounterOperandBinding::new(NamePattern::new(Group::G, false, &target).unwrap(), 0, &[])
                .unwrap();
        f(scoped, binding)
    }
    // Builder tests isolate a synthetic prior ledger debit of seven bytes.
    // Public integration tests charge source, tuple, scope and output together.
    fn ledger(limit: usize) -> ManagedBudget {
        let mut b = ManagedBudget::new(limit);
        b.try_add(7).unwrap();
        b
    }
    #[test]
    fn preflight_requires_each_component_and_checked_layout_before_building() {
        fixture(|scoped, binding| {
            let inline = size_of::<AdmittedCounterOperandCandidates<'_, '_, '_, '_>>();
            let slots = 2 * size_of::<CounterOperandCandidate<'_, '_, '_, '_>>();
            for allowance in [inline, slots] {
                let mut budget = ledger(7 + allowance);
                assert!(
                    matches!(admit_with_builder(&scoped,binding,2,&mut budget,|_|panic!("unfunded builder")),Err(CounterOperandAdmissionError::BudgetExhausted{phase:AdmissionPhase::Preflight,charged:7,requested:Some(n),overflowed:false,..})if n==inline+slots)
                );
                assert_eq!(budget.charged(), 7);
            }
            let mut budget = ledger(usize::MAX);
            let count = usize::MAX / size_of::<CounterOperandCandidate<'_, '_, '_, '_>>() + 1;
            assert!(matches!(
                admit_with_builder(&scoped, binding, count, &mut budget, |_| panic!(
                    "overflow builder"
                )),
                Err(CounterOperandAdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                })
            ));
            assert_eq!(budget.charged(), 7);
            assert_eq!(charge_parts(usize::MAX, 2, 0), None);
            assert_eq!(charge_parts(1, usize::MAX, 1), None);
            assert_eq!(charge_parts(1, usize::MAX - 1, 1), Some(usize::MAX));
            assert_eq!(charge_parts(0, usize::MAX, inline), Some(inline));
            println!(
                "operand retention pointer_bits={} overflow_cases=2",
                usize::BITS
            );
        });
    }
    #[test]
    fn private_allocation_short_excess_short_capacity_and_request_errors_roll_back() {
        fixture(|scoped, binding| {
            let mut budget = ledger(65536);
            let e = admit_with_builder(&scoped, binding, 2, &mut budget, |n| {
                build_entries(
                    n,
                    scoped.counter_operand_candidates(binding).unwrap(),
                    usize::MAX,
                )
            })
            .unwrap_err();
            let CounterOperandAdmissionError::Allocation(e) = e else {
                panic!("reserve error")
            };
            let reference = Vec::<CounterOperandCandidate<'_, '_, '_, '_>>::new()
                .try_reserve_exact(usize::MAX)
                .unwrap_err();
            assert_eq!(e.to_string(), reference.to_string());
            assert_eq!(budget.charged(), 7);
            for count in [0, 1] {
                for request in [count, count + 8] {
                    assert!(matches!(
                        admit_with_builder(&scoped, binding, count, &mut budget, |n| {
                            let scan = scoped
                                .counter_operand_candidates(binding)
                                .unwrap()
                                .take(n + 1)
                                .chain(std::iter::from_fn(|| panic!("past first excess")));
                            build_entries(n, scan, request)
                        }),
                        Err(CounterOperandAdmissionError::InconsistentBuild)
                    ));
                    assert_eq!(budget.charged(), 7);
                }
            }
            for reserve in [0, 1] {
                assert!(matches!(
                    admit_with_builder(&scoped, binding, 2, &mut budget, |n| build_entries(
                        n,
                        scoped.counter_operand_candidates(binding).unwrap(),
                        reserve
                    )),
                    Err(CounterOperandAdmissionError::InconsistentBuild)
                ));
                assert_eq!(budget.charged(), 7);
            }
            assert!(matches!(
                admit_with_builder(&scoped, binding, 2, &mut budget, |n| build_entries(
                    n,
                    scoped.counter_operand_candidates(binding).unwrap().take(1),
                    n
                )),
                Err(CounterOperandAdmissionError::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
            let error = CounterOperandSourceError::Projection(ProjectionError::OutOfBounds);
            assert!(
                matches!(admit_with_builder(&scoped,binding,2,&mut budget,|_|Err(CounterOperandAdmissionError::Request(error))),Err(CounterOperandAdmissionError::Request(e))if e==error)
            );
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn spare_slot_capacity_refuses_then_retry_reconciles_and_release_is_explicit() {
        fixture(|scoped, binding| {
            let mut budget = ledger(7 + charge(2).unwrap());
            assert!(
                matches!(admit_with_builder(&scoped,binding,2,&mut budget,|n|build_entries(n,scoped.counter_operand_candidates(binding).unwrap(),9)),Err(CounterOperandAdmissionError::BudgetExhausted{phase:AdmissionPhase::ActualCapacity,charged:7,requested:Some(n),overflowed:false,..})if n==charge(9).unwrap())
            );
            assert_eq!(budget.charged(), 7);
            budget.try_set_limit(7 + charge(9).unwrap()).unwrap();
            let owner = admit_with_builder(&scoped, binding, 2, &mut budget, |n| {
                build_entries(n, scoped.counter_operand_candidates(binding).unwrap(), 9)
            })
            .unwrap();
            assert_eq!(owner.entries().len(), 2);
            assert_eq!(owner.entry_capacity(), 9);
            assert_eq!(owner.managed_bytes(), charge(9));
            assert_eq!(budget.charged(), 7 + charge(9).unwrap());
            let bytes = owner.managed_bytes().unwrap();
            drop(owner);
            assert_eq!(budget.charged(), 7 + bytes);
            budget.try_release(bytes).unwrap();
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn equal_bytes_foreign_owner_and_foreign_binding_backing_refuse_before_publication() {
        fixture(|scoped, binding| {
            let mut budget = ledger(65536);
            let other = TmatsDocument::copy_source(scoped.document().source_bytes()).unwrap();
            let mut other_budget = ManagedBudget::new(65536);
            let foreign = other
                .admit_scoped_counter_union(
                    scoped.union().property_set(),
                    scoped.requested_parents(),
                    &mut other_budget,
                )
                .unwrap();
            assert!(matches!(
                admit_with_builder(&scoped, binding, 2, &mut budget, |n| build_entries(
                    n,
                    foreign.counter_operand_candidates(binding).unwrap(),
                    n
                )),
                Err(CounterOperandAdmissionError::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
            let parts = [NamePartPattern::new(b"106", 0).unwrap()];
            let other_binding = CounterOperandBinding::new(
                NamePattern::new(Group::G, false, &parts).unwrap(),
                0,
                &[],
            )
            .unwrap();
            assert!(matches!(
                admit_with_builder(&scoped, binding, 2, &mut budget, |n| build_entries(
                    n,
                    scoped.counter_operand_candidates(other_binding).unwrap(),
                    n
                )),
                Err(CounterOperandAdmissionError::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn defensive_error_entries_remain_located_and_do_not_hide_later_candidates() {
        fixture(|scoped, binding| {
            let mut budget = ledger(65536);
            let error = CounterOperandSourceError::Projection(ProjectionError::OutOfBounds);
            let owner = admit_with_builder(&scoped, binding, 2, &mut budget, |n| {
                let scan = scoped
                    .counter_operand_candidates(binding)
                    .unwrap()
                    .enumerate()
                    .map(|(i, entry)| {
                        if i == 0 {
                            entry.with_test_read_error(error)
                        } else {
                            entry
                        }
                    });
                build_entries(n, scan, n)
            })
            .unwrap();
            assert_eq!(owner.entries()[0].read().err(), Some(&error));
            assert_eq!(owner.entries()[0].physical_ordinal(), 0);
            assert!(std::ptr::eq(
                owner.entries()[0].physical_item(),
                &scoped.union().physical_items()[0]
            ));
            assert!(
                matches!(owner.entries()[1].read(),Ok(crate::CounterOperandNameRead::Aligned(e))if e.relation()==crate::CounterOperandNameRelation::Exact)
            );
            let mut items = owner.diagnostic_presence_items().unwrap();
            let first = items.next().unwrap();
            assert!(std::ptr::eq(first.candidate(), &owner.entries()[0]));
            assert_eq!(
                first.evidence(),
                Err(crate::CounterOperandPresenceError::Name(error))
            );
            let later = items.next().unwrap();
            assert_eq!(later.physical_ordinal(), 1);
            assert_eq!(
                later.evidence(),
                Ok(crate::DiagnosticPresenceEvidence::Exact)
            );
            assert!(items.next().is_none());
            assert_eq!(budget.charged(), 7 + owner.managed_bytes().unwrap());
        });
    }
    #[test]
    fn defensive_marked_owner_is_refused_before_arity_and_budget_debit() {
        fixture(|scoped, binding| {
            let marked = TmatsDocument::copy_source(b"\xef\xbb\xbf").unwrap();
            let bad = scoped.with_test_document(&marked);
            let mut budget = ledger(7);
            let wrong_arity = CounterOperandBinding::new(binding.pattern(), 1, &[]).unwrap();
            assert!(matches!(
                bad.admit_counter_operand_candidates(wrong_arity, &mut budget),
                Err(CounterOperandAdmissionError::Request(
                    CounterOperandSourceError::Projection(
                        ProjectionError::UnsupportedLeadingMarker(_)
                    )
                ))
            ));
            assert_eq!(budget.charged(), 7);
        });
    }

    #[test]
    fn reordered_own_candidates_refuse_even_when_all_other_origins_and_bytes_match() {
        fixture(|scoped, binding| {
            let mut budget = ledger(65536);
            assert!(matches!(
                admit_with_builder(&scoped, binding, 2, &mut budget, |n| {
                    let mut entries =
                        build_entries(n, scoped.counter_operand_candidates(binding).unwrap(), n)?;
                    entries.swap(0, 1);
                    Ok(entries)
                }),
                Err(CounterOperandAdmissionError::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        });
    }
    #[test]
    fn equal_content_separately_allocated_nonempty_mapping_slice_refuses() {
        fixture(|original, _| {
            let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
            let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
            let parents = [P::Occurrence];
            let selections =
                [
                    CounterIndexSelection::new(
                        pattern,
                        &parents,
                        P::PartIndex { part: 0, index: 3 },
                    )
                    .unwrap(),
                ];
            let set = CounterPropertySet::new(Group::D, 1, &selections).unwrap();
            let query_document = TmatsDocument::copy_source(b"1").unwrap();
            let query = query_document
                .index_token(crate::Span::new(0, 1, 1).unwrap())
                .unwrap()
                .unwrap();
            let requested = [&query];
            let mut scope_budget = ManagedBudget::new(65536);
            let scoped = original
                .document()
                .admit_scoped_counter_union(set, &requested, &mut scope_budget)
                .unwrap();
            let mappings = [
                (P::Occurrence, 0),
                (P::PartIndex { part: 0, index: 0 }, 0),
                (P::PartIndex { part: 0, index: 1 }, 0),
                (P::PartIndex { part: 0, index: 2 }, 0),
                (P::PartIndex { part: 0, index: 3 }, 0),
            ];
            let copied = mappings.to_vec();
            assert_eq!(copied.as_slice(), mappings);
            assert_ne!(copied.as_ptr(), mappings.as_ptr());
            let binding = CounterOperandBinding::new(pattern, 1, &mappings).unwrap();
            let substituted = CounterOperandBinding::new(pattern, 1, &copied).unwrap();
            let mut budget = ledger(65536);
            assert!(matches!(
                admit_with_builder(&scoped, binding, 2, &mut budget, |n| build_entries(
                    n,
                    scoped.counter_operand_candidates(substituted).unwrap(),
                    n
                )),
                Err(CounterOperandAdmissionError::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        });
    }

    #[test]
    fn diagnostic_summary_withholds_after_exact_when_later_presence_refuses() {
        fixture(|scoped, binding| {
            let mut budget = ledger(65536);
            let error = CounterOperandSourceError::Projection(ProjectionError::OutOfBounds);
            let owner = admit_with_builder(&scoped, binding, 2, &mut budget, |n| {
                build_entries(
                    n,
                    scoped
                        .counter_operand_candidates(binding)
                        .unwrap()
                        .enumerate()
                        .map(|(i, c)| {
                            if i == 1 {
                                c.with_test_read_error(error)
                            } else {
                                c
                            }
                        }),
                    n,
                )
            })
            .unwrap();
            let before = budget.charged();
            let pointer = owner.entries().as_ptr();
            let range = crate::DecimalRange::new(0, 99).unwrap();
            assert_eq!(
                owner.diagnostic_summary(range).unwrap_err(),
                crate::CounterOperandSummaryError::Presence {
                    physical_ordinal: 1,
                    error: crate::CounterOperandPresenceError::Name(error)
                }
            );
            let mut items = owner.diagnostic_observations(range).unwrap();
            assert!(items.next().unwrap().local_read().is_some());
            let last = items.next().unwrap();
            assert_eq!(last.physical_ordinal(), 1);
            assert!(last.local_read().is_none());
            assert_eq!(
                last.presence().evidence(),
                Err(crate::CounterOperandPresenceError::Name(error))
            );
            assert!(items.next().is_none());
            assert_eq!(budget.charged(), before);
            assert_eq!(owner.entries().as_ptr(), pointer);
        });
    }
}
