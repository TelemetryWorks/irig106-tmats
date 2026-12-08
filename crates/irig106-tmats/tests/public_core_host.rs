//! Public source/reader/projection/reduction/return acceptance. Synthetic hand-built
//! bytes only; no captured recordings or parser/governing-record claim.
#![allow(clippy::drop_non_drop)] // Explicit exclusive-loan/source-destruction boundaries.
mod public_core_host {
    pub mod allocator;
}
use irig106_core::{BLOCK_BYTES, BlockPool, PacketBuf, WholePacketReader, WholePolicy};
use irig106_tmats::{ManagedBudget, SetupStreamEventKind, SetupSummaryClass, Span, core_host::*};
use public_core_host::allocator::{self, measured};
use std::{
    io::Cursor,
    time::{Duration, Instant},
};
fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}
// Standard says: RCC 106-24R1 Ch11 §11.1 p.11-1 (little endian);
// §11.2.1.1 a–j pp.11-5–10: [0..2] sync, [2..4] channel,
// [4..8] packet length, [8..12] DATA length, [12] Data Type Version
// (Table 11-4 p.11-6: setup 0x09/time 0x06), [13] channel sequence,
// [14] flags, [15] data type, [16..22] RTC, [22..24] header checksum.
// [24..28] setup CSDW: §11.2.7.2 Fig.11-34 pp.11-50–51:
// RCCVER=0x0e (RCC 106-22), SRCC bit8, FRMT bit9; text begins at28.
// All filler bytes are zero (§11.2.1.4 pp.11-11–12). This construction
// is independent of the production decoder; it creates no tmats trust override.
fn frame(ch: u16, seq: u8, kind: u8, srcc: bool, text: &[u8]) -> Vec<u8> {
    let data = 4 + text.len();
    let len = (24 + data + 3) & !3;
    let mut b = vec![0; len];
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&ch.to_le_bytes());
    b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    b[8..12].copy_from_slice(&(data as u32).to_le_bytes());
    b[12] = if kind == 0x11 { 6 } else { 9 };
    b[13] = seq;
    b[15] = kind;
    b[24..28].copy_from_slice(&[14, u8::from(srcc), 0, 0]);
    b[28..28 + text.len()].copy_from_slice(text);
    header(&mut b);
    b
}
fn header(b: &mut [u8]) {
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
}
// Standard says: time Format1 CSDW/date-day words, §11.2.3.2 a,
// Fig.11-12 p.11-23, ITS p.11-24, Fig.11-13 p.11-25.
fn marker() -> Vec<u8> {
    let mut b = frame(9, 0, 0x11, false, &[0; 6]);
    b[24..28].copy_from_slice(&0x11u32.to_le_bytes());
    b[32..34].copy_from_slice(&1u16.to_le_bytes());
    b
}
fn reader(bytes: Vec<u8>) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf, BlockPool) {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    // Explicit initialization primes only pool backing; it executes no reader
    // call, phase transition or tmats reduction outside the counted windows.
    {
        let mut a = pool.try_begin(2).unwrap();
        let x = a.try_next_block().unwrap();
        let y = a.try_next_block().unwrap();
        drop((x, y));
    }
    let packet = PacketBuf::new(pool.clone()).unwrap();
    let reader = WholePacketReader::stream(
        Cursor::new(bytes),
        WholePolicy::new().with_stream_opt_in(true),
        pool.clone(),
    )
    .unwrap();
    (reader, packet, pool)
}
/// Interpretations: INT-011, INT-045, INT-051, INT-052
#[test]
fn whole_host_first_transitions_refill_return_and_teardown_gate() {
    // Deliberately non-conforming pre-text stress recording: a marker and
    // ordinary traffic precede setup. It admits text larger than the small pool,
    // seals/retires the SRCC=1 update, and crosses refill boundaries under sustained
    // mixed traffic. tmats policy: ADR-0043 counts once at S, not once per owner.
    let premises = [Premise::supported(PacketLayout::V24R1, None, "synthetic")];
    let context = Context::explicit(&premises);
    allocator::start();
    let ((mut r, mut buf, pool, mut b, mut host, source_charge, config_charge), init) =
        measured(|| {
            let mut wire = marker();
            wire.extend(frame(31, 0, 0x30, false, b"before"));
            for i in 0..300 {
                wire.extend(frame(7, i as u8, 1, false, &vec![b'x'; 8192]));
            }
            wire.extend(frame(8, 0, 1, true, b"Y:z;"));
            wire.extend(marker());
            for i in 0..12000 {
                wire.extend(frame(
                    if i % 2 == 0 { 7 } else { 300 },
                    i as u8,
                    0x30,
                    false,
                    b"data",
                ));
            }
            let source_capacity = wire.capacity();
            let (r, buf, pool) = reader(wire);
            // These already-owned initialization resources join the SAME aggregate
            // ledger before host admission. Pool used_bytes includes reader/buffer
            // controls; do not count their embedded Vec header a second time.
            let source_charge = source_capacity + pool.stats().unwrap().used_bytes;
            let config_charge = std::mem::size_of_val(&context) + std::mem::size_of_val(&premises);
            let mut b = ManagedBudget::new(64 << 20);
            b.try_add(source_charge + config_charge).unwrap();
            let host =
                Host::admit(&context, Some("caller-asserted synthetic start"), 4, &mut b).unwrap();
            (r, buf, pool, b, host, source_charge, config_charge)
        });
    assert!(init.alloc > 0);
    let mut no_text = 0;
    b.try_set_limit(b.charged()).unwrap();
    {
        let (attached, attach) =
            measured(|| host.try_scope(&mut r, &mut buf, Some(1), Some(2), &mut b));
        allocator::zero(attach);
        let mut scope = attached.unwrap();
        for i in 0..12304 {
            if !(2..303).contains(&i) {
                b.try_set_limit(b.charged()).unwrap();
            } else {
                b.try_set_limit(64 << 20).unwrap();
            }
            let (result, count) = measured(|| {
                let (r, buf, _) = scope.read_access().unwrap().into_parts();
                let actual = r.next_packet_into(buf, deadline());
                let mut p = scope.project(&actual).unwrap();
                let result = p.try_apply(&mut b);
                if result.is_ok() {
                    for c in p.changes().unwrap() {
                        let rec = c.record();
                        let _ = (
                            rec.ordinal(),
                            c.event(),
                            c.late_evidence_changed(),
                            c.terminal_applied(),
                        );
                        for e in rec.evidence() {
                            for reading in e.readings() {
                                let _ = (reading.kind(), reading.status(), reading.label());
                            }
                        }
                    }
                }
                result
            });
            result.unwrap();
            if !(2..303).contains(&i) {
                allocator::zero(count);
                no_text += 1;
            } else {
                assert!(
                    count.alloc + count.zeroed + count.realloc > 0,
                    "setup window must see allocations"
                );
            }
        }
        let (_, count) = measured(|| {
            let (r, buf, _) = scope.read_access().unwrap().into_parts();
            let actual = r.next_packet_into(buf, deadline());
            let mut p = scope.project(&actual).unwrap();
            assert_eq!(p.outcome().unwrap(), Outcome::Terminal);
            p.try_apply(&mut b).unwrap();
            let _ = p.changes().unwrap().count();
        });
        allocator::zero(count);
        let (_, count) = measured(|| {
            let (r, buf, _) = scope.read_access().unwrap().into_parts();
            let actual = r.next_packet_into(buf, deadline());
            let mut p = scope.project(&actual).unwrap();
            assert_eq!(p.outcome().unwrap(), Outcome::Fused);
            p.try_apply(&mut b).unwrap();
            assert_eq!(p.changes().unwrap().count(), 0);
        });
        allocator::zero(count);
    }
    assert_eq!(
        host.managed_bytes().unwrap() + source_charge + config_charge,
        b.charged()
    );
    assert!(host.record(0).unwrap().text_len() > 4 * BLOCK_BYTES);
    assert!(
        !host
            .record(0)
            .unwrap()
            .has_finding(Finding::InitialSealBoundary)
    );
    // SRCC=0 update stays active independently of the sealed SRCC=1 owner.
    assert_eq!(pool.stats().unwrap().general_bytes, 0);
    assert_eq!(pool.stats().unwrap().coalesced_bytes, 0);
    drop((r, buf, pool));
    b.try_release(source_charge).unwrap(); // only after actual external destruction
    assert_eq!(
        host.record(0)
            .unwrap()
            .text_spans()
            .map(|s| s.len())
            .sum::<usize>(),
        300 * 8192
    );
    assert!(!host.record(1).unwrap().is_active());
    let summary = host
        .record(1)
        .unwrap()
        .receipt(0)
        .unwrap()
        .summary()
        .unwrap();
    assert!(
        summary
            .ordinary(SetupSummaryClass::OtherChannel)
            .count()
            .unwrap()
            > 0
    );
    let charge = host.managed_bytes().unwrap();
    assert_eq!(b.charged(), charge + config_charge);
    drop(host);
    assert_eq!(b.charged(), charge + config_charge); // destruction is not a refund
    b.try_release(charge).unwrap();
    drop(context);
    drop(premises);
    b.try_release(config_charge).unwrap();
    assert_eq!(b.charged(), 0);
    drop(b);
    allocator::finish();
    assert!(no_text >= 12000);
    eprintln!(
        "whole-host initialization {init:?}; {no_text} no-text windows=0 alloc/0 alloc_zeroed/0 realloc; setup pairs balanced at teardown"
    );
}
#[test]
fn public_refusals_preserve_pending_and_capacity_is_permanent() {
    let ps = [Premise::supported(PacketLayout::V24R1, None, "synthetic")];
    let c = Context::explicit(&ps);
    let mut b = ManagedBudget::new(16 << 20);
    assert_eq!(
        Host::admit(&c, None, usize::MAX, &mut b)
            .unwrap_err()
            .kind(),
        ErrorKind::SizeOverflow
    );
    assert_eq!(b.charged(), 0);
    let mut host = Host::admit(&c, None, 0, &mut b).unwrap();
    let (mut r, mut buf, _) = reader(frame(7, 0, 1, false, b"A:b;"));
    let charge = b.charged();
    {
        let mut scope = host
            .try_scope(&mut r, &mut buf, None, None, &mut b)
            .unwrap();
        assert_eq!(
            scope.project(&Ok(None)).unwrap_err().kind(),
            ErrorKind::ReadRequired
        );
        let (r, buf, _) = scope.read_access().unwrap().into_parts();
        let actual = r.next_packet_into(buf, deadline());
        assert_eq!(
            scope.read_access().unwrap_err().kind(),
            ErrorKind::ProjectionOutstanding
        );
        let mut p = scope.project(&actual).unwrap();
        for _ in 0..2 {
            assert_eq!(
                p.try_apply(&mut b).unwrap_err().kind(),
                ErrorKind::ActiveCapacityExceeded
            );
            assert_eq!(b.charged(), charge);
            assert_eq!(p.host().record_count(), 0);
            assert!(p.changes().is_none());
        }
        assert_eq!(
            p.permit_core_retry().unwrap_err().kind(),
            ErrorKind::WrongOutcome
        );
        drop(p);
        assert_eq!(
            scope.read_access().unwrap_err().kind(),
            ErrorKind::UnfinishedDelivery
        );
    }
    assert_eq!(
        host.try_scope(&mut r, &mut buf, None, None, &mut b)
            .unwrap_err()
            .kind(),
        ErrorKind::ScopeAlreadyAttached
    );
    assert_eq!(b.charged(), charge);
}
/// Interpretations: INT-011, INT-045, INT-051, INT-052
#[test]
fn public_text_views_handoff_retirement_and_explicit_retry() {
    let ps = [Premise::supported(PacketLayout::V24R1, None, "synthetic")];
    let c = Context::explicit(&ps);
    let mut b = ManagedBudget::new(16 << 20);
    let mut h = Host::admit(&c, Some("asserted"), 2, &mut b).unwrap();
    let bytes = [
        marker(),
        frame(7, 0, 1, false, b"A:b;"),
        frame(8, 0, 1, true, b"C:d;"),
        marker(),
        frame(7, 1, 1, false, b"E:f;"),
    ]
    .concat();
    let (mut r, mut buf, pool) = reader(bytes);
    {
        let mut s = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
        for i in 0..5 {
            let (r, buf, _) = s.read_access().unwrap().into_parts();
            let actual = r.next_packet_into(buf, deadline());
            let mut p = s.project(&actual).unwrap();
            if i == 4 {
                let old = b.charged();
                b.try_set_limit(old).unwrap();
                let info = p.packet().info().unwrap() as *const _;
                for _ in 0..2 {
                    let error = p.try_apply(&mut b).unwrap_err();
                    assert_eq!(error.kind(), ErrorKind::BudgetExhausted);
                    assert_eq!(
                        error.admission_phase(),
                        Some(irig106_tmats::AdmissionPhase::Preflight)
                    );
                    let refusal = error.budget().expect("original budget refusal retained");
                    assert_eq!(refusal.limit(), b.limit());
                    assert_eq!(refusal.charged(), old);
                    assert!(!refusal.overflowed());
                    assert!(refusal.requested() > 0);
                    assert_eq!(error.requested_additional(), Some(refusal.requested()));
                    assert_eq!(b.try_add(refusal.requested()).unwrap_err(), refusal);
                    assert_eq!(b.charged(), old);
                    assert_eq!(p.packet().info().unwrap() as *const _, info);
                }
                b.try_set_limit(16 << 20).unwrap();
            }
            p.try_apply(&mut b).unwrap();
            assert_eq!(
                p.try_apply(&mut b).unwrap_err().kind(),
                ErrorKind::AlreadyAccepted
            );
            assert_eq!(p.host().managed_bytes(), Some(b.charged()));
            if i == 4 {
                let events: Vec<_> = p
                    .changes()
                    .unwrap()
                    .filter_map(|c| c.event())
                    .map(|e| e.kind())
                    .collect();
                assert_eq!(
                    events,
                    [
                        SetupStreamEventKind::Joined,
                        SetupStreamEventKind::OtherChannel
                    ]
                );
            }
        }
    }
    assert_eq!(h.record_count(), 2);
    assert_eq!(h.active_count(), 1);
    let r0 = h.record(0).unwrap();
    assert_eq!(
        r0.text_spans().flatten().copied().collect::<Vec<_>>(),
        b"A:b;E:f;"
    );
    assert_eq!(r0.frames().count(), 2);
    let span = Span::new(2, 4, 8).unwrap();
    assert_eq!(
        r0.text_range(span)
            .unwrap()
            .flatten()
            .copied()
            .collect::<Vec<_>>(),
        b"b;E:"
    );
    assert_eq!(
        r0.map_range(span)
            .unwrap()
            .map(|m| m.assembled.len())
            .sum::<usize>(),
        4
    );
    assert!(!h.record(1).unwrap().is_active());
    assert_eq!(
        h.record(1)
            .unwrap()
            .receipt(0)
            .unwrap()
            .closed_by()
            .unwrap()
            .record_ordinal(),
        0
    );
    assert!(h.pending_summary().is_none());
    drop((r, buf, pool));
    assert_eq!(
        h.record(0)
            .unwrap()
            .receipt(0)
            .unwrap()
            .packet_info()
            .unwrap()
            .header
            .channel(),
        7
    );
}
#[test]
fn public_types_views_and_every_returned_iterator_are_send_and_sync() {
    fn ss<T: Send + Sync>() {}
    fn value<T: Send + Sync>(_: T) {}
    struct SendOnly(std::cell::Cell<u8>);
    impl std::io::Read for SendOnly {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            let _ = self.0.get();
            Ok(0)
        }
    }
    fn send<T: Send>() {}
    send::<Scope<'_, '_, SendOnly>>();
    send::<Pending<'_, '_, SendOnly>>();
    send::<ReadAccess<'_, SendOnly>>();
    ss::<Host<'_>>();
    ss::<Context<'_>>();
    ss::<Premise<'_>>();
    ss::<PacketLayout>();
    ss::<Error>();
    ss::<ErrorKind>();
    ss::<ReadKind>();
    ss::<Outcome>();
    ss::<Phase>();
    ss::<Finding>();
    ss::<ReadingKind>();
    ss::<ReadingStatus>();
    ss::<ContinuityStatus>();
    ss::<TerminalKind>();
    ss::<TerminalError>();
    ss::<Scope<'_, '_, Cursor<Vec<u8>>>>();
    ss::<Pending<'_, '_, Cursor<Vec<u8>>>>();
    ss::<ReadAccess<'_, Cursor<Vec<u8>>>>();
    ss::<Record<'_>>();
    ss::<Receipt<'_>>();
    ss::<Evidence<'_>>();
    ss::<Reading<'_>>();
    ss::<Change<'_>>();
    ss::<Seal<'_>>();
    ss::<Continuity<'_>>();
    ss::<Terminal<'_>>();
    let ps = [Premise::supported(PacketLayout::V24R1, None, "traits")];
    let ctx = Context::explicit(&ps);
    let mut b = ManagedBudget::new(16 << 20);
    let mut h = Host::admit(&ctx, Some("asserted"), 2, &mut b).unwrap();
    let (mut r, mut buf, _) = reader([frame(7, 0, 1, true, b"A:b;"), marker()].concat());
    {
        let mut s = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
        for _ in 0..2 {
            let (r, buf, _) = s.read_access().unwrap().into_parts();
            let actual = r.next_packet_into(buf, deadline());
            let mut p = s.project(&actual).unwrap();
            p.try_apply(&mut b).unwrap();
            value(p.changes().unwrap());
        }
    }
    value(h.records());
    value(h.changes());
    value(h.prefix_evidence());
    let r = h.record(0).unwrap();
    value(r.fragments());
    value(r.text_spans());
    value(r.text_range(Span::new(0, 4, 4).unwrap()).unwrap());
    value(r.map_range(Span::new(0, 4, 4).unwrap()).unwrap());
    value(r.frames());
    value(r.receipts());
    value(r.join_witnesses());
    value(r.evidence());
    for e in r.evidence() {
        value(e.findings());
        value(e.readings());
    }
}
#[test]
fn every_staged_allocation_failure_is_typed_atomic_and_retryable() {
    let ps = [Premise::supported(
        PacketLayout::V24R1,
        None,
        "allocation refusal",
    )];
    let c = Context::explicit(&ps);
    let mut b = ManagedBudget::new(16 << 20);
    let mut h = Host::admit(&c, None, 2, &mut b).unwrap();
    let (mut r, mut buf, _) = reader(frame(7, 0, 1, true, b"A:b;C:d;"));
    let mut s = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
    let (r, buf, _) = s.read_access().unwrap().into_parts();
    let actual = r.next_packet_into(buf, deadline());
    let mut p = s.project(&actual).unwrap();
    let before = b.charged();
    let mut refusals = 0;
    for fail_index in 0..64 {
        allocator::fail_after(fail_index);
        match p.try_apply(&mut b) {
            Err(e) => {
                assert_eq!(
                    e.kind(),
                    ErrorKind::AllocationFailed,
                    "factory {fail_index}: {e:?}"
                );
                assert_eq!(b.charged(), before);
                assert_eq!(p.host().record_count(), 0);
                assert!(p.changes().is_none());
                assert_eq!(p.host().managed_bytes(), Some(before));
                refusals += 1;
            }
            Ok(_) => break,
        }
    }
    // Disable an unconsumed countdown after the first fully successful build.
    allocator::clear_failure();
    assert!(
        refusals >= 6,
        "must cover owner/index/locator/input/text/frame factories"
    );
    assert_eq!(p.host().record_count(), 1);
    assert_eq!(p.host().managed_bytes(), Some(b.charged()));
}
#[test]
fn actual_core_refusals_require_explicit_permission_and_never_advance_the_producer() {
    let ps = [Premise::supported(PacketLayout::V24R1, None, "refusal")];
    let c = Context::explicit(&ps);
    let mut b = ManagedBudget::new(16 << 20);
    let mut h = Host::admit(&c, None, 1, &mut b).unwrap();
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let mut buf = PacketBuf::new(pool.clone()).unwrap();
    let mut r = WholePacketReader::stream(
        Cursor::new(frame(7, 0, 1, true, b"A:b;")),
        WholePolicy::new().with_hard_limit(28),
        pool,
    )
    .unwrap();
    let charged = b.charged();
    b.try_set_limit(charged).unwrap();
    let mut s = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
    for i in 0..3 {
        let (_, counts) = measured(|| {
            let (r, buf, kind) = s.read_access().unwrap().into_parts();
            assert_eq!(
                kind,
                if i == 0 {
                    ReadKind::Next
                } else {
                    ReadKind::ExplicitCoreRetry
                }
            );
            let actual = r.next_packet_into(buf, deadline());
            assert!(actual.is_err());
            let mut p = s.project(&actual).unwrap();
            assert_eq!(p.outcome().unwrap(), Outcome::CoreRefusal);
            assert_eq!(
                p.try_apply(&mut b).unwrap_err().kind(),
                ErrorKind::CoreRetryRequired
            );
            assert!(p.changes().is_none());
            assert_eq!(p.host().record_count(), 0);
            assert!(p.host().terminal().is_none());
            p.permit_core_retry().unwrap();
            assert_eq!(
                p.try_apply(&mut b).unwrap_err().kind(),
                ErrorKind::AlreadyAccepted
            );
            assert_eq!(b.charged(), charged);
            assert_eq!(p.host().record_count(), 0);
            assert_eq!(
                p.permit_core_retry().unwrap_err().kind(),
                ErrorKind::AlreadyAccepted
            );
            assert!(p.changes().is_none());
        });
        allocator::zero(counts);
        assert_eq!(b.charged(), charged);
    }
}
#[test]
fn detected_foreign_and_stale_actual_results_preserve_the_unaccepted_delivery() {
    let ps = [Premise::supported(PacketLayout::V24R1, None, "association")];
    let c = Context::explicit(&ps);
    for stale in [false, true] {
        let mut b = ManagedBudget::new(16 << 20);
        let mut h = Host::admit(&c, None, 1, &mut b).unwrap();
        let (mut r, mut buf, _) = reader(frame(7, 0, 1, true, b"A:b;"));
        let mut s = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
        let (reader, packet, _) = s.read_access().unwrap().into_parts();
        let actual = reader.next_packet_into(packet, deadline());
        let foreign = if stale {
            None
        } else {
            let (mut other, mut target, _) = self::reader(Vec::new());
            Some(other.next_packet_into(&mut target, deadline()))
        };
        if stale {
            let mut p = s.project(&actual).unwrap();
            p.try_apply(&mut b).unwrap();
            drop(p);
            let _ = s.read_access().unwrap();
        } // no new read: packet floor detects replay
        let before = b.charged();
        let count = s.host().record_count();
        let mut p = s.project(foreign.as_ref().unwrap_or(&actual)).unwrap();
        assert_eq!(
            p.outcome().unwrap_err().kind(),
            ErrorKind::InconsistentEvidence
        );
        assert_eq!(
            p.try_apply(&mut b).unwrap_err().kind(),
            ErrorKind::InconsistentEvidence
        );
        assert_eq!(
            p.permit_core_retry().unwrap_err().kind(),
            ErrorKind::InconsistentEvidence
        );
        assert!(p.changes().is_none());
        assert_eq!(p.host().record_count(), count);
        assert_eq!(b.charged(), before);
        drop(p);
        assert_eq!(
            s.read_access().unwrap_err().kind(),
            ErrorKind::UnfinishedDelivery
        );
    }
}
#[test]
fn missing_unsupported_and_conflicting_layouts_retain_their_readings_and_withhold_a_seal() {
    for (ps, status) in [
        (vec![], ReadingStatus::Unavailable),
        (
            vec![Premise::unsupported(88, None, "opaque")],
            ReadingStatus::Unsupported,
        ),
        (
            vec![
                Premise::supported(PacketLayout::V24R1, None, "a"),
                Premise::supported(PacketLayout::V22, None, "b"),
            ],
            ReadingStatus::Conflicting,
        ),
    ] {
        let c = Context::explicit(&ps);
        let mut b = ManagedBudget::new(16 << 20);
        let mut h = Host::admit(&c, Some("asserted"), 1, &mut b).unwrap();
        let (mut r, mut buf, _) = reader([frame(7, 0, 1, true, b"A:b;"), marker()].concat());
        {
            let mut s = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
            for _ in 0..2 {
                let (r, buf, _) = s.read_access().unwrap().into_parts();
                let actual = r.next_packet_into(buf, deadline());
                let mut p = s.project(&actual).unwrap();
                p.try_apply(&mut b).unwrap();
            }
        }
        let rec = h.record(0).unwrap();
        assert!(rec.seal().is_none());
        assert!(
            rec.evidence()
                .flat_map(|e| e.readings())
                .any(|r| r.kind() == ReadingKind::Layout && r.status() == status)
        );
        assert_eq!(rec.text_len(), 4);
        assert_eq!(h.managed_bytes(), Some(b.charged()));
    }
}
/// Interpretations: INT-011, INT-045, INT-051, INT-052
#[test]
fn real_clean_and_nonclean_terminals_return_qualified_changes_once_at_zero_headroom() {
    for noise in [0, 40] {
        let ps = [Premise::supported(PacketLayout::V24R1, None, "terminal")];
        let c = Context::explicit(&ps);
        let mut b = ManagedBudget::new(16 << 20);
        let mut h = Host::admit(&c, None, 1, &mut b).unwrap();
        let mut bytes = frame(7, 0, 1, false, b"A:b;");
        bytes.extend(vec![0; noise]);
        let (mut r, mut buf, _) = reader(bytes);
        {
            let mut s = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
            {
                let (r, buf, _) = s.read_access().unwrap().into_parts();
                let actual = r.next_packet_into(buf, deadline());
                let mut p = s.project(&actual).unwrap();
                p.try_apply(&mut b).unwrap();
                assert_eq!(
                    p.changes()
                        .unwrap()
                        .map(|c| c.terminal_applied())
                        .collect::<Vec<_>>(),
                    [false]
                );
            }
            b.try_set_limit(b.charged()).unwrap();
            for fused in [false, true] {
                let (_, calls) = measured(|| {
                    let (r, buf, _) = s.read_access().unwrap().into_parts();
                    let actual = r.next_packet_into(buf, deadline());
                    let mut p = s.project(&actual).unwrap();
                    assert_eq!(
                        p.outcome().unwrap(),
                        if fused {
                            Outcome::Fused
                        } else {
                            Outcome::Terminal
                        }
                    );
                    p.try_apply(&mut b).unwrap();
                    let mut changes = p.changes().unwrap();
                    if !fused {
                        assert!(changes.next().unwrap().terminal_applied());
                    }
                    assert!(changes.next().is_none());
                });
                allocator::zero(calls);
            }
        }
        assert_eq!(h.active_count(), 0);
        assert_eq!(
            h.terminal().unwrap().kind(),
            if noise == 0 {
                TerminalKind::Clean
            } else {
                TerminalKind::Tail
            }
        );
        assert_eq!(h.managed_bytes(), Some(b.charged()));
    }
}
#[test]
fn an_unprojectable_real_setup_packet_retains_the_actual_result_and_blocks_the_scan() {
    let ps = [Premise::supported(PacketLayout::V24R1, None, "short setup")];
    let c = Context::explicit(&ps);
    let mut b = ManagedBudget::new(16 << 20);
    let mut h = Host::admit(&c, None, 1, &mut b).unwrap();
    let mut bytes = frame(7, 0, 1, false, b"");
    bytes[8..12].copy_from_slice(&2u32.to_le_bytes());
    header(&mut bytes);
    let (mut r, mut buf, _) = reader(bytes);
    let before = b.charged();
    let mut s = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
    let (r, buf, _) = s.read_access().unwrap().into_parts();
    let actual = r.next_packet_into(buf, deadline());
    assert!(matches!(actual, Ok(Some(irig106_core::WholeEvent::Packet))));
    let mut p = s.project(&actual).unwrap();
    assert!(std::ptr::eq(p.actual(), &actual));
    assert_eq!(p.packet().info().unwrap().header.data_length(), 2);
    assert_eq!(
        p.outcome().unwrap_err().kind(),
        ErrorKind::ProjectionUnavailable
    );
    assert_eq!(
        p.try_apply(&mut b).unwrap_err().kind(),
        ErrorKind::ProjectionUnavailable
    );
    assert_eq!(p.host().record_count(), 0);
    assert_eq!(b.charged(), before);
    drop(p);
    assert_eq!(
        s.read_access().unwrap_err().kind(),
        ErrorKind::UnfinishedDelivery
    );
}

