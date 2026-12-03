//! Private original-core input preparation under the enclosing text reservation.
use super::*;
use crate::{Format1DataError, setup_provenance::heap_bytes_for_counts};

pub(super) struct TemporaryInputs<'p> {
    pub(super) spans: Vec<&'p [u8]>,
    pub(super) pieces: Vec<SetupSourcePiece>,
}
#[derive(Clone, Copy)]
pub(super) struct InputCounts {
    data_spans: usize,
    text_spans: usize,
    text: usize,
    start: usize,
    end: usize,
    bound: usize,
    prefix: [u8; 4],
}
fn temporary_charge(data: usize, pieces: usize) -> Option<usize> {
    size_of::<TemporaryInputs<'_>>()
        .checked_add(bytes::<&[u8]>(data)?)?
        .checked_add(bytes::<SetupSourcePiece>(pieces)?)
}
impl InputCounts {
    pub(super) fn count(
        packet: CorePacketSource<'_>,
        obs: SetupPacketObservation,
        before: (usize, usize),
    ) -> Result<Self, AdmissionError> {
        let fail = || AdmissionError::InconsistentBuild;
        let overflow = || super::overflow(AdmissionPhase::Preflight, before);
        let mut data_spans = 0usize;
        let mut text_spans = 0usize;
        let mut total = 0usize;
        let mut skip = 4usize;
        for s in packet.data_spans() {
            crate::work_counter::input(1);
            data_spans = data_spans.checked_add(1).ok_or_else(overflow)?;
            total = total.checked_add(s.len()).ok_or_else(overflow)?;
            let n = skip.min(s.len());
            skip -= n;
            if s.len() > n {
                text_spans = text_spans.checked_add(1).ok_or_else(overflow)?;
            }
        }
        if total < 4 {
            return Err(AdmissionError::Data(Format1DataError::ShortData {
                len: total,
            }));
        }
        let info = packet.info();
        let start = usize::try_from(info.ranges.data.start).map_err(|_| fail())?;
        let end = usize::try_from(info.ranges.data.end).map_err(|_| fail())?;
        let bound = usize::try_from(info.header.packet_length()).map_err(|_| fail())?;
        if end.checked_sub(start) != Some(total) {
            return Err(fail());
        }
        let start = start.checked_add(4).ok_or_else(overflow)?;
        let text = total - 4;
        let span = Span::new(start, text, bound).ok_or_else(fail)?;
        let mut prefix = [0; 4];
        for (out, byte) in prefix.iter_mut().zip(packet.data_spans().flatten().take(4)) {
            crate::work_counter::input(1);
            *out = *byte;
        }
        if obs.raw_csdw != Some(prefix)
            || !(obs.text_span == Some(span) || (text == 0 && obs.text_span.is_none()))
        {
            return Err(fail());
        }
        Ok(Self {
            data_spans,
            text_spans,
            text,
            start,
            end,
            bound,
            prefix,
        })
    }
    pub(super) fn text_len(self) -> usize {
        self.text
    }
    pub(super) fn heap(self) -> Option<usize> {
        heap_bytes_for_counts(1, self.text_spans)?.checked_add(self.text)
    }
    pub(super) fn new_owner_peak<E: Mode>(self) -> Option<usize> {
        plan::<E>(0, 0, 0, 0, 0, Some(self.text), self.heap())?
            .planned
            .checked_add(self.temporary()?)
    }
    pub(super) fn temporary(self) -> Option<usize> {
        temporary_charge(self.data_spans, self.text_spans)
    }
}
// No pull past the first excess, and no push may cause uncharged growth.
fn exact_buffer<T>(
    count: usize,
    values: impl Iterator<Item = Result<T, AdmissionError>>,
) -> Result<Vec<T>, AdmissionError> {
    let mut out = Vec::new();
    out.try_reserve_exact(count)
        .map_err(AdmissionError::Allocation)?;
    for value in values {
        crate::work_counter::input(1);
        if out.len() == count || out.len() == out.capacity() {
            return Err(AdmissionError::InconsistentBuild);
        }
        out.push(value?);
    }
    if out.len() != count {
        return Err(AdmissionError::InconsistentBuild);
    }
    Ok(out)
}
impl<'p> TemporaryInputs<'p> {
    pub(super) fn build(
        packet: CorePacketSource<'p>,
        counts: InputCounts,
        _: &BudgetReservation<'_>,
    ) -> Result<Self, AdmissionError> {
        let spans = exact_buffer(counts.data_spans, packet.data_spans().map(Ok))?;
        let data = Format1Data::new(&spans).map_err(AdmissionError::Data)?;
        if data.text_len() != counts.text || data.csdw_bytes() != counts.prefix {
            return Err(AdmissionError::InconsistentBuild);
        }
        let mut offset = counts.start;
        let pieces = exact_buffer(
            counts.text_spans,
            data.text_spans().map(|s| {
                let span = Span::new(offset, s.len(), counts.bound)
                    .ok_or(AdmissionError::InconsistentBuild)?;
                offset = offset
                    .checked_add(s.len())
                    .ok_or(AdmissionError::InconsistentBuild)?;
                Ok(SetupSourcePiece {
                    packet_span: span,
                    block: None,
                })
            }),
        )?;
        if offset != counts.end {
            return Err(AdmissionError::InconsistentBuild);
        }
        Ok(Self { spans, pieces })
    }
    pub(super) fn actual(&self) -> Option<usize> {
        temporary_charge(self.spans.capacity(), self.pieces.capacity())
    }
}

