//! Incoming-only frame stage under the enclosing E3b reservation. No assembler,
//! text owner, receipt/phase policy, public surface or independent ledger commit.
use super::*;
use crate::{
    FramedRegion, SetupFramingError, UnsupportedEncodingMarker,
    paged_slots::{
        PagedSlots, Work,
        batch::{Batch, BatchPlan},
    },
    sequence_framing::kernel::State,
};

// INT-035/037; 106-24R1 Ch9 §9.4.1–2 p.9-2. Updated ONLY while
// the existing continuation consumes incoming bytes. No registry or old source.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct StructuralFacts {
    pub(super) substantive: bool,
    pub(super) last_non_layout: Option<(usize, u8)>,
    pub(super) first_high: Option<usize>,
    pub(super) first_nul_field: Option<usize>,
    pub(super) first_name_omission: Option<Span>,
    pub(super) first_missing_colon: Option<Span>,
    pub(super) first_empty_name: Option<Span>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Cache {
    scan: State,
    prefix: [u8; 4],
    prefix_len: usize,
    frames: usize,
    facts: StructuralFacts,
    region_substantive: bool,
    name_substantive: bool,
    colon_seen: bool,
    region_first_nul: Option<usize>,
    name_omission: Option<Span>,
    omitted_start: Option<usize>,
    omitted_left_printable: bool,
    omission_proved: bool,
    previous: u8,
}
impl Cache {
    fn empty() -> Self {
        Self {
            scan: State::empty(),
            prefix: [0; 4],
            prefix_len: 0,
            frames: 0,
            facts: StructuralFacts::default(),
            region_substantive: false,
            name_substantive: false,
            colon_seen: false,
            region_first_nul: None,
            name_omission: None,
            omitted_start: None,
            omitted_left_printable: false,
            omission_proved: false,
            previous: 0,
        }
    }
    fn feed(&mut self, byte: u8, end: usize) -> Result<Option<FramedRegion>, AdmissionError> {
        if self.prefix_len < 4 {
            self.prefix[self.prefix_len] = byte;
            self.prefix_len += 1;
        }
        // One fixed-size structural transition per incoming byte, alongside
        // the existing frame transition (never an old-source visit).
        crate::work_counter::assessment_byte();
        let offset = self.scan.end();
        let layout = crate::findings::is_layout(&byte);
        if !layout {
            self.facts.last_non_layout = Some((offset, byte));
        }
        if byte == 0 {
            self.region_first_nul.get_or_insert(offset);
        }
        if !self.colon_seen && byte != b':' && byte != b';' {
            // INT-036 / character::Locations: internal SP is printable, NOT
            // an omitted control. Both immediate survivors must be printable;
            // never look through a high byte. Candidate edge layout becomes
            // internal only when a later non-layout name byte actually arrives.
            if crate::projection::omitted(byte) {
                if self.omitted_start.is_none() {
                    self.omitted_start = Some(offset);
                    self.omitted_left_printable =
                        self.name_substantive && (0x20..=0x7e).contains(&self.previous);
                }
            } else if let Some(start) = self.omitted_start.take() {
                if self.name_omission.is_none()
                    && self.omitted_left_printable
                    && (0x20..=0x7e).contains(&byte)
                {
                    self.name_omission = Span::new(start, offset - start, end);
                }
            }
            if !layout && self.name_omission.is_some() {
                self.omission_proved = true;
            }
        }
        self.previous = byte;
        if byte >= 0x80 {
            self.facts.first_high.get_or_insert(offset);
        }
        if byte != b';' && !layout {
            self.facts.substantive = true;
            self.region_substantive = true;
            if !self.colon_seen && byte != b':' {
                self.name_substantive = true;
            }
        }
        if byte == b':' {
            self.colon_seen = true;
        }
        let frame = self
            .scan
            .feed(self.scan.end(), byte, end)
            .map_err(scan_error)?;
        if let Some(f) = frame {
            if f.colon_span().is_some() {
                if self.facts.first_nul_field.is_none() {
                    self.facts.first_nul_field = self.region_first_nul;
                }
                if self.facts.first_name_omission.is_none() && self.omission_proved {
                    self.facts.first_name_omission = self.name_omission;
                }
            }
            self.region_first_nul = None;
            self.name_omission = None;
            self.omitted_start = None;
            self.omission_proved = false;
            self.omitted_left_printable = false;
            self.previous = 0;
            if self.region_substantive {
                if f.colon_span().is_none() {
                    self.facts.first_missing_colon.get_or_insert(f.raw_span());
                } else if !self.name_substantive {
                    self.facts
                        .first_empty_name
                        .get_or_insert(f.code_name_span().unwrap());
                }
            }
            self.region_substantive = false;
            self.name_substantive = false;
            self.colon_seen = false;
            self.frames = self
                .frames
                .checked_add(1)
                .ok_or(AdmissionError::InconsistentBuild)?;
        }
        Ok(frame)
    }
}
fn scan_error(_: SetupFramingError) -> AdmissionError {
    AdmissionError::InconsistentBuild
}
fn page_error(
    error: crate::paged_slots::Error,
    phase: AdmissionPhase,
    before: (usize, usize),
) -> AdmissionError {
    match error {
        crate::paged_slots::Error::Allocation(error) => AdmissionError::Allocation(error),
        crate::paged_slots::Error::Overflow => overflow(phase, before),
        crate::paged_slots::Error::Inconsistent => AdmissionError::InconsistentBuild,
    }
}
// A fresh cursor always begins from the ACTUAL owner's cached suffix. It only
// receives incoming bytes, never an old pair/map/text/frame source.
struct Scan<I> {
    cache: Cache,
    bytes: I,
    end: usize,
}
impl<I: Iterator<Item = u8>> Scan<I> {
    fn next(&mut self) -> Result<Option<FramedRegion>, AdmissionError> {
        for byte in self.bytes.by_ref() {
            if let Some(frame) = self.cache.feed(byte, self.end)? {
                return Ok(Some(frame));
            }
        }
        if self.cache.scan.end() != self.end {
            return Err(AdmissionError::InconsistentBuild);
        }
        Ok(None)
    }
}

