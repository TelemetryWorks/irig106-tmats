use super::*;
use irig106_core::{BLOCK_BYTES, BlockPool, TailKind, WholePolicy};
use std::{
    io::Cursor,
    time::{Duration, Instant},
};

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}
// 106-24R1 Ch11 primary header Table11-1 / Format1 Fig.11-34;
// literal checksum-qualified fixture, same geometry as R1a's original tests.
fn frame() -> Vec<u8> {
    let mut b = vec![0; 32];
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&7u16.to_le_bytes());
    b[4..8].copy_from_slice(&32u32.to_le_bytes());
    b[8..12].copy_from_slice(&8u32.to_le_bytes());
    b[12] = 9;
    b[13] = 255;
    b[15] = 1;
    b[24..].copy_from_slice(b"\x0e\0\0\0X:y;");
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
    b
}
fn reader(bytes: Vec<u8>, hard: u32) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf) {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let buf = PacketBuf::new(pool.clone()).unwrap();
    (
        WholePacketReader::stream(
            Cursor::new(bytes),
            WholePolicy::new()
                .with_stream_opt_in(true)
                .with_hard_limit(hard),
            pool,
        )
        .unwrap(),
        buf,
    )
}
fn state() -> TraversalIngress {
    TraversalIngress::new(Some(4), Some(8))
}

#[test]
fn actual_packets_raw_projection_ordinals_and_clean_end_are_distinct_from_pause() {
    let (mut r, mut b) = reader([frame(), frame()].concat(), u32::MAX);
    let mut s = state();
    let paused = s;
    assert_eq!(s, paused); // no observation while host is paused
    for n in 0..2 {
        let result = r.next_packet_into(&mut b, deadline());
        let Observation::Packet(p) = s.observe(&r, &b, &result).unwrap() else {
            panic!("packet")
        };
        let o = p.observation();
        assert_eq!(o.origin.packet_ordinal, Some(n));
        assert_eq!(
            (o.origin.recording, o.origin.input, o.origin.packet_offset),
            (Some(4), Some(8), Some(n * 32))
        );
        assert_eq!(o.raw_csdw, Some([14, 0, 0, 0]));
        assert_eq!((o.fields.format, o.fields.rccver), (None, None));
        assert!(std::ptr::eq(p.source().info(), b.info().unwrap()));
        let before = s;
        assert!(matches!(
            s.observe(&r, &b, &result),
            Err(IngressError::InconsistentSource)
        ));
        assert_eq!(s, before); // same physical packet cannot be processed twice
    }
    let result = r.next_packet_into(&mut b, deadline());
    assert!(matches!(
        s.observe(&r, &b, &result).unwrap(),
        Observation::Terminal {
            evidence: Terminal::Clean { position: 64 },
            original: None
        }
    ));
    let terminal = s;
    for _ in 0..3 {
        let result = r.next_packet_into(&mut b, deadline());
        assert!(matches!(
            s.observe(&r, &b, &result).unwrap(),
            Observation::Fused(Terminal::Clean { position: 64 })
        ));
        assert_eq!(s, terminal);
    }
}

#[test]
fn no_complete_packet_keeps_empty_and_partial_tail_error_and_fused_cause() {
    for bytes in [vec![], vec![0x25, 0xeb, 0], frame()[..28].to_vec()] {
        let (mut r, mut b) = reader(bytes.clone(), u32::MAX);
        let mut s = state();
        let result = r.next_packet_into(&mut b, deadline());
        let error = result.as_ref().unwrap_err();
        let ErrorKind::NoCompletePacket { tail, .. } = &error.reason else {
            panic!("{error:?}")
        };
        let expected = *tail;
        let Observation::Terminal {
            evidence: Terminal::Error(summary),
            original: Some(original),
        } = s.observe(&r, &b, &result).unwrap()
        else {
            panic!("error")
        };
        assert!(std::ptr::eq(error, original));
        assert_eq!(summary.class, ErrorClass::NoCompletePacket(expected));
        assert_eq!(summary.position, error.position);
        assert_eq!(summary.recovery, error.recovery);
        assert_eq!(expected.is_none(), bytes.is_empty());
        let result = r.next_packet_into(&mut b, deadline());
        assert!(
            matches!(s.observe(&r,&b,&result).unwrap(),Observation::Fused(Terminal::Error(x)) if x==summary)
        );
    }
}