/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn an_untrusted_first_candidate_refuses_a_new_channel_seed_without_publication() {
    let ps = [Premise::supported(
        PacketLayout::V24R1,
        None,
        "untrusted first candidate",
    )];
    let c = Context::explicit(&ps);
    let mut b = ManagedBudget::new(16 << 20);
    let mut h = Host::admit(&c, Some("asserted start"), 1, &mut b).unwrap();
    // Standard says: §11.2.1.4 pp.11-11–12, 8-bit DATA checksum excludes
    // the primary header. Marker DATA sums to 0x12; stored 0x00 mismatches.
    // tmats policy: INT-045 never replaces an untrusted first candidate.
    let mut bad = marker();
    bad[14] = 1;
    header(&mut bad);
    let (mut r, mut buf, _) = reader([bad, frame(7, 0, 1, true, b"A:b;")].concat());
    let mut scope = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
    {
        let (r, buf, _) = scope.read_access().unwrap().into_parts();
        let actual = r.next_packet_into(buf, deadline());
        assert!(matches!(
            buf.info().unwrap().ranges.data_checksum,
            irig106_core::DataChecksumState::Mismatch { .. }
        ));
        let mut p = scope.project(&actual).unwrap();
        p.try_apply(&mut b).unwrap();
        assert!(
            p.host()
                .prefix_evidence()
                .flat_map(|e| e.findings())
                .any(|f| f == Finding::InitialFirstCandidateUntrusted)
        );
    }
    let charge = b.charged();
    b.try_set_limit(charge).unwrap();
    let (r, buf, _) = scope.read_access().unwrap().into_parts();
    let actual = r.next_packet_into(buf, deadline());
    let mut p = scope.project(&actual).unwrap();
    let info = p.packet().info().unwrap() as *const _;
    let prefix: Vec<_> = p
        .host()
        .prefix_evidence()
        .flat_map(|e| e.findings())
        .collect();
    for _ in 0..2 {
        let error = p.try_apply(&mut b).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::UnavailableSeed);
        assert_eq!(error.budget(), None);
        assert_eq!(error.admission_phase(), None);
        assert_eq!(error.requested_additional(), None);
        assert_eq!((b.limit(), b.charged()), (charge, charge));
        assert_eq!(p.host().record_count(), 0);
        assert_eq!(p.host().active_count(), 0);
        assert_eq!(p.host().managed_bytes(), Some(charge));
        assert_eq!(
            p.host()
                .prefix_evidence()
                .flat_map(|e| e.findings())
                .collect::<Vec<_>>(),
            prefix
        );
        assert!(p.changes().is_none());
        assert!(std::ptr::eq(p.actual(), &actual));
        assert_eq!(p.packet().info().unwrap() as *const _, info);
    }
    drop(p);
    assert_eq!(
        scope.read_access().unwrap_err().kind(),
        ErrorKind::UnfinishedDelivery
    );
}

