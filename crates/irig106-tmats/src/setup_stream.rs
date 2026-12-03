//! One explicit channel/candidate, owned text and bounded scalar source witnesses.
use crate::{
    BudgetExhausted, Format1Data, ManagedBudget, OwnedSetupFragment, OwnedSetupFragments,
    SetupFragmentsAdmissionError, SetupJoinCheck, SetupJoinContext, SetupJoinFields,
    SetupJoinVerdict, Span, check_setup_join,
};
use std::{fmt, mem::size_of};

/// Caller-supplied opaque recording/input keys and original packet position.
/// No path hashing, fabricated zero, sorting or source authentication occurs.
/// The numeric keys are application identities, not IRIG wire-code definitions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupPacketOrigin {
    pub recording: Option<u64>,
    pub input: Option<u64>,
    pub packet_ordinal: Option<u64>,
    pub packet_offset: Option<u64>,
}
/// Owned scalar observation, with no references, heap objects or core block owners.
/// This is NOT full PacketInfo: core trust/integrity/other facts remain separately
/// owed. text_span is host-supplied PACKET-relative CSDW-stripped text bounds;
/// no fixed header length is inferred. Missing origin fields stay unavailable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupPacketObservation {
    pub origin: SetupPacketOrigin,
    pub fields: SetupJoinFields,
    pub raw_csdw: Option<[u8; 4]>,
    pub text_span: Option<Span>,
}
/// Host-proved applicability/phase assertions. Interruption evidence comes from
/// the stream, never a caller override of its known same-channel observations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupJoinScope {
    pub same_reviewed_binding: Option<bool>,
    pub same_candidate_phase: Option<bool>,
}
/// No event classifies completeness, leading loss, a record split or governance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SetupStreamEventKind {
    Started,
    Joined,
    OtherChannel,
    BeforeFirstFragment,
    Interrupted,
    NotJoinable,
    Unavailable,
}
/// Returned by value so a host can retain the unchanged source witness.
/// Retained event/history storage outside this stream must also be charged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupStreamEvent {
    kind: SetupStreamEventKind,
    observation: SetupPacketObservation,
    check: Option<SetupJoinCheck>,
}
impl SetupStreamEvent {
    pub fn kind(self) -> SetupStreamEventKind {
        self.kind
    }
    pub fn observation(self) -> SetupPacketObservation {
        self.observation
    }
    pub fn check(self) -> Option<SetupJoinCheck> {
        self.check
    }
}
#[derive(Debug)]
pub enum SetupStreamAdmissionError {
    BudgetExhausted(BudgetExhausted),
    Fragment(SetupFragmentsAdmissionError),
    PrefixMismatch { reported: [u8; 4], actual: [u8; 4] },
    TextLengthMismatch { reported: usize, actual: usize },
}

