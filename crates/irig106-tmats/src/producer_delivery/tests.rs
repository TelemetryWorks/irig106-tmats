// These tests deliberately end borrowed delivery/scope fences at explicit
// protocol boundaries. The types own no resources and have no Drop side effects.
#![allow(clippy::drop_non_drop)]
use super::*;
use crate::{
    CorePacketSource, SetupStreamEventKind,
    setup_layout::{ExactSetupLayout, LayoutPremise, LayoutRequest, SetupLayoutContext},
    setup_sequence::mapped::{
        AdmissionError,
        phase::{Kind, Role, SessionStart, Spec},
    },
    traversal_ingress::{ErrorClass, Terminal},
};
use irig106_core::{BLOCK_BYTES, BlockPool, WholePolicy};
use std::{
    cell::Cell,
    io::{self, Cursor},
    rc::Rc,
    time::{Duration, Instant},
};

// Synthetic little-endian fixtures: the hash-pinned header/setup/time sources
// and byte layout in phase_trust/guide_examples.rs, not a second decoder.
fn header(b: &mut [u8]) {
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
}
fn frame(channel: u16, seq: u8, kind: u8, body: &[u8]) -> Vec<u8> {
    let len = (24 + body.len() + 3) & !3;
    let mut b = vec![0; len];
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&channel.to_le_bytes());
    b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    b[8..12].copy_from_slice(&(body.len() as u32).to_le_bytes());
    b[12] = if kind == 0x11 { 6 } else { 9 };
    b[13] = seq;
    b[15] = kind;
    b[24..24 + body.len()].copy_from_slice(body);
    header(&mut b);
    b
}
fn setup(seq: u8, text: &[u8]) -> Vec<u8> {
    let mut body = vec![14, 1, 0, 0];
    body.extend(text);
    frame(7, seq, 1, &body)
}
struct Tracked {
    cursor: Cursor<Vec<u8>>,
    reads: Rc<Cell<usize>>,
    fail_at_end: bool,
}
impl Read for Tracked {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.reads.set(self.reads.get() + 1);
        if self.fail_at_end && self.cursor.position() == self.cursor.get_ref().len() as u64 {
            return Err(io::Error::other("synthetic source failure"));
        }
        self.cursor.read(b)
    }
}
fn reader(
    bytes: Vec<u8>,
    hard: u32,
    fail: bool,
) -> (
    WholePacketReader<Tracked>,
    PacketBuf,
    BlockPool,
    Rc<Cell<usize>>,
) {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let reads = Rc::new(Cell::new(0));
    let r = WholePacketReader::stream(
        Tracked {
            cursor: Cursor::new(bytes),
            reads: reads.clone(),
            fail_at_end: fail,
        },
        WholePolicy::new()
            .with_stream_opt_in(true)
            .with_hard_limit(hard),
        pool.clone(),
    )
    .unwrap();
    let buf = PacketBuf::new(pool.clone()).unwrap();
    (r, buf, pool, reads)
}
fn context<T>(f: impl FnOnce(&SetupLayoutContext<'_>) -> T) -> T {
    let premises = [LayoutPremise::caller(
        LayoutRequest::Supported(ExactSetupLayout::V24R1),
        Some(1),
        "test layout premise",
    )];
    f(&SetupLayoutContext::explicit(&premises))
}
fn make_bank<'c>(ctx: &'c SetupLayoutContext<'c>, b: &mut ManagedBudget) -> Bank<'c> {
    Bank::admit(
        &[Spec {
            channel: 7,
            kind: Kind::Update,
        }],
        ctx,
        SessionStart {
            label: Some("caller asserted start"),
        },
        b,
    )
    .unwrap()
}
fn next(
    scope: &mut DeliveryScope<'_, '_, Tracked>,
    calls: &Cell<usize>,
    expected: ReadKind,
) -> ActualResult {
    let access = scope.read_access().unwrap();
    assert_eq!(access.kind, expected);
    access.packet.clear();
    calls.set(calls.get() + 1);
    // The only actual I/O invocation is in this HOST fixture, outside the library.
    access
        .reader
        .next_packet_into(access.packet, Instant::now() + Duration::from_secs(5))
}
fn bank_snapshot(bank: &Bank<'_>) -> String {
    let seq = bank.sequence(0).unwrap();
    format!(
        "{:?}/{:?}/{}/{}/{:?}/{:?}",
        bank.state(0).unwrap(),
        seq.pairs().as_ptr(),
        seq.pair_capacity(),
        seq.text_len(),
        bank.managed_bytes(),
        bank.events().collect::<Vec<_>>()
    )
}
fn ordinal(p: &Pending<'_, '_, Tracked>) -> u64 {
    match p.observation().unwrap() {
        Observation::Packet(raw) => raw.observation().origin.packet_ordinal.unwrap(),
        _ => panic!("packet"),
    }
}

#[test]
fn fixed_scope_and_operation_controls_are_prepaid_without_reading_or_recharging_the_bank() {
    context(|ctx| {
        let (mut r, mut packet, _pool, reads) = reader(setup(0, b"A:b;"), u32::MAX, false);
        let mut b = ManagedBudget::new(1 << 24);
        let mut bank = make_bank(ctx, &mut b);
        let bank_before = bank_snapshot(&bank);
        let charged = b.charged();
        let reads_before = reads.get();
        let expected = size_of::<DeliveryScope<'_, '_, Tracked>>()
            + size_of::<ReadAccess<'_, Tracked>>()
            + size_of::<Pending<'_, '_, Tracked>>();
        assert_eq!(DeliveryScope::<Tracked>::control_bytes(), Some(expected));
        eprintln!(
            "delivery controls: pointer={} scope={} access={} pending={} total={}",
            usize::BITS,
            size_of::<DeliveryScope<'_, '_, Tracked>>(),
            size_of::<ReadAccess<'_, Tracked>>(),
            size_of::<Pending<'_, '_, Tracked>>(),
            expected
        );
        b.try_set_limit(charged + expected - 1).unwrap();
        let refused =
            DeliveryScope::admit(&mut r, &mut packet, &mut bank, (Some(1), Some(2)), &mut b);
        assert!(matches!(refused,Err(DeliveryError::Budget(e)) if e.requested()==expected));
        assert_eq!(b.charged(), charged);
        assert_eq!(reads.get(), reads_before);
        assert_eq!(bank_snapshot(&bank), bank_before);
        b.try_set_limit(charged + expected).unwrap();
        let scope =
            DeliveryScope::admit(&mut r, &mut packet, &mut bank, (Some(1), Some(2)), &mut b)
                .unwrap();
        assert_eq!(scope.bank().managed_bytes(), Some(charged));
        assert_eq!(b.charged(), charged + expected);
        drop(scope);
        assert_eq!(reads.get(), reads_before);
        assert_eq!(r.position(), 0);
        assert_eq!(bank_snapshot(&bank), bank_before);
        assert_eq!(b.charged(), charged + expected);
        b.try_release(expected).unwrap();
        assert_eq!(b.charged(), charged);
        assert_eq!(controls(usize::MAX, 1, 0), None);
        assert_eq!(controls(0, usize::MAX, 1), None);
    });
}

/// Interpretations: INT-011, INT-045
#[test]
fn repeated_tmats_refusals_reuse_one_projection_and_allow_relief_before_exactly_one_acceptance() {
    context(|ctx| {
        let (mut r, mut packet, _pool, reads) = reader(
            [setup(255, b"A:"), setup(0, b"b;")].concat(),
            u32::MAX,
            false,
        );
        let mut b = ManagedBudget::new(1 << 24);
        let mut bank = make_bank(ctx, &mut b);
        // Separate in-domain owner: released explicitly BEFORE the retry.
        let relief = vec![0u8; 65536];
        let relief_bytes = relief.capacity();
        b.try_add(relief_bytes).unwrap();
        let mut scope =
            DeliveryScope::admit(&mut r, &mut packet, &mut bank, (Some(4), Some(8)), &mut b)
                .unwrap();
        let calls = Cell::new(0);
        let result = next(&mut scope, &calls, ReadKind::Next);
        let mut p = scope.project(&result).unwrap();
        let ingress_after_projection = *p.ingress;
        assert_eq!(ordinal(&p), 0);
        assert_eq!(p.read_kind(), ReadKind::Next);
        let Observation::Packet(raw) = p.observation().unwrap() else {
            panic!("packet")
        };
        assert_eq!(raw.observation().origin.recording, Some(4));
        assert_eq!(raw.observation().origin.input, Some(8));
        assert!(std::ptr::eq(p.actual(), &result));
        assert!(p.events().is_none());
        let info = p.packet().info().unwrap() as *const _;
        let before = bank_snapshot(p.bank());
        let read_count = reads.get();
        b.try_set_limit(b.charged()).unwrap();
        let charged = b.charged();
        for _ in 0..3 {
            let error = p.try_append(0, &mut b, &mut Work::default()).unwrap_err();
            assert!(matches!(
                error,
                DeliveryError::Phase(PhaseError::Admission(
                    AdmissionError::BudgetExhausted { .. }
                ))
            ));
            assert_eq!(b.charged(), charged);
            assert_eq!(bank_snapshot(p.bank()), before);
            assert_eq!(*p.ingress, ingress_after_projection);
            assert_eq!(ordinal(&p), 0);
            assert_eq!(p.packet().info().unwrap() as *const _, info);
            assert_eq!(calls.get(), 1);
            assert_eq!(reads.get(), read_count);
            assert!(p.events().is_none());
            // This compiles and succeeds while Pending lives: no ledger loan or
            // reservation escapes an attempt back to the caller.
            b.try_set_limit(charged).unwrap();
        }
        drop(relief);
        b.try_release(relief_bytes).unwrap();
        let event = p.try_append(0, &mut b, &mut Work::default()).unwrap();
        assert_eq!(event.kind(), SetupStreamEventKind::Started);
        assert_eq!(p.events().unwrap().collect::<Vec<_>>(), vec![event]);
        let committed = bank_snapshot(p.bank());
        let paid = b.charged();
        assert!(matches!(
            p.try_append(0, &mut b, &mut Work::default()),
            Err(DeliveryError::AlreadyAccepted)
        ));
        assert!(matches!(
            p.try_observe(&mut b, &mut Work::default()),
            Err(DeliveryError::AlreadyAccepted)
        ));
        assert!(matches!(
            p.try_terminal(&mut b, &mut Work::default()),
            Err(DeliveryError::AlreadyAccepted)
        ));
        assert!(matches!(
            p.permit_core_retry(),
            Err(DeliveryError::AlreadyAccepted)
        ));
        assert_eq!(bank_snapshot(p.bank()), committed);
        assert_eq!(b.charged(), paid);
        assert_eq!(*p.ingress, ingress_after_projection);
        drop(p);
        b.try_set_limit(1 << 24).unwrap();
        let result = next(&mut scope, &calls, ReadKind::Next);
        let mut p = scope.project(&result).unwrap();
        assert_eq!(ordinal(&p), 1);
        assert!(p.events().is_none());
        assert_eq!(
            p.try_append(0, &mut b, &mut Work::default())
                .unwrap()
                .kind(),
            SetupStreamEventKind::Joined
        );
        assert_eq!(calls.get(), 2);
        assert_eq!(p.bank().sequence(0).unwrap().text_len(), 4);
        assert_eq!(
            b.charged(),
            p.bank().managed_bytes().unwrap() + DeliveryScope::<Tracked>::control_bytes().unwrap()
        );
    });
}

#[test]
fn an_unaccepted_guard_blocks_reading_and_reprojection_instead_of_advancing_or_inventing_eof() {
    context(|ctx| {
        let (mut r, mut packet, _pool, reads) = reader(setup(0, b"A:b;"), u32::MAX, false);
        let mut b = ManagedBudget::new(1 << 24);
        let mut bank = make_bank(ctx, &mut b);
        let mut scope =
            DeliveryScope::admit(&mut r, &mut packet, &mut bank, (None, None), &mut b).unwrap();
        let calls = Cell::new(0);
        let result = next(&mut scope, &calls, ReadKind::Next);
        let p = scope.project(&result).unwrap();
        let before = bank_snapshot(p.bank());
        let ingress = *p.ingress;
        drop(p);
        let reads_before = reads.get();
        let charged = b.charged();
        assert!(matches!(
            scope.read_access(),
            Err(DeliveryError::UnfinishedDelivery)
        ));
        assert!(matches!(
            scope.project(&result),
            Err(DeliveryError::UnfinishedDelivery)
        ));
        assert_eq!(scope.ingress, ingress);
        assert_eq!(bank_snapshot(scope.bank()), before);
        assert_eq!(b.charged(), charged);
        assert_eq!(reads.get(), reads_before);
        assert_eq!(calls.get(), 1);
        assert!(scope.bank().state(0).unwrap().boundary().is_none());
    });
}

#[test]
fn one_read_access_must_precede_one_projection_and_a_reduction_chooses_its_actual_outcome() {
    context(|ctx| {
        let (mut r, mut packet, _pool, _) = reader(setup(0, b"A:b;"), u32::MAX, false);
        let mut b = ManagedBudget::new(1 << 24);
        let mut bank = make_bank(ctx, &mut b);
        let mut scope =
            DeliveryScope::admit(&mut r, &mut packet, &mut bank, (None, None), &mut b).unwrap();
        let before_work = crate::work_counter::input_count();
        assert!(matches!(
            scope.project(&Ok(None)),
            Err(DeliveryError::ReadRequired)
        ));
        assert_eq!(crate::work_counter::input_count() - before_work, 1);
        let calls = Cell::new(0);
        let result = next(&mut scope, &calls, ReadKind::Next);
        assert!(matches!(
            scope.read_access(),
            Err(DeliveryError::ProjectionOutstanding)
        ));
        let mut p = scope.project(&result).unwrap();
        let before = bank_snapshot(p.bank());
        assert!(matches!(
            p.try_terminal(&mut b, &mut Work::default()),
            Err(DeliveryError::WrongOutcome)
        ));
        let before_work = crate::work_counter::input_count();
        assert!(matches!(
            p.permit_core_retry(),
            Err(DeliveryError::WrongOutcome)
        ));
        assert_eq!(crate::work_counter::input_count() - before_work, 1);
        assert_eq!(bank_snapshot(p.bank()), before);
        assert!(matches!(
            p.try_append(99, &mut b, &mut Work::default()),
            Err(DeliveryError::Phase(PhaseError::Inconsistent))
        ));
        assert_eq!(bank_snapshot(p.bank()), before);
        assert_eq!(
            p.try_append(0, &mut b, &mut Work::default())
                .unwrap()
                .kind(),
            SetupStreamEventKind::Started
        );
    });
}

#[test]
fn a_failed_projection_retains_the_real_packet_and_result_and_never_opens_the_next_read() {
    context(|ctx| {
        let (mut r, mut packet, _pool, reads) =
            reader(frame(7, 0, 1, &[14, 1, 0]), u32::MAX, false);
        let mut b = ManagedBudget::new(1 << 24);
        let mut bank = make_bank(ctx, &mut b);
        let mut scope =
            DeliveryScope::admit(&mut r, &mut packet, &mut bank, (None, None), &mut b).unwrap();
        let ingress_before = scope.ingress;
        let calls = Cell::new(0);
        let result = next(&mut scope, &calls, ReadKind::Next);
        let mut p = scope.project(&result).unwrap();
        let before = bank_snapshot(p.bank());
        let charged = b.charged();
        assert!(matches!(p.observation(), Err(IngressError::Projection(_))));
        assert_eq!(*p.ingress, ingress_before);
        assert!(std::ptr::eq(p.actual(), &result));
        assert_eq!(p.packet().info().unwrap().offset, 0);
        assert_eq!(
            CorePacketSource::new(p.packet())
                .unwrap()
                .packet_facts()
                .data_length(),
            3
        );
        assert!(matches!(
            p.try_append(0, &mut b, &mut Work::default()),
            Err(DeliveryError::Ingress(IngressError::Projection(_)))
        ));
        assert!(matches!(
            p.try_observe(&mut b, &mut Work::default()),
            Err(DeliveryError::Ingress(IngressError::Projection(_)))
        ));
        assert!(matches!(
            p.try_terminal(&mut b, &mut Work::default()),
            Err(DeliveryError::Ingress(IngressError::Projection(_)))
        ));
        assert!(matches!(
            p.permit_core_retry(),
            Err(DeliveryError::Ingress(IngressError::Projection(_)))
        ));
        assert_eq!(bank_snapshot(p.bank()), before);
        assert_eq!(b.charged(), charged);
        let read_count = reads.get();
        drop(p);
        assert!(matches!(
            scope.read_access(),
            Err(DeliveryError::UnfinishedDelivery)
        ));
        assert_eq!(reads.get(), read_count);
        assert_eq!(calls.get(), 1);
    });
}

#[test]
fn core_positioned_retry_is_explicit_and_never_a_tmats_packet_or_terminal_acceptance() {
    context(|ctx| {
        let (mut r, mut packet, _pool, reads) = reader(setup(0, b"A:b;"), 28, false);
        let mut b = ManagedBudget::new(1 << 24);
        let mut bank = make_bank(ctx, &mut b);
        let mut scope =
            DeliveryScope::admit(&mut r, &mut packet, &mut bank, (None, None), &mut b).unwrap();
        let calls = Cell::new(0);
        let before = bank_snapshot(scope.bank());
        let charged = b.charged();
        for n in 0..3 {
            let kind = if n == 0 {
                ReadKind::Next
            } else {
                ReadKind::ExplicitCoreRetry
            };
            let result = next(&mut scope, &calls, kind);
            let mut p = scope.project(&result).unwrap();
            assert_eq!(p.read_kind(), kind);
            let Observation::Refused {
                original,
                header,
                summary,
            } = p.observation().unwrap()
            else {
                panic!("actual refused header")
            };
            assert!(std::ptr::eq(*original, result.as_ref().unwrap_err()));
            assert_eq!(header.packet_length(), 32);
            assert_eq!(summary.position, 24);
            assert!(p.packet().info().is_none());
            assert!(p.events().is_none());
            let read_count = reads.get();
            assert!(matches!(
                p.try_append(0, &mut b, &mut Work::default()),
                Err(DeliveryError::WrongOutcome)
            ));
            assert!(matches!(
                p.try_observe(&mut b, &mut Work::default()),
                Err(DeliveryError::WrongOutcome)
            ));
            assert!(matches!(
                p.try_terminal(&mut b, &mut Work::default()),
                Err(DeliveryError::CoreRetryRequired)
            ));
            assert_eq!(bank_snapshot(p.bank()), before);
            assert_eq!(b.charged(), charged);
            p.permit_core_retry().unwrap();
            assert_eq!(reads.get(), read_count);
            assert!(p.events().is_none());
            assert!(matches!(
                p.permit_core_retry(),
                Err(DeliveryError::AlreadyAccepted)
            ));
        }
        assert_eq!(calls.get(), 3);
        assert_eq!(bank_snapshot(scope.bank()), before);
    });
}

/// Interpretations: INT-034, INT-045
#[test]
fn actual_terminal_causes_and_fused_results_keep_the_original_evidence_and_never_return_stale_packet_events()
 {
    context(|ctx| {
        for case in 0..6 {
            let mut bytes = if case < 3 || case == 5 {
                setup(0, b"A:b;")
            } else {
                Vec::new()
            };
            if case == 1 {
                bytes.extend([0x25, 0xeb, 1]);
            }
            if case == 2 {
                bytes.extend_from_slice(&setup(1, b"C:d;")[..26]);
            }
            if case == 4 {
                bytes.extend([0xa5; 40]);
            }
            let (mut r, mut packet, _pool, _) = reader(bytes, u32::MAX, case == 5);
            let mut b = ManagedBudget::new(1 << 24);
            let mut bank = make_bank(ctx, &mut b);
            let mut scope =
                DeliveryScope::admit(&mut r, &mut packet, &mut bank, (None, None), &mut b).unwrap();
            let calls = Cell::new(0);
            if case < 3 || case == 5 {
                let result = next(&mut scope, &calls, ReadKind::Next);
                let mut p = scope.project(&result).unwrap();
                p.try_append(0, &mut b, &mut Work::default()).unwrap();
                assert_eq!(p.events().unwrap().count(), 1);
            }
            let result = next(&mut scope, &calls, ReadKind::Next);
            let mut p = scope.project(&result).unwrap();
            let Observation::Terminal { evidence, original } = p.observation().unwrap() else {
                panic!("actual terminal")
            };
            let terminal = *evidence;
            match (case, terminal) {
                (0, Terminal::Clean { position: 32 }) => (),
                (1 | 2, Terminal::Tail { .. }) => (),
                (3 | 4, Terminal::Error(e)) => {
                    assert!(matches!(e.class, ErrorClass::NoCompletePacket(_)))
                }
                (5, Terminal::Error(e)) => {
                    assert_eq!(e.class, ErrorClass::Io(io::ErrorKind::Other))
                }
                _ => panic!("wrong actual cause {terminal:?}"),
            }
            if let Some(error) = original {
                assert!(std::ptr::eq(*error, result.as_ref().unwrap_err()));
            }
            assert!(p.events().is_none());
            b.try_set_limit(b.charged()).unwrap();
            let paid = b.charged();
            assert!(matches!(
                p.try_append(0, &mut b, &mut Work::default()),
                Err(DeliveryError::WrongOutcome)
            ));
            assert!(matches!(
                p.try_observe(&mut b, &mut Work::default()),
                Err(DeliveryError::WrongOutcome)
            ));
            p.try_terminal(&mut b, &mut Work::default()).unwrap();
            assert!(p.events().is_none());
            assert_eq!(b.charged(), paid);
            assert!(p.bank().state(0).unwrap().boundary().is_none());
            let before = bank_snapshot(p.bank());
            drop(p);
            let result = next(&mut scope, &calls, ReadKind::Next);
            let mut p = scope.project(&result).unwrap();
            assert!(matches!(p.observation(),Ok(Observation::Fused(t)) if *t==terminal));
            p.try_terminal(&mut b, &mut Work::default()).unwrap();
            assert!(p.events().is_none());
            assert_eq!(before, bank_snapshot(p.bank()));
            assert_eq!(b.charged(), paid);
        }
    });
}

#[test]
fn stale_and_foreign_results_remain_failed_deliveries_with_no_producer_publication() {
    context(|ctx| {
        // Two actual readers: never turn the foreign error into this packet.
        let (mut foreign, mut foreign_packet, _pool, _) = reader(vec![0xa5; 40], u32::MAX, false);
        let foreign_error =
            foreign.next_packet_into(&mut foreign_packet, Instant::now() + Duration::from_secs(5));
        let (mut r, mut packet, _pool, _) = reader(setup(0, b"A:b;"), u32::MAX, false);
        let mut b = ManagedBudget::new(1 << 24);
        let mut bank = make_bank(ctx, &mut b);
        {
            let mut scope =
                DeliveryScope::admit(&mut r, &mut packet, &mut bank, (None, None), &mut b).unwrap();
            let calls = Cell::new(0);
            let _actual = next(&mut scope, &calls, ReadKind::Next);
            let before = bank_snapshot(scope.bank());
            let mut p = scope.project(&foreign_error).unwrap();
            assert!(matches!(
                p.observation(),
                Err(IngressError::InconsistentSource)
            ));
            assert!(matches!(
                p.try_terminal(&mut b, &mut Work::default()),
                Err(DeliveryError::Ingress(IngressError::InconsistentSource))
            ));
            assert_eq!(bank_snapshot(p.bank()), before);
            assert!(p.packet().info().is_some());
        }
        // Stale terminal error after a REAL fused call is not fresh EOF.
        let (mut r, mut packet, _pool, _) = reader(vec![0xa5; 40], u32::MAX, false);
        let mut other = make_bank(ctx, &mut b);
        let mut scope =
            DeliveryScope::admit(&mut r, &mut packet, &mut other, (None, None), &mut b).unwrap();
        let calls = Cell::new(0);
        let first = next(&mut scope, &calls, ReadKind::Next);
        let mut p = scope.project(&first).unwrap();
        p.try_terminal(&mut b, &mut Work::default()).unwrap();
        drop(p);
        let fused = next(&mut scope, &calls, ReadKind::Next);
        assert!(matches!(fused, Ok(None)));
        let before = bank_snapshot(scope.bank());
        let mut p = scope.project(&first).unwrap();
        assert!(matches!(
            p.observation(),
            Err(IngressError::InconsistentSource)
        ));
        assert!(matches!(
            p.try_terminal(&mut b, &mut Work::default()),
            Err(DeliveryError::Ingress(IngressError::InconsistentSource))
        ));
        assert_eq!(bank_snapshot(p.bank()), before);
    });
}

/// Interpretations: INT-011, INT-045
#[test]
fn source_to_reduction_work_is_bounded_over_no_text_floods_independent_of_retained_text() {
    context(|ctx| {
        for text_len in [4, 128 * 1024] {
            let mut text = vec![b'X'; text_len];
            text[text_len - 1] = b';';
            let mut bytes = setup(255, &text);
            for i in 0..4096 {
                bytes.extend(match i % 3 {
                    0 => frame(7, i as u8, 2, &[0; 4]),
                    1 => frame(8, i as u8, 1, &[14, 1, 0, 0]),
                    _ => frame(9, i as u8, 0x11, &[0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0]),
                });
            }
            let (mut r, mut packet, _pool, _) = reader(bytes, u32::MAX, false);
            let mut b = ManagedBudget::new(1 << 24);
            let mut bank = make_bank(ctx, &mut b);
            let mut scope =
                DeliveryScope::admit(&mut r, &mut packet, &mut bank, (None, None), &mut b).unwrap();
            let calls = Cell::new(0);
            let result = next(&mut scope, &calls, ReadKind::Next);
            let mut p = scope.project(&result).unwrap();
            p.try_append(0, &mut b, &mut Work::default()).unwrap();
            drop(p);
            let seq = scope.bank().sequence(0).unwrap();
            let ptr = seq.pairs().as_ptr();
            let cap = seq.pair_capacity();
            b.try_set_limit(b.charged()).unwrap();
            let paid = b.charged();
            for n in 0..4096 {
                let before = crate::work_counter::input_count();
                let result = next(&mut scope, &calls, ReadKind::Next);
                let mut p = scope.project(&result).unwrap();
                assert_eq!(ordinal(&p), n + 1);
                let original = match p.observation().unwrap() {
                    Observation::Packet(raw) => raw.observation(),
                    _ => panic!("packet"),
                };
                p.try_observe(&mut b, &mut Work::default()).unwrap();
                let visits = crate::work_counter::input_count() - before;
                assert!(
                    (3..=512).contains(&visits),
                    "actual source/control work {visits}"
                );
                let events = p.events().unwrap().collect::<Vec<_>>();
                assert_eq!(events.len(), 1);
                assert_eq!(events[0].observation(), original);
                assert_eq!(b.charged(), paid);
                let seq = p.bank().sequence(0).unwrap();
                assert_eq!(seq.pairs().as_ptr(), ptr);
                assert_eq!(seq.pair_capacity(), cap);
                assert_eq!(seq.text_len(), text_len);
                assert_eq!(
                    b.charged(),
                    p.bank().managed_bytes().unwrap()
                        + DeliveryScope::<Tracked>::control_bytes().unwrap()
                );
            }
            assert_eq!(calls.get(), 4097);
            assert!(scope.bank().state(0).unwrap().has(Role::UpdateSealBoundary));
        }
    });
}

#[test]
fn owned_text_and_metadata_outlive_scope_reader_and_pool_without_implicit_refunds() {
    context(|ctx| {
        let text = vec![b'X'; 2 * BLOCK_BYTES];
        let bytes = [setup(0, &text), setup(1, &text), setup(2, &text)].concat();
        let retained_text = 3 * text.len();
        assert!(retained_text > 4 * BLOCK_BYTES);
        let (mut r, mut packet, pool, _) = reader(bytes, u32::MAX, false);
        let mut b = ManagedBudget::new(16 * BLOCK_BYTES);
        let mut bank = make_bank(ctx, &mut b);
        let controls = DeliveryScope::<Tracked>::control_bytes().unwrap();
        {
            let mut scope =
                DeliveryScope::admit(&mut r, &mut packet, &mut bank, (Some(4), Some(9)), &mut b)
                    .unwrap();
            let calls = Cell::new(0);
            for n in 0..3 {
                let result = next(&mut scope, &calls, ReadKind::Next);
                let mut p = scope.project(&result).unwrap();
                assert_eq!(ordinal(&p), n);
                let event = p.try_append(0, &mut b, &mut Work::default()).unwrap();
                assert_eq!(
                    event.kind(),
                    if n == 0 {
                        SetupStreamEventKind::Started
                    } else {
                        SetupStreamEventKind::Joined
                    }
                );
            }
            let result = next(&mut scope, &calls, ReadKind::Next);
            let mut p = scope.project(&result).unwrap();
            p.try_terminal(&mut b, &mut Work::default()).unwrap();
            drop(p);
            assert_eq!(calls.get(), 4);
            assert_eq!(scope.bank().sequence(0).unwrap().text_len(), retained_text);
            assert!(
                scope
                    .bank()
                    .state(0)
                    .unwrap()
                    .has(Role::FirstSrccFramingWithheld)
            );
        }
        let paid = b.charged();
        assert!(packet.info().is_none());
        assert_eq!(packet.credits().pinned_capacity_bytes, 0);
        drop(packet);
        drop(r);
        drop(pool);
        let source = bank.sequence(0).unwrap().text_source();
        assert_eq!(source.located_bytes().count(), retained_text);
        assert!(source.located_bytes().all(|(_, v)| *v == b'X'));
        assert_eq!(bank.witness_packet_info(0, 0).unwrap().offset, 0);
        assert_eq!(b.charged(), paid);
        b.try_release(controls).unwrap();
        assert_eq!(b.charged(), bank.managed_bytes().unwrap());
        let retained = b.charged();
        drop(bank);
        assert_eq!(b.charged(), retained);
        b.try_release(retained).unwrap();
        assert_eq!(b.charged(), 0);
    });
}

// Invoked by budget's unit-test child so only that module can create the
// deliberately overdrawn ledger. No invalid-ledger production hook is exposed.
// All packet, ingress and bank operations below use the actual reader path.
pub(crate) fn observe_refusal_fixture(mut inject_limit: impl FnMut(&mut ManagedBudget, usize)) {
    context(|ctx| {
        for abandon_after_refusal in [true, false] {
            let mut bytes = setup(0, b"A:b;");
            bytes.extend(frame(9, 0, 0x11, &[0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0]));
            let (mut r, mut packet, _pool, reads) = reader(bytes, u32::MAX, false);
            let mut b = ManagedBudget::new(1 << 24);
            let mut bank = make_bank(ctx, &mut b);
            let mut scope =
                DeliveryScope::admit(&mut r, &mut packet, &mut bank, (Some(4), Some(8)), &mut b)
                    .unwrap();
            let calls = Cell::new(0);
            let first = next(&mut scope, &calls, ReadKind::Next);
            {
                let mut p = scope.project(&first).unwrap();
                p.try_append(0, &mut b, &mut Work::default()).unwrap();
            }
            let marker = next(&mut scope, &calls, ReadKind::Next);
            let mut p = scope.project(&marker).unwrap();
            let Observation::Packet(raw) = p.observation().unwrap() else {
                panic!("actual marker")
            };
            assert!(
                crate::phase_trust::BoundMarkerTrust::read(raw.source(), ctx)
                    .unwrap()
                    .supports_seal()
            );
            let original_ordinal = ordinal(&p);
            assert_eq!(original_ordinal, 1);
            let info = p.packet().info().unwrap() as *const _;
            let ingress = *p.ingress;
            let before = bank_snapshot(p.bank());
            assert!(p.bank().state(0).unwrap().boundary().is_none());
            let charged = b.charged();
            assert!(matches!(
                b.try_set_limit(charged - 1),
                Err(crate::BudgetEditError::LimitBelowCharge { .. })
            ));
            // Unreachable through the public budget API: fault-inject only the
            // ledger to exercise the otherwise infallible zero-byte reserve.
            inject_limit(&mut b, charged - 1);
            let before_ledger = (b.limit(), b.charged());
            let before_reads = reads.get();
            for _ in 0..2 {
                assert!(matches!(p.try_observe(&mut b, &mut Work::default()),
                    Err(DeliveryError::Phase(PhaseError::Admission(AdmissionError::BudgetExhausted {
                        phase: crate::AdmissionPhase::Preflight, limit, charged: paid,
                        requested: Some(0), overflowed: false,
                    }))) if limit == charged - 1 && paid == charged));
                assert_eq!(*p.gate, Gate::Pending);
                assert_eq!(bank_snapshot(p.bank()), before);
                assert_eq!((b.limit(), b.charged()), before_ledger);
                assert_eq!(*p.ingress, ingress);
                assert_eq!(ordinal(&p), original_ordinal);
                assert_eq!(p.packet().info().unwrap() as *const _, info);
                assert!(std::ptr::eq(p.actual(), &marker));
                assert!(p.events().is_none());
                assert_eq!(calls.get(), 2);
                assert_eq!(reads.get(), before_reads);
            }
            if abandon_after_refusal {
                drop(p);
                assert!(matches!(
                    scope.read_access(),
                    Err(DeliveryError::UnfinishedDelivery)
                ));
                assert!(matches!(
                    scope.project(&marker),
                    Err(DeliveryError::UnfinishedDelivery)
                ));
                assert_eq!(bank_snapshot(scope.bank()), before);
                assert_eq!(scope.ingress, ingress);
                // Repair through the normal public API; relief alone does not
                // acknowledge or discard an abandoned delivery.
                b.try_set_limit(charged).unwrap();
                assert!(matches!(
                    scope.read_access(),
                    Err(DeliveryError::UnfinishedDelivery)
                ));
            } else {
                // Explicit public relief, while the SAME guard/input remains
                // live, followed by one successful zero-headroom reduction.
                b.try_set_limit(charged).unwrap();
                p.try_observe(&mut b, &mut Work::default()).unwrap();
                assert_eq!(*p.gate, Gate::Ready(ReadKind::Next));
                assert_eq!(ordinal(&p), original_ordinal);
                assert_eq!(*p.ingress, ingress);
                assert_eq!(b.charged(), charged);
                assert!(p.bank().state(0).unwrap().has(Role::UpdateSealBoundary));
                assert_eq!(p.bank().state(0).unwrap().witness_count(), 1);
                assert_eq!(p.bank().sequence(0).unwrap().text_len(), 4);
                let events = p.events().unwrap().collect::<Vec<_>>();
                assert_eq!(events.len(), 1);
                assert_eq!(
                    events[0].observation().origin.packet_ordinal,
                    Some(original_ordinal)
                );
                let accepted = bank_snapshot(p.bank());
                assert!(matches!(
                    p.try_observe(&mut b, &mut Work::default()),
                    Err(DeliveryError::AlreadyAccepted)
                ));
                assert_eq!(bank_snapshot(p.bank()), accepted);
                assert_eq!(b.charged(), charged);
                assert_eq!(calls.get(), 2);
                assert_eq!(reads.get(), before_reads);
            }
        }
    });
}