#[test]
fn public_debug_uses_public_configuration_names_and_bounded_fields() {
    let premises = [
        Premise::supported(PacketLayout::V24R1, Some(9), "private caller text"),
        Premise::unsupported(99, None, "opaque caller text"),
    ];
    let context = Context::explicit(&premises);
    let supported = format!("{:?}", premises[0]);
    let unsupported = format!("{:?}", premises[1]);
    let context = format!("{context:?}");
    assert_eq!(
        supported,
        "Premise { layout: Some(V24R1), unsupported_raw: None, input: Some(9), label_bytes: 19 }"
    );
    assert_eq!(
        unsupported,
        "Premise { layout: None, unsupported_raw: Some(99), input: None, label_bytes: 18 }"
    );
    assert!(context.starts_with("Context { label:"));
    assert!(context.ends_with("premise_count: 2 }"));
    for text in [&supported, &unsupported, &context] {
        for hidden in [
            "LayoutPremise",
            "SetupLayoutContext",
            "LayoutRequest",
            "LayoutDescriptor",
            "private caller text",
            "opaque caller text",
        ] {
            assert!(
                !text.contains(hidden),
                "internal/caller detail leaked: {text}"
            );
        }
    }
}

#[test]
fn a_supported_full_ledger_overflow_refuses_host_admission_atomically() {
    let premises = [Premise::supported(PacketLayout::V24R1, None, "overflow")];
    let context = Context::explicit(&premises);
    // A synthetic caller registration via supported ledger calls, not a claim
    // to allocate usize::MAX bytes or a hook corrupting private budget fields.
    let mut budget = ManagedBudget::new(usize::MAX);
    budget.try_add(usize::MAX).unwrap();
    let before = (budget.limit(), budget.charged());
    let error = Host::admit(&context, None, 0, &mut budget).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::SizeOverflow);
    assert_eq!(
        error.admission_phase(),
        Some(irig106_tmats::AdmissionPhase::Preflight)
    );
    let detail = error.budget().unwrap();
    assert!(detail.overflowed());
    assert!(detail.requested() > 0);
    assert_eq!(error.requested_additional(), Some(detail.requested()));
    assert_eq!(detail.limit(), before.0);
    assert_eq!(detail.charged(), before.1);
    assert_eq!(budget.try_add(detail.requested()).unwrap_err(), detail);
    assert_eq!((budget.limit(), budget.charged()), before);
}

