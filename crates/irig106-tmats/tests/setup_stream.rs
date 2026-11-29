use irig106_tmats::{
    Format1Data, ManagedBudget, SetupJoinFields, SetupJoinScope, SetupPacketObservation,
    SetupPacketOrigin, SetupStream, SetupStreamAdmissionError, SetupStreamEventKind, Span,
};
use std::mem::size_of;

fn scope() -> SetupJoinScope {
    SetupJoinScope { same_reviewed_binding: Some(true), same_candidate_phase: Some(true) }
}
fn observation(channel: u16, sequence: u8, ordinal: u64) -> SetupPacketObservation {
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(17), input: Some(23), packet_ordinal: Some(ordinal),
            packet_offset: Some(1000 + ordinal * 100),
        },
        fields: SetupJoinFields {
            channel: Some(channel), data_type: Some(1), sequence: Some(sequence),
            format: Some(false), rccver: Some(0x0e),
        },
        raw_csdw: Some([0x0e, 0, 0, 0]),
        // Synthetic HOST-SUPPLIED packet-relative location, not a header-length inference.
        text_span: Span::new(40, 4, 60),
    }
}
fn data() -> Format1Data<'static> {
    static SPANS: &[&[u8]] = &[b"\x0e\0\0\0X:a;"];
    Format1Data::new(SPANS).unwrap()
}

#[test]
fn interleaved_channels_keep_independent_text_tail_and_owned_source_witnesses() {
    let mut budget = ManagedBudget::new(16384);
    let mut a = SetupStream::admit(0, &mut budget).unwrap();
    let mut b = SetupStream::admit(7, &mut budget).unwrap();
    let a1 = observation(0, 255, 1);
    let b1 = observation(7, 20, 2);
    let a2 = observation(0, 0, 3);
    let b2 = observation(7, 21, 4);
    assert_eq!(a.try_append_fragment(a1, scope(), &data(), &mut budget).unwrap().kind(), SetupStreamEventKind::Started);
    let saved_a = format!("{a:?}");
    assert_eq!(a.observe_intervening(b1).kind(), SetupStreamEventKind::OtherChannel);
    assert_eq!(format!("{a:?}"), saved_a);
    b.try_append_fragment(b1, scope(), &data(), &mut budget).unwrap();
    let saved_b = b.last_fragment();
    assert_eq!(b.observe_intervening(a2).kind(), SetupStreamEventKind::OtherChannel);
    assert_eq!(b.last_fragment(), saved_b);
    let event = a.try_append_fragment(a2, scope(), &data(), &mut budget).unwrap();
    assert_eq!(event.kind(), SetupStreamEventKind::Joined);
    assert_eq!(event.observation(), a2);
    b.try_append_fragment(b2, scope(), &data(), &mut budget).unwrap();
    assert_eq!(a.first_fragment(), Some(a1));
    assert_eq!(a.last_fragment(), Some(a2));
    assert_eq!(b.first_fragment(), Some(b1));
    assert_eq!(b.last_fragment(), Some(b2));
    assert_eq!(a.text_spans().collect::<Vec<_>>(), [b"X:a;", b"X:a;"]);
    assert_eq!(b.text_spans().collect::<Vec<_>>(), [b"X:a;", b"X:a;"]);
    assert_eq!(budget.charged(), a.managed_bytes().unwrap() + b.managed_bytes().unwrap());
    assert!(a.first_stop().is_none());
    assert!(b.first_stop().is_none());
}

