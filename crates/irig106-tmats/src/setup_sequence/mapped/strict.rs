//! Private strict storage adapter; joins, copy/maps, capture, witnesses and
//! receipts use the same closed E3b kernels as the flat adapter.
pub(super) mod revision;
use super::*;
use super::{
    framed::{CoreFramePlan, Frames, ReadyFrames},
    inputs::{InputCounts, TemporaryInputs},
    phase::recipient::ProducerPayload as P,
};
use crate::paged_slots::{PagedSlots, Plan as PagePlan, Prepared as PageReady, Work};
use producer_port::Read;
pub(super) struct Candidate {
    frozen: Option<revision::Descriptor>,
    state: JoinState,
    pending: <P as Mode>::Summary,
    pairs: PagedSlots<ProvenancedSetupFragment>,
    receipts: PagedSlots<Entry<P>>,
    witnesses: [Option<TransitionWitness<P>>; 3],
    frames: Frames,
}
struct Access<'s> {
    frozen: &'s mut Option<revision::Descriptor>,
    id: *const (),
    state: &'s mut JoinState,
    pending: &'s mut <P as Mode>::Summary,
    pairs: &'s mut PagedSlots<ProvenancedSetupFragment>,
    receipts: &'s mut PagedSlots<Entry<P>>,
}
pub(super) struct Plan<'s, 'p> {
    access: Access<'s>,
    frames: CoreFramePlan<'s>,
    packet: CorePacketSource<'p>,
    obs: SetupPacketObservation,
    preview: JoinPreview,
    counts: InputCounts,
    pair_plan: PagePlan,
    receipt_plan: PagePlan,
    receipt: Receipt,
    planned: usize,
}
pub(super) struct Ready<'s, 'p> {
    access: Access<'s>,
    frames: ReadyFrames<'s>,
    pair_pages: PageReady<ProvenancedSetupFragment>,
    receipt_pages: PageReady<Entry<P>>,
    packet: CorePacketSource<'p>,
    pending: <P as Mode>::Pending<'p>,
    pair: ProvenancedSetupFragment,
    receipt: Receipt,
    before: JoinState,
    after: JoinState,
    retained: usize,
}
pub(super) struct View<'a> {
    id: *const (),
    state: &'a JoinState,
    pairs: &'a PagedSlots<ProvenancedSetupFragment>,
    receipts: &'a PagedSlots<Entry<P>>,
    extent: usize,
}
fn get<T>(store: &PagedSlots<T>, i: usize) -> Option<&T> {
    let mut w = Work::default();
    let out = store.get_counted(i, &mut w);
    track(&w);
    out
}
fn get_mut<T>(store: &mut PagedSlots<T>, i: usize) -> Option<&mut T> {
    let mut w = Work::default();
    let out = store.get_mut_counted(i, &mut w);
    track(&w);
    out
}
pub(super) fn track(w: &Work) {
    #[cfg(test)]
    crate::work_counter::pages(w.steps);
    #[cfg(not(test))]
    let _ = w;
}
fn page(
    e: crate::paged_slots::Error,
    phase: AdmissionPhase,
    before: (usize, usize),
) -> AdmissionError {
    match e {
        crate::paged_slots::Error::Allocation(e) => AdmissionError::Allocation(e),
        crate::paged_slots::Error::Overflow => overflow(phase, before),
        _ => AdmissionError::InconsistentBuild,
    }
}
impl Candidate {
    // Scalar/source-only preflight, before any incoming OWNER factory. These
    // empty page descriptors own no allocation; after credit the real receiver
    // recomputes the same plan and must match this peak exactly.
    pub(super) fn new_peak(
        packet: CorePacketSource<'_>,
        obs: SetupPacketObservation,
        before: (usize, usize),
        w: &mut Work,
    ) -> Result<usize, AdmissionError> {
        P::preflight(Some(packet), obs, true)?;
        let counts = InputCounts::count(packet, obs, before)?;
        let pairs = PagedSlots::<ProvenancedSetupFragment>::new();
        let receipts = PagedSlots::<Entry<P>>::new();
        let mut frames = Frames::empty();
        let pp = pairs
            .plan_append(w)
            .map_err(|e| page(e, AdmissionPhase::Preflight, before))?;
        let rp = receipts
            .plan_append(w)
            .map_err(|e| page(e, AdmissionPhase::Preflight, before))?;
        let pb = pairs
            .planned_backing(pp, w)
            .map_err(|e| page(e, AdmissionPhase::Preflight, before))?;
        let rb = receipts
            .planned_backing(rp, w)
            .map_err(|e| page(e, AdmissionPhase::Preflight, before))?;
        let fp = frames.plan_core(packet, counts.text_len(), before, w)?;
        counts
            .heap()
            .and_then(|n| {
                n.checked_add(counts.temporary()?)?
                    .checked_add(pb)?
                    .checked_add(rb)?
                    .checked_add(fp.planned_peak())
            })
            .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))
    }

    pub(super) fn empty(channel: u16) -> Self {
        Self {
            frozen: None,
            state: JoinState::new(channel),
            pending: P::empty_summary(),
            pairs: PagedSlots::new(),
            receipts: PagedSlots::new(),
            witnesses: std::array::from_fn(|_| None),
            frames: Frames::empty(),
        }
    }
    pub(super) fn entry_mut(&mut self, i: usize) -> Option<&mut Entry<P>> {
        get_mut(&mut self.receipts, i)
    }
    pub(super) fn frames(&self) -> &Frames {
        &self.frames
    }
    pub(super) fn join_witnesses(&self) -> impl Iterator<Item = &TransitionWitness<P>> {
        self.witnesses.iter().flatten()
    }
    pub(super) fn pair(&self, i: usize) -> Option<&ProvenancedSetupFragment> {
        get(&self.pairs, i)
    }
    pub(super) fn managed_bytes(&self) -> Option<usize> {
        let mut n = size_of::<Self>()
            .checked_add(self.pairs.heap_bytes())?
            .checked_add(self.receipts.heap_bytes())?
            .checked_add(self.frames.heap_bytes())?;
        // Reporting only. NEVER called from dispatch/planning/admission.
        for i in 0..self.pairs.len() {
            n = n.checked_add(self.pair(i)?.heap_bytes()?)?
        }
        Some(n)
    }
    pub(super) fn no_text(&self, preview: JoinPreview) -> Result<NoTextPlan, AdmissionError> {
        kernel::no_text(self.state, &self.witnesses, preview)
    }
    pub(super) fn validate_no_text(&self, p: NoTextPlan) -> Result<(), AdmissionError> {
        if self.state != p.before || self.no_text(p.preview)?.witness != p.witness {
            Err(AdmissionError::InconsistentBuild)
        } else {
            Ok(())
        }
    }
    pub(super) fn apply_no_text(
        &mut self,
        p: NoTextPlan,
        payload: Option<P>,
        scope: Option<SetupJoinScope>,
    ) -> SetupStreamEvent {
        kernel::witness(
            &mut self.witnesses,
            p,
            payload,
            scope,
            self.frames.extent(),
            self.pairs.len(),
        );
        self.state = p.preview.state();
        p.preview.event()
    }
    pub(super) fn plan_core<'s, 'p>(
        &'s mut self,
        packet: CorePacketSource<'p>,
        obs: SetupPacketObservation,
        scope: SetupJoinScope,
        before: (usize, usize),
        w: &mut Work,
    ) -> Result<Plan<'s, 'p>, AdmissionError> {
        if self.frozen.is_some() {
            return Err(AdmissionError::InconsistentBuild);
        }
        P::preflight(Some(packet), obs, true)?;
        let preview = self.state.preview_fragment(obs, scope);
        if !preview.appends_text() {
            return Err(AdmissionError::InconsistentBuild);
        }
        if self.pairs.len() != self.receipts.len()
            || self.frames.contributions() != self.pairs.len()
        {
            return Err(AdmissionError::InconsistentBuild);
        }
        let counts = InputCounts::count(packet, obs, before)?;
        let after = self
            .frames
            .extent()
            .checked_add(counts.text_len())
            .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
        let receipt = Receipt {
            event: preview.event(),
            scope: Some(scope),
            before: self.frames.extent(),
            after,
            pair_ordinal: Some(self.pairs.len()),
        };
        let pair_plan = self
            .pairs
            .plan_append(w)
            .map_err(|e| page(e, AdmissionPhase::Preflight, before))?;
        let receipt_plan = self
            .receipts
            .plan_append(w)
            .map_err(|e| page(e, AdmissionPhase::Preflight, before))?;
        let pb = self
            .pairs
            .planned_backing(pair_plan, w)
            .map_err(|e| page(e, AdmissionPhase::Preflight, before))?;
        let rb = self
            .receipts
            .planned_backing(receipt_plan, w)
            .map_err(|e| page(e, AdmissionPhase::Preflight, before))?;
        let id = std::ptr::from_ref(&*self).cast();
        let frames = self
            .frames
            .plan_core(packet, counts.text_len(), before, w)?;
        let planned = counts
            .heap()
            .and_then(|n| n.checked_add(counts.temporary()?))
            .and_then(|n| {
                n.checked_add(pb)?
                    .checked_add(rb)?
                    .checked_add(frames.planned_peak())
            })
            .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
        Ok(Plan {
            access: Access {
                frozen: &mut self.frozen,
                id,
                state: &mut self.state,
                pending: &mut self.pending,
                pairs: &mut self.pairs,
                receipts: &mut self.receipts,
            },
            frames,
            packet,
            obs,
            preview,
            counts,
            pair_plan,
            receipt_plan,
            receipt,
            planned,
        })
    }
}
impl Read for Candidate {
    fn identity(&self) -> *const () {
        std::ptr::from_ref(self).cast()
    }
    fn state(&self) -> JoinState {
        self.state
    }
    fn pair_count(&self) -> usize {
        self.pairs.len()
    }
    fn receipt_count(&self) -> usize {
        self.receipts.len()
    }
    fn text_len(&self) -> usize {
        self.frames.extent()
    }
    fn entry(&self, i: usize) -> Option<&Entry<P>> {
        get(&self.receipts, i)
    }
}
impl Read for View<'_> {
    fn identity(&self) -> *const () {
        self.id
    }
    fn state(&self) -> JoinState {
        *self.state
    }
    fn pair_count(&self) -> usize {
        self.pairs.len()
    }
    fn receipt_count(&self) -> usize {
        self.receipts.len()
    }
    fn text_len(&self) -> usize {
        self.extent
    }
    fn entry(&self, i: usize) -> Option<&Entry<P>> {
        get(self.receipts, i)
    }
}
impl<'s, 'p> Plan<'s, 'p> {
    pub(super) fn planned_peak(&self) -> usize {
        self.planned
    }
    // Other outer pages MUST already be staged: ALL actual capacities coexist
    // at this one check, before input buffers die and before any publication.
    pub(super) fn prepare(
        self,
        r: &BudgetReservation<'_>,
        other_actual: usize,
        w: &mut Work,
    ) -> Result<Ready<'s, 'p>, AdmissionError> {
        #[cfg(test)]
        fault::factory();
        let (inputs, pending, pair) = inputs::build_incoming::<P>(
            self.packet,
            self.obs,
            self.counts,
            r,
            |packet, counts, r| {
                let out = TemporaryInputs::build(packet, counts, r)?;
                #[cfg(test)]
                let out = fault::inputs(out);
                Ok(out)
            },
        )?;
        let data = Format1Data::new(&inputs.spans).map_err(AdmissionError::Data)?;
        let source = Source {
            data: &data,
            pieces: &inputs.pieces,
        };
        P::check_text(Some(self.packet), source, self.obs)?;
        P::validate(&pending, Some(self.packet), self.obs, true)?;
        #[cfg(test)]
        fault::factory();
        let pair_pages = self
            .access
            .pairs
            .prepare(self.pair_plan, r, w)
            .map_err(|e| page(e, AdmissionPhase::ActualCapacity, r.before_state()))?;
        #[cfg(test)]
        fault::factory();
        let receipt_pages = self
            .access
            .receipts
            .prepare(self.receipt_plan, r, w)
            .map_err(|e| page(e, AdmissionPhase::ActualCapacity, r.before_state()))?;
        let frames = self
            .frames
            .with_source(source, self.obs)
            .prepare(&pair, r, w)?;
        let retained = pair
            .heap_bytes()
            .and_then(|n| {
                n.checked_add(pair_pages.retained_bytes())?
                    .checked_add(receipt_pages.retained_bytes())
            })
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, r.before_state()))?;
        let peak = frames
            .actual_peak()?
            .checked_add(retained)
            .and_then(|n| n.checked_add(inputs.actual()?)?.checked_add(other_actual))
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, r.before_state()))?;
        r.check_actual(peak)
            .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
        pair_pages
            .validate_receiver(self.access.pairs, w)
            .map_err(|_| AdmissionError::InconsistentBuild)?;
        receipt_pages
            .validate_receiver(self.access.receipts, w)
            .map_err(|_| AdmissionError::InconsistentBuild)?;
        let frames = frames.finish(w)?;
        P::check_text(Some(self.packet), source, self.obs)?;
        P::validate(&pending, Some(self.packet), self.obs, true)?;
        let retained = retained
            .checked_add(frames.retained_bytes())
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, r.before_state()))?;
        drop(inputs);
        Ok(Ready {
            before: *self.access.state,
            after: self.preview.state(),
            access: self.access,
            frames,
            pair_pages,
            receipt_pages,
            packet: self.packet,
            pending,
            pair,
            receipt: self.receipt,
            retained,
        })
    }
}
impl Ready<'_, '_> {
    pub(super) fn view(&self) -> View<'_> {
        View {
            id: self.access.id,
            state: self.access.state,
            pairs: self.access.pairs,
            receipts: self.access.receipts,
            extent: self.frames.before().extent(),
        }
    }
    pub(super) fn validate(&self, w: &mut Work) -> Result<(), AdmissionError> {
        if self.access.frozen.is_some()
            || self.frames.before().extent() != self.receipt.before
            || self.frames.after_extent() != self.receipt.after
            || self.frames.before().contributions() != self.access.pairs.len()
            || *self.access.state != self.before
            || self.access.pairs.len()
                != self
                    .receipt
                    .pair_ordinal
                    .ok_or(AdmissionError::InconsistentBuild)?
            || self.access.receipts.len() != self.access.pairs.len()
        {
            return Err(AdmissionError::InconsistentBuild);
        }
        self.pair_pages
            .validate_receiver(self.access.pairs, w)
            .map_err(|_| AdmissionError::InconsistentBuild)?;
        self.receipt_pages
            .validate_receiver(self.access.receipts, w)
            .map_err(|_| AdmissionError::InconsistentBuild)?;
        P::validate(
            &self.pending,
            Some(self.packet),
            self.receipt.event.observation(),
            true,
        )
    }
    pub(super) fn retained_bytes(&self) -> usize {
        self.retained
    }
    pub(super) fn apply(self, w: &mut Work) -> SetupStreamEvent {
        let summary = if self.access.receipts.len() == 0 {
            std::mem::replace(self.access.pending, P::empty_summary())
        } else {
            P::empty_summary()
        };
        let entry = kernel::text_entry(
            self.pending,
            summary,
            self.before,
            self.after,
            self.receipt,
            Some(self.packet),
        );
        self.pair_pages.apply(self.access.pairs, self.pair, w);
        self.receipt_pages.apply(self.access.receipts, entry, w);
        self.frames.apply(w);
        *self.access.state = self.after;
        self.receipt.event
    }
}
impl producer_port::Proof for Ready<'_, '_> {
    fn receipt(&self) -> Receipt {
        self.receipt
    }
    fn after_state(&self) -> JoinState {
        self.after
    }
    fn packet(&self) -> Option<CorePacketSource<'_>> {
        Some(self.packet)
    }
    fn validate(&self, receiver: &dyn Read) -> Result<(), AdmissionError> {
        if receiver.identity() != self.access.id
            || receiver.pair_count()
                != self
                    .receipt
                    .pair_ordinal
                    .ok_or(AdmissionError::InconsistentBuild)?
            || receiver.state() != self.before
            || receiver.text_len() != self.receipt.before
            || self.frames.after_extent() != self.receipt.after
        {
            return Err(AdmissionError::InconsistentBuild);
        }
        P::validate(
            &self.pending,
            Some(self.packet),
            self.receipt.event.observation(),
            true,
        )
    }
}

