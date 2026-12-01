//! Atomic raw frame metadata retention over the actual borrowed sequence.
use crate::{
    AdmissionPhase, BudgetExhausted, FramedRegion, ManagedBudget, OwnedSetupSequence,
    SetupFramingError, SetupProvenanceRangeError, SetupSequenceMappedRanges, SetupTextRangeError,
    SetupTextRanges, SetupTextSource,
    budget::{BudgetReplacementError, BudgetReservation},
};
use std::{
    collections::TryReserveError, fmt, iter::FusedIterator, marker::PhantomData, mem::size_of,
};

/// Managed raw metadata, not a joined/Complete record or semantic source.
///
/// Inline control and region CAPACITY are charged here. Original text/maps stay
/// separately charged once to the SAME aggregate ledger. Borrowing does not make
/// their storage free. Allocator-private overhead remains uncertainty, not RSS.
/// Drop does not refund: explicitly release managed_bytes after actual release.
/// No public constructor, adoption or source substitution can bypass validation.
pub struct AdmittedSetupFrames<'s> {
    sequence: &'s OwnedSetupSequence,
    regions: Vec<FramedRegion>,
}
impl<'s> AdmittedSetupFrames<'s> {
    pub fn sequence(&self) -> &'s OwnedSetupSequence {
        self.sequence
    }
    pub fn source(&self) -> SetupTextSource<'s> {
        self.sequence.text_source()
    }
    pub fn regions(&self) -> &[FramedRegion] {
        &self.regions
    }
    pub fn region_capacity(&self) -> usize {
        self.regions.capacity()
    }
    /// Actual metadata backing bytes, excluding source/map storage and allocator overhead.
    pub fn region_heap_bytes(&self) -> Option<usize> {
        self.regions
            .capacity()
            .checked_mul(size_of::<FramedRegion>())
    }
    /// Complete metadata owner only; never refund the separately retained sequence.
    pub fn managed_bytes(&self) -> Option<usize> {
        charge(self.regions.capacity())
    }
    /// Every original physical region once, including empty/repeated/raw-only.
    /// Item controls borrow this owner; byte/map ranges borrow the sequence.
    ///
    /// ```compile_fail
    /// use irig106_tmats::{ManagedBudget, OwnedSetupSequence};
    /// let mut budget = ManagedBudget::default();
    /// let sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    /// let item = {
    ///     let frames = sequence.admit_framed_source(&mut budget).unwrap();
    ///     frames.items().next().unwrap()
    /// };
    /// let _ = item.region();
    /// ```
    pub fn items(&self) -> impl FusedIterator<Item = SetupFramedItem<'_, 's>> {
        self.regions
            .iter()
            .enumerate()
            .map(|(ordinal, _)| SetupFramedItem {
                owner: self,
                ordinal,
            })
    }
}
impl fmt::Debug for AdmittedSetupFrames<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedSetupFrames")
            .field("region_count", &self.regions.len())
            .finish_non_exhaustive()
    }
}
/// Original physical item tied to its immutable metadata owner and source.
/// Spans alone are coordinates, not a transferable source/record identity.
pub struct SetupFramedItem<'f, 's> {
    owner: &'f AdmittedSetupFrames<'s>,
    ordinal: usize,
}
impl<'f, 's> SetupFramedItem<'f, 's> {
    pub fn owner(&self) -> &'f AdmittedSetupFrames<'s> {
        self.owner
    }
    pub fn physical_ordinal(&self) -> usize {
        self.ordinal
    }
    pub fn region(&self) -> FramedRegion {
        self.owner.regions[self.ordinal]
    }
    /// Raw original pieces, never a fabricated contiguous slice or payload copy.
    pub fn raw_text(&self) -> Result<SetupTextRanges<'s>, SetupTextRangeError> {
        self.owner.source().text_range(self.region().raw_span())
    }
    /// Exact assembled raw range mapped through THIS sequence's original map.
    /// Host-supplied unknown labels/evidence remain unknown, not authenticated.
    pub fn map_raw(&self) -> Result<SetupSequenceMappedRanges<'s>, SetupProvenanceRangeError> {
        self.owner.sequence.map_range(self.region().raw_span())
    }
}
impl fmt::Debug for SetupFramedItem<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupFramedItem")
            .field("physical_ordinal", &self.ordinal)
            .field("raw_span", &self.region().raw_span())
            .finish_non_exhaustive()
    }
}
/// All-or-nothing operational refusal; never a field/record malformed verdict.
#[derive(Debug)]
pub enum SetupFramesAdmissionError {
    Scan(SetupFramingError),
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
impl fmt::Display for SetupFramesAdmissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scan(e) => write!(f, "setup framing scan failed: {e}"),
            Self::Allocation(e) => write!(f, "setup framing allocation failed: {e}"),
            Self::BudgetExhausted { phase, .. } => {
                write!(f, "setup framing managed budget exhausted at {phase:?}")
            }
            Self::InconsistentBuild => f.write_str("inconsistent setup framing build"),
        }
    }
}
impl std::error::Error for SetupFramesAdmissionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Scan(e) => Some(e),
            Self::Allocation(e) => Some(e),
            _ => None,
        }
    }
}
impl OwnedSetupSequence {
    /// Retain raw framing metadata with one complete charge before allocation.
    ///
    /// #220 A3 / ADR-0036: count, reserve enclosing inline + region slots, build
    /// fallibly, validate source identity/fresh frames, commit actual capacity,
    /// then publish. No text or map copy, marker omission, join or qualification.
    /// Raw framing remains available even under an unsupported encoding marker.
    /// Refusal preserves source, prior owners and ledger exactly. No automatic
    /// retry/buffering, no Drop refund. Hold the external ledger lock throughout.
    ///
    /// ```compile_fail
    /// use irig106_tmats::{ManagedBudget, OwnedSetupSequence};
    /// let mut budget = ManagedBudget::default();
    /// let frames = {
    ///     let sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    ///     sequence.admit_framed_source(&mut budget).unwrap()
    /// };
    /// let _ = frames.regions();
    /// ```
    /// ```compile_fail
    /// use irig106_tmats::{ManagedBudget, OwnedSetupSequence};
    /// let mut budget = ManagedBudget::default();
    /// let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    /// let frames = sequence.admit_framed_source(&mut budget).unwrap();
    /// let _ = sequence.try_adopt(&mut None, &mut budget);
    /// let _ = frames.regions();
    /// ```
    pub fn admit_framed_source(
        &self,
        budget: &mut ManagedBudget,
    ) -> Result<AdmittedSetupFrames<'_>, SetupFramesAdmissionError> {
        let count = count_frames(
            self.text_source().framed_regions(),
            0,
            (budget.limit(), budget.charged()),
        )?;
        admit_with_builder(self, count, budget, |n| {
            build(self, n, n, self.text_source().framed_regions())
        })
    }
}
struct Built<'s> {
    sequence: &'s OwnedSetupSequence,
    regions: Vec<FramedRegion>,
}
fn count_frames(
    scan: impl Iterator<Item = Result<FramedRegion, SetupFramingError>>,
    mut count: usize,
    before: (usize, usize),
) -> Result<usize, SetupFramesAdmissionError> {
    for region in scan {
        region.map_err(SetupFramesAdmissionError::Scan)?;
        count = count
            .checked_add(1)
            .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
    }
    Ok(count)
}
fn charge_parts(capacity: usize, slot: usize, inline: usize) -> Option<usize> {
    capacity.checked_mul(slot)?.checked_add(inline)
}
fn charge(capacity: usize) -> Option<usize> {
    charge_for::<AdmittedSetupFrames<'_>>(capacity)
}
fn charge_for<Output>(capacity: usize) -> Option<usize> {
    charge_parts(capacity, size_of::<FramedRegion>(), size_of::<Output>())
}
fn refusal(e: BudgetExhausted, phase: AdmissionPhase) -> SetupFramesAdmissionError {
    SetupFramesAdmissionError::BudgetExhausted {
        phase,
        limit: e.limit(),
        charged: e.charged(),
        requested: Some(e.requested()),
        overflowed: e.overflowed(),
    }
}
fn overflow(phase: AdmissionPhase, (limit, charged): (usize, usize)) -> SetupFramesAdmissionError {
    SetupFramesAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
fn build<'s>(
    sequence: &'s OwnedSetupSequence,
    count: usize,
    reserve: usize,
    scan: impl Iterator<Item = Result<FramedRegion, SetupFramingError>>,
) -> Result<Built<'s>, SetupFramesAdmissionError> {
    let mut regions = Vec::new();
    regions
        .try_reserve_exact(reserve)
        .map_err(SetupFramesAdmissionError::Allocation)?;
    for region in scan {
        let region = region.map_err(SetupFramesAdmissionError::Scan)?;
        if regions.len() == count || regions.len() == regions.capacity() {
            return Err(SetupFramesAdmissionError::InconsistentBuild);
        }
        regions.push(region);
    }
    Ok(Built { sequence, regions })
}
fn validate(
    sequence: &OwnedSetupSequence,
    built: &Built<'_>,
) -> Result<(), SetupFramesAdmissionError> {
    if !std::ptr::eq(sequence, built.sequence) {
        return Err(SetupFramesAdmissionError::InconsistentBuild);
    }
    let mut fresh = sequence.text_source().framed_regions();
    for region in &built.regions {
        match fresh.next() {
            Some(Ok(expected)) if expected == *region => {}
            Some(Err(e)) => return Err(SetupFramesAdmissionError::Scan(e)),
            _ => return Err(SetupFramesAdmissionError::InconsistentBuild),
        }
    }
    match fresh.next() {
        Some(Err(e)) => Err(SetupFramesAdmissionError::Scan(e)),
        Some(Ok(_)) => Err(SetupFramesAdmissionError::InconsistentBuild),
        None => Ok(()),
    }
}
// Private source-bearing coordinates, not a record or transferable source proof.
// Output is fixed at preparation so a later finish cannot substitute a larger
// uncharged enclosing type. Fields are never exposed mutably to a caller.
struct PreparedFrames<'s, Output> {
    built: Built<'s>,
    output: PhantomData<fn() -> Output>,
}
fn prepare_with_builder_for<'s, Output>(
    sequence: &'s OwnedSetupSequence,
    count: usize,
    reservation: &BudgetReservation<'_>,
    build: impl FnOnce(usize) -> Result<Built<'s>, SetupFramesAdmissionError>,
) -> Result<PreparedFrames<'s, Output>, SetupFramesAdmissionError> {
    let built = build(count)?;
    if built.regions.len() != count {
        return Err(SetupFramesAdmissionError::InconsistentBuild);
    }
    validate(sequence, &built)?;
    charge_for::<Output>(built.regions.capacity())
        .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    Ok(PreparedFrames {
        built,
        output: PhantomData,
    })
}
impl<'s, Output> PreparedFrames<'s, Output> {
    fn check_peak(
        &self,
        reservation: &BudgetReservation<'_>,
        temporary_actual: usize,
    ) -> Result<(), SetupFramesAdmissionError> {
        let retained = charge_for::<Output>(self.built.regions.capacity())
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
        let peak = retained
            .checked_add(temporary_actual)
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
        reservation
            .check_actual(peak)
            .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))
    }
    // Temporary owners must already be dropped. This operation is private and
    // publishes only after receiving-source validation and a single commit.
    fn commit_into(
        self,
        receiver: &OwnedSetupSequence,
        reservation: BudgetReservation<'_>,
        retired: usize,
        finish: impl FnOnce(AdmittedSetupFrames<'s>) -> Output,
    ) -> Result<Output, SetupFramesAdmissionError> {
        // Full syntax/count/source validation already ran in prepare. The
        // shared source loan and private immutable ready state exclude changes;
        // only the caller's receiving object can differ at this boundary.
        if !std::ptr::eq(receiver, self.built.sequence) {
            return Err(SetupFramesAdmissionError::InconsistentBuild);
        }
        let retained_additions = charge_for::<Output>(self.built.regions.capacity())
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
        reservation
            .commit_replacing(retained_additions, retired)
            .map_err(|e| match e {
                BudgetReplacementError::Budget(e) => refusal(e, AdmissionPhase::ActualCapacity),
                BudgetReplacementError::RetirementExceedsCharge { .. } => {
                    SetupFramesAdmissionError::InconsistentBuild
                }
            })?;
        Ok(finish(AdmittedSetupFrames {
            sequence: self.built.sequence,
            regions: self.built.regions,
        }))
    }
}
fn admit_with_builder<'s>(
    sequence: &'s OwnedSetupSequence,
    count: usize,
    budget: &mut ManagedBudget,
    build: impl FnOnce(usize) -> Result<Built<'s>, SetupFramesAdmissionError>,
) -> Result<AdmittedSetupFrames<'s>, SetupFramesAdmissionError> {
    admit_with_builder_into(sequence, count, budget, build, |frames| frames)
}
// No public output-size flag/factory. Production finish is an infallible move.
fn admit_with_builder_into<'s, Output>(
    sequence: &'s OwnedSetupSequence,
    count: usize,
    budget: &mut ManagedBudget,
    build: impl FnOnce(usize) -> Result<Built<'s>, SetupFramesAdmissionError>,
    finish: impl FnOnce(AdmittedSetupFrames<'s>) -> Output,
) -> Result<Output, SetupFramesAdmissionError> {
    let planned = charge_for::<Output>(count).ok_or_else(|| {
        overflow(
            AdmissionPhase::Preflight,
            (budget.limit(), budget.charged()),
        )
    })?;
    let reservation = budget
        .reserve(planned)
        .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
    let ready = prepare_with_builder_for::<Output>(sequence, count, &reservation, build)?;
    ready.check_peak(&reservation, 0)?;
    ready.commit_into(sequence, reservation, 0, finish)
}

