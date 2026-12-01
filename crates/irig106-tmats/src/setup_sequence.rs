//! Explicit ownership grouping only; no joins, parsing or record qualification.
// Private generic engine; only the concrete CoreSetupCandidate surface is public.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) mod mapped;
use crate::budget::BudgetReplacementError;
use crate::{AdmissionPhase, BudgetExhausted, ManagedBudget, ProvenancedSetupFragment};
use crate::{SetupMappedRange, SetupProvenanceRangeError, Span};
use std::{collections::TryReserveError, fmt, iter::FusedIterator, mem::size_of, slice};

/// Caller-selected order of already admitted setup text/provenance owners.
///
/// ADR-0036 setup copy A / reviewed copy-plan ownership handoff: move owners,
/// never copy body bytes, source-map arrays or coalesce text. This does not
/// establish joining, interpret a fragment boundary, recover an undecidable
/// stream, scan text or prove a complete/usable/governing record. The caller
/// still owes scope, core facts, phase/EOF and record qualification evidence.
///
/// All source pairs AND this container must already be charged to the SAME
/// aggregate ledger. Payload/map heaps remain charged during adoption. Only
/// retired standalone inline/old slot charges are explicitly replaced, reported
/// in a receipt; do not release the adopted source's full charge again.
/// Drop does not refund. Release managed_bytes after actual last-owner release.
/// External shared-ledger locks cover the entire call. Allocator-private overhead
/// stays uncertainty, not RSS. Caller Option/receipt/history control needs its
/// own accounting where retained in-domain. Ledger identity is a host contract.
pub struct OwnedSetupSequence {
    pairs: Vec<ProvenancedSetupFragment>,
    text_len: usize,
}
// Shared old-header move path: no payload/map copy, no allocation after commit.
#[derive(Clone, Copy)]
pub(super) enum SlotStore {
    Adoption,
    MappedPair,
    MappedReceipt,
}
#[cfg(test)]
thread_local! {
    static SLOT_MOVES: std::cell::Cell<[usize; 3]> = const { std::cell::Cell::new([0; 3]) };
}
// Outer None is overflow; inner None means prepaid capacity is sufficient.
fn growth_target(required: usize, actual_capacity: usize) -> Option<Option<usize>> {
    if required <= actual_capacity {
        Some(None)
    } else {
        Some(Some(required.max(actual_capacity.checked_mul(2)?.max(1))))
    }
}
fn move_slots<T>(target: &mut Vec<T>, source: &mut Vec<T>, _store: SlotStore) {
    debug_assert!(target.capacity() - target.len() >= source.len());
    for value in source.drain(..) {
        #[cfg(test)]
        SLOT_MOVES.with(|moves| {
            let mut counts = moves.get();
            counts[_store as usize] += 1;
            moves.set(counts);
        });
        target.push(value);
    }
}
impl OwnedSetupSequence {
    pub fn admit_empty(budget: &mut ManagedBudget) -> Result<Self, SetupSequenceAdoptionError> {
        budget
            .try_add(size_of::<Self>())
            .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
        Ok(Self {
            pairs: Vec::new(),
            text_len: 0,
        })
    }
    /// On refusal, both owners (including source Some), pointers, capacities and
    /// ledger stay unchanged. Success moves source out of its Option exactly once.
    /// There is no automatic buffering/retry; caller retries explicitly after relief.
    /// Growth charges simultaneous OLD and NEW slot backing before retirement.
    /// Checked geometric growth charges all slack and the old/new peak. Across N
    /// successful single-item adoptions from empty, old-header moves total < 2*N.
    /// A doubled peak can refuse near the limit even when len+1 would fit; there
    /// is no exact-growth fallback. This is not a worst-case latency/RSS claim.
    pub fn try_adopt(
        &mut self,
        source: &mut Option<ProvenancedSetupFragment>,
        budget: &mut ManagedBudget,
    ) -> Result<SetupSequenceAdoption, SetupSequenceAdoptionError> {
        self.adopt_with(source, budget, |request| {
            let mut slots = Vec::new();
            if let Some(count) = request {
                slots.try_reserve_exact(count)?;
            }
            Ok(slots)
        })
    }
    pub fn pairs(&self) -> &[ProvenancedSetupFragment] {
        &self.pairs
    }
    pub fn pair_capacity(&self) -> usize {
        self.pairs.capacity()
    }
    pub fn text_len(&self) -> usize {
        self.text_len
    }
    /// Borrow the actual retained text source without copying or qualifying it.
    ///
    /// #220 A1 / ADR-0036 setup copy A: bytes remain in their original owned
    /// buffers. No framing, joining, record eligibility or encoding is inferred.
    /// Source/maps and caller-retained view control remain in the aggregate
    /// budget domain; borrowing allocates nothing and does not refund backing.
    ///
    /// A temporary view control can yield a cursor borrowing the sequence:
    /// ```
    /// use irig106_tmats::{ManagedBudget, OwnedSetupSequence};
    /// let mut budget = ManagedBudget::default();
    /// let sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    /// let mut bytes = sequence.text_source().located_bytes();
    /// assert_eq!(bytes.next(), None);
    /// ```
    /// Bytes cannot outlive the original owner:
    /// ```compile_fail
    /// use irig106_tmats::{ManagedBudget, OwnedSetupSequence};
    /// let mut budget = ManagedBudget::default();
    /// let bytes = {
    ///     let sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    ///     sequence.text_source().located_bytes()
    /// };
    /// let _ = bytes.count();
    /// ```
    /// Adoption cannot mutate the sequence while a cursor is still borrowed:
    /// ```compile_fail
    /// use irig106_tmats::{ManagedBudget, OwnedSetupSequence};
    /// let mut budget = ManagedBudget::default();
    /// let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    /// let mut bytes = sequence.text_source().located_bytes();
    /// let _ = sequence.try_adopt(&mut None, &mut budget);
    /// let _ = bytes.next();
    /// ```
    pub fn text_source(&self) -> SetupTextSource<'_> {
        SetupTextSource { sequence: self }
    }
    pub fn text_spans(&self) -> impl Iterator<Item = &[u8]> {
        self.pairs.iter().map(|p| p.fragment().text_bytes())
    }
    /// Borrow raw text pieces for a checked sequence-relative byte range.
    ///
    /// ADR-0036 setup copy A / reviewed parser-handoff plan: access existing
    /// owned buffers without a second body copy or coalescing. No filtering,
    /// decoding, padding/BOM removal, framing or record authorization occurs.
    /// The sequence is still caller-selected order, not proof of a joined record.
    /// Nonempty pieces retain fragment boundaries; empty requests yield none.
    /// Invalid bounds refuse instead of clamping. No allocation/ledger change;
    /// retained iterator/result control needs separate owner accounting.
    pub fn text_range(&self, requested: Span) -> Result<SetupTextRanges<'_>, SetupTextRangeError> {
        let error = SetupTextRangeError {
            requested,
            text_len: self.text_len,
        };
        Span::new(requested.start(), requested.len(), self.text_len).ok_or(error)?;
        let end = requested
            .start()
            .checked_add(requested.len())
            .ok_or(error)?;
        Ok(SetupTextRanges {
            pairs: self.pairs.iter(),
            base: 0,
            start: requested.start(),
            end,
        })
    }
    /// Map sequence-wide raw text coordinates to original packet pieces.
    /// `assembled` is relative to this caller-ordered sequence; fragment ordinal
    /// is the pair position (including empty pairs), and piece ordinal is local
    /// to that pair. No coordinates, qualification or ordering are inferred.
    /// This is geometry only, NOT evidence that the sequence forms a record.
    /// Empty ranges yield no locations. Invalid bounds refuse, never clamp.
    /// No allocations or ledger changes; retained results need own accounting.
    pub fn map_range(
        &self,
        requested: Span,
    ) -> Result<SetupSequenceMappedRanges<'_>, SetupProvenanceRangeError> {
        let error = SetupProvenanceRangeError {
            requested,
            text_len: self.text_len,
        };
        Span::new(requested.start(), requested.len(), self.text_len).ok_or(error)?;
        let end = requested
            .start()
            .checked_add(requested.len())
            .ok_or(error)?;
        Ok(SetupSequenceMappedRanges {
            sequence: self,
            pair: 0,
            piece: 0,
            base: 0,
            start: requested.start(),
            end,
        })
    }
    pub fn managed_bytes(&self) -> Option<usize> {
        let mut bytes = size_of::<Self>().checked_add(slot_bytes(self.pairs.capacity())?)?;
        for pair in &self.pairs {
            bytes = bytes.checked_add(
                pair.managed_bytes()?
                    .checked_sub(size_of::<ProvenancedSetupFragment>())?,
            )?;
        }
        Some(bytes)
    }
    fn adopt_with(
        &mut self,
        source: &mut Option<ProvenancedSetupFragment>,
        budget: &mut ManagedBudget,
        build: impl FnOnce(Option<usize>) -> Result<Vec<ProvenancedSetupFragment>, TryReserveError>,
    ) -> Result<SetupSequenceAdoption, SetupSequenceAdoptionError> {
        let incoming_len = source
            .as_ref()
            .ok_or(SetupSequenceAdoptionError::MissingSource)?
            .fragment()
            .text_bytes()
            .len();
        let before = (budget.limit(), budget.charged());
        let text_len = self
            .text_len
            .checked_add(incoming_len)
            .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
        let count = self
            .pairs
            .len()
            .checked_add(1)
            .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
        let target = growth_target(count, self.pairs.capacity())
            .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
        let grow = target.is_some();
        let planned = slot_bytes(target.unwrap_or(0))
            .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
        let old_slots = if grow {
            slot_bytes(self.pairs.capacity())
        } else {
            Some(0)
        }
        .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
        let source_inline = size_of::<ProvenancedSetupFragment>();
        let retired = old_slots
            .checked_add(source_inline)
            .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
        let reservation = budget
            .reserve(planned)
            .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
        let mut slots = build(target).map_err(SetupSequenceAdoptionError::Allocation)?;
        if !slots.is_empty()
            || (grow && slots.capacity() < target.unwrap())
            || (!grow && slots.capacity() != 0)
        {
            return Err(SetupSequenceAdoptionError::InconsistentBuild);
        }
        let retained_additions = slot_bytes(slots.capacity())
            .ok_or_else(|| overflow(before, AdmissionPhase::ActualCapacity))?;
        reservation
            .commit_replacing(retained_additions, retired)
            .map_err(|e| match e {
                BudgetReplacementError::Budget(error) => {
                    refusal(error, AdmissionPhase::ActualCapacity)
                }
                BudgetReplacementError::RetirementExceedsCharge { charged, requested } => {
                    SetupSequenceAdoptionError::RetirementExceedsCharge { charged, requested }
                }
            })?;
        // Exclusive &mut source and fixed constructors guarantee Some still exists.
        // All capacities/counts are proved; no fallible operation follows commit.
        let owned = source
            .take()
            .expect("source remains present under exclusive borrow");
        if grow {
            move_slots(&mut slots, &mut self.pairs, SlotStore::Adoption);
            slots.push(owned);
            self.pairs = slots;
        } else {
            self.pairs.push(owned);
        }
        self.text_len = text_len;
        Ok(SetupSequenceAdoption {
            charged_before: before.1,
            charged_after: budget.charged(),
            peak_additional: retained_additions,
            retired_source_inline: source_inline,
            retired_slots: old_slots,
        })
    }
}
/// Raw borrowed source identity, not proof of a joined or eligible record.
/// No public constructor can substitute a source or supplied text length.
#[derive(Clone, Copy)]
pub struct SetupTextSource<'a> {
    sequence: &'a OwnedSetupSequence,
}
impl<'a> SetupTextSource<'a> {
    /// Scan raw INT-035 regions in assembled coordinates, across buffer seams.
    /// No encoding guard, semantic field, join or record classification occurs.
    /// The cursor borrows the original sequence, not this temporary control.
    ///
    /// ```compile_fail
    /// use irig106_tmats::{ManagedBudget, OwnedSetupSequence};
    /// let mut budget = ManagedBudget::default();
    /// let frames = {
    ///     let source = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    ///     source.text_source().framed_regions()
    /// };
    /// let _ = frames.count();
    /// ```
    /// ```compile_fail
    /// use irig106_tmats::{ManagedBudget, OwnedSetupSequence};
    /// let mut budget = ManagedBudget::default();
    /// let mut source = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    /// let mut frames = source.text_source().framed_regions();
    /// let _ = source.try_adopt(&mut None, &mut budget);
    /// let _ = frames.next();
    /// ```
    pub fn framed_regions(&self) -> crate::SetupFramedRegions<'a> {
        crate::SetupFramedRegions::new(*self)
    }
    /// INT-037 marker inspection at original assembled offset zero, before any
    /// omission. Copies at most four prefix bytes to fixed stack storage only.
    /// A recognized marker does not prevent raw framing, nor decode the text.
    pub fn check_leading_encoding_marker(&self) -> Result<(), crate::UnsupportedEncodingMarker> {
        let mut prefix = [0; 4];
        let mut len = 0;
        for ((_, byte), slot) in self.located_bytes().take(4).zip(prefix.iter_mut()) {
            *slot = *byte;
            len += 1;
        }
        match crate::encoding::leading_marker(&prefix[..len]) {
            Some(marker) => Err(marker),
            None => Ok(()),
        }
    }
    /// Actual source owner, retained even for empty text.
    pub fn sequence(&self) -> &'a OwnedSetupSequence {
        self.sequence
    }
    pub fn text_len(&self) -> usize {
        self.sequence.text_len()
    }
    /// Original nonempty slices for a checked assembled range; never clamped.
    /// Work is linear in retained pairs. No allocation or ledger change.
    pub fn text_range(&self, requested: Span) -> Result<SetupTextRanges<'a>, SetupTextRangeError> {
        self.sequence.text_range(requested)
    }
    /// Assembled offsets and original byte references, without transformation.
    /// One forward traversal: O(pairs + bytes), fixed state, no allocation.
    /// Empty buffers contribute no bytes; their provenance ordinals remain in
    /// the unchanged sequence's maps. This cursor never restarts range lookup.
    pub fn located_bytes(&self) -> SetupTextBytes<'a> {
        SetupTextBytes {
            pairs: self.sequence.pairs.iter(),
            current: [].iter(),
            offset: 0,
        }
    }
}
impl fmt::Debug for SetupTextSource<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupTextSource")
            .field("text_len", &self.text_len())
            .finish_non_exhaustive()
    }
}
/// Forward raw cursor borrowing the sequence's original buffers.
/// Debug reports only the next assembled offset; no payload or traversal.
pub struct SetupTextBytes<'a> {
    pairs: slice::Iter<'a, ProvenancedSetupFragment>,
    current: slice::Iter<'a, u8>,
    offset: usize,
}
impl<'a> Iterator for SetupTextBytes<'a> {
    type Item = (usize, &'a u8);
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(byte) = self.current.next() {
                let offset = self.offset;
                // Adoption checked the total text length. Each yielded byte
                // advances at most to that representable length, never beyond.
                self.offset = offset
                    .checked_add(1)
                    .expect("admitted text length fits usize");
                return Some((offset, byte));
            }
            self.current = self.pairs.next()?.fragment().text_bytes().iter();
        }
    }
}
impl FusedIterator for SetupTextBytes<'_> {}
impl fmt::Debug for SetupTextBytes<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupTextBytes")
            .field("offset", &self.offset)
            .finish_non_exhaustive()
    }
}
/// A descriptor invalid for THIS sequence, regardless of its original bounds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupTextRangeError {
    pub requested: Span,
    pub text_len: usize,
}
/// Borrowed nonempty raw subslices in caller sequence order.
/// Traversal is linear in retained pairs; no throughput or output-policy claim.
pub struct SetupTextRanges<'a> {
    pairs: slice::Iter<'a, ProvenancedSetupFragment>,
    base: usize,
    start: usize,
    end: usize,
}
impl<'a> Iterator for SetupTextRanges<'a> {
    type Item = &'a [u8];
    fn next(&mut self) -> Option<Self::Item> {
        if self.start == self.end {
            return None;
        }
        for pair in self.pairs.by_ref() {
            let bytes = pair.fragment().text_bytes();
            let base = self.base;
            // Admission proved that the aggregate length fits usize.
            self.base = base.checked_add(bytes.len())?;
            let start = self.start.max(base);
            let end = self.end.min(self.base);
            if start >= end {
                continue;
            }
            return bytes.get(start.checked_sub(base)?..end.checked_sub(base)?);
        }
        None
    }
}
impl FusedIterator for SetupTextRanges<'_> {}
impl fmt::Debug for SetupTextRanges<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupTextRanges").finish_non_exhaustive()
    }
}
/// Borrowed intersections in caller sequence order; no core/source owners.
/// Traversal is linear in the retained source pieces, with no throughput claim.
/// Missing source identity fields remain exactly as supplied by the host.
pub struct SetupSequenceMappedRanges<'a> {
    sequence: &'a OwnedSetupSequence,
    pair: usize,
    piece: usize,
    base: usize,
    start: usize,
    end: usize,
}
impl<'a> Iterator for SetupSequenceMappedRanges<'a> {
    type Item = SetupMappedRange<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.start == self.end {
            return None;
        }
        while let Some(pair) = self.sequence.pairs.get(self.pair) {
            let map = pair.provenance();
            while let Some(piece) = map.pieces().get(self.piece) {
                self.piece = self.piece.checked_add(1)?;
                // Admitted pair geometry and checked sequence length prove these
                // additions fit. Keep checked arithmetic as defensive bounds.
                let text = piece.text_span();
                let piece_start = self.base.checked_add(text.start())?;
                let piece_end = piece_start.checked_add(text.len())?;
                let start = self.start.max(piece_start);
                let end = self.end.min(piece_end);
                if start >= end {
                    continue;
                }
                let len = end.checked_sub(start)?;
                let source = piece.source();
                let packet_start = source
                    .packet_span
                    .start()
                    .checked_add(start.checked_sub(piece_start)?)?;
                let packet_end = source
                    .packet_span
                    .start()
                    .checked_add(source.packet_span.len())?;
                let fragment = map.fragments().get(piece.fragment_ordinal())?;
                return Some(SetupMappedRange {
                    observation: fragment.observation_ref(),
                    assembled: Span::new(start, len, self.sequence.text_len)?,
                    packet_span: Span::new(packet_start, len, packet_end)?,
                    fragment_ordinal: self.pair,
                    piece_ordinal: piece.piece_ordinal(),
                    block: source.block,
                });
            }
            self.base = self.base.checked_add(pair.fragment().text_bytes().len())?;
            self.pair = self.pair.checked_add(1)?;
            self.piece = 0;
        }
        None
    }
}
impl FusedIterator for SetupSequenceMappedRanges<'_> {}
impl fmt::Debug for SetupSequenceMappedRanges<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupSequenceMappedRanges")
            .finish_non_exhaustive()
    }
}
impl fmt::Debug for OwnedSetupSequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnedSetupSequence")
            .field("pair_count", &self.pairs.len())
            .field("text_len", &self.text_len)
            .field("managed_bytes", &self.managed_bytes())
            .finish_non_exhaustive()
    }
}
/// Explicit ownership/accounting receipt, not a payload-free or RSS claim.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupSequenceAdoption {
    charged_before: usize,
    charged_after: usize,
    peak_additional: usize,
    retired_source_inline: usize,
    retired_slots: usize,
}
impl SetupSequenceAdoption {
    pub fn charged_before(self) -> usize {
        self.charged_before
    }
    pub fn charged_after(self) -> usize {
        self.charged_after
    }
    pub fn peak_additional_bytes(self) -> usize {
        self.peak_additional
    }
    pub fn retired_source_inline_bytes(self) -> usize {
        self.retired_source_inline
    }
    pub fn retired_slot_bytes(self) -> usize {
        self.retired_slots
    }
}
#[derive(Debug)]
pub enum SetupSequenceAdoptionError {
    MissingSource,
    Allocation(TryReserveError),
    BudgetExhausted {
        phase: AdmissionPhase,
        limit: usize,
        charged: usize,
        requested: Option<usize>,
        overflowed: bool,
    },
    RetirementExceedsCharge {
        charged: usize,
        requested: usize,
    },
    InconsistentBuild,
}
fn slot_bytes(count: usize) -> Option<usize> {
    count.checked_mul(size_of::<ProvenancedSetupFragment>())
}
fn refusal(e: BudgetExhausted, phase: AdmissionPhase) -> SetupSequenceAdoptionError {
    SetupSequenceAdoptionError::BudgetExhausted {
        phase,
        limit: e.limit(),
        charged: e.charged(),
        requested: Some(e.requested()),
        overflowed: e.overflowed(),
    }
}
fn overflow((limit, charged): (usize, usize), phase: AdmissionPhase) -> SetupSequenceAdoptionError {
    SetupSequenceAdoptionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Format1Data, SetupJoinFields, SetupPacketObservation, SetupPacketOrigin, SetupSourcePiece,
        Span,
    };
    fn source(budget: &mut ManagedBudget) -> ProvenancedSetupFragment {
        let spans: &[&[u8]] = &[b"\x0e\0\0\0X:a;"];
        let observation = SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: None,
                input: Some(0),
                packet_ordinal: Some(7),
                packet_offset: None,
            },
            fields: SetupJoinFields {
                channel: None,
                data_type: Some(1),
                sequence: None,
                format: None,
                rccver: None,
            },
            raw_csdw: Some([0x0e, 0, 0, 0]),
            text_span: Span::new(40, 4, 80),
        };
        let pieces = [SetupSourcePiece {
            packet_span: observation.text_span.unwrap(),
            block: None,
        }];
        ProvenancedSetupFragment::admit(
            &Format1Data::new(spans).unwrap(),
            observation,
            &pieces,
            budget,
        )
        .unwrap()
    }
    #[test]
    fn checked_geometric_targets_use_actual_spare_and_refuse_overflow() {
        assert_eq!(growth_target(0, 0), Some(None));
        assert_eq!(growth_target(1, 0), Some(Some(1)));
        assert_eq!(growth_target(4, 3), Some(Some(6)));
        assert_eq!(growth_target(8, 3), Some(Some(8)));
        assert_eq!(growth_target(3, 3), Some(None));
        assert_eq!(growth_target(usize::MAX, usize::MAX), Some(None));
        assert_eq!(growth_target(usize::MAX, usize::MAX / 2 + 1), None);
    }
    #[test]
    fn doubled_adoption_peak_refuses_without_exact_fallback_then_retries() {
        let mut b = ManagedBudget::new(1 << 20);
        let mut c = OwnedSetupSequence::admit_empty(&mut b).unwrap();
        // Seed actual spare capacity, fill it and retain each original pointer.
        let mut incoming = Some(source(&mut b));
        c.adopt_with(&mut incoming, &mut b, |_| {
            let mut slots = Vec::new();
            slots.try_reserve_exact(3)?;
            Ok(slots)
        })
        .unwrap();
        while c.pairs.len() < c.pairs.capacity() {
            let mut incoming = Some(source(&mut b));
            c.try_adopt(&mut incoming, &mut b).unwrap();
        }
        let old = (c.pairs.as_ptr(), c.pairs.capacity(), c.text_len());
        let mut incoming = Some(source(&mut b));
        let text = incoming.as_ref().unwrap().fragment().text_bytes().as_ptr();
        let before = b.charged();
        let required = c.pairs.len() + 1;
        b.try_set_limit(before + slot_bytes(required).unwrap())
            .unwrap();
        assert!(matches!(
            c.adopt_with(&mut incoming, &mut b, |_| panic!(
                "exact fallback or pre-reserve allocation"
            )),
            Err(SetupSequenceAdoptionError::BudgetExhausted {
                phase: AdmissionPhase::Preflight,
                ..
            })
        ));
        assert_eq!(b.charged(), before);
        assert_eq!((c.pairs.as_ptr(), c.pairs.capacity(), c.text_len()), old);
        assert_eq!(
            incoming.as_ref().unwrap().fragment().text_bytes().as_ptr(),
            text
        );
        b.try_set_limit(1 << 20).unwrap();
        c.try_adopt(&mut incoming, &mut b).unwrap();
        assert!(c.pair_capacity() >= 2 * old.1);
        assert_eq!(c.managed_bytes(), Some(b.charged()));
    }
    #[test]
    fn many_adoptions_have_total_linear_actual_header_moves() {
        let mut budget = ManagedBudget::new(1 << 26);
        let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
        SLOT_MOVES.with(|m| m.set([0; 3]));
        for n in 1..=4096 {
            let mut incoming = Some(source(&mut budget));
            sequence.try_adopt(&mut incoming, &mut budget).unwrap();
            let moved = SLOT_MOVES.with(|m| m.get()[SlotStore::Adoption as usize]);
            assert!(moved < 2 * n, "{moved} old headers moved by append {n}");
        }
        assert_eq!(sequence.managed_bytes(), Some(budget.charged()));
    }
    #[test]
    fn preflight_overflow_allocation_and_short_private_buffer_preserve_source() {
        let mut budget = ManagedBudget::new(16384);
        budget.try_add(7).unwrap();
        let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
        let mut incoming = Some(source(&mut budget));
        let before = budget.charged();
        let pointer = incoming.as_ref().unwrap().fragment().text_bytes().as_ptr();
        budget.try_set_limit(before).unwrap();
        assert!(matches!(
            sequence.adopt_with(&mut incoming, &mut budget, |_| panic!(
                "allocation before slot credit"
            )),
            Err(SetupSequenceAdoptionError::BudgetExhausted {
                phase: AdmissionPhase::Preflight,
                ..
            })
        ));
        assert_eq!(budget.charged(), before);
        budget.try_set_limit(16384).unwrap();
        sequence.text_len = usize::MAX; // integer-only counter seam, no huge payload
        assert!(matches!(
            sequence.adopt_with(&mut incoming, &mut budget, |_| panic!(
                "overflow reached allocation"
            )),
            Err(SetupSequenceAdoptionError::BudgetExhausted {
                requested: None,
                overflowed: true,
                ..
            })
        ));
        assert_eq!(sequence.text_len, usize::MAX);
        sequence.text_len = 0;
        assert_eq!(
            slot_bytes(usize::MAX / size_of::<ProvenancedSetupFragment>() + 1),
            None
        );
        assert!(matches!(
            sequence.adopt_with(&mut incoming, &mut budget, |_| {
                let mut slots = Vec::new();
                slots.try_reserve_exact(usize::MAX)?;
                Ok(slots)
            }),
            Err(SetupSequenceAdoptionError::Allocation(_))
        ));
        assert!(matches!(
            sequence.adopt_with(&mut incoming, &mut budget, |_| Ok(Vec::new())),
            Err(SetupSequenceAdoptionError::InconsistentBuild)
        ));
        assert!(matches!(
            sequence.adopt_with(&mut incoming, &mut budget, |_| {
                let mut other = ManagedBudget::new(16384);
                let mut slots = Vec::new();
                slots.try_reserve_exact(1)?;
                slots.push(source(&mut other));
                Ok(slots)
            }),
            Err(SetupSequenceAdoptionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), before);
        assert_eq!(
            incoming.as_ref().unwrap().fragment().text_bytes().as_ptr(),
            pointer
        );
        assert_eq!(incoming.as_ref().unwrap().fragment().text_bytes(), b"X:a;");
        assert!(sequence.pairs.is_empty());
        assert_eq!(sequence.pairs.capacity(), 0);
        assert_eq!(sequence.text_len, 0);
        println!(
            "pointer_bits={} pair_slot_bytes={}",
            usize::BITS,
            size_of::<ProvenancedSetupFragment>()
        );
    }
    #[test]
    fn actual_peak_spare_capacity_and_header_retirement_reconcile_then_reuse_slots() {
        let mut budget = ManagedBudget::new(16384);
        budget.try_add(7).unwrap();
        let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
        let mut incoming = Some(source(&mut budget));
        let before = budget.charged();
        let width = size_of::<ProvenancedSetupFragment>();
        let pointer = incoming.as_ref().unwrap().fragment().text_bytes().as_ptr();
        let build = |_| {
            let mut slots = Vec::new();
            slots.try_reserve_exact(3)?;
            Ok(slots)
        };
        budget.try_set_limit(before + width).unwrap();
        assert!(
            matches!(sequence.adopt_with(&mut incoming, &mut budget, build), Err(SetupSequenceAdoptionError::BudgetExhausted { phase: AdmissionPhase::ActualCapacity, charged, requested: Some(n), .. }) if charged == before && n == 3 * width)
        );
        assert_eq!(budget.charged(), before);
        assert_eq!(
            incoming.as_ref().unwrap().fragment().text_bytes().as_ptr(),
            pointer
        );
        assert!(sequence.pairs.is_empty());
        budget.try_set_limit(before + 3 * width).unwrap();
        let receipt = sequence
            .adopt_with(&mut incoming, &mut budget, build)
            .unwrap();
        assert_eq!(sequence.pair_capacity(), 3);
        assert_eq!(receipt.charged_after(), before + 2 * width);
        assert_eq!(budget.charged(), 7 + sequence.managed_bytes().unwrap());
        budget.try_set_limit(16384).unwrap();
        incoming = Some(source(&mut budget));
        let before = budget.charged();
        budget.try_set_limit(before).unwrap();
        let receipt = sequence.try_adopt(&mut incoming, &mut budget).unwrap();
        assert_eq!(receipt.peak_additional_bytes(), 0);
        assert_eq!(receipt.retired_slot_bytes(), 0);
        assert_eq!(budget.charged(), before - width);
        assert_eq!(budget.charged(), 7 + sequence.managed_bytes().unwrap());
        assert_eq!(sequence.pair_capacity(), 3);
        assert_eq!(sequence.pairs.len(), 2);
        assert_eq!(sequence.text_len, 8);
        assert!(incoming.is_none());
        budget.try_set_limit(16384).unwrap();
        incoming = Some(source(&mut budget));
        let before = budget.charged();
        let slots_pointer = sequence.pairs.as_ptr();
        assert!(matches!(
            sequence.adopt_with(&mut incoming, &mut budget, |request| {
                assert_eq!(request, None);
                let mut unexpected = Vec::new();
                unexpected.try_reserve_exact(1)?;
                Ok(unexpected)
            }),
            Err(SetupSequenceAdoptionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), before);
        assert_eq!(sequence.pairs.as_ptr(), slots_pointer);
        assert_eq!(sequence.pairs.len(), 2);
        assert_eq!(sequence.text_len, 8);
        assert!(incoming.is_some());
    }
    #[test]
    fn wrong_retirement_bookkeeping_refuses_without_consuming_an_owner() {
        let mut budget = ManagedBudget::new(16384);
        let mut other = ManagedBudget::new(16384);
        let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
        let mut incoming = Some(source(&mut other)); // invalid SAME-ledger contract, must not panic
        let before = budget.charged();
        assert!(
            matches!(sequence.try_adopt(&mut incoming, &mut budget), Err(SetupSequenceAdoptionError::RetirementExceedsCharge { charged, .. }) if charged == before)
        );
        assert_eq!(budget.charged(), before);
        assert!(incoming.is_some());
        assert!(sequence.pairs.is_empty());
        assert_eq!(sequence.pair_capacity(), 0);
    }
}
