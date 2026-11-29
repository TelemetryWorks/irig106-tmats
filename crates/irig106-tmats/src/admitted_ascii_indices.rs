//! One source item's managed aligned slots; no registry or semantic parent mapping.
use std::{collections::TryReserveError, fmt, mem::size_of};

use crate::{
    AdmissionPhase, AsciiIndexPosition, AsciiIndexRead, AsciiIndexSlot, AsciiNameShapeProbe,
    BudgetExhausted, DiagnosticParentCompatibility, IndexToken, ManagedBudget, NamePattern,
    ProjectionError, RawItem, TmatsDocument, diagnostic_parent_compatibility,
};

/// A fresh shape result: either admitted exact-shape slots or unchanged unaligned
/// evidence. Unaligned never charges the ledger or authorizes parent positions.
#[derive(Debug)]
pub enum AsciiIndexAdmission<'a> {
    Aligned(AdmittedAsciiIndices<'a>),
    Unaligned(AsciiNameShapeProbe),
}

/// One physical item's source-associated slots, including unusable positions.
/// All token data is embedded/borrowed; only the slot Vec owns heap storage.
/// Charge backing source separately to the SAME aggregate ledger. Drop does not
/// refund: explicitly release managed_bytes after actual release. No full key,
/// family coverage, counter pass, field state or record qualification is implied.
pub struct AdmittedAsciiIndices<'a> {
    physical_ordinal: usize,
    item: RawItem<'a>,
    slots: Vec<AsciiIndexSlot<'a>>,
}
impl<'a> AdmittedAsciiIndices<'a> {
    pub fn physical_ordinal(&self) -> usize {
        self.physical_ordinal
    }
    pub fn raw_item(&self) -> &RawItem<'a> {
        &self.item
    }
    pub fn slots(&self) -> &[AsciiIndexSlot<'a>] {
        &self.slots
    }
    pub fn slot_capacity(&self) -> usize {
        self.slots.capacity()
    }
    /// Inline owner (including RawItem) plus actual slot capacity, no nested heap.
    pub fn managed_bytes(&self) -> Option<usize> {
        charge(self.slots.capacity())
    }

    /// Compare only caller-reviewed parent positions, in the supplied order.
    ///
    /// The source's exact shape proved these syntactic slots; the host must still
    /// supply the correct semantic parent mapping and same-record association.
    /// Query tokens provide identity only, never imported source evidence. Unknown
    /// slot values impose no restriction; missing positions are request errors.
    /// Validate ALL positions before a known contradiction can decide. No shifted
    /// suffix, default, hypothetical parent, membership or presence is inferred.
    /// No allocation/ledger mutation; O(parents × slots), no throughput claim.
    pub fn parent_compatibility(
        &self,
        parents: &[AsciiIndexPosition],
        requested: &[&IndexToken<'_>],
    ) -> Result<DiagnosticParentCompatibility, ParentSelectionError> {
        if parents.len() != requested.len() {
            return Err(ParentSelectionError::ArityMismatch {
                expected: parents.len(),
                supplied: requested.len(),
            });
        }
        for (parent, &position) in parents.iter().enumerate() {
            if self.slot(position).is_none() {
                return Err(ParentSelectionError::MissingPosition { parent, position });
            }
        }
        for (position, (&selected, &query)) in parents.iter().zip(requested).enumerate() {
            let slot = self
                .slot(selected)
                .ok_or(ParentSelectionError::MissingPosition {
                    parent: position,
                    position: selected,
                })?;
            // #171's guard over this proved position; no temporary parent Vec.
            if matches!(
                diagnostic_parent_compatibility(&[slot.token()], &[query]),
                Ok(DiagnosticParentCompatibility::Contradictory { .. })
            ) {
                return Ok(DiagnosticParentCompatibility::Contradictory { position });
            }
        }
        Ok(DiagnosticParentCompatibility::Compatible)
    }
    fn slot(&self, position: AsciiIndexPosition) -> Option<&AsciiIndexSlot<'a>> {
        self.slots.iter().find(|slot| slot.position() == position)
    }
}
impl fmt::Debug for AdmittedAsciiIndices<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedAsciiIndices")
            .field("physical_ordinal", &self.physical_ordinal)
            .field("slot_count", &self.slots.len())
            .finish_non_exhaustive()
    }
}
/// Invalid query shape, never an unknown source position or data incompatibility.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParentSelectionError {
    ArityMismatch {
        expected: usize,
        supplied: usize,
    },
    MissingPosition {
        parent: usize,
        position: AsciiIndexPosition,
    },
}
#[derive(Debug)]
pub enum AsciiIndicesAdmissionError {
    MissingPhysicalItem {
        physical_ordinal: usize,
    },
    Projection(ProjectionError),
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
    /// Retain one actual physical item's aligned ASCII diagnostic evidence.
    ///
    /// INT-035/036/038/040, Ch9 §9.4.2 and caller-reviewed name definitions:
    /// count ALL physical regions when selecting the ordinal; freshly re-probe
    /// the item/pattern, count observed slots without allocation, reserve inline
    /// plus slots, privately build and reconcile actual capacity before publish.
    /// No source bytes are copied or owned twice. Pattern need not outlive call.
    /// Refusal leaves source/ledger/prior evidence unchanged; retry and release
    /// are explicit, never buffered or automatic. Hold any external shared-ledger
    /// lock for the whole operation. No whole-document scan/coverage is claimed.
    pub fn admit_ascii_indices(
        &self,
        physical_ordinal: usize,
        pattern: &NamePattern<'_>,
        budget: &mut ManagedBudget,
    ) -> Result<AsciiIndexAdmission<'_>, AsciiIndicesAdmissionError> {
        let item = self
            .raw_items()
            .nth(physical_ordinal)
            .ok_or(AsciiIndicesAdmissionError::MissingPhysicalItem { physical_ordinal })?;
        let read = item
            .aligned_ascii_indices(pattern)
            .map_err(AsciiIndicesAdmissionError::Projection)?;
        let scan = match read {
            AsciiIndexRead::Aligned(scan) => scan,
            AsciiIndexRead::Unaligned(probe) => return Ok(AsciiIndexAdmission::Unaligned(probe)),
        };
        let mut count = 0usize;
        for slot in scan {
            slot.map_err(AsciiIndicesAdmissionError::Projection)?;
            count = count.checked_add(1).ok_or_else(|| {
                overflow(
                    AdmissionPhase::Preflight,
                    (budget.limit(), budget.charged()),
                )
            })?;
        }
        // Immutable source and metadata; a second fresh proof precedes build.
        let evidence = admit_with_builder(item, physical_ordinal, count, budget, |item, count| {
            let read = item
                .aligned_ascii_indices(pattern)
                .map_err(AsciiIndicesAdmissionError::Projection)?;
            let AsciiIndexRead::Aligned(scan) = read else {
                return Err(AsciiIndicesAdmissionError::InconsistentBuild);
            };
            build_slots(count, scan, count)
        })?;
        Ok(AsciiIndexAdmission::Aligned(evidence))
    }
}
fn charge(capacity: usize) -> Option<usize> {
    capacity
        .checked_mul(size_of::<AsciiIndexSlot<'_>>())?
        .checked_add(size_of::<AdmittedAsciiIndices<'_>>())
}
fn refusal(error: BudgetExhausted, phase: AdmissionPhase) -> AsciiIndicesAdmissionError {
    AsciiIndicesAdmissionError::BudgetExhausted {
        phase,
        limit: error.limit(),
        charged: error.charged(),
        requested: Some(error.requested()),
        overflowed: error.overflowed(),
    }
}
fn overflow(phase: AdmissionPhase, (limit, charged): (usize, usize)) -> AsciiIndicesAdmissionError {
    AsciiIndicesAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
// Only tests change the request; production reserves the measured slot count.
fn build_slots<'a>(
    count: usize,
    scan: impl Iterator<Item = Result<AsciiIndexSlot<'a>, ProjectionError>>,
    reserve_request: usize,
) -> Result<Vec<AsciiIndexSlot<'a>>, AsciiIndicesAdmissionError> {
    let mut slots = Vec::new();
    slots
        .try_reserve_exact(reserve_request)
        .map_err(AsciiIndicesAdmissionError::Allocation)?;
    for slot in scan {
        if slots.len() == count {
            return Err(AsciiIndicesAdmissionError::InconsistentBuild);
        }
        slots.push(slot.map_err(AsciiIndicesAdmissionError::Projection)?);
    }
    Ok(slots)
}
fn admit_with_builder<'a>(
    item: RawItem<'a>,
    physical_ordinal: usize,
    count: usize,
    budget: &mut ManagedBudget,
    build: impl FnOnce(
        &RawItem<'a>,
        usize,
    ) -> Result<Vec<AsciiIndexSlot<'a>>, AsciiIndicesAdmissionError>,
) -> Result<AdmittedAsciiIndices<'a>, AsciiIndicesAdmissionError> {
    let planned = charge(count).ok_or_else(|| {
        overflow(
            AdmissionPhase::Preflight,
            (budget.limit(), budget.charged()),
        )
    })?;
    let reservation = budget
        .reserve(planned)
        .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
    let slots = build(&item, count)?;
    if slots.len() != count {
        return Err(AsciiIndicesAdmissionError::InconsistentBuild);
    }
    let actual = charge(slots.capacity())
        .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    reservation
        .commit(actual)
        .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
    Ok(AdmittedAsciiIndices {
        physical_ordinal,
        item,
        slots,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AsciiIndexSlots, Group, NamePartPattern};

    fn scan<'a>(item: &RawItem<'a>) -> AsciiIndexSlots<'a> {
        let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let AsciiIndexRead::Aligned(scan) = item.aligned_ascii_indices(&pattern).unwrap() else {
            panic!("fixture shape")
        };
        scan
    }
    fn fixture() -> TmatsDocument {
        TmatsDocument::copy_source(b"D-1\\WP-1-1-x-2:v;").unwrap()
    }
    #[test]
    fn preflight_charges_slots_and_inline_before_building_and_overflow_refuses() {
        let doc = fixture();
        let n = 5;
        let slots = n * size_of::<AsciiIndexSlot<'_>>();
        let inline = size_of::<AdmittedAsciiIndices<'_>>();
        for allowance in [slots, inline] {
            let mut budget = ManagedBudget::new(7 + allowance);
            budget.try_add(7).unwrap();
            assert!(
                matches!(admit_with_builder(doc.raw_items().next().unwrap(),0,n,&mut budget,|_,_|panic!("allocated before charge")),
                Err(AsciiIndicesAdmissionError::BudgetExhausted{phase:AdmissionPhase::Preflight,limit,charged:7,requested:Some(requested),overflowed:false}) if requested==slots+inline && limit==7+allowance)
            );
            assert_eq!(budget.charged(), 7);
        }
        // Independent counts overflow separately at multiply and inline add on
        // either pointer width; builders can only see the tiny fixture.
        let near = usize::MAX / size_of::<AsciiIndexSlot<'_>>();
        // Largest representable slot subtotal may or may not leave inline room;
        // this fixture's layout deliberately exceeds that remainder.
        assert!(inline > usize::MAX % size_of::<AsciiIndexSlot<'_>>());
        for n in [near + 1, near] {
            let mut budget = ManagedBudget::new(usize::MAX);
            budget.try_add(7).unwrap();
            assert!(matches!(
                admit_with_builder(
                    doc.raw_items().next().unwrap(),
                    0,
                    n,
                    &mut budget,
                    |_, _| panic!("overflow reached builder")
                ),
                Err(AsciiIndicesAdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                })
            ));
            assert_eq!(budget.charged(), 7);
        }
        println!(
            "pointer_bits={} aligned_slot_bytes={} overflow_cases=2",
            usize::BITS,
            size_of::<AsciiIndexSlot<'_>>()
        );
    }
    #[test]
    fn private_build_failures_roll_back_and_never_pull_past_first_excess_slot() {
        let doc = fixture();
        let mut budget = ManagedBudget::new(65536);
        budget.try_add(7).unwrap();
        let error = admit_with_builder(
            doc.raw_items().next().unwrap(),
            0,
            5,
            &mut budget,
            |item, n| build_slots(n, scan(item), usize::MAX),
        )
        .unwrap_err();
        let AsciiIndicesAdmissionError::Allocation(error) = error else {
            panic!("expected reserve failure")
        };
        let mut reference = Vec::<AsciiIndexSlot<'_>>::new();
        assert_eq!(
            error.to_string(),
            reference
                .try_reserve_exact(usize::MAX)
                .unwrap_err()
                .to_string()
        );
        assert_eq!(budget.charged(), 7);
        for count in [0, 1, 4] {
            assert!(matches!(
                admit_with_builder(
                    doc.raw_items().next().unwrap(),
                    0,
                    count,
                    &mut budget,
                    |item, n| {
                        let excess = scan(item).take(n + 1).chain(std::iter::from_fn(|| {
                            panic!("pulled beyond first excess slot")
                        }));
                        build_slots(n, excess, n)
                    }
                ),
                Err(AsciiIndicesAdmissionError::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        }
        assert!(matches!(
            admit_with_builder(
                doc.raw_items().next().unwrap(),
                0,
                5,
                &mut budget,
                |item, n| build_slots(n, scan(item).take(4), n)
            ),
            Err(AsciiIndicesAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
        assert!(matches!(
            admit_with_builder(
                doc.raw_items().next().unwrap(),
                0,
                5,
                &mut budget,
                |item, n| {
                    let broken = scan(item)
                        .take(1)
                        .chain(std::iter::once(Err(ProjectionError::OutOfBounds)));
                    build_slots(n, broken, n)
                }
            ),
            Err(AsciiIndicesAdmissionError::Projection(
                ProjectionError::OutOfBounds
            ))
        ));
        assert_eq!(budget.charged(), 7);
        assert_eq!(doc.source_bytes(), b"D-1\\WP-1-1-x-2:v;");
    }
    #[test]
    fn spare_capacity_refuses_at_actual_then_retry_charges_capacity_without_double_count() {
        let doc = fixture();
        fn build<'a>(
            item: &RawItem<'a>,
            n: usize,
        ) -> Result<Vec<AsciiIndexSlot<'a>>, AsciiIndicesAdmissionError> {
            build_slots(n, scan(item), 9)
        }
        let mut budget = ManagedBudget::new(7 + charge(5).unwrap());
        budget.try_add(7).unwrap();
        assert!(
            matches!(admit_with_builder(doc.raw_items().next().unwrap(),0,5,&mut budget,build),
            Err(AsciiIndicesAdmissionError::BudgetExhausted{phase:AdmissionPhase::ActualCapacity,charged:7,requested:Some(n),..}) if n==charge(9).unwrap())
        );
        assert_eq!(budget.charged(), 7);
        budget.try_set_limit(7 + charge(9).unwrap()).unwrap();
        let evidence =
            admit_with_builder(doc.raw_items().next().unwrap(), 0, 5, &mut budget, build).unwrap();
        assert_eq!(evidence.slots().len(), 5);
        assert_eq!(evidence.slot_capacity(), 9);
        assert_eq!(evidence.managed_bytes(), charge(9));
        assert_eq!(budget.charged(), 7 + charge(9).unwrap());
        let bytes = evidence.managed_bytes().unwrap();
        drop(evidence);
        assert_eq!(budget.charged(), 7 + bytes);
        budget.try_release(bytes).unwrap();
        assert_eq!(budget.charged(), 7);
    }
}