#[cfg(test)]
mod enclosing_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Format1Data, ProvenancedSetupFragment, SetupJoinFields, SetupPacketObservation,
        SetupPacketOrigin, SetupSourcePiece, Span,
    };
    pub(super) fn fixture(raw: &[u8]) -> (OwnedSetupSequence, ManagedBudget) {
        let mut budget = ManagedBudget::new(1 << 20);
        let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
        let mut packet = vec![14, 0, 0, 0];
        packet.extend_from_slice(raw);
        let spans = [packet.as_slice()];
        let text_span = Span::new(4, raw.len(), packet.len()).unwrap();
        let observation = SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: None,
                input: None,
                packet_ordinal: None,
                packet_offset: None,
            },
            fields: SetupJoinFields {
                channel: None,
                data_type: Some(1),
                sequence: None,
                format: None,
                rccver: None,
            },
            raw_csdw: Some([14, 0, 0, 0]),
            text_span: Some(text_span),
        };
        let mut pair = Some(
            ProvenancedSetupFragment::admit(
                &Format1Data::new(&spans).unwrap(),
                observation,
                &[SetupSourcePiece {
                    packet_span: text_span,
                    block: None,
                }],
                &mut budget,
            )
            .unwrap(),
        );
        sequence.try_adopt(&mut pair, &mut budget).unwrap();
        budget.try_add(7).unwrap();
        (sequence, budget)
    }
    fn independent_charge(capacity: usize) -> usize {
        size_of::<AdmittedSetupFrames<'_>>() + capacity * size_of::<FramedRegion>()
    }
    #[test]
    fn preflight_charges_inline_and_slots_independently_before_builder() {
        let (sequence, mut budget) = fixture(b"A:;");
        let before = budget.charged();
        for allowance in [
            size_of::<AdmittedSetupFrames<'_>>(),
            size_of::<FramedRegion>(),
        ] {
            budget.try_set_limit(before + allowance).unwrap();
            let err = admit_with_builder(&sequence, 1, &mut budget, |_| {
                panic!("builder before full charge")
            })
            .err()
            .unwrap();
            assert!(
                matches!(err,SetupFramesAdmissionError::BudgetExhausted {phase:AdmissionPhase::Preflight,charged,requested:Some(n),..} if charged==before && n==independent_charge(1))
            );
            assert_eq!(budget.charged(), before);
        }
    }
    #[test]
    fn count_multiply_and_add_overflow_are_typed_before_build_on_both_widths() {
        let (sequence, mut budget) = fixture(b"A:;");
        let frame = sequence
            .text_source()
            .framed_regions()
            .next()
            .unwrap()
            .unwrap();
        assert!(matches!(
            count_frames(
                std::iter::once(Ok(frame)),
                usize::MAX,
                (budget.limit(), budget.charged())
            ),
            Err(SetupFramesAdmissionError::BudgetExhausted {
                phase: AdmissionPhase::Preflight,
                requested: None,
                overflowed: true,
                ..
            })
        ));
        assert_eq!(charge_parts(usize::MAX, 2, 0), None);
        assert_eq!(charge_parts(1, usize::MAX, 1), None);
        assert_eq!(charge_parts(usize::MAX, 1, 0), Some(usize::MAX));
        let before = budget.charged();
        assert!(matches!(
            admit_with_builder(&sequence, usize::MAX, &mut budget, |_| panic!(
                "overflow built"
            )),
            Err(SetupFramesAdmissionError::BudgetExhausted {
                phase: AdmissionPhase::Preflight,
                requested: None,
                overflowed: true,
                ..
            })
        ));
        assert_eq!(budget.charged(), before);
        println!("setup frame admission pointer_bits={}", usize::BITS);
    }
    #[test]
    fn allocation_late_scan_error_and_count_mismatch_restore_exact_charge() {
        let (sequence, mut budget) = fixture(b"A:;B:;");
        let before = budget.charged();
        let err = admit_with_builder(&sequence, 2, &mut budget, |n| {
            build(
                &sequence,
                n,
                usize::MAX,
                sequence.text_source().framed_regions(),
            )
        })
        .err()
        .unwrap();
        assert!(matches!(err, SetupFramesAdmissionError::Allocation(_)));
        assert!(std::error::Error::source(&err).is_some());
        assert_eq!(budget.charged(), before);
        let frames: Vec<_> = sequence
            .text_source()
            .framed_regions()
            .map(Result::unwrap)
            .collect();
        let late = SetupFramingError::InconsistentSource;
        let err = admit_with_builder(&sequence, 2, &mut budget, |n| {
            build(
                &sequence,
                n,
                n,
                std::iter::once(Ok(frames[0])).chain(std::iter::once(Err(late))),
            )
        })
        .err()
        .unwrap();
        assert!(matches!(err,SetupFramesAdmissionError::Scan(e) if e==late));
        assert_eq!(budget.charged(), before);
        assert!(
            matches!(count_frames(std::iter::once(Ok(frames[0])).chain(std::iter::once(Err(late))),0,(budget.limit(),before)),Err(SetupFramesAdmissionError::Scan(e)) if e==late)
        );
        for (count, actual) in [(2, 1), (1, 2)] {
            let err = admit_with_builder(&sequence, count, &mut budget, |_| {
                build(
                    &sequence,
                    actual,
                    actual,
                    frames.iter().copied().take(actual).map(Ok),
                )
            })
            .err()
            .unwrap();
            assert!(matches!(err, SetupFramesAdmissionError::InconsistentBuild));
            assert_eq!(budget.charged(), before);
        }
    }
    #[test]
    fn build_never_pushes_past_count_or_reserved_capacity() {
        let (sequence, _budget) = fixture(b"A:;B:;");
        let frame = sequence
            .text_source()
            .framed_regions()
            .next()
            .unwrap()
            .unwrap();
        let scan = (0..).map(|i| {
            assert!(i < 3, "pulled past first excess");
            Ok(frame)
        });
        assert!(matches!(
            build(&sequence, 2, 3, scan),
            Err(SetupFramesAdmissionError::InconsistentBuild)
        ));
        assert!(matches!(
            build(&sequence, 2, 0, sequence.text_source().framed_regions()),
            Err(SetupFramesAdmissionError::InconsistentBuild)
        ));
    }
    #[test]
    fn foreign_equal_source_and_empty_source_refuse_at_source_bearing_seam() {
        for raw in [b"A:;B:;".as_slice(), b""] {
            let (sequence, mut budget) = fixture(raw);
            let (foreign, _foreign_budget) = fixture(raw);
            let before = budget.charged();
            let count = sequence.text_source().framed_regions().count();
            let err = admit_with_builder(&sequence, count, &mut budget, |n| {
                build(&foreign, n, n, foreign.text_source().framed_regions())
            })
            .err()
            .unwrap();
            assert!(matches!(err, SetupFramesAdmissionError::InconsistentBuild));
            assert_eq!(budget.charged(), before);
        }
    }
    #[test]
    fn forged_syntax_reordered_or_missing_fresh_frames_never_publish() {
        let (sequence, mut budget) = fixture(b"A:;B:;");
        let before = budget.charged();
        for reordered in [false, true] {
            let err = admit_with_builder(&sequence, 2, &mut budget, |n| {
                let mut built = build(&sequence, n, n, sequence.text_source().framed_regions())?;
                if reordered {
                    built.regions.swap(0, 1);
                } else {
                    let raw = built.regions[0].raw_span();
                    built.regions[0] = FramedRegion::scanned(raw, None, true).unwrap();
                }
                Ok(built)
            })
            .err()
            .unwrap();
            assert!(matches!(err, SetupFramesAdmissionError::InconsistentBuild));
            assert_eq!(budget.charged(), before);
        }
        // Final count is self-consistent, but differs from the fresh actual source.
        let err = admit_with_builder(&sequence, 0, &mut budget, |_| {
            Ok(Built {
                sequence: &sequence,
                regions: Vec::new(),
            })
        })
        .err()
        .unwrap();
        assert!(matches!(err, SetupFramesAdmissionError::InconsistentBuild));
        assert_eq!(budget.charged(), before);
        let (empty, mut empty_budget) = fixture(b"");
        let frame = sequence
            .text_source()
            .framed_regions()
            .next()
            .unwrap()
            .unwrap();
        let before = empty_budget.charged();
        let err = admit_with_builder(&empty, 1, &mut empty_budget, |_| {
            Ok(Built {
                sequence: &empty,
                regions: vec![frame],
            })
        })
        .err()
        .unwrap();
        assert!(matches!(err, SetupFramesAdmissionError::InconsistentBuild));
        assert_eq!(empty_budget.charged(), before);
    }
    #[test]
    fn spare_capacity_refuses_then_reconciles_exactly_once_on_explicit_retry() {
        let (sequence, mut budget) = fixture(b"A:;B:;");
        let before = budget.charged();
        budget
            .try_set_limit(before + independent_charge(2))
            .unwrap();
        let capacity = std::cell::Cell::new(0);
        let err = admit_with_builder(&sequence, 2, &mut budget, |n| {
            let built = build(&sequence, n, 8, sequence.text_source().framed_regions())?;
            capacity.set(built.regions.capacity());
            Ok(built)
        })
        .err()
        .unwrap();
        assert!(capacity.get() >= 8);
        assert!(
            matches!(err,SetupFramesAdmissionError::BudgetExhausted {phase:AdmissionPhase::ActualCapacity,charged,requested:Some(n),..} if charged==before && n==independent_charge(capacity.get()))
        );
        assert_eq!(budget.charged(), before);
        budget.try_set_limit(1 << 20).unwrap();
        let owner = admit_with_builder(&sequence, 2, &mut budget, |n| {
            build(&sequence, n, 8, sequence.text_source().framed_regions())
        })
        .unwrap();
        let actual = independent_charge(owner.region_capacity());
        assert_eq!(owner.managed_bytes(), Some(actual));
        assert_eq!(budget.charged(), before + actual);
        assert_eq!(
            owner.region_heap_bytes(),
            Some(owner.region_capacity() * size_of::<FramedRegion>())
        );
        drop(owner);
        assert_eq!(budget.charged(), before + actual);
        budget.try_release(actual).unwrap();
        assert_eq!(budget.charged(), before);
    }
}