#[cfg(test)]
pub(super) struct ObservationCut {
    state: JoinState,
    witnesses: String,
}
#[cfg(test)]
impl Candidate {
    pub(super) fn independent_heap(&self) -> usize {
        let mut n = crate::paged_slots::tests::inventory(&self.pairs)
            - std::mem::size_of_val(&self.pairs)
            + crate::paged_slots::tests::inventory(&self.receipts)
            - std::mem::size_of_val(&self.receipts)
            + self.frames.independent_heap();
        for i in 0..self.pairs.len() {
            let p = self.pair(i).unwrap();
            n += p.fragment().storage_inventory().text_capacity()
                + p.provenance().fragment_capacity() * size_of::<crate::SetupProvenanceFragment>()
                + p.provenance().piece_capacity() * size_of::<crate::SetupProvenancePiece>();
        }
        n
    }
    pub(super) fn storage_identity(&self) -> String {
        format!(
            "{:?} {:?} {}",
            self.pairs.identity(),
            self.receipts.identity(),
            self.frames.snapshot()
        )
    }
    /// Complete semantic snapshot: omit addresses ONLY, retaining every byte,
    /// CSDW, original map, frame/cache, receipt/PacketInfo and witness reading.
    pub(super) fn observation_cut(&self) -> ObservationCut {
        ObservationCut {
            state: self.state,
            witnesses: format!("{:?}", self.witnesses),
        }
    }
    pub(super) fn canonical_snapshot(&self) -> String {
        self.canonical_with_cut(None)
    }
    pub(super) fn canonical_with_cut(&self, cut: Option<&ObservationCut>) -> String {
        let pairs = (0..self.pairs.len())
            .map(|i| {
                let p = self.pair(i).unwrap();
                format!(
                    "{:?} {:?} {:?} {:?}",
                    p.fragment().csdw_bytes(),
                    p.fragment().text_bytes(),
                    p.provenance().fragments(),
                    p.provenance().pieces()
                )
            })
            .collect::<Vec<_>>();
        let entries = (0..self.receipts.len())
            .map(|i| format!("{:?}", self.entry(i)))
            .collect::<Vec<_>>();
        format!(
            "{:?} {:?} {:?} {:?} {:?} {:?}",
            (
                self.state.channel(),
                self.state.first(),
                self.state.last(),
                cut.map_or(self.state, |c| c.state).first_stop(),
                cut.map_or(self.state, |c| c.state).first_unavailable(),
                cut.map_or(self.state, |c| c.state).unavailable_join()
            ),
            self.pending,
            self.frames.canonical_snapshot(),
            pairs,
            entries,
            cut.map_or_else(|| format!("{:?}", self.witnesses), |c| c.witnesses.clone())
        )
    }
    pub(super) fn snapshot(&self) -> String {
        let pairs = (0..self.pairs.len())
            .map(|i| {
                let p = self.pair(i).unwrap();
                format!(
                    "{:p} {:?} {:?} {:?} {:?}",
                    p,
                    p.fragment().text_bytes().as_ptr(),
                    p.fragment().text_bytes(),
                    p.provenance(),
                    (
                        p.fragment().storage_inventory(),
                        p.provenance().fragment_capacity(),
                        p.provenance().piece_capacity()
                    )
                )
            })
            .collect::<Vec<_>>();
        let entries = (0..self.receipts.len())
            .map(|i| format!("{:?}", self.entry(i)))
            .collect::<Vec<_>>();
        format!(
            "{:?} {:?} {:?} {:?} {:?} {:?} {:?}",
            self.state,
            self.pending,
            self.pairs.identity(),
            self.receipts.identity(),
            self.frames.snapshot(),
            pairs,
            (entries, &self.witnesses, self.frozen)
        )
    }
}