// Prospective scalar transitions only. Host facts are not authenticated here.
// Private fields prevent attaching a fabricated joined history to a source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct JoinState {
    channel: u16,
    first: Option<SetupPacketObservation>,
    last: Option<SetupPacketObservation>,
    first_stop: Option<SetupStreamEvent>,
    first_unavailable: Option<SetupStreamEvent>,
    unavailable_join: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct JoinPreview {
    state: JoinState,
    event: SetupStreamEvent,
}
impl JoinPreview {
    pub(crate) fn state(self) -> JoinState {
        self.state
    }
    pub(crate) fn event(self) -> SetupStreamEvent {
        self.event
    }
    pub(crate) fn appends_text(self) -> bool {
        matches!(
            self.event.kind,
            SetupStreamEventKind::Started | SetupStreamEventKind::Joined
        )
    }
}
impl JoinState {
    pub(crate) fn new(channel: u16) -> Self {
        Self {
            channel,
            first: None,
            last: None,
            first_stop: None,
            first_unavailable: None,
            unavailable_join: false,
        }
    }
    pub(crate) fn channel(self) -> u16 {
        self.channel
    }
    pub(crate) fn first(self) -> Option<SetupPacketObservation> {
        self.first
    }
    pub(crate) fn last(self) -> Option<SetupPacketObservation> {
        self.last
    }
    pub(crate) fn first_stop(self) -> Option<SetupStreamEvent> {
        self.first_stop
    }
    pub(crate) fn first_unavailable(self) -> Option<SetupStreamEvent> {
        self.first_unavailable
    }
    pub(crate) fn unavailable_join(self) -> bool {
        self.unavailable_join
    }
    pub(crate) fn preview_intervening(self, incoming: SetupPacketObservation) -> JoinPreview {
        let kind = match incoming.fields.channel {
            Some(channel) if channel != self.channel => SetupStreamEventKind::OtherChannel,
            None => SetupStreamEventKind::Unavailable,
            Some(_) if self.last.is_none() => SetupStreamEventKind::BeforeFirstFragment,
            Some(_) => SetupStreamEventKind::Interrupted,
        };
        self.record_event(SetupStreamEvent {
            kind,
            observation: incoming,
            check: None,
        })
    }
    pub(crate) fn preview_fragment(
        mut self,
        incoming: SetupPacketObservation,
        scope: SetupJoinScope,
    ) -> JoinPreview {
        if incoming.fields.channel != Some(self.channel) {
            return self.preview_intervening(incoming);
        }
        let check = self.last.map(|last| {
            let sequence_continuous = matches!(
                (last.fields.sequence, incoming.fields.sequence),
                (Some(before), Some(after)) if before.wrapping_add(1) == after
            );
            check_setup_join(
                last.fields,
                incoming.fields,
                SetupJoinContext {
                    same_reviewed_binding: scope.same_reviewed_binding,
                    same_candidate_phase: scope.same_candidate_phase,
                    no_same_channel_intervener: if self.first_stop.is_some() {
                        Some(false)
                    } else if self.unavailable_join
                        || (self.first_unavailable.is_some() && !sequence_continuous)
                    {
                        None
                    } else {
                        Some(true)
                    },
                },
            )
        });
        let kind = match check.map(SetupJoinCheck::verdict) {
            Some(SetupJoinVerdict::Joinable) => SetupStreamEventKind::Joined,
            Some(SetupJoinVerdict::NotJoinable) => SetupStreamEventKind::NotJoinable,
            Some(SetupJoinVerdict::Unavailable) => SetupStreamEventKind::Unavailable,
            Some(SetupJoinVerdict::OtherChannel) => SetupStreamEventKind::OtherChannel,
            None => match incoming.fields.data_type {
                Some(0x01) => SetupStreamEventKind::Started,
                Some(_) => SetupStreamEventKind::BeforeFirstFragment,
                None => SetupStreamEventKind::Unavailable,
            },
        };
        let event = SetupStreamEvent {
            kind,
            observation: incoming,
            check,
        };

        if matches!(
            kind,
            SetupStreamEventKind::Started | SetupStreamEventKind::Joined
        ) {
            if self.first.is_none() {
                self.first = Some(incoming);
            }
            self.last = Some(incoming);
            JoinPreview { state: self, event }
        } else {
            self.record_event(event)
        }
    }
    fn record_event(mut self, event: SetupStreamEvent) -> JoinPreview {
        // Before a first admitted fragment there is no joining interval to break.
        if self.last.is_some() {
            match event.kind {
                SetupStreamEventKind::Interrupted | SetupStreamEventKind::NotJoinable => {
                    self.first_stop.get_or_insert(event);
                }
                SetupStreamEventKind::Unavailable => {
                    // Damaged A resolves unknown CHANNEL evidence only. An
                    // unavailable same-channel field/scope remains a barrier.
                    if event.observation.fields.channel == Some(self.channel) {
                        self.unavailable_join = true;
                    }
                    self.first_unavailable.get_or_insert(event);
                }
                _ => {}
            }
        }
        JoinPreview { state: self, event }
    }
}

