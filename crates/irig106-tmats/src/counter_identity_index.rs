//! Managed physical entries plus a scoped structural identity index, not a verdict.
use crate::{
    AdmissionPhase, BudgetExhausted, CounterCandidatesAdmissionError as Error,
    CounterIndexCandidate, CounterIndexRead, CounterIndexSelection, DiagnosticParentCompatibility,
    IndexToken, ManagedBudget, TmatsDocument, admitted_counters::build_entries,
};
use std::{fmt, iter::FusedIterator, mem::size_of};

/// Complete physical entries and an owned, numerically sorted position index.
/// Both buffers and enclosing control are charged in ONE atomic admission.
/// Borrowed backing/parent metadata must be in the SAME aggregate ledger.
/// Drop never refunds; explicitly release managed_bytes after actual release.
/// No rule membership, full-key identity, usable counter, coverage/readiness or
/// record/counter verdict follows. All unindexed evidence remains in entries.
pub struct AdmittedCounterIdentityIndex<'a, 'm> {
    entries: Vec<CounterIndexCandidate<'a, 'm>>,
    positions: Vec<usize>,
}
impl<'a, 'm> AdmittedCounterIdentityIndex<'a, 'm> {
    /// Every physical item/error/unaligned result in original order, unfiltered.
    pub fn entries(&self) -> &[CounterIndexCandidate<'a, 'm>] {
        &self.entries
    }
    pub fn entry_capacity(&self) -> usize {
        self.entries.capacity()
    }
    pub fn index_capacity(&self) -> usize {
        self.positions.capacity()
    }
    /// Enclosing inline (both Vec headers) plus both actual capacities, no nested heap.
    pub fn managed_bytes(&self) -> Option<usize> {
        charge(self.entries.capacity(), self.positions.capacity())
    }
    /// Scoped structural witnesses, numerical identity then physical source order.
    /// Unknown/contradictory parents or unusable governed slots stay in entries,
    /// never inferred positive members. Values do not select these witnesses.
    pub fn identity_witnesses(
        &self,
    ) -> impl FusedIterator<Item = CounterIdentityWitness<'_, 'a, 'm>> + '_ {
        let entries = self.entries.as_slice();
        self.positions.iter().map(move |&p| witness(entries, p))
    }
    /// Nonempty canonical governed-identity groups, keeping ALL source witnesses.
    /// This groups only the supplied role/query observations, not full keys or
    /// a reviewed rule union. Empty output/complete numeric sets prove no pass.
    pub fn identity_groups(
        &self,
    ) -> impl FusedIterator<Item = CounterIdentityGroup<'_, 'a, 'm>> + '_ {
        let entries = self.entries.as_slice();
        self.positions
            .chunk_by(move |&l, &r| witness(entries, l).token == witness(entries, r).token)
            .map(move |positions| CounterIdentityGroup { entries, positions })
    }
}
impl fmt::Debug for AdmittedCounterIdentityIndex<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedCounterIdentityIndex")
            .field("entry_count", &self.entries.len())
            .field("identity_witness_count", &self.positions.len())
            .finish_non_exhaustive()
    }
}
/// One original entry and its own readable explicitly selected governed token.
/// Borrowed from the immutable owner; no source bytes/token headers are copied.
pub struct CounterIdentityWitness<'i, 'a, 'm> {
    entry: &'i CounterIndexCandidate<'a, 'm>,
    token: &'i IndexToken<'a>,
}
impl<'i, 'a, 'm> CounterIdentityWitness<'i, 'a, 'm> {
    pub fn entry(&self) -> &'i CounterIndexCandidate<'a, 'm> {
        self.entry
    }
    pub fn token(&self) -> &'i IndexToken<'a> {
        self.token
    }
}
impl fmt::Debug for CounterIdentityWitness<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterIdentityWitness")
            .field("physical_ordinal", &self.entry.physical_ordinal())
            .finish_non_exhaustive()
    }
}
/// One canonical numerical identity with every contributing physical occurrence.
/// Source order within the group is original, not a selected first/last value.
pub struct CounterIdentityGroup<'i, 'a, 'm> {
    entries: &'i [CounterIndexCandidate<'a, 'm>],
    positions: &'i [usize],
}
impl<'i, 'a, 'm> CounterIdentityGroup<'i, 'a, 'm> {
    /// First original token supplies numerical identity ONLY, never a preferred
    /// spelling/value or replacement for the remaining witnesses.
    pub fn identity(&self) -> &'i IndexToken<'a> {
        witness(self.entries, self.positions[0]).token
    }
    pub fn witnesses(&self) -> impl FusedIterator<Item = CounterIdentityWitness<'i, 'a, 'm>> + 'i {
        let entries = self.entries;
        self.positions.iter().map(move |&p| witness(entries, p))
    }
}
impl fmt::Debug for CounterIdentityGroup<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterIdentityGroup")
            .field("witness_count", &self.positions.len())
            .finish_non_exhaustive()
    }
}
fn scoped_token<'i, 'a, 'm>(
    entry: &'i CounterIndexCandidate<'a, 'm>,
) -> Option<&'i IndexToken<'a>> {
    let CounterIndexRead::Aligned(e) = entry.read().ok()? else {
        return None;
    };
    if e.parent_compatibility() != DiagnosticParentCompatibility::Compatible
        || e.unreadable_parent_count() != 0
    {
        return None;
    }
    e.governed().token()
}
fn witness<'i, 'a, 'm>(
    entries: &'i [CounterIndexCandidate<'a, 'm>],
    position: usize,
) -> CounterIdentityWitness<'i, 'a, 'm> {
    let entry = &entries[position];
    // Admission validates every position against the exact immutable eligibility
    // sequence before sorting; the owner exposes no mutable buffer access.
    let token = scoped_token(entry).expect("validated counter identity position");
    CounterIdentityWitness { entry, token }
}
fn eligible_positions<'i>(
    entries: &'i [CounterIndexCandidate<'_, '_>],
) -> impl Iterator<Item = usize> + 'i {
    entries
        .iter()
        .enumerate()
        .filter_map(|(p, e)| scoped_token(e).map(|_| p))
}
#[derive(Clone, Copy)]
struct Counts {
    entries: usize,
    identities: usize,
}
impl TmatsDocument {
    /// Admit a complete physical scan AND its compact scoped position index.
    /// Marker/query guards precede an allocation-free count; reserve control and
    /// both buffers before building either, then reconcile actual capacities.
    /// Any refusal restores prior ledger/source/owners; retry/release are explicit.
    /// All #197 errors/unaligned evidence remain available; only exact/readable,
    /// fully known matching selected parents supply indexed structural witnesses.
    /// Query/pattern need not outlive this call; source/parent roles must remain.
    /// One external shared-ledger lock must cover the transaction. No automatic
    /// buffering, retry, ledger-identity proof, source copy or record authorization.
    /// INT-035–040, reviewed #194 plan; Ch9 §9.4.2 / §9.5.1 a, 106-24R1.
    pub fn admit_counter_identity_index<'a, 'm>(
        &'a self,
        selection: CounterIndexSelection<'_, 'm>,
        requested: &[&IndexToken<'_>],
        budget: &mut ManagedBudget,
    ) -> Result<AdmittedCounterIdentityIndex<'a, 'm>, Error> {
        let scan = self
            .counter_index_candidates(selection, requested)
            .map_err(Error::Request)?;
        let mut counts = Counts {
            entries: 0,
            identities: 0,
        };
        for entry in scan {
            counts.entries = counts.entries.checked_add(1).ok_or_else(|| {
                overflow(
                    AdmissionPhase::Preflight,
                    (budget.limit(), budget.charged()),
                )
            })?;
            if scoped_token(&entry).is_some() {
                counts.identities = counts.identities.checked_add(1).ok_or_else(|| {
                    overflow(
                        AdmissionPhase::Preflight,
                        (budget.limit(), budget.charged()),
                    )
                })?;
            }
        }
        admit_with_builder(counts, budget, |c| {
            let scan = self
                .counter_index_candidates(selection, requested)
                .map_err(Error::Request)?;
            build_parts(c, scan, c.entries, c.identities)
        })
    }
}
fn charge(entries: usize, identities: usize) -> Option<usize> {
    entries
        .checked_mul(size_of::<CounterIndexCandidate<'_, '_>>())?
        .checked_add(identities.checked_mul(size_of::<usize>())?)?
        .checked_add(size_of::<AdmittedCounterIdentityIndex<'_, '_>>())
}
fn refusal(e: BudgetExhausted, phase: AdmissionPhase) -> Error {
    Error::BudgetExhausted {
        phase,
        limit: e.limit(),
        charged: e.charged(),
        requested: Some(e.requested()),
        overflowed: e.overflowed(),
    }
}
fn overflow(phase: AdmissionPhase, (limit, charged): (usize, usize)) -> Error {
    Error::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
fn build_positions(
    count: usize,
    positions: impl Iterator<Item = usize>,
    reserve_request: usize,
) -> Result<Vec<usize>, Error> {
    let mut built = Vec::new();
    built
        .try_reserve_exact(reserve_request)
        .map_err(Error::Allocation)?;
    for position in positions {
        if built.len() == count {
            return Err(Error::InconsistentBuild);
        }
        built.push(position);
    }
    Ok(built)
}
fn build_parts<'a, 'm>(
    counts: Counts,
    scan: impl Iterator<Item = CounterIndexCandidate<'a, 'm>>,
    entry_request: usize,
    index_request: usize,
) -> Result<(Vec<CounterIndexCandidate<'a, 'm>>, Vec<usize>), Error> {
    let entries = build_entries(counts.entries, scan, entry_request)?;
    let positions = build_positions(
        counts.identities,
        eligible_positions(&entries),
        index_request,
    )?;
    Ok((entries, positions))
}
fn admit_with_builder<'a, 'm>(
    counts: Counts,
    budget: &mut ManagedBudget,
    build: impl FnOnce(Counts) -> Result<(Vec<CounterIndexCandidate<'a, 'm>>, Vec<usize>), Error>,
) -> Result<AdmittedCounterIdentityIndex<'a, 'm>, Error> {
    let planned = charge(counts.entries, counts.identities).ok_or_else(|| {
        overflow(
            AdmissionPhase::Preflight,
            (budget.limit(), budget.charged()),
        )
    })?;
    let reservation = budget
        .reserve(planned)
        .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
    let (entries, mut positions) = build(counts)?;
    if entries.len() != counts.entries
        || positions.len() != counts.identities
        || !positions.iter().copied().eq(eligible_positions(&entries))
    {
        return Err(Error::InconsistentBuild);
    }
    positions.sort_unstable_by(|&l, &r| {
        witness(&entries, l)
            .token
            .cmp_numeric(witness(&entries, r).token)
            .then_with(|| l.cmp(&r))
    });
    let actual = charge(entries.capacity(), positions.capacity())
        .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    reservation
        .commit(actual)
        .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
    Ok(AdmittedCounterIdentityIndex { entries, positions })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AsciiIndexPosition, CounterIndexCandidates, CounterIndexSelectionError, Group,
        NamePartPattern, NamePattern, ProjectionError,
    };
    fn fixture() -> TmatsDocument {
        TmatsDocument::copy_source(b";D-1\\WP-1-1-1-2:v;D-1\\WP-1-1-1-1:v;").unwrap()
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
    fn counts() -> Counts {
        Counts {
            entries: 3,
            identities: 2,
        }
    }
    #[test]
    fn each_charge_component_and_each_arithmetic_stage_refuse_before_build() {
        let c = counts();
        let e = c.entries * size_of::<CounterIndexCandidate<'_, '_>>();
        let i = c.identities * size_of::<usize>();
        let inline = size_of::<AdmittedCounterIdentityIndex<'_, '_>>();
        for missing in [e, i, inline] {
            let limit = 7 + e + i + inline - missing;
            let mut budget = ManagedBudget::new(limit);
            budget.try_add(7).unwrap();
            assert!(
                matches!(admit_with_builder(c,&mut budget,|_|panic!("build before full charge")),Err(Error::BudgetExhausted {phase:AdmissionPhase::Preflight,limit:l,charged:7,requested:Some(n),overflowed:false}) if l==limit && n==e+i+inline)
            );
            assert_eq!(budget.charged(), 7);
        }
        let near_e = usize::MAX / size_of::<CounterIndexCandidate<'_, '_>>();
        let near_i = usize::MAX / size_of::<usize>();
        let cases = [
            Counts {
                entries: near_e + 1,
                identities: 0,
            },
            Counts {
                entries: 0,
                identities: near_i + 1,
            },
            Counts {
                entries: near_e,
                identities: near_i,
            },
            Counts {
                entries: 0,
                identities: near_i,
            },
        ];
        for c in cases {
            let mut budget = ManagedBudget::new(usize::MAX);
            budget.try_add(7).unwrap();
            assert!(matches!(
                admit_with_builder(c, &mut budget, |_| panic!("overflow reached build")),
                Err(Error::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                })
            ));
            assert_eq!(budget.charged(), 7);
        }
        assert_eq!(charge(0, 0), Some(inline));
        assert_eq!(charge(3, 2), Some(e + i + inline));
        println!(
            "counter identity pointer_bits={} entry_bytes={} arithmetic_cases=4",
            usize::BITS,
            size_of::<CounterIndexCandidate<'_, '_>>()
        );
    }
    #[test]
    fn either_allocation_failure_drops_both_private_buffers_and_restores_charge() {
        let doc = fixture();
        let parts = parts();
        let c = counts();
        let mut budget = ManagedBudget::new(65536);
        budget.try_add(7).unwrap();
        for (e, i) in [(usize::MAX, c.identities), (c.entries, usize::MAX)] {
            let error =
                admit_with_builder(c, &mut budget, |c| build_parts(c, scan(&doc, &parts), e, i))
                    .unwrap_err();
            let Error::Allocation(error) = error else {
                panic!("expected fallible allocation refusal")
            };
            let mut reference = Vec::<usize>::new();
            assert_eq!(
                error.to_string(),
                reference
                    .try_reserve_exact(usize::MAX)
                    .unwrap_err()
                    .to_string()
            );
            assert_eq!(budget.charged(), 7);
        }
        assert_eq!(doc.source_bytes(), b";D-1\\WP-1-1-1-2:v;D-1\\WP-1-1-1-1:v;");
    }
    #[test]
    fn inconsistent_private_entries_and_positions_never_sort_or_publish() {
        let doc = fixture();
        let parts = parts();
        let mut budget = ManagedBudget::new(65536);
        budget.try_add(7).unwrap();
        for c in [
            Counts {
                entries: 2,
                identities: 2,
            },
            Counts {
                entries: 4,
                identities: 2,
            },
            Counts {
                entries: 3,
                identities: 1,
            },
            Counts {
                entries: 3,
                identities: 3,
            },
        ] {
            assert!(matches!(
                admit_with_builder(c, &mut budget, |c| build_parts(
                    c,
                    scan(&doc, &parts),
                    c.entries,
                    c.identities
                )),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        }
        for n in [0, 1] {
            assert!(matches!(
                admit_with_builder(
                    Counts {
                        entries: 3,
                        identities: n
                    },
                    &mut budget,
                    |c| {
                        let entries = build_entries(c.entries, scan(&doc, &parts), c.entries)?;
                        let sequence =
                            [1, 2].into_iter().take(n + 1).chain(std::iter::from_fn(|| {
                                panic!("pulled past first excess position")
                            }));
                        let positions = build_positions(n, sequence, n)?;
                        Ok((entries, positions))
                    }
                ),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        }
        // Includes duplicate, out-of-bounds, unindexable and reordered references.
        // Validation is BEFORE sort; bad indexes must never panic in comparison.
        for positions in [[1, 1], [1, 9], [0, 1], [2, 1]] {
            assert!(matches!(
                admit_with_builder(counts(), &mut budget, |c| Ok((
                    build_entries(c.entries, scan(&doc, &parts), c.entries)?,
                    positions.to_vec()
                ))),
                Err(Error::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        }
        let error = CounterIndexSelectionError::Projection(ProjectionError::OutOfBounds);
        assert!(matches!(admit_with_builder(counts(),&mut budget,|c|{
            let _private=build_entries(c.entries,scan(&doc,&parts),c.entries)?;Err(Error::Request(error))
        }),Err(Error::Request(e)) if e==error));
        assert_eq!(budget.charged(), 7);
    }
    #[test]
    fn original_selector_error_remains_an_entry_and_never_becomes_a_witness() {
        let doc = fixture();
        let parts = parts();
        let mut budget = ManagedBudget::new(65536);
        budget.try_add(7).unwrap();
        let error = CounterIndexSelectionError::Projection(ProjectionError::OutOfBounds);
        let owner = admit_with_builder(
            Counts {
                entries: 3,
                identities: 1,
            },
            &mut budget,
            |c| {
                let scan = scan(&doc, &parts).enumerate().map(|(i, e)| {
                    if i == 1 {
                        e.with_test_read_error(error)
                    } else {
                        e
                    }
                });
                build_parts(c, scan, c.entries, c.identities)
            },
        )
        .unwrap();
        assert_eq!(owner.entries()[1].read().err(), Some(&error));
        assert_eq!(owner.entries()[1].physical_ordinal(), 1);
        assert_eq!(
            owner.entries()[1].raw_item().raw_bytes().as_ptr(),
            doc.source_bytes()[1..].as_ptr()
        );
        assert_eq!(
            owner
                .identity_witnesses()
                .map(|w| w.entry().physical_ordinal())
                .collect::<Vec<_>>(),
            [2]
        );
        assert_eq!(budget.charged(), 7 + owner.managed_bytes().unwrap());
    }
    #[test]
    fn actual_capacity_of_either_buffer_refuses_then_retry_charges_both_once() {
        let doc = fixture();
        let parts = parts();
        let c = counts();
        for (entry_capacity, index_capacity) in [(8, 2), (3, 8), (8, 8)] {
            let mut budget = ManagedBudget::new(7 + charge(3, 2).unwrap());
            budget.try_add(7).unwrap();
            let actual = charge(entry_capacity, index_capacity).unwrap();
            assert!(
                matches!(admit_with_builder(c,&mut budget,|c|build_parts(c,scan(&doc,&parts),entry_capacity,index_capacity)),Err(Error::BudgetExhausted {phase:AdmissionPhase::ActualCapacity,charged:7,requested:Some(n),overflowed:false,..}) if n==actual)
            );
            assert_eq!(budget.charged(), 7);
            budget.try_set_limit(7 + actual).unwrap();
            let owner = admit_with_builder(c, &mut budget, |c| {
                build_parts(c, scan(&doc, &parts), entry_capacity, index_capacity)
            })
            .unwrap();
            assert_eq!(
                (owner.entry_capacity(), owner.index_capacity()),
                (entry_capacity, index_capacity)
            );
            assert_eq!(owner.managed_bytes(), Some(actual));
            assert_eq!(budget.charged(), 7 + actual);
            assert_eq!(
                owner
                    .identity_witnesses()
                    .map(|w| w.entry().physical_ordinal())
                    .collect::<Vec<_>>(),
                [2, 1]
            );
            drop(owner);
            assert_eq!(budget.charged(), 7 + actual);
            budget.try_release(actual).unwrap();
            assert_eq!(budget.charged(), 7);
        }
    }
}
