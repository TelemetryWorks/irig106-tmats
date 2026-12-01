use irig106_tmats::{
    Format1Data, ManagedBudget, SetupJoinFields, SetupJoinScope, SetupPacketObservation,
    SetupPacketOrigin, SetupStream, SetupStreamAdmissionError, SetupStreamEventKind, Span,
};
use std::mem::size_of;

fn scope() -> SetupJoinScope {
    SetupJoinScope {
        same_reviewed_binding: Some(true),
        same_candidate_phase: Some(true),
    }
}
fn observation(channel: u16, sequence: u8, ordinal: u64) -> SetupPacketObservation {
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(17),
            input: Some(23),
            packet_ordinal: Some(ordinal),
            packet_offset: Some(1000 + ordinal * 100),
        },
        fields: SetupJoinFields {
            channel: Some(channel),
            data_type: Some(1),
            sequence: Some(sequence),
            format: Some(false),
            rccver: Some(0x0e),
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
    assert_eq!(
        a.try_append_fragment(a1, scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Started
    );
    let saved_a = format!("{a:?}");
    assert_eq!(
        a.observe_intervening(b1).kind(),
        SetupStreamEventKind::OtherChannel
    );
    assert_eq!(format!("{a:?}"), saved_a);
    b.try_append_fragment(b1, scope(), &data(), &mut budget)
        .unwrap();
    let saved_b = b.last_fragment();
    assert_eq!(
        b.observe_intervening(a2).kind(),
        SetupStreamEventKind::OtherChannel
    );
    assert_eq!(b.last_fragment(), saved_b);
    let event = a
        .try_append_fragment(a2, scope(), &data(), &mut budget)
        .unwrap();
    assert_eq!(event.kind(), SetupStreamEventKind::Joined);
    assert_eq!(event.observation(), a2);
    b.try_append_fragment(b2, scope(), &data(), &mut budget)
        .unwrap();
    assert_eq!(a.first_fragment(), Some(a1));
    assert_eq!(a.last_fragment(), Some(a2));
    assert_eq!(b.first_fragment(), Some(b1));
    assert_eq!(b.last_fragment(), Some(b2));
    assert_eq!(a.text_spans().collect::<Vec<_>>(), [b"X:a;", b"X:a;"]);
    assert_eq!(b.text_spans().collect::<Vec<_>>(), [b"X:a;", b"X:a;"]);
    assert_eq!(
        budget.charged(),
        a.managed_bytes().unwrap() + b.managed_bytes().unwrap()
    );
    assert!(a.first_stop().is_none());
    assert!(b.first_stop().is_none());
}

#[test]
fn known_interruption_survives_full_wrap_and_unknown_observations() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(42, &mut budget).unwrap();
    let first = observation(42, 10, 1);
    stream
        .try_append_fragment(first, scope(), &data(), &mut budget)
        .unwrap();
    let mut ordinary = observation(42, 11, 2);
    ordinary.fields.data_type = Some(0x11);
    ordinary.raw_csdw = None;
    ordinary.text_span = None;
    let stop = stream.observe_intervening(ordinary);
    assert_eq!(stop.kind(), SetupStreamEventKind::Interrupted);
    assert_eq!(stop.observation(), ordinary);
    // 255 more ordinary packets finish one full 256-packet wrap after q=10.
    for (index, sequence) in (12u8..=255).chain(0..=10).enumerate() {
        let mut packet = ordinary;
        let ordinal = 3 + u64::try_from(index).unwrap();
        packet.origin.packet_ordinal = Some(ordinal);
        packet.origin.packet_offset = Some(1000 + ordinal * 100);
        packet.fields.sequence = Some(sequence);
        stream.observe_intervening(packet);
    }
    let mut unknown = ordinary;
    unknown.origin.packet_ordinal = Some(258);
    unknown.origin.packet_offset = None;
    unknown.fields.channel = None;
    unknown.fields.sequence = None;
    stream.observe_intervening(unknown);
    assert_eq!(stream.first_stop(), Some(stop));
    let mut unclear_scope = scope();
    unclear_scope.same_candidate_phase = None;
    let event = stream
        .try_append_fragment(
            observation(42, 11, 259),
            unclear_scope,
            &data(),
            &mut budget,
        )
        .unwrap();
    assert_eq!(event.kind(), SetupStreamEventKind::NotJoinable);
    assert_eq!(
        event
            .check()
            .unwrap()
            .predicates()
            .no_same_channel_intervener,
        Some(false)
    );
    assert_eq!(stream.first_stop(), Some(stop));
    assert_eq!(stream.last_fragment(), Some(first));
    assert_eq!(stream.fragments().len(), 1);
}

