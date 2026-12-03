//! Fixed receipt-associated diagnostic summaries; never a per-packet archive.
use super::*;
use crate::{SetupPacketOrigin, core_evidence::OwnedCoreEvidence};
use irig106_core::Authorization;
use std::fmt;

pub(crate) type HostCandidate = MappedCandidate<HostPayload>;
#[derive(Debug)]
pub(crate) struct HostPayload(pub(super) CorePayload);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OrdinaryClass {
    OtherChannel,
    UnknownChannel,
    PreStart,
    PostStop,
    /// Accounting fallback, not a new joining or validity verdict.
    OtherUnchanged,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LossClass {
    SkippedBeforePacket,
    UnconfirmedSize,
    UnreadableChannel,
    UnreadableSequence,
}
#[derive(Clone, Copy, Eq, PartialEq)]
struct ExactCount {
    value: u64,
    overflowed: bool,
}
impl ExactCount {
    const fn new() -> Self {
        Self {
            value: 0,
            overflowed: false,
        }
    }
    fn add(&mut self, n: u64) {
        if let Some(next) = self.value.checked_add(n) {
            self.value = next;
        } else {
            self.overflowed = true;
        }
    }
    fn known(self) -> Option<u64> {
        (!self.overflowed).then_some(self.value)
    }
}
impl fmt::Debug for ExactCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExactCount")
            .field("known", &self.known())
            .field("overflowed", &self.overflowed)
            .finish()
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Counter {
    count: ExactCount,
    first: Option<SetupPacketOrigin>,
    last: Option<SetupPacketOrigin>,
}
impl Counter {
    const fn new() -> Self {
        Self {
            count: ExactCount::new(),
            first: None,
            last: None,
        }
    }
    fn record(&mut self, origin: SetupPacketOrigin) {
        self.count.add(1);
        if self.first.is_none() {
            self.first = Some(origin);
        }
        self.last = Some(origin);
    }
    pub(crate) fn count(&self) -> Option<u64> {
        self.count.known()
    }
    pub(crate) fn first(&self) -> Option<SetupPacketOrigin> {
        self.first
    }
    pub(crate) fn last(&self) -> Option<SetupPacketOrigin> {
        self.last
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Summary {
    ordinary: [Counter; 5],
    loss: [Counter; 4],
    recovered_bytes: ExactCount,
    unavailable_sideband: bool,
}
impl Summary {
    pub(super) const fn new() -> Self {
        Self {
            ordinary: [Counter::new(); 5],
            loss: [Counter::new(); 4],
            recovered_bytes: ExactCount::new(),
            unavailable_sideband: false,
        }
    }
    pub(crate) fn ordinary(&self, class: OrdinaryClass) -> &Counter {
        &self.ordinary[class as usize]
    }
    pub(crate) fn loss(&self, class: LossClass) -> &Counter {
        &self.loss[class as usize]
    }
    pub(crate) fn recovered_bytes(&self) -> Option<u64> {
        self.recovered_bytes.known()
    }
    pub(crate) fn sideband_unavailable(&self) -> bool {
        self.unavailable_sideband
    }
    pub(super) fn record(
        &mut self,
        before: JoinState,
        after: JoinState,
        event: SetupStreamEvent,
        packet: Option<CorePacketSource<'_>>,
    ) {
        let obs = event.observation();
        let class = if event.kind() == SetupStreamEventKind::OtherChannel {
            Some(OrdinaryClass::OtherChannel)
        } else if obs.fields.channel.is_none() {
            Some(OrdinaryClass::UnknownChannel)
        } else if event.kind() == SetupStreamEventKind::BeforeFirstFragment {
            Some(OrdinaryClass::PreStart)
        } else if before.first_stop().is_some() && before == after {
            Some(OrdinaryClass::PostStop)
        } else if before == after
            && !matches!(
                event.kind(),
                SetupStreamEventKind::Started | SetupStreamEventKind::Joined
            )
        {
            // Account for every other unretained no-text event, without
            // assigning a new joining or validity meaning to its context.
            Some(OrdinaryClass::OtherUnchanged)
        } else {
            None
        };
        self.record_parts(class, obs, packet);
    }
    pub(super) fn record_pending(
        &mut self,
        obs: SetupPacketObservation,
        packet: Option<CorePacketSource<'_>>,
    ) {
        self.record_parts(
            Some(if obs.fields.channel.is_none() {
                OrdinaryClass::UnknownChannel
            } else {
                OrdinaryClass::PreStart
            }),
            obs,
            packet,
        );
    }
    fn record_parts(
        &mut self,
        class: Option<OrdinaryClass>,
        obs: SetupPacketObservation,
        packet: Option<CorePacketSource<'_>>,
    ) {
        if let Some(class) = class {
            self.ordinary[class as usize].record(obs.origin);
        }
        // Loss is an independent dimension, never merged away by routing class.
        if obs.fields.channel.is_none() {
            self.loss[LossClass::UnreadableChannel as usize].record(obs.origin);
        }
        if obs.fields.sequence.is_none() {
            self.loss[LossClass::UnreadableSequence as usize].record(obs.origin);
        }
        if let Some(packet) = packet {
            let info = packet.info();
            if info.recovered_bytes != 0 {
                self.loss[LossClass::SkippedBeforePacket as usize].record(obs.origin);
                self.recovered_bytes.add(info.recovered_bytes);
            }
            if matches!(info.admission.authorization, Authorization::Unconfirmed(_)) {
                self.loss[LossClass::UnconfirmedSize as usize].record(obs.origin);
            }
        } else {
            self.unavailable_sideband = true;
        }
    }
}
impl HostPayload {
    pub(crate) fn info(&self) -> Option<&OwnedCoreEvidence> {
        match &self.0 {
            CorePayload::Packet(info) => Some(info),
            CorePayload::NoPacketInfo => None,
        }
    }
}
pub(crate) struct TextSummary<'a> {
    entry: &'a Entry<HostPayload>,
    witnesses: &'a [Option<TransitionWitness<HostPayload>>; 3],
    pair_count: usize,
    closed: bool,
}
impl TextSummary<'_> {
    pub(crate) fn receipt(&self) -> &Receipt {
        &self.entry.receipt
    }
    pub(crate) fn summary(&self) -> &Summary {
        &self.entry.summary
    }
    pub(crate) fn label(&self) -> &'static str {
        "receipt summary; not complete per-packet provenance"
    }
    // Only a later successful text receipt closes this interval; not INT-045 closure.
    pub(crate) fn interval_closed(&self) -> bool {
        self.closed
    }
    pub(super) fn witnesses(
        &self,
    ) -> impl std::iter::FusedIterator<Item = &TransitionWitness<HostPayload>> {
        self.witnesses
            .iter()
            .flatten()
            .filter(|w| w.pair_count == self.pair_count)
    }
}
impl fmt::Debug for TextSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TextSummary")
            .field("label", &self.label())
            .field("pair_count", &self.pair_count)
            .field("closed", &self.closed)
            .field("witness_count", &self.witnesses().count())
            .field("summary", &self.entry.summary)
            .finish()
    }
}
impl MappedCandidate<HostPayload> {
    pub(crate) fn admit_host(
        channel: u16,
        budget: &mut ManagedBudget,
    ) -> Result<Self, AdmissionError> {
        Self::admit_typed(channel, budget)
    }
    pub(crate) fn text_summaries(&self) -> impl std::iter::FusedIterator<Item = TextSummary<'_>> {
        self.receipts
            .iter()
            .enumerate()
            .map(|(i, entry)| TextSummary {
                entry,
                witnesses: &self.witnesses,
                pair_count: i + 1,
                closed: i + 1 < self.receipts.len(),
            })
    }
}
impl Mode for HostPayload {
    type Summary = Summary;
    type Pending<'p> = payload::PendingCore<'p>;
    fn empty_summary() -> Summary {
        Summary::new()
    }
    fn record_summary(
        s: &mut Summary,
        b: JoinState,
        a: JoinState,
        e: SetupStreamEvent,
        p: Option<CorePacketSource<'_>>,
    ) {
        s.record(b, a, e, p)
    }
    fn preflight(
        p: Option<CorePacketSource<'_>>,
        o: SetupPacketObservation,
        t: bool,
    ) -> Result<(), AdmissionError> {
        CorePayload::preflight(p, o, t)
    }
    fn check_text(
        p: Option<CorePacketSource<'_>>,
        s: Source<'_, '_, '_>,
        o: SetupPacketObservation,
    ) -> Result<(), AdmissionError> {
        CorePayload::check_text(p, s, o)
    }
    fn capture<'p>(
        p: Option<CorePacketSource<'p>>,
        r: &BudgetReservation<'_>,
    ) -> Result<Self::Pending<'p>, AdmissionError> {
        CorePayload::capture(p, r)
    }
    fn validate(
        p: &Self::Pending<'_>,
        s: Option<CorePacketSource<'_>>,
        o: SetupPacketObservation,
        t: bool,
    ) -> Result<(), AdmissionError> {
        CorePayload::validate(p, s, o, t)
    }
    fn finish(p: Self::Pending<'_>) -> Self {
        Self(CorePayload::finish(p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn obs(
        channel: Option<u16>,
        sequence: Option<u8>,
        offset: Option<u64>,
    ) -> SetupPacketObservation {
        SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: Some(3),
                input: Some(5),
                packet_ordinal: Some(7),
                packet_offset: offset,
            },
            fields: crate::SetupJoinFields {
                channel,
                data_type: Some(1),
                sequence,
                format: Some(false),
                rccver: Some(14),
            },
            raw_csdw: None,
            text_span: None,
        }
    }
    #[test]
    fn fixed_counter_preserves_unavailable_and_zero_endpoints_and_never_wraps() {
        let mut c = Counter::new();
        let a = obs(None, None, None).origin;
        let b = obs(None, None, Some(0)).origin;
        c.record(a);
        c.record(b);
        assert_eq!(c.count(), Some(2));
        assert_eq!(c.first(), Some(a));
        assert_eq!(c.last(), Some(b));
        c.count.value = u64::MAX;
        c.record(b);
        assert_eq!(c.count(), None);
        assert!(c.count.overflowed);
        assert_eq!(c.first(), Some(a));
        let mut bytes = ExactCount::new();
        bytes.add(u64::MAX);
        assert_eq!(bytes.known(), Some(u64::MAX));
        bytes.add(1);
        assert_eq!(bytes.known(), None);
        bytes.add(0);
        assert_eq!(bytes.known(), None);
        let debug = format!("{bytes:?}");
        assert!(debug.contains("known: None"));
        assert!(!debug.contains(&u64::MAX.to_string()));
    }
    #[test]
    fn routing_and_possible_loss_are_separate_without_inventing_missing_core_facts() {
        let mut summary = Summary::new();
        let state = JoinState::new(7);
        for o in [
            obs(Some(8), Some(10), Some(90)),
            obs(None, None, None),
            obs(Some(7), Some(0), Some(0)),
        ] {
            let p = state.preview_intervening(o);
            summary.record(state, p.state(), p.event(), None);
        }
        assert_eq!(
            summary.ordinary(OrdinaryClass::OtherChannel).count(),
            Some(1)
        );
        assert_eq!(
            summary.ordinary(OrdinaryClass::UnknownChannel).count(),
            Some(1)
        );
        assert_eq!(summary.ordinary(OrdinaryClass::PreStart).count(), Some(1));
        assert_eq!(summary.ordinary(OrdinaryClass::PostStop).count(), Some(0));
        assert_eq!(summary.loss(LossClass::UnreadableChannel).count(), Some(1));
        assert_eq!(summary.loss(LossClass::UnreadableSequence).count(), Some(1));
        assert_eq!(
            summary
                .loss(LossClass::UnreadableChannel)
                .first()
                .unwrap()
                .packet_offset,
            None
        );
        assert_eq!(summary.loss(LossClass::UnconfirmedSize).count(), Some(0));
        assert_eq!(
            summary.loss(LossClass::SkippedBeforePacket).count(),
            Some(0)
        );
        assert!(summary.sideband_unavailable());
        // Missing sideband is not a known zero physical-loss finding.
        assert_eq!(summary.recovered_bytes(), Some(0));
    }
}