#[test]
fn every_actual_tail_keeps_kind_location_recovery_and_never_becomes_clean() {
    let mut truncated = frame();
    truncated.truncate(28);
    for (suffix, kind) in [
        (vec![0x25, 0xeb, 0], TailKind::PartialHeader),
        (truncated, TailKind::TruncatedPacket),
        (vec![0; 40], TailKind::Unsynchronized),
    ] {
        let (mut r, mut b) = reader([frame(), suffix].concat(), u32::MAX);
        let mut s = state();
        let result = r.next_packet_into(&mut b, deadline());
        s.observe(&r, &b, &result).unwrap();
        let result = r.next_packet_into(&mut b, deadline());
        let Some(WholeEvent::Tail { tail, recovery, .. }) = result.as_ref().unwrap() else {
            panic!("{result:?}")
        };
        assert_eq!(tail.kind, kind);
        let expected = Terminal::Tail {
            position: r.position(),
            tail: *tail,
            recovery: *recovery,
        };
        assert!(
            matches!(s.observe(&r,&b,&result).unwrap(),Observation::Terminal{evidence,original:None} if evidence==expected)
        );
        let result = r.next_packet_into(&mut b, deadline());
        assert!(matches!(s.observe(&r,&b,&result).unwrap(),Observation::Fused(x) if x==expected));
    }
}

#[test]
fn actual_positioned_refusal_requires_explicit_permission_and_can_retry_without_an_ordinal() {
    let (mut r, mut b) = reader(frame(), 28);
    let mut s = state();
    let result = r.next_packet_into(&mut b, deadline());
    assert!(r.refused_header().is_some());
    let Observation::Refused {
        original,
        header,
        summary,
    } = s.observe(&r, &b, &result).unwrap()
    else {
        panic!("refused")
    };
    assert!(std::ptr::eq(original, result.as_ref().unwrap_err()));
    assert_eq!(header, *r.refused_header().unwrap());
    assert_eq!(summary.position, 24);
    let before = s;
    assert!(matches!(
        s.observe(&r, &b, &result),
        Err(IngressError::RetryRequired)
    ));
    assert_eq!(s, before);
    s.permit_retry().unwrap();
    // Unchanged core policy: explicit retry still refuses at the same position.
    let result = r.next_packet_into(&mut b, deadline());
    assert!(matches!(
        s.observe(&r, &b, &result).unwrap(),
        Observation::Refused { .. }
    ));
    assert_eq!(s.next_ordinal, 0);
    s.permit_retry().unwrap();
    assert!(matches!(s.permit_retry(), Err(IngressError::NotRefused)));
}

#[test]
fn actual_io_error_keeps_original_and_fused_none_never_promotes_it() {
    // Use a non-retrying I/O kind; Interrupted may be retried by std Read helpers.
    struct Broken;
    impl std::io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
        }
    }
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let mut b = PacketBuf::new(pool.clone()).unwrap();
    let mut r = WholePacketReader::stream(Broken, WholePolicy::new(), pool).unwrap();
    let mut s = state();
    let result = r.next_packet_into(&mut b, deadline());
    let Observation::Terminal {
        evidence: Terminal::Error(summary),
        original: Some(original),
    } = s.observe(&r, &b, &result).unwrap()
    else {
        panic!("io")
    };
    assert!(std::ptr::eq(original, result.as_ref().unwrap_err()));
    assert_eq!(
        summary.class,
        ErrorClass::Io(std::io::ErrorKind::PermissionDenied)
    );
    let result = r.next_packet_into(&mut b, deadline());
    assert!(
        matches!(s.observe(&r,&b,&result).unwrap(),Observation::Fused(Terminal::Error(x)) if x==summary)
    );
}