// R3c: these windows include the ACTUAL first descriptor publication, not a
// prewarmed revision borrow. The private write/order oracle independently pins
// the exact frozen owner set; the public host executes the same transaction.
#[test]
fn immutable_handoff_first_multi_seal_and_superseded_empty_terminals_allocate_nothing() {
    for boundary in 0..3 {
        let ps = [Premise::supported(
            PacketLayout::V24R1,
            None,
            "synthetic R3c",
        )];
        let c = Context::explicit(&ps);
        let mut wire = Vec::new();
        if boundary == 0 {
            wire.extend(marker());
        }
        wire.extend(frame(7, 0, 1, boundary == 0, b""));
        wire.extend(frame(
            if boundary == 0 { 8 } else { 7 },
            2,
            1,
            boundary == 0,
            b"",
        ));
        if boundary == 0 {
            wire.extend(marker());
        }
        if boundary == 2 {
            wire.extend([0; 40]);
        }
        let (mut r, mut buf, pool) = reader(wire);
        let mut b = ManagedBudget::new(16 << 20);
        let mut h = Host::admit(&c, Some("asserted start"), 2, &mut b).unwrap();
        {
            let mut scope = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
            let preceding = if boundary == 0 { 3 } else { 2 };
            for _ in 0..preceding {
                let (r, buf, _) = scope.read_access().unwrap().into_parts();
                let actual = r.next_packet_into(buf, deadline());
                scope.project(&actual).unwrap().try_apply(&mut b).unwrap();
            }
            assert_eq!(scope.host().active_count(), 2);
            b.try_set_limit(b.charged()).unwrap();
            let charged = b.charged();
            let (_, calls) = measured(|| {
                let (r, buf, _) = scope.read_access().unwrap().into_parts();
                let actual = r.next_packet_into(buf, deadline());
                let mut pending = scope.project(&actual).unwrap();
                pending.try_apply(&mut b).unwrap();
                assert_eq!(pending.host().active_count(), 0);
                assert_eq!(pending.changes().unwrap().count(), 2);
                for record in pending.host().records() {
                    assert_eq!(record.text_len(), 0);
                    assert_eq!(record.receipts().count(), 1);
                }
            });
            allocator::zero(calls);
            assert_eq!(b.charged(), charged);
        }
        drop((r, buf, pool));
        assert_eq!(h.records().count(), 2);
        assert_eq!(h.managed_bytes(), Some(b.charged()));
    }
}