#[test]
fn known_interruption_survives_full_wrap_and_unknown_observations() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(42, &mut budget).unwrap();
    let first = observation(42, 10, 1);
    stream.try_append_fragment(first, scope(), &data(), &mut budget).unwrap();
    let mut ordinary = observation(42, 11, 2);
    ordinary.fields.data_type = Some(0x11);
    ordinary.raw_csdw = None;
    ordinary.text_span = None;
    let stop = stream.observe_intervening(ordinary);
    assert_eq!(stop.kind(), SetupStreamEventKind::Interrupted);
    assert_eq!(stop.observation(), ordinary);
    for ordinal in 3..259 {
        let mut packet = ordinary;
        packet.origin.packet_ordinal = Some(ordinal);
        stream.observe_intervening(packet);
    }
    let mut unknown = ordinary;
    unknown.fields.channel = None;
    stream.observe_intervening(unknown);
    assert_eq!(stream.first_stop(), Some(stop));
    let mut unclear_scope = scope();
    unclear_scope.same_candidate_phase = None;
    let event = stream.try_append_fragment(observation(42, 11, 259), unclear_scope, &data(), &mut budget).unwrap();
    assert_eq!(event.kind(), SetupStreamEventKind::NotJoinable);
    assert_eq!(event.check().unwrap().predicates().no_same_channel_intervener, Some(false));
    assert_eq!(stream.first_stop(), Some(stop));
    assert_eq!(stream.last_fragment(), Some(first));
    assert_eq!(stream.fragments().len(), 1);
}

#[test]
fn unknown_channel_taints_continuity_but_never_invents_a_stop() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(0, &mut budget).unwrap();
    let first = observation(0, 10, 1);
    stream.try_append_fragment(first, scope(), &data(), &mut budget).unwrap();
    let mut unknown = observation(0, 11, 2);
    unknown.fields.channel = None;
    unknown.origin.recording = None;
    unknown.origin.packet_offset = None;
    let uncertain = stream.observe_intervening(unknown);
    assert_eq!(uncertain.kind(), SetupStreamEventKind::Unavailable);
    assert_eq!(uncertain.observation(), unknown);
    assert_eq!(stream.first_unavailable(), Some(uncertain));
    assert!(stream.first_stop().is_none());
    assert_eq!(stream.try_append_fragment(observation(0, 11, 3), scope(), &data(), &mut budget).unwrap().kind(), SetupStreamEventKind::Unavailable);
    assert_eq!(stream.fragments().len(), 1);
    let event = stream.try_append_fragment(observation(0, 14, 4), scope(), &data(), &mut budget).unwrap();
    assert_eq!(event.kind(), SetupStreamEventKind::NotJoinable);
    assert_eq!(stream.first_stop(), Some(event));
    assert_eq!(stream.first_unavailable(), Some(uncertain));
    assert_eq!(stream.last_fragment(), Some(first));
}

#[test]
fn budget_refusal_preserves_both_stream_and_text_then_explicit_retry_succeeds() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(0, &mut budget).unwrap();
    let first = observation(0, 255, 1);
    stream.try_append_fragment(first, scope(), &data(), &mut budget).unwrap();
    let charged = budget.charged();
    let snapshot = format!("{stream:?}");
    let pointer = stream.fragments()[0].text_bytes().as_ptr();
    let slots = stream.fragments().as_ptr();
    budget.try_set_limit(charged).unwrap();
    let next = observation(0, 0, 2);
    assert!(matches!(stream.try_append_fragment(next, scope(), &data(), &mut budget), Err(SetupStreamAdmissionError::Fragment(_))));
    assert_eq!(budget.charged(), charged);
    assert_eq!(format!("{stream:?}"), snapshot);
    assert_eq!(stream.first_fragment(), Some(first));
    assert_eq!(stream.last_fragment(), Some(first));
    assert!(stream.first_stop().is_none());
    assert!(stream.first_unavailable().is_none());
    assert_eq!(stream.fragments().len(), 1);
    assert_eq!(stream.fragments().as_ptr(), slots);
    assert_eq!(stream.fragments()[0].text_bytes().as_ptr(), pointer);
    assert_eq!(stream.fragments()[0].text_bytes(), b"X:a;");
    budget.try_set_limit(16384).unwrap();
    assert_eq!(stream.last_fragment(), Some(first));
    assert_eq!(stream.try_append_fragment(next, scope(), &data(), &mut budget).unwrap().kind(), SetupStreamEventKind::Joined);
    assert_eq!(stream.last_fragment(), Some(next));
    assert_eq!(stream.fragments().len(), 2);
    assert_eq!(stream.fragments()[0].text_bytes().as_ptr(), pointer);
    assert_eq!(budget.charged(), stream.managed_bytes().unwrap());
}