/// Immutable cached facts, not a source-free framing certificate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct FrozenFrames {
    cache: Cache,
    generation: usize,
}
impl FrozenFrames {
    pub(super) fn structural(self) -> StructuralFacts {
        self.cache.facts
    }
    pub(super) fn marker(self) -> Option<UnsupportedEncodingMarker> {
        crate::encoding::leading_marker(&self.cache.prefix[..self.cache.prefix_len])
    }
    pub(super) fn extent(self) -> usize {
        self.cache.scan.end()
    }
    pub(super) fn contributions(self) -> usize {
        self.generation
    }
    pub(super) fn terminated(self) -> usize {
        self.cache.frames
    }
    pub(super) fn suffix(self) -> Option<FramedRegion> {
        self.cache
            .scan
            .suffix(self.extent())
            .expect("validated frozen cache")
    }
}
pub(super) struct Frames {
    completed: PagedSlots<FramedRegion>,
    cache: Cache,
    generation: usize,
}
pub(super) struct FramePlan<'s, 'd, 'a, 'p> {
    receiver: &'s mut Frames,
    source: Source<'d, 'a, 'p>,
    observation: SetupPacketObservation,
    before: Cache,
    after: Cache,
    generation: usize,
    pages: BatchPlan,
    planned: usize,
}
pub(super) struct PreparedFrames<'s, 'd, 'a, 'p, 'pair> {
    receiver: &'s mut Frames,
    source: Source<'d, 'a, 'p>,
    observation: SetupPacketObservation,
    pair: &'pair ProvenancedSetupFragment,
    before: Cache,
    after: Cache,
    generation: usize,
    pages: Batch<FramedRegion>,
}
pub(super) struct ReadyFrames<'s> {
    receiver: &'s mut Frames,
    after: Cache,
    generation: usize,
    pages: Batch<FramedRegion>,
}
impl Frames {
    // Unadmitted fixed control. The enclosing owner charges it once, including
    // its empty page-store header; this constructor performs no allocation.
    // The enclosing operation must ALSO prepay FramePlan and ReadyFrames
    // controls (or include them in its full reservation). planned_peak and
    // actual_peak include PreparedFrames, replacing the raw Batch header once.
    // If the enclosing ready already embeds PreparedFrames, remove that header
    // exactly once from BOTH terms, not from retained backing.
    pub(super) fn empty() -> Self {
        Self {
            completed: PagedSlots::new(),
            cache: Cache::empty(),
            generation: 0,
        }
    }
    pub(super) fn extent(&self) -> usize {
        self.cache.scan.end()
    }
    pub(super) fn contributions(&self) -> usize {
        self.generation
    }
    pub(super) fn frame_count(&self) -> usize {
        self.completed.len()
    }
    pub(super) fn frame(&self, index: usize, w: &mut Work) -> Option<&FramedRegion> {
        self.completed.get_counted(index, w)
    }
    pub(super) fn suffix(&self) -> Option<FramedRegion> {
        self.cache
            .scan
            .suffix(self.extent())
            .expect("validated cache")
    }
    pub(super) fn marker(&self) -> Option<UnsupportedEncodingMarker> {
        crate::encoding::leading_marker(&self.cache.prefix[..self.cache.prefix_len])
    }
    pub(super) fn heap_bytes(&self) -> usize {
        self.completed.heap_bytes()
    }
    pub(super) fn frozen_facts(&self) -> Result<FrozenFrames, AdmissionError> {
        crate::work_counter::freeze_steps(3);
        self.cache.scan.suffix(self.extent()).map_err(scan_error)?;
        if self.cache.frames != self.completed.len() {
            return Err(AdmissionError::InconsistentBuild);
        }
        Ok(FrozenFrames {
            cache: self.cache,
            generation: self.generation,
        })
    }
    pub(super) fn scalar_identity(&self) -> crate::paged_slots::ScalarIdentity {
        self.completed.scalar_identity()
    }
    pub(super) fn plan<'s, 'd, 'a, 'p>(
        &'s mut self,
        source: Source<'d, 'a, 'p>,
        observation: SetupPacketObservation,
        before_budget: (usize, usize),
        w: &mut Work,
    ) -> Result<FramePlan<'s, 'd, 'a, 'p>, AdmissionError> {
        let core = self.plan_bytes(
            source.data.text_spans().flatten().copied(),
            source.data.text_len(),
            before_budget,
            w,
        )?;
        Ok(core.with_source(source, observation))
    }
}