#[test]
fn unknown_channel_evidence_survives_sequence_recovery_and_a_later_gap() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(0, &mut budget).unwrap();
    let first = observation(0, 10, 1);
    stream
        .try_append_fragment(first, scope(), &data(), &mut budget)
        .unwrap();
    let mut unknown = observation(0, 11, 2);
    unknown.fields.channel = None;
    unknown.origin.recording = None;
    unknown.origin.packet_offset = None;
    let uncertain = stream.observe_intervening(unknown);
    assert_eq!(uncertain.kind(), SetupStreamEventKind::Unavailable);
    assert_eq!(uncertain.observation(), unknown);
    assert_eq!(stream.first_unavailable(), Some(uncertain));
    assert!(stream.first_stop().is_none());
    assert_eq!(
        stream
            .try_append_fragment(observation(0, 11, 3), scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Joined
    );
    assert_eq!(stream.fragments().len(), 2);
    let event = stream
        .try_append_fragment(observation(0, 14, 4), scope(), &data(), &mut budget)
        .unwrap();
    assert_eq!(event.kind(), SetupStreamEventKind::NotJoinable);
    assert_eq!(stream.first_stop(), Some(event));
    assert_eq!(stream.first_unavailable(), Some(uncertain));
    assert_eq!(stream.last_fragment(), Some(observation(0, 11, 3)));
}

#[test]
fn budget_refusal_preserves_both_stream_and_text_then_explicit_retry_succeeds() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(0, &mut budget).unwrap();
    let first = observation(0, 255, 1);
    stream
        .try_append_fragment(first, scope(), &data(), &mut budget)
        .unwrap();
    let charged = budget.charged();
    let snapshot = format!("{stream:?}");
    let pointer = stream.fragments()[0].text_bytes().as_ptr();
    let slots = stream.fragments().as_ptr();
    budget.try_set_limit(charged).unwrap();
    let next = observation(0, 0, 2);
    assert!(matches!(
        stream.try_append_fragment(next, scope(), &data(), &mut budget),
        Err(SetupStreamAdmissionError::Fragment(_))
    ));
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
    assert_eq!(
        stream
            .try_append_fragment(next, scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Joined
    );
    assert_eq!(stream.last_fragment(), Some(next));
    assert_eq!(stream.fragments().len(), 2);
    assert_eq!(stream.fragments()[0].text_bytes().as_ptr(), pointer);
    assert_eq!(budget.charged(), stream.managed_bytes().unwrap());
}

#[test]
fn inline_state_is_charged_once_and_drop_requires_explicit_relief() {
    let inline = size_of::<SetupStream>();
    let mut budget = ManagedBudget::new(inline - 1);
    assert!(matches!(
        SetupStream::admit(0, &mut budget),
        Err(SetupStreamAdmissionError::BudgetExhausted(_))
    ));
    assert_eq!(budget.charged(), 0);
    budget.try_set_limit(inline).unwrap();
    let mut stream = SetupStream::admit(0, &mut budget).unwrap();
    assert_eq!(stream.channel(), 0);
    assert_eq!(stream.managed_bytes(), Some(inline));
    assert_eq!(budget.charged(), inline);
    assert_eq!(stream.fragment_capacity(), 0);
    assert!(stream.fragments().is_empty());
    budget.try_set_limit(16384).unwrap();
    stream
        .try_append_fragment(observation(0, 0, 1), scope(), &data(), &mut budget)
        .unwrap();
    // Independent inventory oracle, including the EMBEDDED collection header once.
    let expected =
        inline + stream.fragment_capacity() * size_of::<irig106_tmats::OwnedSetupFragment>() + 4;
    assert_eq!(stream.managed_bytes(), Some(expected));
    assert_eq!(budget.charged(), expected);
    assert_eq!(
        format!("{stream:?}"),
        format!(
            "SetupStream {{ channel: 0, fragment_count: 1, stopped: false, unavailable: false, managed_bytes: Some({expected}), .. }}"
        )
    );
    let mut ordinary = observation(0, 1, 2);
    ordinary.fields.data_type = Some(0x11);
    let stop = stream.observe_intervening(ordinary);
    assert_eq!(stop.kind(), SetupStreamEventKind::Interrupted);
    assert_eq!(
        format!("{stream:?}"),
        format!(
            "SetupStream {{ channel: 0, fragment_count: 1, stopped: true, unavailable: false, managed_bytes: Some({expected}), .. }}"
        )
    );
    let mut unknown = observation(0, 2, 3);
    unknown.fields.channel = None;
    let finding = stream.observe_intervening(unknown);
    assert_eq!(stream.first_stop(), Some(stop));
    assert_eq!(stream.first_unavailable(), Some(finding));
    assert_eq!(
        format!("{stream:?}"),
        format!(
            "SetupStream {{ channel: 0, fragment_count: 1, stopped: true, unavailable: true, managed_bytes: Some({expected}), .. }}"
        )
    );
    drop(stream);
    assert_eq!(budget.charged(), expected);
    budget.try_release(expected).unwrap();
    assert_eq!(budget.charged(), 0);
}