// ONE shared original-source copy/map/capture builder for flat and paged
// storage. No reservation/commit, no receiver or storage policy here.
pub(super) fn build_incoming<'p, E: PacketMode>(
    packet: CorePacketSource<'p>,
    obs: SetupPacketObservation,
    counts: InputCounts,
    reserved: &BudgetReservation<'_>,
    build_inputs: impl FnOnce(
        CorePacketSource<'p>,
        InputCounts,
        &BudgetReservation<'_>,
    ) -> Result<TemporaryInputs<'p>, AdmissionError>,
) -> Result<
    (
        TemporaryInputs<'p>,
        E::Pending<'p>,
        ProvenancedSetupFragment,
    ),
    AdmissionError,
> {
    let inputs = build_inputs(packet, counts, reserved)?;
    if inputs.spans.len() != counts.data_spans || inputs.pieces.len() != counts.text_spans {
        return Err(AdmissionError::InconsistentBuild);
    }
    let data = Format1Data::new(&inputs.spans).map_err(AdmissionError::Data)?;
    let input = [SetupProvenanceInput {
        observation: obs,
        text_len: data.text_len(),
        pieces: &inputs.pieces,
    }];
    let prepared = PreparedSetupFragment::new(&data, &input).map_err(AdmissionError::Pair)?;
    if prepared.planned_heap_bytes() != counts.heap() {
        return Err(AdmissionError::InconsistentBuild);
    }
    let pending = E::capture(Some(packet), reserved)?;
    let pair = prepared.build(&data).map_err(AdmissionError::Pair)?;
    Ok((inputs, pending, pair))
}
pub(super) type Buffers<E> = (Vec<ProvenancedSetupFragment>, Vec<Entry<E>>);
pub(super) fn default_buffers<E: Mode>(p: Plan) -> Result<Buffers<E>, AdmissionError> {
    let built = built_for::<E>(p, None, None)?;
    Ok((built.pairs, built.receipts))
}
// The caller-held receiver stays exclusively borrowed from planning through
// publication. No by-value candidate can contain a ready pointing into itself.
pub(super) struct CoreTextPlan<'s, 'p, E: PacketMode> {
    receiver: &'s mut MappedCandidate<E>,
    packet: CorePacketSource<'p>,
    obs: SetupPacketObservation,
    scope: SetupJoinScope,
    preview: JoinPreview,
    counts: InputCounts,
    planned: Plan,
    peak: usize,
}
pub(super) struct PreparedCoreText<'s, 'p, E: PacketMode> {
    receiver: &'s mut MappedCandidate<E>,
    ready: ValidatedText<'p, E>,
    inputs: TemporaryInputs<'p>,
}
pub(super) struct ReadyCoreText<'s, 'p, E: PacketMode> {
    receiver: &'s mut MappedCandidate<E>,
    ready: ValidatedText<'p, E>,
}
impl<'s, 'p, E: PacketMode> CoreTextPlan<'s, 'p, E> {
    pub(super) fn planned_peak(&self) -> usize {
        self.peak
    }
    // No reservation or commit here: the enclosing owner/index transaction owns
    // the ONE token, and must include this peak before invoking any factory.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn prepare(
        self,
        reserved: &BudgetReservation<'_>,
    ) -> Result<PreparedCoreText<'s, 'p, E>, AdmissionError> {
        self.prepare_with(reserved, TemporaryInputs::build, default_buffers)
    }
    pub(super) fn prepare_with(
        self,
        reserved: &BudgetReservation<'_>,
        build_inputs: impl FnOnce(
            CorePacketSource<'p>,
            InputCounts,
            &BudgetReservation<'_>,
        ) -> Result<TemporaryInputs<'p>, AdmissionError>,
        build_buffers: impl FnOnce(Plan) -> Result<Buffers<E>, AdmissionError>,
    ) -> Result<PreparedCoreText<'s, 'p, E>, AdmissionError> {
        let Self {
            receiver,
            packet,
            obs,
            scope,
            preview,
            counts,
            planned,
            ..
        } = self;
        let (inputs, pending, pair) =
            build_incoming::<E>(packet, obs, counts, reserved, build_inputs)?;
        let data = Format1Data::new(&inputs.spans).map_err(AdmissionError::Data)?;
        let (pairs, receipts) = build_buffers(planned)?;
        let output = Built {
            source: Some(&data),
            pair: Some(pair),
            pairs,
            receipts,
        };
        let op = Transition {
            preview,
            scope: Some(scope),
            source: Some(Source {
                data: &data,
                pieces: &inputs.pieces,
            }),
            heap: counts.heap(),
            packet: Some(packet),
        };
        let ready = receiver.validate_text_build(op, planned, pending, output, reserved)?;
        // validate_text_build leaves no DATA/input-list loan in ready; moving
        // inputs keeps their allocations live for the enclosing combined peak.
        Ok(PreparedCoreText {
            receiver,
            ready,
            inputs,
        })
    }
}
impl<'s, 'p, E: PacketMode> PreparedCoreText<'s, 'p, E> {
    pub(super) fn check_peak(
        &self,
        reserved: &BudgetReservation<'_>,
        other_actual: usize,
    ) -> Result<(), AdmissionError> {
        let temporary = self
            .inputs
            .actual()
            .and_then(|n| n.checked_add(other_actual))
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reserved.before_state()))?;
        self.ready.check_peak(reserved, temporary)
    }
    pub(super) fn views(&self) -> (&MappedCandidate<E>, &ValidatedText<'p, E>) {
        (self.receiver, &self.ready)
    }
    #[cfg(test)]
    pub(super) fn corrupt_receiver_for_test(&mut self) {
        self.ready.receiver = std::ptr::null();
    }
    // ActivationReady already prepays the embedded TemporaryInputs header.
    // Reconcile its BUFFER capacities only, with other staged backings live.
    pub(super) fn check_peak_prepaid_inputs(
        &self,
        reserved: &BudgetReservation<'_>,
        other_actual: usize,
    ) -> Result<(), AdmissionError> {
        let temporary = self
            .inputs
            .actual()
            .and_then(|n| n.checked_sub(size_of::<TemporaryInputs<'_>>()))
            .and_then(|n| n.checked_add(other_actual))
            .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reserved.before_state()))?;
        self.ready.check_peak(reserved, temporary)
    }
    // Called after the combined actual-peak check. Inputs end BEFORE the single
    // enclosing commit; ready/receiver controls must be prepaid by that owner.
    pub(super) fn finish(self) -> Result<ReadyCoreText<'s, 'p, E>, AdmissionError> {
        self.receiver.validate_text_receiver(&self.ready)?;
        let Self {
            receiver,
            ready,
            inputs,
        } = self;
        drop(inputs);
        Ok(ReadyCoreText { receiver, ready })
    }
}
#[cfg(test)]
impl PreparedCoreText<'_, '_, CorePayload> {
    pub(super) fn corrupt_pending_for_test(&mut self) {
        self.ready.pending = payload::PendingCore::NoPacketInfo;
    }
}
#[cfg_attr(not(test), allow(dead_code))]
impl<E: PacketMode> ReadyCoreText<'_, '_, E> {
    pub(super) fn retained_bytes(&self) -> usize {
        self.ready.actual
    }
    pub(super) fn retired_bytes(&self) -> usize {
        self.ready.plan.retired
    }
    // Only after the enclosing commit and all-target validation. No source
    // re-read, allocation, fallible callback, or second ledger operation.
    pub(super) fn apply(self) -> SetupStreamEvent {
        self.receiver.apply_text(self.ready)
    }
}