/// A single explicit channel/candidate, not an automatic dispatcher or registry.
///
/// INT-011 / 106-24R1 Ch11 section 11.2.7.2 p. 11-50 and section 11.2.1.1 f
/// p. 11-8: other channels never stop joining; a known same-channel intervening
/// packet stops it even if a later counter wraps to +1. INT-045/049 phase and
/// profile boundaries remain explicit host assertions, not a new closure engine.
///
/// One caller-shared aggregate ledger covers inline state and embedded fragment
/// storage. All source witnesses are finite owned scalars. No core owner or
/// borrow survives a copy. No per-fragment provenance HISTORY, full PacketInfo,
/// source-range map, EOF/phase finalization or snapshot/error journal exists yet.
/// The host must retain returned observations where history is required; no L3
/// assembler-complete claim follows. Allocator overhead is uncertainty, not RSS.
/// Drop does not refund; release managed_bytes only after actual owner release.
/// Hold one external aggregate-ledger lock for the whole admission transaction.
pub struct SetupStream {
    fragments: OwnedSetupFragments,
    state: JoinState,
}
impl SetupStream {
    /// Charge ALL inline control/witness slots before publishing an empty stream.
    pub fn admit(
        channel: u16,
        budget: &mut ManagedBudget,
    ) -> Result<Self, SetupStreamAdmissionError> {
        budget
            .try_add(size_of::<Self>())
            .map_err(SetupStreamAdmissionError::BudgetExhausted)?;
        Ok(Self {
            fragments: OwnedSetupFragments::empty_embedded(),
            state: JoinState::new(channel),
        })
    }
    pub fn channel(&self) -> u16 {
        self.state.channel()
    }
    pub fn first_fragment(&self) -> Option<SetupPacketObservation> {
        self.state.first()
    }
    pub fn last_fragment(&self) -> Option<SetupPacketObservation> {
        self.state.last()
    }
    pub fn first_stop(&self) -> Option<SetupStreamEvent> {
        self.state.first_stop()
    }
    /// Earliest retained unavailable observation, even after sequence recovery.
    /// This is finding evidence, not a current permanent-uncertainty verdict.
    pub fn first_unavailable(&self) -> Option<SetupStreamEvent> {
        self.state.first_unavailable()
    }
    pub fn fragments(&self) -> &[OwnedSetupFragment] {
        self.fragments.fragments()
    }
    pub fn fragment_capacity(&self) -> usize {
        self.fragments.fragment_capacity()
    }
    pub fn text_spans(&self) -> impl Iterator<Item = &[u8]> {
        self.fragments.text_spans()
    }
    pub fn managed_bytes(&self) -> Option<usize> {
        // Embedded collection inline bytes are already covered by Self.
        self.fragments
            .managed_bytes()?
            .checked_sub(size_of::<OwnedSetupFragments>())?
            .checked_add(size_of::<Self>())
    }
    /// Observe a packet consumed outside this candidate's setup-fragment path.
    /// Host routing/classification is the contract, not re-derived from headers.
    /// No allocation/copy occurs. Unknown channel remains reported evidence.
    /// Owner damaged A: exact next sequence +1 can prove continuity; a known
    /// first stop can never be erased by that proof or by uncertainty.
    pub fn observe_intervening(&mut self, incoming: SetupPacketObservation) -> SetupStreamEvent {
        let preview = self.state.preview_intervening(incoming);
        self.state = preview.state();
        preview.event()
    }
    /// Admit only after all joining checks. A copy/allocation/budget or reported
    /// prefix/length inconsistency leaves text AND scalar state unchanged. No
    /// refusal is buffered, marked EOF or turned into a run termination; retry
    /// requires source still available/reacquired. Other/nonjoining observations
    /// are returned without copying their text or automatically starting a run.
    /// Original origin association is the host's responsibility: comparing the
    /// optional raw prefix/length is not authentication of a packet/file identity.
    pub fn try_append_fragment(
        &mut self,
        incoming: SetupPacketObservation,
        scope: SetupJoinScope,
        data: &Format1Data<'_>,
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, SetupStreamAdmissionError> {
        let preview = self.state.preview_fragment(incoming, scope);
        let event = preview.event();
        if !preview.appends_text() {
            self.state = preview.state();
            return Ok(event);
        }
        if let Some(reported) = incoming.raw_csdw {
            let actual = data.csdw_bytes();
            if reported != actual {
                return Err(SetupStreamAdmissionError::PrefixMismatch { reported, actual });
            }
        }
        if let Some(reported) = incoming.text_span {
            let actual = data.text_len();
            if reported.len() != actual {
                return Err(SetupStreamAdmissionError::TextLengthMismatch {
                    reported: reported.len(),
                    actual,
                });
            }
        }
        self.fragments
            .try_append(data, budget)
            .map_err(SetupStreamAdmissionError::Fragment)?;
        // No fallible operation remains after the reviewed text transaction commits.
        self.state = preview.state();
        Ok(event)
    }
}
impl fmt::Debug for SetupStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupStream")
            .field("channel", &self.state.channel())
            .field("fragment_count", &self.fragments.fragments().len())
            .field("stopped", &self.state.first_stop().is_some())
            .field("unavailable", &self.state.first_unavailable().is_some())
            .field("managed_bytes", &self.managed_bytes())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_inline_charge_and_refusal_on_both_pointer_widths() {
        let inline = size_of::<SetupStream>();
        let mut budget = ManagedBudget::new(7 + inline - 1);
        budget.try_add(7).unwrap();
        assert!(matches!(
            SetupStream::admit(65535, &mut budget),
            Err(SetupStreamAdmissionError::BudgetExhausted(_))
        ));
        assert_eq!(budget.charged(), 7);
        budget.try_set_limit(7 + inline).unwrap();
        let stream = SetupStream::admit(65535, &mut budget).unwrap();
        assert_eq!(stream.managed_bytes(), Some(inline));
        assert_eq!(budget.charged(), 7 + inline);
        assert_eq!(stream.channel(), 65535);
        assert!(stream.fragments().is_empty());
        println!("pointer_bits={} stream_inline_bytes={inline}", usize::BITS);
    }
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    fn observation(sequence: u8, ordinal: u64) -> SetupPacketObservation {
        SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: None,
                input: None,
                packet_ordinal: Some(ordinal),
                packet_offset: None,
            },
            fields: SetupJoinFields {
                channel: Some(7),
                data_type: Some(1),
                sequence: Some(sequence),
                format: Some(false),
                rccver: Some(14),
            },
            raw_csdw: Some([14, 0, 0, 0]),
            text_span: Span::new(4, 4, 8),
        }
    }
    fn scope() -> SetupJoinScope {
        SetupJoinScope {
            same_reviewed_binding: Some(true),
            same_candidate_phase: Some(true),
        }
    }
    fn two_fragments() -> JoinState {
        JoinState::new(7)
            .preview_fragment(observation(10, 1), scope())
            .state()
            .preview_fragment(observation(11, 2), scope())
            .state()
    }
    #[test]
    fn preview_is_pure_and_all_channel_and_guard_combinations_keep_literal_precedence() {
        let state = two_fragments();
        let unchanged = state;
        let mut checked = 0;
        for channel in [Some(7), Some(8), None] {
            for data_type in [Some(1), Some(17), None] {
                for sequence in [Some(12), Some(13), None] {
                    for format in [Some(false), Some(true), None] {
                        for rccver in [Some(14), Some(13), None] {
                            for binding in [Some(true), Some(false), None] {
                                for phase in [Some(true), Some(false), None] {
                                    let mut incoming = observation(12, 3);
                                    incoming.fields = SetupJoinFields {
                                        channel,
                                        data_type,
                                        sequence,
                                        format,
                                        rccver,
                                    };
                                    let preview = state.preview_fragment(
                                        incoming,
                                        SetupJoinScope {
                                            same_reviewed_binding: binding,
                                            same_candidate_phase: phase,
                                        },
                                    );
                                    let failed = data_type == Some(17)
                                        || sequence == Some(13)
                                        || format == Some(true)
                                        || rccver == Some(13)
                                        || binding == Some(false)
                                        || phase == Some(false);
                                    let unknown = data_type.is_none()
                                        || sequence.is_none()
                                        || format.is_none()
                                        || rccver.is_none()
                                        || binding.is_none()
                                        || phase.is_none();
                                    let expected = match channel {
                                        Some(8) => SetupStreamEventKind::OtherChannel,
                                        None => SetupStreamEventKind::Unavailable,
                                        _ if failed => SetupStreamEventKind::NotJoinable,
                                        _ if unknown => SetupStreamEventKind::Unavailable,
                                        _ => SetupStreamEventKind::Joined,
                                    };
                                    assert_eq!(preview.event().kind(), expected);
                                    assert_eq!(preview.event().observation(), incoming);
                                    assert_eq!(
                                        preview.appends_text(),
                                        expected == SetupStreamEventKind::Joined
                                    );
                                    assert!(state == unchanged);
                                    assert_eq!(preview.state().first(), Some(observation(10, 1)));
                                    assert_eq!(
                                        preview.state().last(),
                                        Some(if expected == SetupStreamEventKind::Joined {
                                            incoming
                                        } else {
                                            observation(11, 2)
                                        })
                                    );
                                    if channel == Some(7) {
                                        assert_eq!(
                                            preview.event().check().unwrap().before(),
                                            observation(11, 2).fields
                                        );
                                        assert_eq!(
                                            preview
                                                .event()
                                                .check()
                                                .unwrap()
                                                .context()
                                                .no_same_channel_intervener,
                                            Some(true)
                                        );
                                    } else {
                                        assert!(preview.event().check().is_none());
                                    }
                                    checked += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(checked, 2187);
    }
    #[test]
    fn damaged_channel_recovery_and_same_channel_barrier_keep_both_original_witnesses() {
        let state = two_fragments();
        let mut unknown = observation(44, 3);
        unknown.fields.channel = None;
        let uncertain = state.preview_intervening(unknown);
        assert_eq!(uncertain.event().kind(), SetupStreamEventKind::Unavailable);
        assert!(state.first_unavailable().is_none());
        let tainted = uncertain.state();
        for (sequence, expected, reading) in [
            (Some(12), SetupStreamEventKind::Joined, Some(true)),
            (Some(13), SetupStreamEventKind::NotJoinable, None),
            (None, SetupStreamEventKind::Unavailable, None),
        ] {
            let mut incoming = observation(12, 4);
            incoming.fields.sequence = sequence;
            let next = tainted.preview_fragment(incoming, scope());
            assert_eq!(next.event().kind(), expected);
            assert_eq!(
                next.event()
                    .check()
                    .unwrap()
                    .context()
                    .no_same_channel_intervener,
                reading
            );
            assert_eq!(next.state().first_unavailable(), Some(uncertain.event()));
        }
        let mut unreadable = observation(12, 4);
        unreadable.fields.sequence = None;
        let blocked = tainted.preview_fragment(unreadable, scope()).state();
        let next = blocked.preview_fragment(observation(12, 5), scope());
        assert_eq!(next.event().kind(), SetupStreamEventKind::Unavailable);
        let mut invalid = observation(12, 6);
        invalid.fields.format = Some(true);
        let stop = blocked.preview_fragment(invalid, scope());
        assert_eq!(stop.event().kind(), SetupStreamEventKind::NotJoinable);
        let later = stop.state().preview_fragment(observation(12, 7), scope());
        assert_eq!(later.event().kind(), SetupStreamEventKind::NotJoinable);
        assert_eq!(later.state().first_stop(), Some(stop.event()));
        assert_eq!(later.state().first_unavailable(), Some(uncertain.event()));
    }
    #[test]
    fn prestart_observation_and_first_fragment_preview_do_not_fabricate_old_evidence() {
        let state = JoinState::new(7);
        for channel in [Some(7), Some(8), None] {
            let mut incoming = observation(10, 1);
            incoming.fields.channel = channel;
            let preview = state.preview_intervening(incoming);
            assert!(!preview.appends_text());
            assert!(preview.state() == state);
        }
        let incoming = observation(10, 1);
        let preview = state.preview_fragment(incoming, scope());
        assert_eq!(preview.event().kind(), SetupStreamEventKind::Started);
        assert!(preview.appends_text());
        assert!(state.first().is_none());
        assert_eq!(preview.state().first(), Some(incoming));
        assert_eq!(preview.state().last(), Some(incoming));
        assert!(preview.state().first_stop().is_none());
        assert!(preview.state().first_unavailable().is_none());
        // Starting has no previous fragment to compare. Preserve the old
        // type-0x01 rule without inventing source/profile availability guards.
        let mut unknown = incoming;
        unknown.fields.sequence = None;
        unknown.fields.format = None;
        unknown.fields.rccver = None;
        let start = state.preview_fragment(
            unknown,
            SetupJoinScope {
                same_reviewed_binding: None,
                same_candidate_phase: None,
            },
        );
        assert_eq!(start.event().kind(), SetupStreamEventKind::Started);
        assert!(start.event().check().is_none());
        assert_eq!(start.state().first(), Some(unknown));
        assert_eq!(start.state().last(), Some(unknown));
    }
}