#[cfg(test)]
mod independent_field_tests {
    use super::*;
    #[test]
    fn unreadable_channel_and_sequence_are_independent_and_some_zero_is_readable() {
        for channel in [None, Some(0)] {
            for sequence in [None, Some(0)] {
                let o = SetupPacketObservation {
                    origin: SetupPacketOrigin {
                        recording: Some(0),
                        input: Some(0),
                        packet_ordinal: Some(0),
                        packet_offset: Some(0),
                    },
                    fields: crate::SetupJoinFields {
                        channel,
                        sequence,
                        data_type: Some(17),
                        format: None,
                        rccver: None,
                    },
                    raw_csdw: None,
                    text_span: None,
                };
                let state = JoinState::new(7);
                let p = state.preview_intervening(o);
                let mut s = Summary::new();
                s.record(state, p.state(), p.event(), None);
                assert_eq!(
                    s.loss(LossClass::UnreadableChannel).count(),
                    Some(u64::from(channel.is_none()))
                );
                assert_eq!(
                    s.loss(LossClass::UnreadableSequence).count(),
                    Some(u64::from(sequence.is_none()))
                );
                assert_eq!(
                    s.ordinary(OrdinaryClass::UnknownChannel).count(),
                    Some(u64::from(channel.is_none()))
                );
                assert_eq!(
                    s.ordinary(OrdinaryClass::OtherChannel).count(),
                    Some(u64::from(channel.is_some()))
                );
                if sequence.is_none() {
                    assert_eq!(
                        s.loss(LossClass::UnreadableSequence).first(),
                        Some(o.origin)
                    );
                }
                assert_eq!(s.loss(LossClass::UnconfirmedSize).count(), Some(0));
                assert_eq!(s.loss(LossClass::SkippedBeforePacket).count(), Some(0));
            }
        }
    }
}