// Private fault control is compiled only in unit tests. No public hook, allocator
// acceptance claim or non-test branch is introduced.
#[cfg(test)]
pub(in crate::setup_sequence::mapped) mod fault {
    use super::*;
    thread_local! {static MODE:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};}
    pub(in crate::setup_sequence::mapped) struct Guard;
    impl Guard {
        pub(in crate::setup_sequence::mapped) fn set(mode: u8) -> Self {
            MODE.with(|c| assert_eq!(c.replace(mode), 0));
            Self
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            MODE.with(|c| c.set(0));
        }
    }
    // Modes 3/4 corrupt ONLY privately staged data after the other proof
    // consumers ran. Published receiver fields and the actual source stay intact.
    pub(in crate::setup_sequence::mapped) fn before_validate<'s, 'p>(
        mut ready: Ready<'s, 'p>,
    ) -> Ready<'s, 'p> {
        MODE.with(|c| match c.get() {
            3 => ready.receipt.after = ready.receipt.after.checked_add(1).unwrap(),
            4 => ready.pending = payload::PendingCore::NoPacketInfo,
            _ => {}
        });
        ready
    }
    pub(in crate::setup_sequence::mapped) fn factory() {
        MODE.with(|c| assert_ne!(c.get(), 1, "factory reached before preflight credit"));
    }
    pub(in crate::setup_sequence::mapped) fn inputs(
        mut i: TemporaryInputs<'_>,
    ) -> TemporaryInputs<'_> {
        MODE.with(|c| {
            if c.get() == 2 {
                i.spans.try_reserve_exact(8192).unwrap();
                i.pieces.try_reserve_exact(8192).unwrap();
            }
        });
        i
    }
}