#[test]
fn association_projection_and_ordinal_refusals_are_exactly_atomic() {
    let (mut r, mut b) = reader(frame(), u32::MAX);
    let result = r.next_packet_into(&mut b, deadline());
    let mut s = state();
    s.next_ordinal = u64::MAX;
    let before = s;
    assert!(matches!(
        s.observe(&r, &b, &result),
        Err(IngressError::OrdinalExhausted)
    ));
    assert_eq!(s, before);
    let mut s = state();
    let before = s;
    assert!(matches!(
        s.observe(&r, &b, &Ok(None)),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);
    let (mut foreign, mut fb) = reader([frame(), frame()].concat(), u32::MAX);
    foreign.next_packet_into(&mut fb, deadline()).unwrap();
    foreign.next_packet_into(&mut fb, deadline()).unwrap();
    assert!(matches!(
        s.observe(&foreign, &b, &result),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);
    b.clear();
    assert!(matches!(
        s.observe(&r, &b, &result),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);
    s.last_position = 100;
    let before = s;
    assert!(matches!(
        s.observe(&r, &b, &Ok(None)),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);
}

#[test]
fn actual_recovery_and_projection_failure_keep_original_source_and_atomic_counters() {
    let (mut r, mut b) = reader([vec![0; 100], frame()].concat(), u32::MAX);
    let mut s = state();
    let result = r.next_packet_into(&mut b, deadline());
    let Observation::Packet(p) = s.observe(&r, &b, &result).unwrap() else {
        panic!("recovered packet")
    };
    assert_eq!(p.observation().origin.packet_offset, Some(100));
    assert_eq!(p.source().info().recovered_bytes, 100);
    assert!(std::ptr::eq(p.source().info(), b.info().unwrap()));
    assert_eq!(s.next_ordinal, 1);
    // A real completed packet with ShortData is not a fabricated setup fragment.
    let mut short = frame();
    short.truncate(28);
    short[8..12].copy_from_slice(&3u32.to_le_bytes());
    short[4..8].copy_from_slice(&28u32.to_le_bytes());
    let sum = short[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    short[22..24].copy_from_slice(&sum.to_le_bytes());
    let (mut r, mut b) = reader(short, u32::MAX);
    let mut s = state();
    let before = s;
    let result = r.next_packet_into(&mut b, deadline());
    assert!(matches!(result, Ok(Some(WholeEvent::Packet))));
    assert!(matches!(
        s.observe(&r, &b, &result),
        Err(IngressError::Projection(ProjectionError::Data(
            crate::Format1DataError::ShortData { .. }
        )))
    ));
    assert_eq!(s, before);
}

#[test]
fn terminal_rejects_changed_position_or_a_later_packet_without_erasing_cause() {
    let (mut r, mut b) = reader(vec![], u32::MAX);
    let mut s = state();
    let result = r.next_packet_into(&mut b, deadline());
    s.observe(&r, &b, &result).unwrap();
    let before = s;
    let (mut other, mut ob) = reader(frame(), u32::MAX);
    let packet = other.next_packet_into(&mut ob, deadline());
    assert!(matches!(
        s.observe(&other, &ob, &packet),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);
    let end = other.next_packet_into(&mut ob, deadline());
    assert!(matches!(
        s.observe(&other, &ob, &end),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);
    assert!(matches!(s.permit_retry(), Err(IngressError::NotRefused)));
    assert_eq!(s, before);
}

#[test]
fn real_terminal_errors_keep_nonempty_recovery_through_summary_and_fused_calls() {
    for skipped in [1, 7, 40] {
        let bytes = [vec![0; skipped], frame()[..28].to_vec()].concat();
        let (mut r, mut b) = reader(bytes, u32::MAX);
        let mut s = state();
        let result = r.next_packet_into(&mut b, deadline());
        let error = result.as_ref().unwrap_err();
        let recovery = error.recovery.expect("actual skipped-byte recovery");
        assert_eq!(recovery.start_offset, 0);
        assert_eq!(recovery.scanned_bytes, skipped as u64);
        let ErrorKind::NoCompletePacket {
            tail: Some(tail), ..
        } = &error.reason
        else {
            panic!("{error:?}")
        };
        assert_eq!(tail.kind, TailKind::TruncatedPacket);
        assert_eq!((tail.offset, tail.bytes), (skipped as u64, 28));
        let Observation::Terminal {
            evidence: Terminal::Error(summary),
            original: Some(original),
        } = s.observe(&r, &b, &result).unwrap()
        else {
            panic!("terminal error")
        };
        assert!(std::ptr::eq(original, error));
        assert_eq!(summary.recovery, Some(recovery));
        assert_eq!(summary.recovery, error.recovery);
        assert_eq!(summary.class, ErrorClass::NoCompletePacket(Some(*tail)));
        let before = s;
        let result = r.next_packet_into(&mut b, deadline());
        assert!(
            matches!(s.observe(&r, &b, &result).unwrap(), Observation::Fused(Terminal::Error(x)) if x == summary)
        );
        assert_eq!(s, before);
    }
    // Unsynchronized EOF before any frame also carries actual recovery evidence.
    let (mut r, mut b) = reader(vec![0; 40], u32::MAX);
    let result = r.next_packet_into(&mut b, deadline());
    let error = result.as_ref().unwrap_err();
    let recovery = error.recovery.expect("unsynchronized recovery");
    assert_eq!(recovery.start_offset, 0);
    assert!(recovery.scanned_bytes > 0);
    let mut s = state();
    let Observation::Terminal {
        evidence: Terminal::Error(summary),
        ..
    } = s.observe(&r, &b, &result).unwrap()
    else {
        panic!("terminal error")
    };
    assert_eq!(summary.recovery, error.recovery);
    assert_eq!(summary.recovery, Some(recovery));
}

#[test]
fn stale_or_foreign_results_cannot_bypass_fused_refused_header_or_error_position_guards() {
    // T4: an old Err at the same terminal position is not a fused None.
    let (mut empty, mut eb) = reader(vec![], u32::MAX);
    let old_error = empty.next_packet_into(&mut eb, deadline());
    let mut s = state();
    s.observe(&empty, &eb, &old_error).unwrap();
    let before = s;
    assert!(matches!(
        s.observe(&empty, &eb, &old_error),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);

    // T15: actual error from a different reader has a different consumed position.
    let (mut partial, mut pb) = reader(vec![0x25, 0xeb, 0], u32::MAX);
    let foreign_error = partial.next_packet_into(&mut pb, deadline());
    assert_ne!(
        foreign_error.as_ref().unwrap_err().position,
        empty.position()
    );
    let mut s = state();
    let before = s;
    assert!(matches!(
        s.observe(&empty, &eb, &foreign_error),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);

    // T10: a supplied None cannot hide the reader's actual refused header.
    let (mut refused, mut rb) = reader(frame(), 28);
    let refusal = refused.next_packet_into(&mut rb, deadline());
    assert!(refusal.is_err());
    assert!(refused.refused_header().is_some());
    let mut s = state();
    let before = s;
    assert!(matches!(
        s.observe(&refused, &rb, &Ok(None)),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);

    // T22: another reader's genuine zero-DATA non-setup packet ends at exactly
    // the refused reader's position (24), isolating the refused-header guard.
    let mut header_only = frame();
    header_only.truncate(24);
    header_only[4..8].copy_from_slice(&24u32.to_le_bytes());
    header_only[8..12].copy_from_slice(&0u32.to_le_bytes());
    header_only[15] = 2;
    let sum = header_only[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    header_only[22..24].copy_from_slice(&sum.to_le_bytes());
    let (mut other, mut ob) = reader(header_only, u32::MAX);
    let packet = other.next_packet_into(&mut ob, deadline());
    assert!(matches!(packet, Ok(Some(WholeEvent::Packet))));
    assert_eq!(other.position(), refused.position());
    assert_eq!(other.position(), 24);
    let before = s;
    assert!(matches!(
        s.observe(&refused, &ob, &packet),
        Err(IngressError::InconsistentSource)
    ));
    assert_eq!(s, before);
    // Positive control: the same packet is accepted against its actual reader.
    assert!(matches!(
        s.observe(&other, &ob, &packet).unwrap(),
        Observation::Packet(_)
    ));
}