// R4/R5 stays private. These actual first no-text transitions execute its
// prepare/validate/publish path in THIS whole-binary allocator gate. The +1
// positive follower is a setup admission: its existing text/page allocations
// belong to the separately measured setup window, not a false no-text claim.
#[test]
fn structural_first_boundary_and_late_negative_resolution_have_no_allocator_entry_calls() {
    for follower in [1u8, 2] {
        let ps = [Premise::supported(
            PacketLayout::V24R1,
            None,
            "synthetic structural gate",
        )];
        let c = Context::explicit(&ps);
        let wire = [
            marker(),
            frame(7, 0, 1, true, b"A:b;"),
            marker(),
            if follower == 1 {
                frame(7, 1, 1, true, b"C:d;")
            } else {
                frame(7, 2, 0x30, false, b"ordinary")
            },
            frame(8, 0, 0x30, false, b"other"),
        ]
        .concat();
        let (mut r, mut buf, pool) = reader(wire);
        let mut b = ManagedBudget::new(16 << 20);
        let mut h = Host::admit(&c, Some("caller start"), 2, &mut b).unwrap();
        {
            let mut scope = h.try_scope(&mut r, &mut buf, None, None, &mut b).unwrap();
            for _ in 0..2 {
                let (r, buf, _) = scope.read_access().unwrap().into_parts();
                let actual = r.next_packet_into(buf, deadline());
                scope.project(&actual).unwrap().try_apply(&mut b).unwrap();
            }
            b.try_set_limit(b.charged()).unwrap();
            let paid = b.charged();
            let (_, calls) = measured(|| {
                let (r, buf, _) = scope.read_access().unwrap().into_parts();
                let actual = r.next_packet_into(buf, deadline());
                let mut p = scope.project(&actual).unwrap();
                p.try_apply(&mut b).unwrap();
                assert_eq!(p.host().active_count(), 0);
                assert_eq!(p.changes().unwrap().count(), 1);
                assert!(p.host().record(0).unwrap().seal().is_some());
            });
            allocator::zero(calls);
            assert_eq!(b.charged(), paid);
            if follower == 1 {
                b.try_set_limit(16 << 20).unwrap();
            }
            let (_, calls) = measured(|| {
                let (r, buf, _) = scope.read_access().unwrap().into_parts();
                let actual = r.next_packet_into(buf, deadline());
                let mut p = scope.project(&actual).unwrap();
                p.try_apply(&mut b).unwrap();
                assert!(p.host().record(0).unwrap().continuity().is_some());
            });
            if follower == 2 {
                allocator::zero(calls);
                assert_eq!(b.charged(), paid);
            } else {
                assert!(
                    calls.alloc > 0,
                    "positive follower also admits real new setup bytes"
                );
            }
            b.try_set_limit(b.charged()).unwrap();
            for _ in 0..2 {
                let (_, calls) = measured(|| {
                    let (r, buf, _) = scope.read_access().unwrap().into_parts();
                    let actual = r.next_packet_into(buf, deadline());
                    let mut p = scope.project(&actual).unwrap();
                    p.try_apply(&mut b).unwrap();
                    let _ = p.host().changes().count();
                });
                allocator::zero(calls);
            }
        }
        drop((r, buf, pool));
        assert_eq!(
            h.record(0)
                .unwrap()
                .text_range(Span::new(0, 4, 4).unwrap())
                .unwrap()
                .flatten()
                .copied()
                .collect::<Vec<_>>(),
            b"A:b;"
        );
        assert_eq!(h.managed_bytes(), Some(b.charged()));
    }
}
