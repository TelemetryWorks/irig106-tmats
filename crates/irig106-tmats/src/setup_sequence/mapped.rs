//! Closed private supplied/core receipt transaction; no public assembly claim.
use super::{OwnedSetupSequence, SlotStore, growth_target, move_slots};
use crate::budget::{BudgetReplacementError, BudgetReservation};
use crate::provenanced_setup::{PreparedSetupFragment, validate_pair};
use crate::setup_stream::{JoinPreview, JoinState};
use crate::{
    AdmissionPhase, BudgetExhausted, CorePacketSource, Format1Data, ManagedBudget,
    ProvenancedSetupAdmissionError, ProvenancedSetupFragment, SetupJoinScope,
    SetupPacketObservation, SetupProvenanceInput, SetupSourcePiece, SetupStreamEvent,
    SetupStreamEventKind, Span,
};
use std::{collections::TryReserveError, mem::size_of, ops::Deref};
#[cfg_attr(not(test), allow(dead_code))]
mod framed;
mod inputs;
mod payload;
pub(crate) mod phase;
pub(crate) use payload::CorePayload;
use payload::{Mode, PacketMode};
pub(crate) mod public;
mod summary;
pub(crate) type CoreMappedCandidate = MappedCandidate<CorePayload>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Receipt {
    pub(crate) event: SetupStreamEvent,
    pub(crate) scope: Option<SetupJoinScope>,
    pub(crate) before: usize,
    pub(crate) after: usize,
    pub(crate) pair_ordinal: Option<usize>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Entry<E: Mode = ()> {
    receipt: Receipt,
    payload: E,
    summary: E::Summary,
}
impl<E: Mode> Deref for Entry<E> {
    type Target = Receipt;
    fn deref(&self) -> &Receipt {
        &self.receipt
    }
}
impl From<Receipt> for Entry<()> {
    fn from(receipt: Receipt) -> Self {
        Self {
            receipt,
            payload: (),
            summary: (),
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TransitionWitness<E: Mode = ()> {
    receipt: Entry<E>,
    pair_count: usize,
    changed: [bool; 3],
}
pub(crate) struct MappedCandidate<E: Mode = ()> {
    state: JoinState,
    pending_summary: E::Summary,
    sequence: OwnedSetupSequence,
    receipts: Vec<Entry<E>>,
    witnesses: [Option<TransitionWitness<E>>; 3],
}
#[derive(Debug)]
pub(crate) enum AdmissionError {
    Data(crate::Format1DataError),
    Pair(ProvenancedSetupAdmissionError),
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
#[derive(Clone, Copy)]
pub(crate) struct Source<'data, 'spans, 'pieces> {
    data: &'data Format1Data<'spans>,
    pieces: &'pieces [SetupSourcePiece],
}
#[derive(Clone, Copy)]
struct Transition<'data, 'spans, 'pieces, 'packet> {
    preview: JoinPreview,
    scope: Option<SetupJoinScope>,
    source: Option<Source<'data, 'spans, 'pieces>>,
    heap: Option<usize>,
    packet: Option<CorePacketSource<'packet>>,
}
struct Built<'data, 'spans, E: Mode = ()> {
    source: Option<&'data Format1Data<'spans>>,
    pair: Option<ProvenancedSetupFragment>,
    pairs: Vec<ProvenancedSetupFragment>,
    receipts: Vec<Entry<E>>,
}
// Validated private output carries no DATA-view or input-list lifetime.
// The actual packet/pending evidence borrow remains until the final commit.
struct ValidatedText<'p, E: Mode> {
    receiver: *const MappedCandidate<E>,
    plan: Plan,
    receipt: Receipt,
    state: JoinState,
    packet: Option<CorePacketSource<'p>>,
    pending: E::Pending<'p>,
    pair: ProvenancedSetupFragment,
    pairs: Vec<ProvenancedSetupFragment>,
    receipts: Vec<Entry<E>>,
    actual: usize,
}
impl<E: Mode> ValidatedText<'_, E> {
    fn check_peak(
        &self,
        reserved: &BudgetReservation<'_>,
        temporary_actual: usize,
    ) -> Result<(), AdmissionError> {
        let peak = self
            .actual
            .checked_add(temporary_actual)
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reserved.before_state()))?;
        reserved
            .check_actual(peak)
            .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))
    }
}
#[derive(Clone, Copy)]
struct NoTextPlan {
    before: JoinState,
    preview: JoinPreview,
    witness: Option<(usize, [bool; 3])>,
}
#[derive(Clone, Copy, Debug)]
struct Plan {
    pair_slots: Option<usize>,
    receipt_slots: Option<usize>,
    pair_count: usize,
    receipt_count: usize,
    text_len: usize,
    planned: usize,
    retired: usize,
}
fn bytes<T>(capacity: usize) -> Option<usize> {
    capacity.checked_mul(size_of::<T>())
}
fn plan<E: Mode>(
    pair_len: usize,
    pair_cap: usize,
    receipt_len: usize,
    receipt_cap: usize,
    text_len: usize,
    incoming: Option<usize>,
    heap: Option<usize>,
) -> Option<Plan> {
    if pair_len > pair_cap || receipt_len > receipt_cap {
        return None;
    }
    let pair_count = pair_len.checked_add(usize::from(incoming.is_some()))?;
    let receipt_count = receipt_len.checked_add(1)?;
    let text_len = text_len.checked_add(incoming.unwrap_or(0))?;
    let pair_slots = growth_target(pair_count, pair_cap)?;
    let receipt_slots = growth_target(receipt_count, receipt_cap)?;
    let planned = heap?
        .checked_add(bytes::<ProvenancedSetupFragment>(pair_slots.unwrap_or(0))?)?
        .checked_add(bytes::<Entry<E>>(receipt_slots.unwrap_or(0))?)?;
    let retired =
        bytes::<ProvenancedSetupFragment>(if pair_slots.is_some() { pair_cap } else { 0 })?
            .checked_add(bytes::<Entry<E>>(if receipt_slots.is_some() {
                receipt_cap
            } else {
                0
            })?)?;
    Some(Plan {
        pair_slots,
        receipt_slots,
        pair_count,
        receipt_count,
        text_len,
        planned,
        retired,
    })
}
fn overflow(phase: AdmissionPhase, (limit, charged): (usize, usize)) -> AdmissionError {
    AdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
fn refusal(e: BudgetExhausted, phase: AdmissionPhase) -> AdmissionError {
    AdmissionError::BudgetExhausted {
        phase,
        limit: e.limit(),
        charged: e.charged(),
        requested: Some(e.requested()),
        overflowed: e.overflowed(),
    }
}
fn slots<T>(request: Option<usize>) -> Result<Vec<T>, AdmissionError> {
    let mut result = Vec::new();
    if let Some(n) = request {
        result
            .try_reserve_exact(n)
            .map_err(AdmissionError::Allocation)?;
    }
    Ok(result)
}
fn built_for<'d, 's, E: Mode>(
    p: Plan,
    pair: Option<ProvenancedSetupFragment>,
    source: Option<&'d Format1Data<'s>>,
) -> Result<Built<'d, 's, E>, AdmissionError> {
    Ok(Built {
        source,
        pair,
        pairs: slots(p.pair_slots)?,
        receipts: slots(p.receipt_slots)?,
    })
}
#[cfg(test)]
fn built<'d, 's>(
    p: Plan,
    pair: Option<ProvenancedSetupFragment>,
    source: Option<&'d Format1Data<'s>>,
) -> Result<Built<'d, 's>, AdmissionError> {
    built_for(p, pair, source)
}
fn valid_slots<T>(buffer: &Vec<T>, request: Option<usize>) -> bool {
    buffer.is_empty()
        && match request {
            Some(n) => buffer.capacity() >= n,
            None => buffer.capacity() == 0,
        }
}
impl MappedCandidate<()> {
    pub(crate) fn admit(channel: u16, budget: &mut ManagedBudget) -> Result<Self, AdmissionError> {
        Self::admit_typed(channel, budget)
    }
    pub(crate) fn append(
        &mut self,
        observation: SetupPacketObservation,
        scope: SetupJoinScope,
        data: &Format1Data<'_>,
        pieces: &[SetupSourcePiece],
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        self.append_inner(None, observation, scope, data, pieces, budget)
    }
    pub(crate) fn observe(
        &mut self,
        observation: SetupPacketObservation,
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        self.observe_inner(None, observation, budget)
    }
    #[cfg(test)]
    fn finish_with<'d, 's>(
        &mut self,
        preview: JoinPreview,
        scope: Option<SetupJoinScope>,
        expected: Option<Source<'d, 's, '_>>,
        heap: Option<usize>,
        budget: &mut ManagedBudget,
        build: impl FnOnce(Plan) -> Result<Built<'d, 's>, AdmissionError>,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        self.finish(
            Transition {
                preview,
                scope,
                source: expected,
                heap,
                packet: None,
            },
            budget,
            build,
        )
    }
}
impl MappedCandidate<CorePayload> {
    pub(crate) fn admit_core(
        channel: u16,
        budget: &mut ManagedBudget,
    ) -> Result<Self, AdmissionError> {
        Self::admit_typed(channel, budget)
    }
    pub(crate) fn append_packet(
        &mut self,
        packet: CorePacketSource<'_>,
        observation: SetupPacketObservation,
        scope: SetupJoinScope,
        data: &Format1Data<'_>,
        pieces: &[SetupSourcePiece],
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        self.append_inner(Some(packet), observation, scope, data, pieces, budget)
    }
}
impl<E: PacketMode> MappedCandidate<E> {
    pub(crate) fn observe_packet(
        &mut self,
        packet: CorePacketSource<'_>,
        observation: SetupPacketObservation,
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        self.observe_inner(Some(packet), observation, budget)
    }
    /// Explicit supplied no-text input; never an automatic packet/resource-error fallback.
    pub(crate) fn observe_without_packet_info(
        &mut self,
        observation: SetupPacketObservation,
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        self.observe_inner(None, observation, budget)
    }
}
impl<E: Mode> MappedCandidate<E> {
    fn admit_typed(channel: u16, budget: &mut ManagedBudget) -> Result<Self, AdmissionError> {
        budget
            .try_add(size_of::<Self>())
            .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
        Ok(Self {
            state: JoinState::new(channel),
            pending_summary: E::empty_summary(),
            sequence: OwnedSetupSequence {
                pairs: Vec::new(),
                text_len: 0,
            },
            receipts: Vec::new(),
            witnesses: std::array::from_fn(|_| None),
        })
    }
    pub(crate) fn sequence(&self) -> &OwnedSetupSequence {
        &self.sequence
    }
    fn entries(&self) -> impl std::iter::FusedIterator<Item = &Entry<E>> {
        let mut text = self.receipts.iter();
        let mut witnesses = self.witnesses.iter().flatten().peekable();
        let mut pair_count = 0;
        std::iter::from_fn(move || {
            if witnesses.peek().is_some_and(|w| w.pair_count <= pair_count) {
                return witnesses.next().map(|w| &w.receipt);
            }
            let entry = text.next()?;
            pair_count += 1;
            Some(entry)
        })
        .fuse()
    }
    pub(crate) fn receipts(&self) -> impl std::iter::FusedIterator<Item = &Receipt> {
        self.entries().map(|e| &e.receipt)
    }
    pub(crate) fn managed_bytes(&self) -> Option<usize> {
        self.sequence
            .managed_bytes()?
            .checked_sub(size_of::<OwnedSetupSequence>())?
            .checked_add(size_of::<Self>())?
            .checked_add(bytes::<Entry<E>>(self.receipts.capacity())?)
    }
    fn append_inner(
        &mut self,
        packet: Option<CorePacketSource<'_>>,
        observation: SetupPacketObservation,
        scope: SetupJoinScope,
        data: &Format1Data<'_>,
        pieces: &[SetupSourcePiece],
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        E::preflight(packet, observation, false)?;
        let preview = self.state.preview_fragment(observation, scope);
        if !preview.appends_text() {
            return self.finish(
                Transition {
                    preview,
                    scope: Some(scope),
                    source: None,
                    heap: Some(0),
                    packet,
                },
                budget,
                |p| built_for(p, None, None),
            );
        }
        let source = Source { data, pieces };
        E::check_text(packet, source, observation)?;
        let input = [SetupProvenanceInput {
            observation,
            text_len: data.text_len(),
            pieces,
        }];
        let prepared = PreparedSetupFragment::new(data, &input).map_err(AdmissionError::Pair)?;
        let heap = prepared.planned_heap_bytes();
        self.finish(
            Transition {
                preview,
                scope: Some(scope),
                source: Some(source),
                heap,
                packet,
            },
            budget,
            |p| {
                let pair = prepared.build(data).map_err(AdmissionError::Pair)?;
                built_for(p, Some(pair), Some(data))
            },
        )
    }
    fn observe_inner(
        &mut self,
        packet: Option<CorePacketSource<'_>>,
        observation: SetupPacketObservation,
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        E::preflight(packet, observation, false)?;
        let preview = self.state.preview_intervening(observation);
        self.finish(
            Transition {
                preview,
                scope: None,
                source: None,
                heap: Some(0),
                packet,
            },
            budget,
            |p| built_for(p, None, None),
        )
    }
    fn finish<'d, 's, 'p>(
        &mut self,
        op: Transition<'d, 's, '_, 'p>,
        budget: &mut ManagedBudget,
        build: impl FnOnce(Plan) -> Result<Built<'d, 's, E>, AdmissionError>,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        let packet = op.packet;
        self.transact(op, budget, |reserved| E::capture(packet, reserved), build)
    }
    fn transact<'d, 's, 'p>(
        &mut self,
        op: Transition<'d, 's, '_, 'p>,
        budget: &mut ManagedBudget,
        capture: impl FnOnce(&BudgetReservation<'_>) -> Result<E::Pending<'p>, AdmissionError>,
        build: impl FnOnce(Plan) -> Result<Built<'d, 's, E>, AdmissionError>,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        let event = op.preview.event();
        E::preflight(op.packet, event.observation(), op.preview.appends_text())?;
        if event.kind() == SetupStreamEventKind::OtherChannel {
            self.record_returned(event, op.packet, self.state);
            return Ok(event);
        }
        if op.preview.appends_text() != op.source.is_some() {
            return Err(AdmissionError::InconsistentBuild);
        }
        if !op.preview.appends_text() {
            let plan = self.prepare_no_text(op.preview)?;
            let Some(_) = plan.witness else {
                return Ok(self.apply_no_text(plan, None, op.packet, op.scope));
            };
            let reservation = budget
                .reserve(0)
                .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
            let pending = capture(&reservation)?;
            E::validate(&pending, op.packet, event.observation(), false)?;
            reservation
                .commit(0)
                .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
            return Ok(self.apply_no_text(plan, Some(E::finish(pending)), op.packet, op.scope));
        }
        let expected = op.source.ok_or(AdmissionError::InconsistentBuild)?;
        E::check_text(op.packet, expected, event.observation())?;
        let before = (budget.limit(), budget.charged());
        let p = plan::<E>(
            self.sequence.pairs.len(),
            self.sequence.pairs.capacity(),
            self.receipts.len(),
            self.receipts.capacity(),
            self.sequence.text_len,
            Some(expected.data.text_len()),
            op.heap,
        )
        .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
        let reservation = budget
            .reserve(p.planned)
            .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
        let pending = capture(&reservation)?;
        let output = build(p)?;
        let ready = self.validate_text_build(op, p, pending, output, &reservation)?;
        ready.check_peak(&reservation, 0)?;
        self.commit_text(ready, reservation)
    }
    fn validate_text_build<'p>(
        &self,
        op: Transition<'_, '_, '_, 'p>,
        p: Plan,
        pending: E::Pending<'p>,
        output: Built<'_, '_, E>,
        reserved: &BudgetReservation<'_>,
    ) -> Result<ValidatedText<'p, E>, AdmissionError> {
        let before = reserved.before_state();
        let event = op.preview.event();
        let expected = op.source.ok_or(AdmissionError::InconsistentBuild)?;
        if !valid_slots(&output.pairs, p.pair_slots)
            || !valid_slots(&output.receipts, p.receipt_slots)
        {
            return Err(AdmissionError::InconsistentBuild);
        }
        let pair = match (output.source, output.pair) {
            (Some(actual), Some(pair)) if std::ptr::eq(expected.data, actual) => {
                validate_pair(&pair, expected.data.csdw_bytes(), expected.data.text_len())
                    .map_err(AdmissionError::Pair)?;
                validate_source(&pair, expected, event.observation())?;
                pair
            }
            _ => return Err(AdmissionError::InconsistentBuild),
        };
        E::check_text(op.packet, expected, event.observation())?;
        E::validate(&pending, op.packet, event.observation(), true)?;
        let actual = pair
            .heap_bytes()
            .and_then(|n| {
                n.checked_add(bytes::<ProvenancedSetupFragment>(output.pairs.capacity())?)
            })
            .and_then(|n| n.checked_add(bytes::<Entry<E>>(output.receipts.capacity())?))
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, before))?;
        Ok(ValidatedText {
            receiver: self,
            plan: p,
            receipt: Receipt {
                event,
                scope: op.scope,
                before: self.sequence.text_len,
                after: p.text_len,
                pair_ordinal: Some(self.sequence.pairs.len()),
            },
            state: op.preview.state(),
            packet: op.packet,
            pending,
            pair,
            pairs: output.pairs,
            receipts: output.receipts,
            actual,
        })
    }
    fn commit_text<'p>(
        &mut self,
        ready: ValidatedText<'p, E>,
        reserved: BudgetReservation<'_>,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        self.validate_text_receiver(&ready)?;
        reserved
            .commit_replacing(ready.actual, ready.plan.retired)
            .map_err(|e| match e {
                BudgetReplacementError::Budget(e) => refusal(e, AdmissionPhase::ActualCapacity),
                BudgetReplacementError::RetirementExceedsCharge { charged, requested } => {
                    AdmissionError::RetirementExceedsCharge { charged, requested }
                }
            })?;
        Ok(self.apply_text(ready))
    }
    fn validate_text_receiver(&self, ready: &ValidatedText<'_, E>) -> Result<(), AdmissionError> {
        if !std::ptr::eq(self, ready.receiver) {
            return Err(AdmissionError::InconsistentBuild);
        }
        E::validate(
            &ready.pending,
            ready.packet,
            ready.receipt.event.observation(),
            true,
        )?;
        Ok(())
    }
    fn prepare_no_text(&self, preview: JoinPreview) -> Result<NoTextPlan, AdmissionError> {
        if preview.appends_text() {
            return Err(AdmissionError::InconsistentBuild);
        }
        let next = preview.state();
        let witness = if next == self.state {
            None
        } else {
            let changed = [
                self.state.first_stop().is_none() && next.first_stop().is_some(),
                self.state.first_unavailable().is_none() && next.first_unavailable().is_some(),
                !self.state.unavailable_join() && next.unavailable_join(),
            ];
            if !changed.contains(&true) {
                return Err(AdmissionError::InconsistentBuild);
            }
            Some((
                self.witnesses
                    .iter()
                    .inspect(|_| crate::work_counter::input(1))
                    .position(Option::is_none)
                    .ok_or(AdmissionError::InconsistentBuild)?,
                changed,
            ))
        };
        Ok(NoTextPlan {
            before: self.state,
            preview,
            witness,
        })
    }
    // Used by the closed aggregate phase transaction before its ONE commit.
    fn validate_no_text(&self, plan: NoTextPlan) -> Result<(), AdmissionError> {
        if self.state != plan.before || self.prepare_no_text(plan.preview)?.witness != plan.witness
        {
            return Err(AdmissionError::InconsistentBuild);
        }
        Ok(())
    }
    fn apply_no_text(
        &mut self,
        plan: NoTextPlan,
        payload: Option<E>,
        packet: Option<CorePacketSource<'_>>,
        scope: Option<SetupJoinScope>,
    ) -> SetupStreamEvent {
        let event = plan.preview.event();
        if let Some((index, changed)) = plan.witness {
            let payload = payload.expect("validated prepaid witness payload");
            self.witnesses[index] = Some(TransitionWitness {
                receipt: Entry {
                    receipt: Receipt {
                        event,
                        scope,
                        before: self.sequence.text_len,
                        after: self.sequence.text_len,
                        pair_ordinal: None,
                    },
                    payload,
                    summary: E::empty_summary(),
                },
                pair_count: self.sequence.pairs.len(),
                changed,
            });
        }
        self.record_returned(event, packet, plan.preview.state());
        self.state = plan.preview.state();
        event
    }
    fn record_returned(
        &mut self,
        event: SetupStreamEvent,
        packet: Option<CorePacketSource<'_>>,
        after: JoinState,
    ) {
        let before = self.state;
        let summary = match self.receipts.last_mut() {
            Some(entry) => &mut entry.summary,
            None => &mut self.pending_summary,
        };
        E::record_summary(summary, before, after, event, packet);
    }
    // Only infallible moves follow the one full-capacity commit.
    fn apply_text(&mut self, mut ready: ValidatedText<'_, E>) -> SetupStreamEvent {
        let p = ready.plan;
        if p.pair_slots.is_some() {
            move_slots(
                &mut ready.pairs,
                &mut self.sequence.pairs,
                SlotStore::MappedPair,
            );
            self.sequence.pairs = ready.pairs;
        }
        if p.receipt_slots.is_some() {
            move_slots(
                &mut ready.receipts,
                &mut self.receipts,
                SlotStore::MappedReceipt,
            );
            self.receipts = ready.receipts;
        }
        self.sequence.pairs.push(ready.pair);
        self.sequence.text_len = p.text_len;
        let mut summary = if self.receipts.is_empty() {
            std::mem::replace(&mut self.pending_summary, E::empty_summary())
        } else {
            E::empty_summary()
        };
        E::record_summary(
            &mut summary,
            self.state,
            ready.state,
            ready.receipt.event,
            ready.packet,
        );
        self.receipts.push(Entry {
            receipt: ready.receipt,
            payload: E::finish(ready.pending),
            summary,
        });
        self.state = ready.state;
        debug_assert_eq!(self.sequence.pairs.len(), p.pair_count);
        debug_assert_eq!(self.receipts.len(), p.receipt_count);
        ready.receipt.event
    }
}
fn validate_source(
    pair: &ProvenancedSetupFragment,
    source: Source<'_, '_, '_>,
    observation: SetupPacketObservation,
) -> Result<(), AdmissionError> {
    let map = pair.provenance();
    let fragment = &map.fragments()[0]; // validate_pair established exactly one.
    if fragment.observation() != observation
        || fragment.text_span()
            != Span::new(0, source.data.text_len(), source.data.text_len())
                .ok_or(AdmissionError::InconsistentBuild)?
        || map.pieces().len() != source.pieces.len()
        || !pair
            .fragment()
            .text_bytes()
            .iter()
            .copied()
            .inspect(|_| crate::work_counter::input(1))
            .eq(source
                .data
                .text_spans()
                .flatten()
                .copied()
                .inspect(|_| crate::work_counter::input(1)))
    {
        return Err(AdmissionError::InconsistentBuild);
    }
    let mut offset = 0;
    for (i, (actual, expected)) in map.pieces().iter().zip(source.pieces).enumerate() {
        crate::work_counter::input(1);
        let span = Span::new(offset, expected.packet_span.len(), source.data.text_len())
            .ok_or(AdmissionError::InconsistentBuild)?;
        if actual.source() != *expected
            || actual.text_span() != span
            || actual.fragment_ordinal() != 0
            || actual.piece_ordinal() != i
        {
            return Err(AdmissionError::InconsistentBuild);
        }
        offset = offset
            .checked_add(expected.packet_span.len())
            .ok_or(AdmissionError::InconsistentBuild)?;
    }
    if offset != source.data.text_len() {
        return Err(AdmissionError::InconsistentBuild);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Format1Data, ManagedBudget, SetupJoinFields, SetupPacketOrigin, Span};
    fn observation(seq: u8) -> SetupPacketObservation {
        SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: None,
                input: Some(7),
                packet_ordinal: Some(seq as u64),
                packet_offset: None,
            },
            fields: SetupJoinFields {
                channel: Some(7),
                data_type: Some(1),
                sequence: Some(seq),
                format: Some(false),
                rccver: Some(14),
            },
            raw_csdw: Some([14, 0, 0, 0]),
            text_span: Span::new(40, 4, 80),
        }
    }
    fn scope() -> SetupJoinScope {
        SetupJoinScope {
            same_reviewed_binding: Some(true),
            same_candidate_phase: Some(true),
        }
    }
    fn data() -> Format1Data<'static> {
        static SPANS: &[&[u8]] = &[b"\x0e\x00", b"\x00\x00X:a;"];
        Format1Data::new(SPANS).unwrap()
    }
    fn pieces() -> [SetupSourcePiece; 2] {
        [
            SetupSourcePiece {
                packet_span: Span::new(40, 2, 80).unwrap(),
                block: Some(9),
            },
            SetupSourcePiece {
                packet_span: Span::new(42, 2, 80).unwrap(),
                block: None,
            },
        ]
    }
    fn inventory(c: &MappedCandidate) -> usize {
        size_of::<MappedCandidate>()
            + c.sequence.pair_capacity() * size_of::<ProvenancedSetupFragment>()
            + c.sequence
                .pairs()
                .iter()
                .map(|p| {
                    p.fragment().storage_inventory().text_capacity()
                        + p.provenance().fragment_capacity()
                            * size_of::<crate::SetupProvenanceFragment>()
                        + p.provenance().piece_capacity() * size_of::<crate::SetupProvenancePiece>()
                })
                .sum::<usize>()
            + c.receipts.capacity() * size_of::<Receipt>()
    }
    #[derive(PartialEq, Eq)]
    struct PairSnapshot {
        text: Vec<u8>,
        text_ptr: usize,
        text_cap: usize,
        fragments: Vec<crate::SetupProvenanceFragment>,
        fragment_ptr: usize,
        fragment_cap: usize,
        pieces: Vec<crate::SetupProvenancePiece>,
        piece_ptr: usize,
        piece_cap: usize,
    }
    #[derive(PartialEq, Eq)]
    struct Snapshot {
        charge: usize,
        text_len: usize,
        pair_ptr: usize,
        pair_cap: usize,
        receipt_ptr: usize,
        receipt_cap: usize,
        pairs: Vec<PairSnapshot>,
        receipts: Vec<Entry>,
        state: JoinState,
        witnesses: [Option<TransitionWitness>; 3],
    }
    fn snapshot(c: &MappedCandidate, b: &ManagedBudget) -> Snapshot {
        Snapshot {
            charge: b.charged(),
            text_len: c.sequence.text_len(),
            pair_ptr: c.sequence.pairs.as_ptr() as usize,
            pair_cap: c.sequence.pair_capacity(),
            receipt_ptr: c.receipts.as_ptr() as usize,
            receipt_cap: c.receipts.capacity(),
            pairs: c
                .sequence
                .pairs()
                .iter()
                .map(|p| PairSnapshot {
                    text: p.fragment().text_bytes().to_vec(),
                    text_ptr: p.fragment().text_bytes().as_ptr() as usize,
                    text_cap: p.fragment().storage_inventory().text_capacity(),
                    fragments: p.provenance().fragments().to_vec(),
                    fragment_ptr: p.provenance().fragments().as_ptr() as usize,
                    fragment_cap: p.provenance().fragment_capacity(),
                    pieces: p.provenance().pieces().to_vec(),
                    piece_ptr: p.provenance().pieces().as_ptr() as usize,
                    piece_cap: p.provenance().piece_capacity(),
                })
                .collect(),
            receipts: c.receipts.clone(),
            state: c.state,
            witnesses: c.witnesses,
        }
    }
    #[test]
    fn many_mapped_appends_have_linear_actual_pair_and_receipt_moves() {
        let mut b = ManagedBudget::new(1 << 26);
        let mut c = MappedCandidate::admit(7, &mut b).unwrap();
        let d = data();
        let pieces = pieces();
        super::super::SLOT_MOVES.with(|m| m.set([0; 3]));
        for n in 1..=4096 {
            c.append(observation(n as u8), scope(), &d, &pieces, &mut b)
                .unwrap();
            let counts = super::super::SLOT_MOVES.with(|m| m.get());
            assert!(counts[SlotStore::MappedPair as usize] < 2 * n);
            assert!(counts[SlotStore::MappedReceipt as usize] < 2 * n);
        }
        assert_eq!(c.managed_bytes(), Some(inventory(&c)));
        assert_eq!(b.charged(), inventory(&c));
        let before = snapshot(&c, &b);
        let moves = super::super::SLOT_MOVES.with(|m| m.get());
        for n in 0..65536 {
            let mut obs = observation(n as u8);
            obs.fields.data_type = Some(2);
            c.observe(obs, &mut b).unwrap();
        }
        assert_eq!(super::super::SLOT_MOVES.with(|m| m.get()), moves);
        assert_eq!(c.receipts.len(), before.receipts.len());
        assert_eq!(c.sequence.pair_capacity(), before.pair_cap);
        assert_eq!(c.receipts.capacity(), before.receipt_cap);
        assert_eq!(b.charged(), before.charge);
    }
    #[test]
    fn repeated_non_setup_events_use_prepaid_witnesses_without_heap_construction() {
        let mut b = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut b).unwrap();
        let d = data();
        let pieces = pieces();
        // Before any text: every observation returns, no source or builder needed.
        let initial = snapshot(&c, &b);
        for n in 0..4096 {
            let mut incoming = observation(n as u8);
            incoming.fields.data_type = Some(17);
            let preview = c.state.preview_intervening(incoming);
            let event = c
                .finish_with(preview, None, None, Some(0), &mut b, |_| {
                    panic!("no-text event reached heap builder")
                })
                .unwrap();
            assert_eq!(event.kind(), SetupStreamEventKind::BeforeFirstFragment);
            assert_eq!(event.observation(), incoming);
        }
        for n in 0..4096 {
            let mut incoming = observation(n as u8);
            incoming.fields.data_type = Some(17);
            if n % 3 == 0 {
                incoming.fields.channel = Some(8);
            }
            if n % 3 == 1 {
                incoming.fields.channel = None;
            }
            let expected = c.state.preview_fragment(incoming, scope()).event();
            assert_eq!(
                c.append(incoming, scope(), &d, &pieces, &mut b).unwrap(),
                expected
            );
        }
        assert!(snapshot(&c, &b) == initial);
        c.append(observation(10), scope(), &d, &pieces, &mut b)
            .unwrap();
        // Fill the ledger: even the first stop must use prepaid inline storage.
        b.try_set_limit(b.charged()).unwrap();
        let charge = b.charged();
        let buffers = (
            c.sequence.pairs.as_ptr(),
            c.sequence.pairs.capacity(),
            c.receipts.as_ptr(),
            c.receipts.capacity(),
        );
        let mut ordinary = observation(11);
        ordinary.fields.data_type = Some(17);
        let first = c.observe(ordinary, &mut b).unwrap();
        assert_eq!(first.kind(), SetupStreamEventKind::Interrupted);
        assert_eq!(b.charged(), charge);
        assert_eq!(c.witnesses.iter().flatten().count(), 1);
        let stopped = snapshot(&c, &b);
        for n in 0..4096 {
            let mut incoming = observation(n as u8);
            incoming.origin.packet_ordinal = Some(1000 + n);
            incoming.fields.data_type = Some(17);
            let expected = if n % 2 == 0 {
                c.state.preview_intervening(incoming).event()
            } else {
                c.state.preview_fragment(incoming, scope()).event()
            };
            let event = if n % 2 == 0 {
                c.observe(incoming, &mut b).unwrap()
            } else {
                c.append(incoming, scope(), &d, &pieces, &mut b).unwrap()
            };
            assert_eq!(event, expected);
            assert_eq!(event.observation(), incoming);
            assert_eq!(
                event.kind(),
                if n % 2 == 0 {
                    SetupStreamEventKind::Interrupted
                } else {
                    SetupStreamEventKind::NotJoinable
                }
            );
        }
        assert!(snapshot(&c, &b) == stopped);
        assert_eq!(
            (
                c.sequence.pairs.as_ptr(),
                c.sequence.pairs.capacity(),
                c.receipts.as_ptr(),
                c.receipts.capacity()
            ),
            buffers
        );
        assert_eq!(b.charged(), charge);
        assert_eq!(c.managed_bytes(), Some(inventory(&c)));
        // Independently tripwire the private builder after the stop as well.
        c.finish_with(
            c.state.preview_intervening(ordinary),
            None,
            None,
            Some(0),
            &mut b,
            |_| panic!("post-stop heap builder"),
        )
        .unwrap();
    }
    #[test]
    fn fixed_witnesses_keep_hidden_barrier_and_retained_order_with_empty_pairs() {
        let mut b = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut b).unwrap();
        let spans: &[&[u8]] = &[b"\x0e\0\0\0"];
        let empty = Format1Data::new(spans).unwrap();
        let mut start = observation(10);
        start.text_span = None;
        c.append(start, scope(), &empty, &[], &mut b).unwrap();
        let mut unknown = observation(77);
        unknown.fields.channel = None;
        c.observe(unknown, &mut b).unwrap();
        let mut next = observation(11);
        next.text_span = None;
        c.append(next, scope(), &empty, &[], &mut b).unwrap();
        let charge = b.charged();
        b.try_set_limit(charge).unwrap();
        let mut unreadable = observation(12);
        unreadable.fields.sequence = None;
        let barrier = c.append(unreadable, scope(), &empty, &[], &mut b).unwrap();
        assert_eq!(barrier.kind(), SetupStreamEventKind::Unavailable);
        let mut ordinary = observation(13);
        ordinary.fields.data_type = Some(17);
        c.observe(ordinary, &mut b).unwrap();
        let witnesses: Vec<_> = c.witnesses.iter().flatten().collect();
        assert_eq!(witnesses.len(), 3);
        assert_eq!(
            witnesses.iter().map(|w| w.pair_count).collect::<Vec<_>>(),
            [1, 2, 2]
        );
        assert_eq!(
            witnesses.iter().map(|w| w.changed).collect::<Vec<_>>(),
            [
                [false, true, false],
                [false, false, true],
                [true, false, false]
            ]
        );
        assert_eq!(witnesses[1].receipt.scope, Some(scope()));
        assert_eq!(witnesses[0].receipt.scope, None);
        let mut all = c.receipts();
        for expected in [start, unknown, next, unreadable, ordinary] {
            let receipt = all.next().unwrap();
            assert_eq!(receipt.event.observation(), expected);
            assert_eq!((receipt.before, receipt.after), (0, 0));
        }
        assert!(all.next().is_none());
        assert!(all.next().is_none());
        assert_eq!(b.charged(), charge);
        assert_eq!(c.state.first_unavailable().unwrap().observation(), unknown);
    }
    #[test]
    fn stop_then_unknown_labels_only_the_facet_each_event_installs() {
        let (mut c, mut b) = seeded(1, 1);
        let charge = b.charged();
        b.try_set_limit(charge).unwrap();
        let mut stop = observation(11);
        stop.fields.data_type = Some(17);
        assert_eq!(
            c.observe(stop, &mut b).unwrap().kind(),
            SetupStreamEventKind::Interrupted
        );
        let mut unknown = observation(12);
        unknown.fields.channel = None;
        assert_eq!(
            c.observe(unknown, &mut b).unwrap().kind(),
            SetupStreamEventKind::Unavailable
        );
        assert_eq!(
            c.witnesses
                .iter()
                .flatten()
                .map(|w| w.changed)
                .collect::<Vec<_>>(),
            [[true, false, false], [false, true, false]]
        );
        // A known stop dominates unknown guards (#150); this cannot install
        // the same-channel unavailable barrier after that stop.
        let mut unreadable = observation(13);
        unreadable.fields.sequence = None;
        let event = c
            .append(unreadable, scope(), &data(), &pieces(), &mut b)
            .unwrap();
        assert_eq!(event.kind(), SetupStreamEventKind::NotJoinable);
        assert_eq!(event.observation(), unreadable);
        assert_eq!(
            event
                .check()
                .unwrap()
                .predicates()
                .no_same_channel_intervener,
            Some(false)
        );
        assert!(!c.state.unavailable_join());
        assert!(c.witnesses[2].is_none());
        assert_eq!(
            c.receipts()
                .map(|r| r.event.observation())
                .collect::<Vec<_>>(),
            [observation(10), stop, unknown]
        );
        assert_eq!(c.state.first_stop().unwrap().observation(), stop);
        assert_eq!(c.state.first_unavailable().unwrap().observation(), unknown);
        assert_eq!(b.charged(), charge);
    }
    #[test]
    fn one_unavailable_event_keeps_both_new_facets_in_one_fixed_slot() {
        let (mut c, mut b) = seeded(1, 1);
        let charge = b.charged();
        b.try_set_limit(charge).unwrap();
        let mut unknown = observation(11);
        unknown.fields.sequence = None;
        c.append(unknown, scope(), &data(), &pieces(), &mut b)
            .unwrap();
        let first = c.witnesses[0].unwrap();
        assert_eq!(first.changed, [false, true, true]);
        assert_eq!(first.receipt.scope, Some(scope()));
        assert_eq!(first.receipt.event.observation(), unknown);
        assert!(c.witnesses[1..].iter().all(Option::is_none));
        assert_eq!(b.charged(), charge);
    }
    #[test]
    fn source_receipts_state_and_charge_advance_together_without_recopy() {
        let mut budget = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut budget).unwrap();
        let source_charge = budget.charged();
        assert_eq!(source_charge, size_of::<MappedCandidate>());
        let event = c
            .append(observation(10), scope(), &data(), &pieces(), &mut budget)
            .unwrap();
        assert_eq!(event.kind(), SetupStreamEventKind::Started);
        let text = c.sequence.pairs()[0].fragment().text_bytes().as_ptr();
        let map = c.sequence.pairs()[0].provenance().pieces().as_ptr();
        c.append(observation(11), scope(), &data(), &pieces(), &mut budget)
            .unwrap();
        let mut unknown = observation(99);
        unknown.fields.channel = None;
        c.observe(unknown, &mut budget).unwrap();
        assert_eq!(
            c.append(observation(12), scope(), &data(), &pieces(), &mut budget)
                .unwrap()
                .kind(),
            SetupStreamEventKind::Joined
        );
        assert_eq!(c.sequence.pairs()[0].fragment().text_bytes().as_ptr(), text);
        assert_eq!(c.sequence.pairs()[0].provenance().pieces().as_ptr(), map);
        assert_eq!(c.sequence.text_len(), 12);
        assert_eq!(c.receipts().count(), 4);
        assert_eq!(
            c.receipts().map(|r| r.pair_ordinal).collect::<Vec<_>>(),
            [Some(0), Some(1), None, Some(2)]
        );
        assert_eq!(
            c.receipts()
                .map(|r| (r.before, r.after))
                .collect::<Vec<_>>(),
            [(0, 4), (4, 8), (8, 8), (8, 12)]
        );
        assert_eq!(c.receipts().nth(2).unwrap().event.observation(), unknown);
        assert_eq!(c.state.first_unavailable().unwrap().observation(), unknown);
        assert_eq!(c.state.last(), Some(observation(12)));
        assert_eq!(c.managed_bytes(), Some(inventory(&c)));
        assert_eq!(budget.charged(), inventory(&c));
        let ranges = c
            .sequence
            .map_range(Span::new(3, 6, 12).unwrap())
            .unwrap()
            .collect::<Vec<_>>();
        assert_eq!(
            ranges
                .iter()
                .map(|m| (
                    m.fragment_ordinal,
                    m.packet_span.start(),
                    m.packet_span.len(),
                    m.block
                ))
                .collect::<Vec<_>>(),
            [
                (0, 43, 1, None),
                (1, 40, 2, Some(9)),
                (1, 42, 2, None),
                (2, 40, 1, Some(9))
            ]
        );
        let mut ordinary = observation(13);
        ordinary.fields.data_type = Some(17);
        let stop = c.observe(ordinary, &mut budget).unwrap();
        assert_eq!(
            c.append(observation(13), scope(), &data(), &pieces(), &mut budget)
                .unwrap()
                .kind(),
            SetupStreamEventKind::NotJoinable
        );
        assert_eq!(c.state.first_stop(), Some(stop));
        assert_eq!(c.sequence.pairs().len(), 3);
        let charged = c.managed_bytes().unwrap();
        drop(c);
        assert_eq!(budget.charged(), charged);
        budget.try_release(charged).unwrap();
        assert_eq!(budget.charged(), 0);
    }
    #[test]
    fn refused_append_keeps_prior_state_while_prepaid_witness_still_succeeds() {
        let mut b = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut b).unwrap();
        c.append(observation(10), scope(), &data(), &pieces(), &mut b)
            .unwrap();
        let before = snapshot(&c, &b);
        b.try_set_limit(b.charged()).unwrap();
        assert!(
            c.append(observation(11), scope(), &data(), &pieces(), &mut b)
                .is_err()
        );
        assert!(snapshot(&c, &b) == before);
        let mut unknown = observation(55);
        unknown.fields.channel = None;
        c.observe(unknown, &mut b).unwrap();
        assert_eq!(b.charged(), before.charge);
        assert_eq!(c.state.first_unavailable().unwrap().observation(), unknown);
        let after_unknown = snapshot(&c, &b);
        assert!(
            c.append(observation(11), scope(), &data(), &pieces(), &mut b)
                .is_err()
        );
        assert!(snapshot(&c, &b) == after_unknown);
        let mut other = observation(55);
        other.fields.channel = Some(8);
        assert_eq!(
            c.observe(other, &mut b).unwrap().kind(),
            SetupStreamEventKind::OtherChannel
        );
        assert!(snapshot(&c, &b) == after_unknown);
        b.try_set_limit(1 << 20).unwrap();
        c.append(observation(11), scope(), &data(), &pieces(), &mut b)
            .unwrap();
        assert_eq!(c.state.last(), Some(observation(11)));
        assert_eq!(c.receipts.len(), 2);
        assert_eq!(c.managed_bytes(), Some(inventory(&c)));
        assert_eq!(b.charged(), inventory(&c));
    }
    #[test]
    fn every_preflight_component_is_needed_before_any_builder_runs() {
        let mut b = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut b).unwrap();
        let d = data();
        let p = pieces();
        let obs = observation(10);
        let input = [SetupProvenanceInput {
            observation: obs,
            text_len: 4,
            pieces: &p,
        }];
        let heap = PreparedSetupFragment::new(&d, &input)
            .unwrap()
            .planned_heap_bytes()
            .unwrap();
        let preview = c.state.preview_fragment(obs, scope());
        let total = heap + size_of::<ProvenancedSetupFragment>() + size_of::<Receipt>();
        let before = snapshot(&c, &b);
        for omitted in [
            4,
            heap - 4,
            size_of::<ProvenancedSetupFragment>(),
            size_of::<Receipt>(),
        ] {
            b.try_set_limit(b.charged() + total - omitted).unwrap();
            let e = c
                .finish_with(
                    preview,
                    Some(scope()),
                    Some(Source {
                        data: &d,
                        pieces: &p,
                    }),
                    Some(heap),
                    &mut b,
                    |_| panic!("build before complete peak"),
                )
                .unwrap_err();
            assert!(
                matches!(e,AdmissionError::BudgetExhausted {phase:AdmissionPhase::Preflight,requested:Some(n),..} if n==total)
            );
            assert!(snapshot(&c, &b) == before);
        }
    }
    fn fresh_pair(
        data: &Format1Data<'_>,
        obs: SetupPacketObservation,
        pieces: &[SetupSourcePiece],
    ) -> ProvenancedSetupFragment {
        let input = [SetupProvenanceInput {
            observation: obs,
            text_len: data.text_len(),
            pieces,
        }];
        PreparedSetupFragment::new(data, &input)
            .unwrap()
            .build(data)
            .unwrap()
    }
    fn seeded(pair_cap: usize, receipt_cap: usize) -> (MappedCandidate, ManagedBudget) {
        let mut b = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut b).unwrap();
        let d = data();
        let pieces = pieces();
        let obs = observation(10);
        let input = [SetupProvenanceInput {
            observation: obs,
            text_len: 4,
            pieces: &pieces,
        }];
        let prepared = PreparedSetupFragment::new(&d, &input).unwrap();
        let heap = prepared.planned_heap_bytes();
        c.finish_with(
            c.state.preview_fragment(obs, scope()),
            Some(scope()),
            Some(Source {
                data: &d,
                pieces: &pieces,
            }),
            heap,
            &mut b,
            |_| {
                let pair = prepared.build(&d).map_err(AdmissionError::Pair)?;
                Ok(Built {
                    source: Some(&d),
                    pair: Some(pair),
                    pairs: slots(Some(pair_cap))?,
                    receipts: slots(Some(receipt_cap))?,
                })
            },
        )
        .unwrap();
        assert_eq!(b.charged(), inventory(&c));
        (c, b)
    }
    #[test]
    fn mixed_growth_and_prepaid_slots_keep_independent_inventory_exact() {
        for (pc, rc) in [(1, 1), (4, 1), (1, 4), (4, 4)] {
            let (mut c, mut b) = seeded(pc, rc);
            let old = c.sequence().pairs()[0].fragment().text_bytes().as_ptr();
            c.append(observation(11), scope(), &data(), &pieces(), &mut b)
                .unwrap();
            assert_eq!(
                c.sequence().pairs()[0].fragment().text_bytes().as_ptr(),
                old
            );
            assert_eq!(c.receipts().count(), 2);
            assert_eq!(c.receipts().nth(1).unwrap().scope, Some(scope()));
            assert_eq!(c.managed_bytes(), Some(inventory(&c)));
            assert_eq!(b.charged(), inventory(&c));
            // Receipt-only admission must not grow/copy the pair buffer.
            let pair_ptr = c.sequence.pairs.as_ptr();
            let cap = c.sequence.pair_capacity();
            let mut unknown = observation(77);
            unknown.fields.channel = None;
            c.observe(unknown, &mut b).unwrap();
            assert_eq!(c.sequence.pairs.as_ptr(), pair_ptr);
            assert_eq!(c.sequence.pair_capacity(), cap);
            assert_eq!(c.receipts().last().unwrap().scope, None);
            assert_eq!(c.receipts().last().unwrap().pair_ordinal, None);
            assert_eq!(b.charged(), inventory(&c));
        }
    }
    #[test]
    fn last_prepaid_slot_is_used_without_replacing_either_buffer() {
        for append in [true, false] {
            let (mut c, mut b) = seeded(2, 2);
            assert_eq!(c.sequence.pairs.len(), 1);
            assert_eq!(c.receipts.len(), 1);
            assert_eq!(c.sequence.pairs.capacity(), 2);
            assert_eq!(c.receipts.capacity(), 2);
            let pairs = (c.sequence.pairs.as_ptr(), c.sequence.pairs.capacity());
            let receipts = (c.receipts.as_ptr(), c.receipts.capacity());
            if append {
                c.append(observation(11), scope(), &data(), &pieces(), &mut b)
                    .unwrap();
            } else {
                let mut unknown = observation(77);
                unknown.fields.channel = None;
                c.observe(unknown, &mut b).unwrap();
            }
            assert_eq!(c.receipts.len(), if append { 2 } else { 1 });
            assert_eq!(c.receipts().count(), 2);
            assert_eq!(c.sequence.pairs.len(), if append { 2 } else { 1 });
            assert_eq!(
                (c.sequence.pairs.as_ptr(), c.sequence.pairs.capacity()),
                pairs
            );
            assert_eq!((c.receipts.as_ptr(), c.receipts.capacity()), receipts);
            assert_eq!(c.managed_bytes(), Some(inventory(&c)));
            assert_eq!(b.charged(), inventory(&c));
        }
    }
    #[test]
    fn each_geometric_store_can_refuse_when_exact_growth_would_fit() {
        for (pair_cap, receipt_cap) in [(3, 3), (3, 16), (16, 3)] {
            let (mut c, mut b) = seeded(pair_cap, receipt_cap);
            let d = data();
            let pieces = pieces();
            let full = c.sequence.pair_capacity().min(c.receipts.capacity());
            for n in 1..full {
                c.append(observation((10 + n) as u8), scope(), &d, &pieces, &mut b)
                    .unwrap();
            }
            let obs = observation((10 + full) as u8);
            let input = [SetupProvenanceInput {
                observation: obs,
                text_len: 4,
                pieces: &pieces,
            }];
            let heap = PreparedSetupFragment::new(&d, &input)
                .unwrap()
                .planned_heap_bytes()
                .unwrap();
            let before = snapshot(&c, &b);
            let count = full + 1;
            let exact = heap
                + usize::from(count > c.sequence.pair_capacity())
                    * count
                    * size_of::<ProvenancedSetupFragment>()
                + usize::from(count > c.receipts.capacity()) * count * size_of::<Entry>();
            b.try_set_limit(b.charged() + exact).unwrap();
            assert!(matches!(
                c.finish_with(
                    c.state.preview_fragment(obs, scope()),
                    Some(scope()),
                    Some(Source {
                        data: &d,
                        pieces: &pieces
                    }),
                    Some(heap),
                    &mut b,
                    |_| panic!("exact-growth fallback reached builder")
                ),
                Err(AdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    ..
                })
            ));
            assert!(snapshot(&c, &b) == before);
            b.try_set_limit(1 << 20).unwrap();
            c.append(obs, scope(), &d, &pieces, &mut b).unwrap();
            assert_eq!(b.charged(), inventory(&c));
        }
    }
    #[test]
    fn planned_and_actual_growth_peaks_are_checked_before_old_slot_retirement() {
        let (mut c, mut b) = seeded(1, 1);
        let d = data();
        let pieces = pieces();
        let obs = observation(11);
        let input = [SetupProvenanceInput {
            observation: obs,
            text_len: 4,
            pieces: &pieces,
        }];
        let heap = PreparedSetupFragment::new(&d, &input)
            .unwrap()
            .planned_heap_bytes();
        let p = plan::<()>(
            1,
            c.sequence.pair_capacity(),
            1,
            c.receipts.capacity(),
            4,
            Some(4),
            heap,
        )
        .unwrap();
        let before = snapshot(&c, &b);
        b.try_set_limit(b.charged() + p.planned - p.retired)
            .unwrap();
        assert!(matches!(
            c.finish_with(
                c.state.preview_fragment(obs, scope()),
                Some(scope()),
                Some(Source {
                    data: &d,
                    pieces: &pieces
                }),
                heap,
                &mut b,
                |_| panic!("used final instead of peak")
            ),
            Err(AdmissionError::BudgetExhausted {
                phase: AdmissionPhase::Preflight,
                ..
            })
        ));
        assert!(snapshot(&c, &b) == before);
        b.try_set_limit(b.charged() + p.planned).unwrap();
        let actual = std::cell::Cell::new(0);
        let make = |p: Plan| {
            let pair = fresh_pair(&d, obs, &pieces);
            let out = Built {
                source: Some(&d),
                pair: Some(pair),
                pairs: slots(p.pair_slots.map(|n| n + 1))?,
                receipts: slots(p.receipt_slots)?,
            };
            let pair = out.pair.as_ref().unwrap();
            let h = pair.fragment().storage_inventory().text_capacity()
                + pair.provenance().fragment_capacity()
                    * size_of::<crate::SetupProvenanceFragment>()
                + pair.provenance().piece_capacity() * size_of::<crate::SetupProvenancePiece>();
            actual.set(
                h + out.pairs.capacity() * size_of::<ProvenancedSetupFragment>()
                    + out.receipts.capacity() * size_of::<Receipt>(),
            );
            Ok(out)
        };
        let e = c
            .finish_with(
                c.state.preview_fragment(obs, scope()),
                Some(scope()),
                Some(Source {
                    data: &d,
                    pieces: &pieces,
                }),
                heap,
                &mut b,
                make,
            )
            .unwrap_err();
        assert!(actual.get() > p.planned);
        assert!(actual.get() - p.retired <= p.planned);
        assert!(
            matches!(e,AdmissionError::BudgetExhausted {phase:AdmissionPhase::ActualCapacity,limit,charged,requested:Some(n),overflowed:false} if limit==before.charge+p.planned && charged==before.charge && n==actual.get())
        );
        assert!(snapshot(&c, &b) == before);
        b.try_set_limit(1 << 20).unwrap();
        c.finish_with(
            c.state.preview_fragment(obs, scope()),
            Some(scope()),
            Some(Source {
                data: &d,
                pieces: &pieces,
            }),
            heap,
            &mut b,
            make,
        )
        .unwrap();
        assert_eq!(b.charged(), before.charge + actual.get() - p.retired);
        assert_eq!(c.managed_bytes(), Some(inventory(&c)));
        assert_eq!(b.charged(), inventory(&c));
    }
    #[test]
    fn every_private_allocation_failure_drops_all_output_and_restores_prior_owner() {
        let (mut c, mut b) = seeded(1, 1);
        let d = data();
        let pieces = pieces();
        let obs = observation(11);
        let input = [SetupProvenanceInput {
            observation: obs,
            text_len: 4,
            pieces: &pieces,
        }];
        let heap = PreparedSetupFragment::new(&d, &input)
            .unwrap()
            .planned_heap_bytes();
        for stage in 0..4 {
            let before = snapshot(&c, &b);
            let e = c
                .finish_with(
                    c.state.preview_fragment(obs, scope()),
                    Some(scope()),
                    Some(Source {
                        data: &d,
                        pieces: &pieces,
                    }),
                    heap,
                    &mut b,
                    |p| {
                        if stage < 2 {
                            let cause = Vec::<u8>::new().try_reserve_exact(usize::MAX).unwrap_err();
                            return Err(AdmissionError::Pair(if stage == 0 {
                                ProvenancedSetupAdmissionError::Provenance(
                                    crate::SetupProvenanceAdmissionError::Allocation(cause),
                                )
                            } else {
                                ProvenancedSetupAdmissionError::PayloadAllocation(cause)
                            }));
                        }
                        let _pair = fresh_pair(&d, obs, &pieces);
                        // Keep the replacement pair backing live through the
                        // later receipt-allocation refusal, not just its setup.
                        let _pair_slots: Option<Vec<ProvenancedSetupFragment>> = if stage == 3 {
                            Some(slots(p.pair_slots)?)
                        } else {
                            None
                        };
                        let cause = if stage == 2 {
                            Vec::<ProvenancedSetupFragment>::new()
                                .try_reserve_exact(usize::MAX)
                                .unwrap_err()
                        } else {
                            Vec::<Receipt>::new()
                                .try_reserve_exact(usize::MAX)
                                .unwrap_err()
                        };
                        Err(AdmissionError::Allocation(cause))
                    },
                )
                .unwrap_err();
            match e {
                AdmissionError::Pair(ProvenancedSetupAdmissionError::PayloadAllocation(cause))
                | AdmissionError::Pair(ProvenancedSetupAdmissionError::Provenance(
                    crate::SetupProvenanceAdmissionError::Allocation(cause),
                ))
                | AdmissionError::Allocation(cause) => assert!(!cause.to_string().is_empty()),
                _ => panic!("unexpected refusal"),
            }
            assert!(snapshot(&c, &b) == before);
        }
    }
    #[test]
    fn replacement_slots_refuse_short_prefilled_and_unrequested_buffers() {
        for spare in [false, true] {
            let (mut c, mut b) = seeded(if spare { 4 } else { 1 }, if spare { 4 } else { 1 });
            let d = data();
            let pieces = pieces();
            let obs = observation(11);
            let input = [SetupProvenanceInput {
                observation: obs,
                text_len: 4,
                pieces: &pieces,
            }];
            let heap = PreparedSetupFragment::new(&d, &input)
                .unwrap()
                .planned_heap_bytes();
            for kind in 0..4 {
                let before = snapshot(&c, &b);
                let e = c
                    .finish_with(
                        c.state.preview_fragment(obs, scope()),
                        Some(scope()),
                        Some(Source {
                            data: &d,
                            pieces: &pieces,
                        }),
                        heap,
                        &mut b,
                        |p| {
                            let mut out = built(p, Some(fresh_pair(&d, obs, &pieces)), Some(&d))?;
                            if kind < 2 {
                                if kind == 0 {
                                    out.pairs =
                                        slots(Some(if spare { 1 } else { p.pair_count - 1 }))?;
                                } else {
                                    out.receipts =
                                        slots(Some(if spare { 1 } else { p.receipt_count - 1 }))?;
                                }
                            } else if kind == 2 {
                                if spare {
                                    out.pairs = slots(Some(1))?;
                                }
                                out.pairs.push(out.pair.take().unwrap());
                            } else {
                                if spare {
                                    out.receipts = slots(Some(1))?;
                                }
                                out.receipts.push(
                                    Receipt {
                                        event: candidate_event(obs),
                                        scope: Some(scope()),
                                        before: 4,
                                        after: 8,
                                        pair_ordinal: Some(1),
                                    }
                                    .into(),
                                );
                            }
                            Ok(out)
                        },
                    )
                    .unwrap_err();
                assert!(matches!(e, AdmissionError::InconsistentBuild));
                assert!(snapshot(&c, &b) == before);
            }
        }
    }
    fn candidate_event(obs: SetupPacketObservation) -> SetupStreamEvent {
        JoinState::new(7).preview_fragment(obs, scope()).event()
    }
    #[test]
    fn post_build_validation_is_load_bearing_for_all_four_pair_guards() {
        for kind in 0..4 {
            let mut b = ManagedBudget::new(1 << 20);
            let mut c = MappedCandidate::admit(7, &mut b).unwrap();
            let raw = if kind == 3 {
                b"\x0e\0\0\0".as_slice()
            } else {
                b"\x0e\0\0\0X:a;".as_slice()
            };
            let spans = [raw];
            let d = Format1Data::new(&spans).unwrap();
            let mut obs = observation(10);
            obs.text_span = Span::new(40, d.text_len(), 80);
            let pieces = [SetupSourcePiece {
                packet_span: obs.text_span.unwrap(),
                block: None,
            }];
            let input = [SetupProvenanceInput {
                observation: obs,
                text_len: d.text_len(),
                pieces: &pieces,
            }];
            let heap = PreparedSetupFragment::new(&d, &input)
                .unwrap()
                .planned_heap_bytes();
            let before = snapshot(&c, &b);
            let e = c
                .finish_with(
                    c.state.preview_fragment(obs, scope()),
                    Some(scope()),
                    Some(Source {
                        data: &d,
                        pieces: &pieces,
                    }),
                    heap,
                    &mut b,
                    |p| {
                        let other = match kind {
                            0 => b"\x0e\0\0\0X:;".as_slice(),
                            1 => b"\x0f\0\0\0X:a;".as_slice(),
                            _ => raw,
                        };
                        let other_spans = [other];
                        let other_data = Format1Data::new(&other_spans).unwrap();
                        let fragment =
                            crate::OwnedSetupFragment::copy_unadmitted(&other_data).unwrap();
                        let provenance = if kind == 3 {
                            crate::setup_provenance::PreparedProvenance::new(&[])
                                .unwrap()
                                .build()
                                .unwrap()
                        } else if kind == 2 {
                            let mut different = obs;
                            different.text_span = Span::new(40, 3, 80);
                            let sp = [SetupSourcePiece {
                                packet_span: different.text_span.unwrap(),
                                block: None,
                            }];
                            crate::setup_provenance::PreparedProvenance::new(&[
                                SetupProvenanceInput {
                                    observation: different,
                                    text_len: 3,
                                    pieces: &sp,
                                },
                            ])
                            .unwrap()
                            .build()
                            .unwrap()
                        } else {
                            crate::setup_provenance::PreparedProvenance::new(&input)
                                .unwrap()
                                .build()
                                .unwrap()
                        };
                        built(
                            p,
                            Some(ProvenancedSetupFragment::from_test_parts(
                                fragment, provenance,
                            )),
                            Some(&d),
                        )
                    },
                )
                .unwrap_err();
            assert!(
                matches!(
                    e,
                    AdmissionError::Pair(ProvenancedSetupAdmissionError::InconsistentBuild)
                ),
                "guard={kind}"
            );
            assert!(snapshot(&c, &b) == before);
        }
    }
    #[test]
    fn post_build_source_observation_geometry_and_bytes_are_all_bound_to_original_input() {
        let (mut c, mut b) = seeded(1, 1);
        let d = data();
        let p = pieces();
        let obs = observation(11);
        let input = [SetupProvenanceInput {
            observation: obs,
            text_len: 4,
            pieces: &p,
        }];
        let heap = PreparedSetupFragment::new(&d, &input)
            .unwrap()
            .planned_heap_bytes();
        let foreign = data();
        let wrong_spans: &[&[u8]] = &[b"\x0e\0\0\0Q:a;"];
        let wrong = Format1Data::new(wrong_spans).unwrap();
        for kind in 0..5 {
            let before = snapshot(&c, &b);
            let e = c
                .finish_with(
                    c.state.preview_fragment(obs, scope()),
                    Some(scope()),
                    Some(Source {
                        data: &d,
                        pieces: &p,
                    }),
                    heap,
                    &mut b,
                    |plan| {
                        let mut observation = obs;
                        let mut pieces = p;
                        if kind == 1 {
                            observation.origin.packet_ordinal = Some(999);
                        }
                        if kind == 2 {
                            pieces[0].block = Some(999);
                        }
                        let data = if kind == 3 { &wrong } else { &d };
                        let pair = fresh_pair(data, observation, &pieces);
                        let source = if kind == 0 {
                            Some(&foreign)
                        } else if kind == 4 {
                            None
                        } else {
                            Some(&d)
                        };
                        built(plan, Some(pair), source)
                    },
                )
                .unwrap_err();
            assert!(matches!(e, AdmissionError::InconsistentBuild));
            assert!(snapshot(&c, &b) == before);
        }
    }
    #[test]
    fn spare_map_capacity_is_reconciled_and_wrong_ledger_retirement_refuses() {
        let (mut c, mut b) = seeded(1, 1);
        let d = data();
        let pieces = pieces();
        let obs = observation(11);
        let input = [SetupProvenanceInput {
            observation: obs,
            text_len: 4,
            pieces: &pieces,
        }];
        let heap = PreparedSetupFragment::new(&d, &input)
            .unwrap()
            .planned_heap_bytes();
        let plan = plan::<()>(
            1,
            c.sequence.pair_capacity(),
            1,
            c.receipts.capacity(),
            4,
            Some(4),
            heap,
        )
        .unwrap();
        let before = snapshot(&c, &b);
        b.try_set_limit(b.charged() + plan.planned).unwrap();
        let make = |p| {
            let map = crate::setup_provenance::PreparedProvenance::new(&input)
                .unwrap()
                .build()
                .unwrap()
                .with_test_spare_capacity(3, 4)
                .unwrap();
            let fragment = crate::OwnedSetupFragment::copy_unadmitted(&d).unwrap();
            built(
                p,
                Some(ProvenancedSetupFragment::from_test_parts(fragment, map)),
                Some(&d),
            )
        };
        assert!(matches!(
            c.finish_with(
                c.state.preview_fragment(obs, scope()),
                Some(scope()),
                Some(Source {
                    data: &d,
                    pieces: &pieces
                }),
                heap,
                &mut b,
                make
            ),
            Err(AdmissionError::BudgetExhausted {
                phase: AdmissionPhase::ActualCapacity,
                ..
            })
        ));
        assert!(snapshot(&c, &b) == before);
        b.try_set_limit(1 << 20).unwrap();
        let mut foreign_budget = ManagedBudget::new(1 << 20);
        assert!(
            matches!(c.finish_with(c.state.preview_fragment(obs,scope()),Some(scope()),Some(Source {data:&d,pieces:&pieces}),heap,&mut foreign_budget,make),Err(AdmissionError::RetirementExceedsCharge {charged:0,requested}) if requested==plan.retired)
        );
        assert!(snapshot(&c, &b) == before);
        assert_eq!(foreign_budget.charged(), 0);
        c.finish_with(
            c.state.preview_fragment(obs, scope()),
            Some(scope()),
            Some(Source {
                data: &d,
                pieces: &pieces,
            }),
            heap,
            &mut b,
            make,
        )
        .unwrap();
        assert_eq!(b.charged(), inventory(&c));
        assert_eq!(c.managed_bytes(), Some(inventory(&c)));
    }
    #[test]
    fn integer_only_count_length_and_peak_overflow_refuse_on_both_widths() {
        assert!(plan::<()>(usize::MAX, usize::MAX, 0, 0, 0, Some(0), Some(0)).is_none());
        assert!(plan::<()>(0, 0, usize::MAX, usize::MAX, 0, None, Some(0)).is_none());
        assert!(plan::<()>(0, 0, 0, 0, usize::MAX, Some(1), Some(0)).is_none());
        assert!(plan::<()>(0, 0, 0, 0, 0, Some(0), None).is_none());
        assert!(plan::<()>(0, 0, 0, 0, 0, Some(0), Some(usize::MAX)).is_none());
        assert!(bytes::<Receipt>(usize::MAX).is_none());
        assert!(bytes::<ProvenancedSetupFragment>(usize::MAX).is_none());
        println!("mapped kernel pointer_bits={}", usize::BITS);
    }
    #[test]
    fn empty_fragments_and_nonappending_events_preserve_receipts_without_fake_data_guards() {
        let mut b = ManagedBudget::new(1 << 20);
        let mut c = MappedCandidate::admit(7, &mut b).unwrap();
        let spans: &[&[u8]] = &[b"\x0e\0", b"\0\0"];
        let empty = Format1Data::new(spans).unwrap();
        for seq in [10, 11] {
            let mut obs = observation(seq);
            obs.text_span = None;
            c.append(obs, scope(), &empty, &[], &mut b).unwrap();
        }
        assert_eq!(c.sequence.pairs().len(), 2);
        assert_eq!(c.sequence.text_len(), 0);
        assert_eq!(
            c.receipts
                .iter()
                .map(|r| (r.pair_ordinal, r.before, r.after))
                .collect::<Vec<_>>(),
            [(Some(0), 0, 0), (Some(1), 0, 0)]
        );
        let mut bad = observation(13);
        bad.raw_csdw = Some([99; 4]);
        bad.text_span = Span::new(0, 999, 999);
        assert_eq!(
            c.append(bad, scope(), &data(), &[], &mut b).unwrap().kind(),
            SetupStreamEventKind::NotJoinable
        );
        assert_eq!(c.sequence.pairs().len(), 2);
        assert_eq!(c.receipts().last().unwrap().pair_ordinal, None);
        assert_eq!(c.receipts().last().unwrap().event.observation(), bad);
        assert_eq!(c.receipts().last().unwrap().scope, Some(scope()));
        assert_eq!(c.managed_bytes(), Some(inventory(&c)));
        assert_eq!(b.charged(), inventory(&c));
    }
}

#[cfg(test)]
mod core_tests;