impl<E: PacketMode> MappedCandidate<E> {
    /// Supplied observation remains unqualified; only physical inputs are derived.
    pub(crate) fn append_core_packet(
        &mut self,
        packet: CorePacketSource<'_>,
        obs: SetupPacketObservation,
        scope: SetupJoinScope,
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        self.append_core_with(
            packet,
            obs,
            scope,
            budget,
            TemporaryInputs::build,
            default_buffers,
        )
    }
    pub(super) fn append_core_with<'p>(
        &mut self,
        packet: CorePacketSource<'p>,
        obs: SetupPacketObservation,
        scope: SetupJoinScope,
        budget: &mut ManagedBudget,
        build_inputs: impl FnOnce(
            CorePacketSource<'p>,
            InputCounts,
            &BudgetReservation<'_>,
        ) -> Result<TemporaryInputs<'p>, AdmissionError>,
        build_buffers: impl FnOnce(Plan) -> Result<Buffers<E>, AdmissionError>,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        self.append_core_staged(
            packet,
            obs,
            scope,
            budget,
            build_inputs,
            build_buffers,
            |_, _, _| Ok(()),
        )
    }
    // Closed internal staging point: only prepaid controls may publish after the
    // text commit. Ready source/receipt validation precedes this callback.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn append_core_staged<'p>(
        &mut self,
        packet: CorePacketSource<'p>,
        obs: SetupPacketObservation,
        scope: SetupJoinScope,
        budget: &mut ManagedBudget,
        build_inputs: impl FnOnce(
            CorePacketSource<'p>,
            InputCounts,
            &BudgetReservation<'_>,
        ) -> Result<TemporaryInputs<'p>, AdmissionError>,
        build_buffers: impl FnOnce(Plan) -> Result<Buffers<E>, AdmissionError>,
        stage: impl FnOnce(
            &Self,
            &ValidatedText<'p, E>,
            &BudgetReservation<'_>,
        ) -> Result<(), AdmissionError>,
    ) -> Result<SetupStreamEvent, AdmissionError> {
        E::preflight(Some(packet), obs, false)?;
        let preview = self.state.preview_fragment(obs, scope);
        if !preview.appends_text() {
            return self.finish(
                Transition {
                    preview,
                    scope: Some(scope),
                    source: None,
                    heap: Some(0),
                    packet: Some(packet),
                },
                budget,
                |p| built_for(p, None, None),
            );
        }
        let before = (budget.limit(), budget.charged());
        let plan = self.plan_core_text(packet, obs, scope, before)?;
        let reserved = budget
            .reserve(plan.planned_peak())
            .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
        let prepared = plan.prepare_with(&reserved, build_inputs, build_buffers)?;
        prepared.check_peak(&reserved, 0)?;
        let ready = prepared.finish()?;
        stage(ready.receiver, &ready.ready, &reserved)?;
        ready.receiver.commit_text(ready.ready, reserved)
    }
    pub(super) fn plan_core_text<'s, 'p>(
        &'s mut self,
        packet: CorePacketSource<'p>,
        obs: SetupPacketObservation,
        scope: SetupJoinScope,
        before: (usize, usize),
    ) -> Result<CoreTextPlan<'s, 'p, E>, AdmissionError> {
        E::preflight(Some(packet), obs, false)?;
        let preview = self.state.preview_fragment(obs, scope);
        if !preview.appends_text() {
            return Err(AdmissionError::InconsistentBuild);
        }
        let counts = InputCounts::count(packet, obs, before)?;
        let planned = plan::<E>(
            self.sequence.pairs.len(),
            self.sequence.pairs.capacity(),
            self.receipts.len(),
            self.receipts.capacity(),
            self.sequence.text_len,
            Some(counts.text),
            counts.heap(),
        )
        .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
        let peak = counts
            .temporary()
            .and_then(|n| n.checked_add(planned.planned))
            .ok_or_else(|| overflow(AdmissionPhase::Preflight, before))?;
        Ok(CoreTextPlan {
            receiver: self,
            packet,
            obs,
            scope,
            preview,
            counts,
            planned,
            peak,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn temporary_counts_overflow_and_exact_buffers_refuse_without_growth() {
        assert_eq!(
            temporary_charge(0, 0),
            Some(size_of::<TemporaryInputs<'_>>())
        );
        assert_eq!(
            temporary_charge(2, 3),
            Some(
                size_of::<TemporaryInputs<'_>>()
                    + 2 * size_of::<&[u8]>()
                    + 3 * size_of::<SetupSourcePiece>()
            )
        );
        assert!(temporary_charge(usize::MAX, 0).is_none());
        assert!(temporary_charge(0, usize::MAX).is_none());
        let d = usize::MAX / size_of::<&[u8]>();
        assert!(temporary_charge(d, 0).is_none()); // inline addition, without huge allocation
        assert!(matches!(
            exact_buffer::<u8>(usize::MAX, std::iter::empty()),
            Err(AdmissionError::Allocation(_))
        ));
        assert!(matches!(
            exact_buffer::<u8>(2, [Ok(1)].into_iter()),
            Err(AdmissionError::InconsistentBuild)
        ));
        let pulls = std::cell::Cell::new(0);
        let result = exact_buffer(
            1,
            (0..4).map(|n| {
                pulls.set(pulls.get() + 1);
                Ok(n)
            }),
        );
        assert!(matches!(result, Err(AdmissionError::InconsistentBuild)));
        assert_eq!(pulls.get(), 2);
        println!("atomic temporary pointer_bits={}", usize::BITS);
    }
}