#[test]
fn pre_start_observations_never_fabricate_a_leading_cut_or_a_running_candidate() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(7, &mut budget).unwrap();
    let charged = budget.charged();
    budget.try_set_limit(charged).unwrap();
    let mut packet = observation(7, 254, 1);
    packet.fields.data_type = Some(0x11);
    assert_eq!(
        stream.observe_intervening(packet).kind(),
        SetupStreamEventKind::BeforeFirstFragment
    );
    assert_eq!(
        stream
            .try_append_fragment(packet, scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::BeforeFirstFragment
    );
    packet.fields.channel = None;
    assert_eq!(
        stream.observe_intervening(packet).kind(),
        SetupStreamEventKind::Unavailable
    );
    packet.fields.channel = Some(9);
    assert_eq!(
        stream
            .try_append_fragment(packet, scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::OtherChannel
    );
    packet.fields.channel = Some(7);
    packet.fields.data_type = None;
    assert_eq!(
        stream
            .try_append_fragment(packet, scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Unavailable
    );
    assert_eq!(budget.charged(), charged);
    assert!(stream.first_fragment().is_none());
    assert!(stream.last_fragment().is_none());
    assert!(stream.first_stop().is_none());
    assert!(stream.first_unavailable().is_none());
    assert!(stream.fragments().is_empty());
    budget.try_set_limit(16384).unwrap();
    assert_eq!(
        stream
            .try_append_fragment(observation(7, 255, 2), scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Started
    );
    assert_eq!(
        stream
            .try_append_fragment(observation(7, 0, 3), scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Joined
    );
}

#[test]
fn inconsistent_reported_prefix_or_length_never_changes_state_or_charges() {
    for initially_empty in [true, false] {
        let mut budget = ManagedBudget::new(16384);
        let mut stream = SetupStream::admit(0, &mut budget).unwrap();
        if !initially_empty {
            stream
                .try_append_fragment(observation(0, 0, 1), scope(), &data(), &mut budget)
                .unwrap();
        }
        let before = budget.charged();
        let first = stream.first_fragment();
        let last = stream.last_fragment();
        let slots = stream.fragments().as_ptr();
        let capacity = stream.fragment_capacity();
        let mut inconsistent = observation(0, 1, 2);
        inconsistent.raw_csdw = Some([0xff, 0, 0, 0]);
        assert!(matches!(
            stream.try_append_fragment(inconsistent, scope(), &data(), &mut budget),
            Err(SetupStreamAdmissionError::PrefixMismatch {
                reported: [0xff, 0, 0, 0],
                actual: [0x0e, 0, 0, 0]
            })
        ));
        inconsistent = observation(0, 1, 2);
        inconsistent.text_span = Span::new(40, 3, 60);
        assert!(matches!(
            stream.try_append_fragment(inconsistent, scope(), &data(), &mut budget),
            Err(SetupStreamAdmissionError::TextLengthMismatch {
                reported: 3,
                actual: 4
            })
        ));
        assert_eq!(stream.first_fragment(), first);
        assert_eq!(stream.last_fragment(), last);
        assert_eq!(stream.fragments().as_ptr(), slots);
        assert_eq!(stream.fragment_capacity(), capacity);
        assert!(stream.first_stop().is_none());
        assert!(stream.first_unavailable().is_none());
        assert_eq!(budget.charged(), before);
    }
}

#[test]
fn owned_text_and_scalar_origins_outlive_the_packet_without_filling_unknowns() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(0, &mut budget).unwrap();
    let mut incoming = observation(0, 10, 1);
    incoming.origin.recording = None;
    incoming.origin.input = Some(0);
    incoming.origin.packet_offset = None;
    incoming.raw_csdw = None;
    incoming.text_span = None;
    let original = incoming;
    {
        let mut packet = b"\x0e\0\0\0X:a;".to_vec();
        {
            let spans = [packet.as_slice()];
            let event = stream
                .try_append_fragment(
                    incoming,
                    scope(),
                    &Format1Data::new(&spans).unwrap(),
                    &mut budget,
                )
                .unwrap();
            assert_eq!(event.observation(), original);
        }
        incoming.origin.input = Some(999);
        packet.fill(0);
    }
    assert_eq!(incoming.origin.input, Some(999));
    assert_eq!(stream.first_fragment(), Some(original));
    assert_eq!(stream.last_fragment(), Some(original));
    assert_eq!(stream.fragments()[0].text_bytes(), b"X:a;");
    assert_eq!(stream.fragments()[0].csdw_bytes(), [0x0e, 0, 0, 0]);
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<SetupStream>();
    assert_send_sync::<SetupPacketObservation>();
    // SRCC-only raw-prefix differences are preserved, not an extra join guard.
    let spans: &[&[u8]] = &[b"\x0e\x01\0\0X:a;"];
    let mut next = observation(0, 11, 2);
    next.raw_csdw = Some([0x0e, 1, 0, 0]);
    assert_eq!(
        stream
            .try_append_fragment(
                next,
                scope(),
                &Format1Data::new(spans).unwrap(),
                &mut budget
            )
            .unwrap()
            .kind(),
        SetupStreamEventKind::Joined
    );
    assert_eq!(stream.first_fragment().unwrap().raw_csdw, None);
    assert_eq!(stream.last_fragment(), Some(next));
    assert_eq!(stream.fragments()[1].csdw_bytes(), [0x0e, 1, 0, 0]);
}

#[test]
fn field_and_scope_barriers_reach_stream_state_without_appending_or_resetting_it() {
    for case in 0..12 {
        let mut budget = ManagedBudget::new(16384);
        let mut stream = SetupStream::admit(0, &mut budget).unwrap();
        let first = observation(0, 0, 1);
        stream
            .try_append_fragment(first, scope(), &data(), &mut budget)
            .unwrap();
        let before = budget.charged();
        let pointer = stream.fragments()[0].text_bytes().as_ptr();
        let mut next = observation(0, 1, 2);
        let mut supplied_scope = scope();
        let mut bytes = *b"\x0e\0\0\0X:a;";
        match case {
            0 => next.fields.sequence = Some(3),
            1 => {
                next.fields.format = Some(true);
                bytes[1] = 2;
            }
            2 => {
                next.fields.rccver = Some(0x0d);
                bytes[0] = 0x0d;
            }
            3 => supplied_scope.same_reviewed_binding = Some(false),
            4 => supplied_scope.same_candidate_phase = Some(false),
            5 => supplied_scope.same_reviewed_binding = None,
            6 => supplied_scope.same_candidate_phase = None,
            7 => next.fields.sequence = None,
            8 => next.fields.format = None,
            9 => next.fields.rccver = None,
            10 => next.fields.data_type = None,
            11 => next.fields.data_type = Some(0x11),
            _ => unreachable!(),
        }
        next.raw_csdw = Some([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let spans = [bytes.as_slice()];
        let event = stream
            .try_append_fragment(
                next,
                supplied_scope,
                &Format1Data::new(&spans).unwrap(),
                &mut budget,
            )
            .unwrap();
        let expected = if case < 5 || case == 11 {
            SetupStreamEventKind::NotJoinable
        } else {
            SetupStreamEventKind::Unavailable
        };
        assert_eq!(event.kind(), expected);
        assert_eq!(event.observation(), next);
        assert_eq!(event.check().unwrap().before(), first.fields);
        assert_eq!(event.check().unwrap().after(), next.fields);
        assert_eq!(
            stream.first_stop(),
            if expected == SetupStreamEventKind::NotJoinable {
                Some(event)
            } else {
                None
            }
        );
        assert_eq!(
            stream.first_unavailable(),
            if expected == SetupStreamEventKind::Unavailable {
                Some(event)
            } else {
                None
            }
        );
        assert_eq!(stream.first_fragment(), Some(first));
        assert_eq!(stream.last_fragment(), Some(first));
        assert_eq!(stream.fragments().len(), 1);
        assert_eq!(stream.fragments()[0].text_bytes().as_ptr(), pointer);
        assert_eq!(budget.charged(), before);
        // Later apparent continuity cannot erase a stop or heal unknown history.
        assert_eq!(
            stream
                .try_append_fragment(observation(0, 1, 3), scope(), &data(), &mut budget)
                .unwrap()
                .kind(),
            expected
        );
    }
}

/// Interpretations: INT-011
#[test]
fn damaged_a_all_256_successors_recover_without_erasing_the_unknown_finding() {
    const NEXT: [u8; 256] = [
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
        26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48,
        49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71,
        72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94,
        95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113,
        114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131,
        132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149,
        150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167,
        168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185,
        186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203,
        204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221,
        222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
        240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0,
    ];
    for (first, next) in (0..=u8::MAX).zip(NEXT) {
        let mut budget = ManagedBudget::new(16384);
        let mut stream = SetupStream::admit(7, &mut budget).unwrap();
        stream
            .try_append_fragment(observation(7, first, 1), scope(), &data(), &mut budget)
            .unwrap();
        let mut unknown = observation(7, 90, 2);
        unknown.fields.channel = None;
        unknown.fields.sequence = None;
        let finding = stream.observe_intervening(unknown);
        let incoming = observation(7, next, 3);
        let event = stream
            .try_append_fragment(incoming, scope(), &data(), &mut budget)
            .unwrap();
        assert_eq!(
            event.kind(),
            SetupStreamEventKind::Joined,
            "{first} -> {next}"
        );
        assert_eq!(
            event
                .check()
                .unwrap()
                .predicates()
                .no_same_channel_intervener,
            Some(true)
        );
        assert_eq!(stream.first_unavailable(), Some(finding));
        assert_eq!(stream.first_unavailable().unwrap().observation(), unknown);
        assert_eq!(stream.last_fragment(), Some(incoming));
        assert!(stream.first_stop().is_none());
        assert_eq!(stream.fragments().len(), 2);
        assert_eq!(budget.charged(), stream.managed_bytes().unwrap());
    }
}

/// Interpretations: INT-011
#[test]
fn damaged_a_does_not_cure_missing_sequences_or_other_current_unknown_guards() {
    for missing in 0..6 {
        let mut budget = ManagedBudget::new(16384);
        let mut stream = SetupStream::admit(7, &mut budget).unwrap();
        let mut first = observation(7, 10, 1);
        if missing == 0 {
            first.fields.sequence = None;
        }
        stream
            .try_append_fragment(first, scope(), &data(), &mut budget)
            .unwrap();
        let mut unknown = observation(7, 22, 2);
        unknown.fields.channel = None;
        let finding = stream.observe_intervening(unknown);
        let mut next = observation(7, 11, 3);
        let mut context = scope();
        match missing {
            1 => next.fields.sequence = None,
            2 => context.same_candidate_phase = None,
            3 => context.same_reviewed_binding = None,
            4 => next.fields.format = None,
            5 => next.fields.rccver = None,
            _ => {}
        }
        let before = budget.charged();
        let event = stream
            .try_append_fragment(next, context, &data(), &mut budget)
            .unwrap();
        assert_eq!(event.kind(), SetupStreamEventKind::Unavailable);
        let expected_continuity = if missing < 2 { None } else { Some(true) };
        assert_eq!(
            event
                .check()
                .unwrap()
                .predicates()
                .no_same_channel_intervener,
            expected_continuity
        );
        assert_eq!(stream.first_unavailable(), Some(finding));
        assert!(stream.first_stop().is_none());
        assert_eq!(stream.last_fragment(), Some(first));
        assert_eq!(budget.charged(), before);
        assert_eq!(stream.fragments().len(), 1);
    }
}

/// Interpretations: INT-011
#[test]
fn recovered_join_budget_refusal_preserves_history_then_explicit_retry_joins() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(7, &mut budget).unwrap();
    let first = observation(7, 255, 1);
    stream
        .try_append_fragment(first, scope(), &data(), &mut budget)
        .unwrap();
    let mut unknown = observation(7, 23, 2);
    unknown.fields.channel = None;
    let finding = stream.observe_intervening(unknown);
    let before = budget.charged();
    let snapshot = format!("{stream:?}");
    let pointer = stream.fragments()[0].text_bytes().as_ptr();
    budget.try_set_limit(before).unwrap();
    let next = observation(7, 0, 3);
    assert!(matches!(
        stream.try_append_fragment(next, scope(), &data(), &mut budget),
        Err(SetupStreamAdmissionError::Fragment(_))
    ));
    assert_eq!(format!("{stream:?}"), snapshot);
    assert_eq!(budget.charged(), before);
    assert_eq!(stream.last_fragment(), Some(first));
    assert_eq!(stream.first_unavailable(), Some(finding));
    assert!(stream.first_stop().is_none());
    assert_eq!(stream.fragments()[0].text_bytes().as_ptr(), pointer);
    budget.try_set_limit(16384).unwrap();
    assert_eq!(
        stream
            .try_append_fragment(next, scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Joined
    );
    assert_eq!(stream.first_unavailable(), Some(finding));
    assert_eq!(stream.last_fragment(), Some(next));
}

/// Interpretations: INT-011
#[test]
fn damaged_a_recovery_uses_the_last_admitted_fragment_not_the_first() {
    let mut budget = ManagedBudget::new(16384);
    let mut stream = SetupStream::admit(7, &mut budget).unwrap();
    let first = observation(7, 10, 1);
    let second = observation(7, 11, 2);
    stream
        .try_append_fragment(first, scope(), &data(), &mut budget)
        .unwrap();
    assert_eq!(
        stream
            .try_append_fragment(second, scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Joined
    );
    let mut unknown = observation(7, 90, 3);
    unknown.fields.channel = None;
    let finding = stream.observe_intervening(unknown);
    let third = observation(7, 12, 4);
    let event = stream
        .try_append_fragment(third, scope(), &data(), &mut budget)
        .unwrap();
    assert_eq!(event.kind(), SetupStreamEventKind::Joined);
    assert_eq!(event.check().unwrap().before(), second.fields);
    assert_eq!(
        event
            .check()
            .unwrap()
            .predicates()
            .no_same_channel_intervener,
        Some(true)
    );
    assert_eq!(stream.first_fragment(), Some(first));
    assert_eq!(stream.last_fragment(), Some(third));
    assert_eq!(stream.first_unavailable(), Some(finding));
    assert!(stream.first_stop().is_none());
    assert_eq!(stream.fragments().len(), 3);
}

/// Interpretations: INT-011
#[test]
fn unknown_channel_gap_and_missing_sequence_do_not_claim_proven_continuity() {
    for (sequence, expected) in [
        (Some(12), SetupStreamEventKind::NotJoinable),
        (None, SetupStreamEventKind::Unavailable),
    ] {
        let mut budget = ManagedBudget::new(16384);
        let mut stream = SetupStream::admit(7, &mut budget).unwrap();
        let first = observation(7, 10, 1);
        stream
            .try_append_fragment(first, scope(), &data(), &mut budget)
            .unwrap();
        let mut unknown = observation(7, 90, 2);
        unknown.fields.channel = None;
        let finding = stream.observe_intervening(unknown);
        let mut next = observation(7, 12, 3);
        next.fields.sequence = sequence;
        let before = budget.charged();
        let event = stream
            .try_append_fragment(next, scope(), &data(), &mut budget)
            .unwrap();
        assert_eq!(event.kind(), expected);
        assert_eq!(
            event
                .check()
                .unwrap()
                .predicates()
                .no_same_channel_intervener,
            None
        );
        assert_eq!(stream.last_fragment(), Some(first));
        assert_eq!(stream.first_unavailable(), Some(finding));
        assert_eq!(stream.fragments().len(), 1);
        assert_eq!(budget.charged(), before);
    }
}

#[test]
fn nonappending_events_preserve_order_before_data_validation_or_budget_growth() {
    for (started, channel, data_type, sequence, expected) in [
        (
            false,
            Some(8),
            Some(1),
            Some(11),
            SetupStreamEventKind::OtherChannel,
        ),
        (
            false,
            None,
            Some(1),
            Some(11),
            SetupStreamEventKind::Unavailable,
        ),
        (
            false,
            Some(7),
            Some(17),
            Some(11),
            SetupStreamEventKind::BeforeFirstFragment,
        ),
        (
            false,
            Some(7),
            None,
            Some(11),
            SetupStreamEventKind::Unavailable,
        ),
        (
            true,
            Some(8),
            Some(1),
            Some(11),
            SetupStreamEventKind::OtherChannel,
        ),
        (
            true,
            None,
            Some(1),
            Some(11),
            SetupStreamEventKind::Unavailable,
        ),
        (
            true,
            Some(7),
            Some(1),
            Some(12),
            SetupStreamEventKind::NotJoinable,
        ),
        (
            true,
            Some(7),
            None,
            Some(11),
            SetupStreamEventKind::Unavailable,
        ),
    ] {
        let mut budget = ManagedBudget::new(16384);
        let mut stream = SetupStream::admit(7, &mut budget).unwrap();
        let first = observation(7, 10, 1);
        if started {
            stream
                .try_append_fragment(first, scope(), &data(), &mut budget)
                .unwrap();
        }
        let before = (
            budget.charged(),
            stream.managed_bytes(),
            stream.fragment_capacity(),
        );
        budget.try_set_limit(before.0).unwrap();
        let mut incoming = observation(7, 11, 2);
        incoming.fields.channel = channel;
        incoming.fields.data_type = data_type;
        incoming.fields.sequence = sequence;
        incoming.raw_csdw = Some([99; 4]);
        incoming.text_span = Span::new(0, 999, 999);
        let event = stream
            .try_append_fragment(incoming, scope(), &data(), &mut budget)
            .unwrap();
        assert_eq!(event.kind(), expected);
        assert_eq!(event.observation(), incoming);
        assert_eq!(
            (
                budget.charged(),
                stream.managed_bytes(),
                stream.fragment_capacity()
            ),
            before
        );
        assert_eq!(stream.first_fragment(), started.then_some(first));
        assert_eq!(stream.last_fragment(), started.then_some(first));
        assert_eq!(stream.fragments().len(), usize::from(started));
        if !started {
            assert!(stream.first_stop().is_none());
            assert!(stream.first_unavailable().is_none());
        }
    }
}

#[test]
fn a_refused_first_fragment_does_not_install_prospective_witnesses() {
    let mut budget = ManagedBudget::new(size_of::<SetupStream>());
    let mut stream = SetupStream::admit(7, &mut budget).unwrap();
    let before = budget.charged();
    let first = observation(7, 10, 1);
    for refusal in 0..3 {
        let mut incoming = first;
        match refusal {
            0 => incoming.raw_csdw = Some([99; 4]),
            1 => incoming.text_span = Span::new(0, 999, 999),
            _ => {}
        }
        let error = stream
            .try_append_fragment(incoming, scope(), &data(), &mut budget)
            .unwrap_err();
        match refusal {
            0 => assert!(matches!(
                error,
                SetupStreamAdmissionError::PrefixMismatch { .. }
            )),
            1 => assert!(matches!(
                error,
                SetupStreamAdmissionError::TextLengthMismatch { .. }
            )),
            _ => assert!(matches!(error, SetupStreamAdmissionError::Fragment(_))),
        }
        assert!(stream.first_fragment().is_none());
        assert!(stream.last_fragment().is_none());
        assert!(stream.first_stop().is_none());
        assert!(stream.first_unavailable().is_none());
        assert!(stream.fragments().is_empty());
        assert_eq!(budget.charged(), before);
    }
    budget.try_set_limit(16384).unwrap();
    assert_eq!(
        stream
            .try_append_fragment(first, scope(), &data(), &mut budget)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Started
    );
    assert_eq!(stream.first_fragment(), Some(first));
    assert_eq!(stream.last_fragment(), Some(first));
}