#[cfg(test)]
mod exhaustiveness_tests {
    use super::*;
    #[test]
    fn every_unchanged_no_text_or_other_event_selects_one_accounting_class() {
        const CLASSES: [OrdinaryClass; 5] = [
            OrdinaryClass::OtherChannel,
            OrdinaryClass::UnknownChannel,
            OrdinaryClass::PreStart,
            OrdinaryClass::PostStop,
            OrdinaryClass::OtherUnchanged,
        ];
        fn observation(
            channel: Option<u16>,
            kind: Option<u8>,
            sequence: Option<u8>,
            format: Option<bool>,
        ) -> SetupPacketObservation {
            SetupPacketObservation {
                origin: SetupPacketOrigin {
                    recording: Some(1),
                    input: Some(2),
                    packet_ordinal: Some(3),
                    packet_offset: Some(0),
                },
                fields: crate::SetupJoinFields {
                    channel,
                    data_type: kind,
                    sequence,
                    format,
                    rccver: Some(14),
                },
                raw_csdw: None,
                text_span: None,
            }
        }
        let scope = SetupJoinScope {
            same_reviewed_binding: Some(true),
            same_candidate_phase: Some(true),
        };
        let empty = JoinState::new(7);
        let started = empty
            .preview_fragment(observation(Some(7), Some(1), Some(10), Some(false)), scope)
            .state();
        let blocked = started
            .preview_fragment(
                observation(Some(7), Some(1), Some(11), Some(false)),
                SetupJoinScope {
                    same_candidate_phase: None,
                    ..scope
                },
            )
            .state();
        let stopped = started
            .preview_intervening(observation(Some(7), Some(17), Some(11), Some(false)))
            .state();
        let mut examined = 0;
        for before in [empty, started, blocked, stopped] {
            for channel in [None, Some(7), Some(8)] {
                for kind in [None, Some(1), Some(17)] {
                    for sequence in [None, Some(10), Some(11), Some(12)] {
                        for format in [None, Some(false)] {
                            for binding in [None, Some(true)] {
                                for phase in [None, Some(true)] {
                                    let o = observation(channel, kind, sequence, format);
                                    let s = SetupJoinScope {
                                        same_reviewed_binding: binding,
                                        same_candidate_phase: phase,
                                    };
                                    for p in [
                                        before.preview_intervening(o),
                                        before.preview_fragment(o, s),
                                    ] {
                                        if p.event().kind() == SetupStreamEventKind::OtherChannel
                                            || (!p.appends_text() && before == p.state())
                                        {
                                            let mut summary = Summary::new();
                                            summary.record(before, p.state(), p.event(), None);
                                            let counts = CLASSES
                                                .map(|c| summary.ordinary(c).count().unwrap());
                                            assert_eq!(
                                                counts.iter().sum::<u64>(),
                                                1,
                                                "event={:?}, input={o:?}",
                                                p.event()
                                            );
                                            assert_eq!(
                                                counts.iter().filter(|&&n| n == 1).count(),
                                                1
                                            );
                                            for class in CLASSES {
                                                let counter = summary.ordinary(class);
                                                if counter.count() == Some(1) {
                                                    assert_eq!(counter.first(), Some(o.origin));
                                                    assert_eq!(counter.last(), Some(o.origin));
                                                }
                                            }
                                            examined += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(examined > 1000);
    }
}