pub(super) struct CoreFramePlan<'s> {
    receiver: &'s mut Frames,
    before: Cache,
    after: Cache,
    generation: usize,
    pages: BatchPlan,
    planned: usize,
}
impl Frames {
    pub(super) fn plan_core<'s>(
        &'s mut self,
        packet: CorePacketSource<'_>,
        text_len: usize,
        before_budget: (usize, usize),
        w: &mut Work,
    ) -> Result<CoreFramePlan<'s>, AdmissionError> {
        let bytes = packet
            .data_spans()
            .inspect(|_| crate::work_counter::input(1))
            .flatten()
            .skip(4)
            .copied();
        self.plan_bytes(bytes, text_len, before_budget, w)
    }
    fn plan_bytes(
        &mut self,
        bytes: impl Iterator<Item = u8>,
        text_len: usize,
        before_budget: (usize, usize),
        w: &mut Work,
    ) -> Result<CoreFramePlan<'_>, AdmissionError> {
        if self.cache.frames != self.completed.len() {
            return Err(AdmissionError::InconsistentBuild);
        }
        let generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| overflow(AdmissionPhase::Preflight, before_budget))?;
        let end = self
            .extent()
            .checked_add(text_len)
            .ok_or_else(|| overflow(AdmissionPhase::Preflight, before_budget))?;
        let mut scan = Scan {
            cache: self.cache,
            bytes,
            end,
        };
        while scan.next()?.is_some() {}
        let after = scan.cache;
        let n = after
            .frames
            .checked_sub(self.cache.frames)
            .ok_or(AdmissionError::InconsistentBuild)?;
        let pages = self
            .completed
            .plan_batch(n, w)
            .map_err(|e| page_error(e, AdmissionPhase::Preflight, before_budget))?;
        let planned = pages
            .planned_peak()
            .checked_sub(size_of::<Batch<FramedRegion>>())
            .and_then(|n| n.checked_add(size_of::<PreparedFrames<'_, '_, '_, '_, '_>>()))
            .ok_or_else(|| overflow(AdmissionPhase::Preflight, before_budget))?;
        Ok(CoreFramePlan {
            before: self.cache,
            receiver: self,
            after,
            generation,
            pages,
            planned,
        })
    }
}
impl<'s> CoreFramePlan<'s> {
    pub(super) fn planned_peak(&self) -> usize {
        self.planned
    }
    pub(super) fn with_source<'d, 'a, 'p>(
        self,
        source: Source<'d, 'a, 'p>,
        observation: SetupPacketObservation,
    ) -> FramePlan<'s, 'd, 'a, 'p> {
        FramePlan {
            receiver: self.receiver,
            source,
            observation,
            before: self.before,
            after: self.after,
            generation: self.generation,
            pages: self.pages,
            planned: self.planned,
        }
    }
}
impl<'s, 'd, 'a, 'p> FramePlan<'s, 'd, 'a, 'p> {
    pub(super) fn planned_peak(&self) -> usize {
        self.planned
    }
    pub(super) fn prepare<'pair>(
        self,
        pair: &'pair ProvenancedSetupFragment,
        reservation: &BudgetReservation<'_>,
        w: &mut Work,
    ) -> Result<PreparedFrames<'s, 'd, 'a, 'p, 'pair>, AdmissionError> {
        self.prepare_with(pair, reservation, w, Ok)
    }
    fn prepare_with<'pair>(
        self,
        pair: &'pair ProvenancedSetupFragment,
        reservation: &BudgetReservation<'_>,
        w: &mut Work,
        mut build_frame: impl FnMut(FramedRegion) -> Result<FramedRegion, AdmissionError>,
    ) -> Result<PreparedFrames<'s, 'd, 'a, 'p, 'pair>, AdmissionError> {
        if self.receiver.cache != self.before
            || self.receiver.generation.checked_add(1) != Some(self.generation)
        {
            return Err(AdmissionError::InconsistentBuild);
        }
        validate_pair(
            pair,
            self.source.data.csdw_bytes(),
            self.source.data.text_len(),
        )
        .map_err(AdmissionError::Pair)?;
        validate_source(pair, self.source, self.observation)?;
        let mut copied = Scan {
            cache: self.before,
            bytes: pair.fragment().text_bytes().iter().copied(),
            end: self.after.scan.end(),
        };
        #[cfg(test)]
        super::strict::fault::factory();
        let pages = self
            .receiver
            .completed
            .prepare_generated(self.pages, reservation, w, |_| {
                let actual = copied
                    .next()
                    .map_err(|_| crate::paged_slots::Error::Inconsistent)?;
                let frame = actual.ok_or(crate::paged_slots::Error::Inconsistent)?;
                build_frame(frame).map_err(|_| crate::paged_slots::Error::Inconsistent)
            })
            .map_err(|e| {
                page_error(
                    e,
                    AdmissionPhase::ActualCapacity,
                    reservation.before_state(),
                )
            })?;
        // Source equality was proved; fresh validation below checks all descriptors/cache.
        // Fresh scan of ONLY the privately copied new pair, checking the actual
        // new retained descriptors (full syntax), not a count or span checksum.
        let mut fresh = Scan {
            cache: self.before,
            bytes: pair.fragment().text_bytes().iter().copied(),
            end: self.after.scan.end(),
        };
        let mut index = self.before.frames;
        while let Some(frame) = fresh.next()? {
            if pages.generated(index, w) != Some(&frame) {
                return Err(AdmissionError::InconsistentBuild);
            }
            index = index
                .checked_add(1)
                .ok_or(AdmissionError::InconsistentBuild)?;
        }
        if index != self.after.frames || fresh.cache != self.after {
            return Err(AdmissionError::InconsistentBuild);
        }
        pages
            .validate_receiver(&self.receiver.completed, w)
            .map_err(|_| AdmissionError::InconsistentBuild)?;
        Ok(PreparedFrames {
            receiver: self.receiver,
            source: self.source,
            observation: self.observation,
            pair,
            before: self.before,
            after: self.after,
            generation: self.generation,
            pages,
        })
    }
}
impl<'s> PreparedFrames<'s, '_, '_, '_, '_> {
    pub(super) fn actual_peak(&self) -> Result<usize, AdmissionError> {
        self.pages
            .retained_bytes()
            .checked_add(size_of::<Self>())
            .ok_or(AdmissionError::InconsistentBuild)
    }
    // Call only after the enclosing actual-peak check, with all other temporary
    // backing still live. Ending these loans does not copy or adopt the pair.
    pub(super) fn finish(self, w: &mut Work) -> Result<ReadyFrames<'s>, AdmissionError> {
        if self.receiver.cache != self.before
            || self.receiver.generation.checked_add(1) != Some(self.generation)
        {
            return Err(AdmissionError::InconsistentBuild);
        }
        self.pages
            .validate_receiver(&self.receiver.completed, w)
            .map_err(|_| AdmissionError::InconsistentBuild)?;
        validate_pair(
            self.pair,
            self.source.data.csdw_bytes(),
            self.source.data.text_len(),
        )
        .map_err(AdmissionError::Pair)?;
        validate_source(self.pair, self.source, self.observation)?;
        Ok(ReadyFrames {
            receiver: self.receiver,
            after: self.after,
            generation: self.generation,
            pages: self.pages,
        })
    }
}
impl ReadyFrames<'_> {
    pub(super) fn before(&self) -> &Frames {
        self.receiver
    }
    pub(super) fn after_extent(&self) -> usize {
        self.after.scan.end()
    }
    pub(super) fn retained_bytes(&self) -> usize {
        self.pages.retained_bytes()
    }
    pub(super) fn apply(self, w: &mut Work) {
        self.pages.apply(&mut self.receiver.completed, w);
        self.receiver.cache = self.after;
        self.receiver.generation = self.generation;
    }
}
#[cfg(test)]
mod tests;

#[cfg(test)]
impl Frames {
    pub(super) fn independent_heap(&self) -> usize {
        crate::paged_slots::tests::inventory(&self.completed)
            - size_of::<PagedSlots<FramedRegion>>()
    }
    pub(super) fn canonical_snapshot(&self) -> String {
        format!(
            "{:?} {:?} {}",
            (0..self.completed.len())
                .map(|i| self.completed.get(i).copied())
                .collect::<Vec<_>>(),
            self.cache,
            self.generation
        )
    }
    pub(super) fn snapshot(&self) -> String {
        format!(
            "{:?} {:?} {}",
            self.completed.identity(),
            self.cache,
            self.generation
        )
    }
}
