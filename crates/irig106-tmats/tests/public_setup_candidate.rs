//! Public candidate gate. Reader/refill and setup allocations are reported separately.
use irig106_core::{BLOCK_BYTES, BlockPool, PacketBuf, WholeEvent, WholePacketReader, WholePolicy};
use irig106_tmats::{
    CorePacketSource, CoreSetupCandidate, ManagedBudget, SetupCandidateAdmissionError,
    SetupJoinFields, SetupJoinScope, SetupLossClass, SetupPacketObservation, SetupPacketOrigin,
    SetupStreamEventKind as K, SetupSummaryClass as C, Span,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    io::Cursor,
    time::{Duration, Instant},
};

thread_local! {
    static COUNTS: Cell<(bool, u64, u64)> = const { Cell::new((false, 0, 0)) };
}
struct CounterAllocator;
fn allocation(realloc: bool) {
    let _ = COUNTS.try_with(|c| {
        let (on, a, r) = c.get();
        if on {
            c.set((on, a + u64::from(!realloc), r + u64::from(realloc)));
        }
    });
}
// SAFETY: every allocation/deallocation is forwarded unchanged to System.
unsafe impl GlobalAlloc for CounterAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        allocation(false);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        allocation(false);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, n: usize) -> *mut u8 {
        allocation(true);
        unsafe { System.realloc(p, layout, n) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: CounterAllocator = CounterAllocator;
fn measured<T>(f: impl FnOnce() -> T) -> (T, (u64, u64)) {
    struct Stop;
    impl Drop for Stop {
        fn drop(&mut self) {
            COUNTS.with(|c| {
                let (_, a, r) = c.get();
                c.set((false, a, r));
            });
        }
    }
    COUNTS.with(|c| {
        assert!(!c.get().0);
        c.set((true, 0, 0));
    });
    let stop = Stop;
    let value = f();
    drop(stop); // Disable BEFORE reporting/assertions, including on unwind.
    let (_, a, r) = COUNTS.with(Cell::get);
    (value, (a, r))
}
fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}
fn scope() -> SetupJoinScope {
    SetupJoinScope {
        same_reviewed_binding: Some(true),
        same_candidate_phase: Some(true),
    }
}
// Independent Chapter 11 primary-header fixture, as in the reviewed core-source tests.
fn frame(channel: u16, seq: u8, kind: u8, text: &[u8]) -> Vec<u8> {
    let data = 4 + text.len();
    let len = (24 + data + 3) & !3;
    let mut b = vec![0; len];
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&channel.to_le_bytes());
    b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    b[8..12].copy_from_slice(&(data as u32).to_le_bytes());
    b[12] = 9;
    b[13] = seq;
    b[15] = kind;
    b[24..28].copy_from_slice(&[14, 0, 0, 0]);
    b[28..28 + text.len()].copy_from_slice(text);
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
    b
}
fn reader(bytes: Vec<u8>) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf, BlockPool) {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let buf = PacketBuf::new(pool.clone()).unwrap();
    let r = WholePacketReader::stream(
        Cursor::new(bytes),
        WholePolicy::new().with_stream_opt_in(true),
        pool.clone(),
    )
    .unwrap();
    (r, buf, pool)
}
// This test-host projection is supplied/unqualified; it is not a record/phase producer.
// ALL source construction, header facts, range arithmetic and observation building
// are inside each measured closure, not precomputed outside the allocator gate.
fn observation(p: CorePacketSource<'_>) -> SetupPacketObservation {
    let f = p.packet_facts();
    let setup = f.data_type() == 1;
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(1),
            input: Some(2),
            packet_ordinal: Some(u64::from(f.sequence())),
            packet_offset: Some(f.byte_offset()),
        },
        fields: SetupJoinFields {
            channel: Some(f.channel_id()),
            data_type: Some(f.data_type()),
            sequence: Some(f.sequence()),
            format: setup.then_some(false),
            rccver: setup.then_some(14),
        },
        raw_csdw: setup.then_some([14, 0, 0, 0]),
        text_span: if setup {
            Span::new(
                p.info().ranges.data.start as usize + 4,
                f.data_length() as usize - 4,
                f.packet_length() as usize,
            )
        } else {
            None
        },
    }
}
fn unknown() -> SetupPacketObservation {
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(1),
            input: Some(2),
            packet_ordinal: None,
            packet_offset: None,
        },
        fields: SetupJoinFields {
            channel: None,
            data_type: None,
            sequence: None,
            format: None,
            rccver: None,
        },
        raw_csdw: None,
        text_span: None,
    }
}
const CLASSES: [C; 5] = [
    C::OtherChannel,
    C::UnknownChannel,
    C::PreStart,
    C::PostStop,
    C::OtherUnchanged,
];
fn counts(c: &CoreSetupCandidate) -> [u64; 5] {
    let s = c
        .text_summaries()
        .last()
        .map(|v| v.summary())
        .unwrap_or_else(|| c.pending_summary());
    CLASSES.map(|k| s.ordinary(k).count().unwrap())
}
fn unchanged_storage(c: &CoreSetupCandidate) -> (usize, usize, usize, usize) {
    let s = c.sequence();
    (
        s.pairs().as_ptr() as usize,
        s.pair_capacity(),
        c.receipts()
            .next()
            .and_then(|r| r.packet_info())
            .map_or(0, |i| i as *const _ as usize),
        c.managed_bytes().unwrap(),
    )
}

#[test]
fn first_public_allocator_gate_counts_sources_projections_and_all_no_text_paths() {
    // Construct/read/refill outside candidate-only measured calls; report separately.
    let mut bytes = frame(7, 8, 17, b""); // Pre-start same channel.
    bytes.extend(frame(8, 9, 17, b"")); // Pre-start other channel.
    bytes.extend(frame(7, 10, 1, b"A:b;"));
    for _ in 0..4 {
        bytes.extend(frame(7, 11, 1, b"B:c;"));
    }
    bytes.extend(frame(7, 12, 1, b"D:e;"));
    for i in 0..4096 {
        bytes.extend(frame(
            if i % 3 == 0 { 8 } else { 7 },
            i as u8,
            if i % 2 == 0 { 2 } else { 3 },
            b"",
        ));
    }
    let ((mut r, mut buf, pool), initialization) = measured(|| reader(bytes));
    let mut b = ManagedBudget::new(1 << 24);
    let (candidate, owner_allocations) = measured(|| CoreSetupCandidate::admit(7, &mut b));
    let mut c = candidate.unwrap();
    assert_eq!(owner_allocations, (0, 0));
    b.try_set_limit(b.charged()).unwrap();
    let mut refill_calls = (0, 0);
    let mut setup_calls = (0, 0);
    let mut no_text_calls = 0;
    // Sustained mixed pre-start traffic, no warm-up exception for the first call.
    for i in 0..1024 {
        let prior = counts(&c);
        let storage = unchanged_storage(&c);
        let charge = b.charged();
        let ((event, original), a) = measured(|| {
            let mut o = unknown();
            o.fields.channel = match i % 3 {
                0 => Some(7),
                1 => Some(8),
                _ => None,
            };
            o.fields.data_type = Some(17);
            o.fields.sequence = Some(i as u8);
            (c.try_observe_without_packet_info(o, &mut b), o)
        });
        assert_eq!(a, (0, 0));
        assert_eq!(event.unwrap().observation(), original);
        assert_eq!(b.charged(), charge);
        assert_eq!(unchanged_storage(&c), storage);
        assert_eq!(
            counts(&c)
                .into_iter()
                .zip(prior)
                .map(|(a, b)| a - b)
                .sum::<u64>(),
            1
        );
        no_text_calls += 1;
    }
    for ordinal in 0..4104 {
        let (read, allocations) = measured(|| r.next_packet_into(&mut buf, deadline()));
        assert!(matches!(read.unwrap(), Some(WholeEvent::Packet)));
        refill_calls.0 += allocations.0;
        refill_calls.1 += allocations.1;
        if ordinal == 2 {
            b.try_set_limit(1 << 24).unwrap();
        }
        let prior = counts(&c);
        let storage = unchanged_storage(&c);
        let charged = b.charged();
        let (result, allocations) = measured(|| {
            let p = CorePacketSource::new(&buf).unwrap();
            let o = observation(p);
            let phase = SetupJoinScope {
                same_candidate_phase: if (3..=6).contains(&ordinal) {
                    None
                } else {
                    Some(true)
                },
                ..scope()
            };
            let event = if !(2..8).contains(&ordinal) {
                c.try_observe_packet(p, o, &mut b)
            } else {
                c.try_append_packet(p, o, phase, &mut b)
            };
            (event, o)
        });
        let (event, o) = result;
        let event = event.unwrap();
        assert_eq!(event.observation(), o);
        if ordinal == 2 {
            assert_eq!(event.kind(), K::Started);
            setup_calls = allocations;
            assert!(allocations.0 > 0); // Counter sees actual setup allocations.
            b.try_set_limit(b.charged()).unwrap();
            // Unknown channel installs first-unavailable before the hidden barrier.
            let before = b.charged();
            let ((e, original), a) = measured(|| {
                let o = unknown();
                (c.try_observe_without_packet_info(o, &mut b), o)
            });
            assert_eq!(a, (0, 0));
            assert_eq!(e.unwrap().observation(), original);
            assert_eq!(b.charged(), before);
            no_text_calls += 1;
        } else {
            assert_eq!(allocations, (0, 0), "ordinal={ordinal}");
            assert_eq!(b.charged(), charged);
            assert_eq!(unchanged_storage(&c), storage);
            no_text_calls += 1;
            if ordinal != 3 && ordinal != 7 {
                // Barrier/stop are full witnesses.
                let now = counts(&c);
                let delta: u64 = now
                    .into_iter()
                    .zip(prior)
                    .map(|(a, b)| a.checked_sub(b).unwrap())
                    .sum();
                assert_eq!(delta, 1, "ordinal={ordinal}");
            }
        }
        if (4..=6).contains(&ordinal) {
            assert_eq!(event.kind(), K::Unavailable);
        }
        buf.clear();
        assert_eq!(buf.credits().pinned_capacity_bytes, 0);
    }
    let s = c.text_summaries().next().unwrap();
    assert_eq!(s.summary().ordinary(C::OtherUnchanged).count(), Some(3));
    let fallback = s.summary().ordinary(C::OtherUnchanged);
    assert!(fallback.first().unwrap().packet_offset < fallback.last().unwrap().packet_offset);
    assert_eq!(
        s.label(),
        "receipt summary; not complete per-packet provenance"
    );
    assert!(!s.interval_closed());
    let facets: Vec<_> = s
        .witnesses()
        .map(|w| {
            (
                w.installs_first_stop(),
                w.installs_first_unavailable(),
                w.installs_unavailable_barrier(),
            )
        })
        .collect();
    assert_eq!(
        facets,
        [
            (false, true, false),
            (false, false, true),
            (true, false, false)
        ]
    );
    assert!(s.summary().sideband_unavailable());
    assert_eq!(
        s.summary().loss(SetupLossClass::UnreadableChannel).count(),
        Some(342)
    );
    assert_eq!(s.summary().ordinary(C::PreStart).count(), Some(343));
    assert_eq!(s.summary().ordinary(C::OtherChannel).count(), Some(1708));
    assert_eq!(s.summary().ordinary(C::UnknownChannel).count(), Some(342));
    assert_eq!(s.summary().ordinary(C::PostStop).count(), Some(2730));
    assert_eq!(
        s.summary().loss(SetupLossClass::UnreadableSequence).count(),
        Some(1)
    );
    assert_eq!(
        s.summary()
            .loss(SetupLossClass::SkippedBeforePacket)
            .count(),
        Some(0)
    );
    assert_eq!(
        s.summary().loss(SetupLossClass::UnconfirmedSize).count(),
        Some(0)
    );
    assert_eq!(s.summary().recovered_bytes(), Some(0));
    assert_eq!(c.pending_summary().ordinary(C::PreStart).count(), Some(0));
    assert_eq!(s.receipt().before(), 0);
    assert_eq!(s.receipt().after(), 4);
    assert_eq!(s.receipt().pair_ordinal(), Some(0));
    assert_eq!(s.receipt().scope(), Some(scope()));
    assert_eq!(c.receipts().count(), 4); // One text receipt, three full witnesses.
    drop(buf);
    drop(r);
    drop(pool);
    assert_eq!(
        c.receipts().next().unwrap().packet_info().unwrap().offset,
        56
    );
    assert_eq!(
        c.sequence()
            .text_source()
            .located_bytes()
            .map(|(_, b)| *b)
            .collect::<Vec<_>>(),
        b"A:b;"
    );
    let charge = c.managed_bytes().unwrap();
    assert_eq!(b.charged(), charge);
    drop(c);
    assert_eq!(b.charged(), charge);
    b.try_release(charge).unwrap();
    assert_eq!(b.charged(), 0);
    eprintln!(
        "initialization alloc/realloc={initialization:?}; refill={refill_calls:?}; setup={setup_calls:?}; {no_text_calls} no-text calls=0/0 (source construction and projection included)"
    );
}

#[test]
fn public_refusal_retry_double_facet_and_owned_source_survival() {
    let (mut r, mut buf, pool) =
        reader([frame(7, 10, 1, b"A:b;"), frame(7, 11, 1, b"B:c;")].concat());
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = CoreSetupCandidate::admit(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    let mut o = observation(p);
    o.origin.packet_offset = None;
    let before = b.charged();
    assert!(matches!(
        c.try_append_packet(p, o, scope(), &mut b),
        Err(SetupCandidateAdmissionError::InconsistentBuild)
    ));
    assert_eq!(b.charged(), before);
    assert_eq!(c.receipts().count(), 0);
    let o = observation(p);
    b.try_set_limit(before).unwrap();
    assert!(matches!(
        c.try_append_packet(p, o, scope(), &mut b),
        Err(SetupCandidateAdmissionError::BudgetExhausted { .. })
    ));
    assert_eq!(b.charged(), before);
    assert_eq!(c.sequence().text_len(), 0);
    b.try_set_limit(1 << 24).unwrap();
    c.try_append_packet(p, o, scope(), &mut b).unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    b.try_set_limit(b.charged()).unwrap();
    let ((e, o), a) = measured(|| {
        let p = CorePacketSource::new(&buf).unwrap();
        let o = observation(p);
        (
            c.try_append_packet(
                p,
                o,
                SetupJoinScope {
                    same_candidate_phase: None,
                    ..scope()
                },
                &mut b,
            ),
            o,
        )
    });
    assert_eq!(a, (0, 0));
    assert_eq!(e.unwrap().kind(), K::Unavailable);
    let s = c.text_summaries().next().unwrap();
    let w = s.witnesses().next().unwrap();
    assert_eq!(w.receipt().event().observation(), o);
    assert!(!w.installs_first_stop());
    assert!(w.installs_first_unavailable());
    assert!(w.installs_unavailable_barrier());
    assert_eq!(
        w.receipt().scope(),
        Some(SetupJoinScope {
            same_candidate_phase: None,
            ..scope()
        })
    );
    assert_eq!(w.pair_count(), 1);
    assert_eq!(w.receipt().packet_info().unwrap().offset, 32);
    buf.clear();
    drop(buf);
    drop(r);
    assert_eq!(pool.stats().unwrap().general_bytes, 0);
    drop(pool);
    assert_eq!(c.receipts().count(), 2);
    assert_eq!(c.sequence().text_len(), 4);
    assert_eq!(b.charged(), c.managed_bytes().unwrap());
}

#[test]
fn public_owned_candidates_outlive_small_pool_and_slot_growth_without_recopy() {
    let text = vec![b'X'; BLOCK_BYTES + 17];
    let bytes = [
        frame(7, 10, 1, &text),
        frame(7, 11, 1, b"B:c;"),
        frame(7, 20, 1, &text),
        frame(7, 30, 1, &text),
        frame(7, 40, 1, &text),
        frame(7, 50, 1, &text),
    ]
    .concat();
    let (mut r, mut buf, pool) = reader(bytes);
    let mut b = ManagedBudget::new(64 << 20);
    let mut owners = Vec::new();
    let mut offsets = Vec::new();
    for n in 0..5 {
        let mut c = CoreSetupCandidate::admit(7, &mut b).unwrap();
        r.next_packet_into(&mut buf, deadline()).unwrap();
        let p = CorePacketSource::new(&buf).unwrap();
        let o = observation(p);
        offsets.push(o.origin.packet_offset.unwrap());
        c.try_append_packet(p, o, scope(), &mut b).unwrap();
        assert_eq!(c.sequence().pairs()[0].provenance().pieces().len(), 2);
        let original_body = c.sequence().pairs()[0].fragment().text_bytes().as_ptr();
        let original_map = c.sequence().pairs()[0].provenance().pieces().as_ptr();
        buf.clear();
        assert_eq!(buf.credits().pinned_capacity_bytes, 0);
        if n == 0 {
            r.next_packet_into(&mut buf, deadline()).unwrap();
            let p = CorePacketSource::new(&buf).unwrap();
            assert_eq!(
                c.try_append_packet(p, observation(p), scope(), &mut b)
                    .unwrap()
                    .kind(),
                K::Joined
            );
            assert_eq!(
                c.sequence().pairs()[0].fragment().text_bytes().as_ptr(),
                original_body
            );
            assert_eq!(
                c.sequence().pairs()[0].provenance().pieces().as_ptr(),
                original_map
            );
            let intervals: Vec<_> = c.text_summaries().collect();
            assert!(intervals[0].interval_closed());
            assert!(!intervals[1].interval_closed());
            assert_eq!(intervals[1].receipt().pair_ordinal(), Some(1));
            assert_eq!(intervals[1].receipt().before(), text.len());
            assert_eq!(intervals[1].receipt().after(), text.len() + 4);
            buf.clear();
        }
        owners.push(c);
    }
    assert!(b.charged() > pool.stats().unwrap().budget_bytes);
    assert_eq!(pool.stats().unwrap().general_bytes, 0);
    assert_eq!(pool.stats().unwrap().coalesced_bytes, 0);
    drop(buf);
    drop(r);
    drop(pool);
    for (c, offset) in owners.iter().zip(offsets) {
        assert_eq!(c.sequence().pairs()[0].fragment().text_bytes(), text);
        assert_eq!(
            c.receipts().next().unwrap().packet_info().unwrap().offset,
            offset
        );
        let mapped: Vec<_> = c
            .sequence()
            .map_range(Span::new(0, text.len(), c.sequence().text_len()).unwrap())
            .unwrap()
            .collect();
        assert_eq!(mapped.len(), 2);
        assert_eq!(
            mapped.iter().map(|m| m.assembled.len()).sum::<usize>(),
            text.len()
        );
        let debug = format!("{c:?}");
        assert!(debug.len() < 300);
        assert!(!debug.contains("XXXXX"));
    }
    let charged: usize = owners.iter().map(|c| c.managed_bytes().unwrap()).sum();
    assert_eq!(b.charged(), charged);
    drop(owners);
    b.try_release(charged).unwrap();
    assert_eq!(b.charged(), 0);
}

#[test]
fn public_operational_error_sources_and_metadata_are_preserved() {
    use irig106_tmats::{
        Format1DataError, ProvenancedSetupAdmissionError, SetupProvenanceAdmissionError,
    };
    use std::error::Error;
    let data = SetupCandidateAdmissionError::Data(Format1DataError::ShortData { len: 3 });
    assert!(data.to_string().contains("3"));
    assert!(data.source().unwrap().is::<Format1DataError>());
    let pair = SetupCandidateAdmissionError::Pair(ProvenancedSetupAdmissionError::Provenance(
        SetupProvenanceAdmissionError::UnavailableTextSpan { fragment: 2 },
    ));
    assert!(pair.to_string().contains("UnavailableTextSpan"));
    let cause = pair.source().unwrap();
    assert!(cause.is::<ProvenancedSetupAdmissionError>());
    assert!(
        cause
            .source()
            .unwrap()
            .is::<SetupProvenanceAdmissionError>()
    );
    let alloc = Vec::<u8>::new().try_reserve_exact(usize::MAX).unwrap_err();
    let e = SetupCandidateAdmissionError::Allocation(alloc);
    assert!(
        e.source()
            .unwrap()
            .is::<std::collections::TryReserveError>()
    );
    assert!(!e.to_string().is_empty());
    assert!(
        SetupCandidateAdmissionError::InconsistentBuild
            .source()
            .is_none()
    );
    let mut b = ManagedBudget::new(std::mem::size_of::<CoreSetupCandidate>() - 1);
    assert!(matches!(
        CoreSetupCandidate::admit(7, &mut b),
        Err(SetupCandidateAdmissionError::BudgetExhausted { charged: 0, .. })
    ));
    assert_eq!(b.charged(), 0);
    b.try_set_limit(std::mem::size_of::<CoreSetupCandidate>())
        .unwrap();
    let c = CoreSetupCandidate::admit(7, &mut b).unwrap();
    assert_eq!(b.charged(), std::mem::size_of::<CoreSetupCandidate>());
    assert_eq!(c.managed_bytes(), Some(b.charged()));
    assert_eq!(
        c.pending_summary().ordinary(C::OtherUnchanged).first(),
        None
    );
    assert!(c.receipts().next().is_none());
    assert!(
        format!("{:?}", c.pending_summary())
            .contains("receipt summary; not complete per-packet provenance")
    );
}

#[test]
fn allocation_oracle_observes_alloc_and_realloc_and_stays_thread_local() {
    let (v, counts) = measured(|| {
        let mut v = Vec::<u8>::with_capacity(1);
        v.push(7);
        v.reserve_exact(100);
        std::hint::black_box(v)
    });
    assert_eq!(v[0], 7);
    assert!(counts.0 > 0);
    assert!(counts.1 > 0);
    let (_, empty) = measured(|| std::hint::black_box(42));
    assert_eq!(empty, (0, 0));
    // Concurrent allocations must not contaminate this synchronous-call oracle.
    // No Barrier/Mutex/Condvar in this region: their first use may allocate
    // on the measuring thread on macOS, independently of the worker's Vec.
    use std::sync::atomic::{AtomicU8, Ordering};
    let handshake = std::sync::Arc::new(AtomicU8::new(0));
    let other = handshake.clone();
    let worker = std::thread::spawn(move || {
        while other.load(Ordering::Acquire) != 1 {
            std::hint::spin_loop();
        }
        std::hint::black_box(vec![42u8; 1024]);
        other.store(2, Ordering::Release);
    });
    let (_, independent) = measured(|| {
        handshake.store(1, Ordering::Release);
        while handshake.load(Ordering::Acquire) != 2 {
            std::hint::spin_loop();
        }
    });
    worker.join().unwrap();
    assert_eq!(independent, (0, 0));
}

#[test]
fn public_loss_classes_distinguish_recovery_from_unconfirmed_size_and_locations() {
    use irig106_core::{Authorization, SourceStamp, StableSource, UnconfirmedReason};
    use std::io::{Read, Seek, SeekFrom};
    struct Stable(Cursor<Vec<u8>>);
    impl Read for Stable {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            self.0.read(b)
        }
    }
    impl Seek for Stable {
        fn seek(&mut self, p: SeekFrom) -> std::io::Result<u64> {
            self.0.seek(p)
        }
    }
    impl StableSource for Stable {
        fn source_stamp(&mut self) -> std::io::Result<SourceStamp> {
            Ok(SourceStamp::new(self.0.get_ref().len() as u64, 1, 0))
        }
    }
    // Asymmetric source facts are essential: (1,1) cannot detect swapped classes.
    for (skipped, unconfirmed) in [(100usize, false), (0, true)] {
        let text = if unconfirmed {
            vec![b'X'; BLOCK_BYTES + 17]
        } else {
            b"A:b;".to_vec()
        };
        let mut bytes = vec![0x55; skipped];
        bytes.extend(frame(7, 10, 1, &text));
        let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
        let mut buf = PacketBuf::new(pool.clone()).unwrap();
        let mut r = WholePacketReader::seek_checked(
            Stable(Cursor::new(bytes)),
            WholePolicy::new(),
            pool.clone(),
        )
        .unwrap();
        assert!(matches!(
            r.next_packet_into(&mut buf, deadline()).unwrap(),
            Some(WholeEvent::Packet)
        ));
        let p = CorePacketSource::new(&buf).unwrap();
        let o = observation(p);
        assert_eq!(p.info().offset, skipped as u64);
        assert_eq!(p.info().recovered_bytes, skipped as u64);
        if unconfirmed {
            assert_eq!(
                p.info().admission.authorization,
                Authorization::Unconfirmed(UnconfirmedReason::ExactEof)
            );
        } else {
            assert_eq!(p.info().admission.authorization, Authorization::WithinSoft);
        }
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = CoreSetupCandidate::admit(7, &mut b).unwrap();
        c.try_append_packet(p, o, scope(), &mut b).unwrap();
        // Also exercise the pre-start public summary on a no-text OtherChannel route.
        let mut other_budget = ManagedBudget::new(1 << 24);
        let mut other = CoreSetupCandidate::admit(8, &mut other_budget).unwrap();
        other_budget.try_set_limit(other_budget.charged()).unwrap();
        let before = other_budget.charged();
        let (e, a) = measured(|| {
            let p = CorePacketSource::new(&buf).unwrap();
            other.try_observe_packet(p, observation(p), &mut other_budget)
        });
        assert_eq!(a, (0, 0));
        assert_eq!(e.unwrap().kind(), K::OtherChannel);
        assert_eq!(other_budget.charged(), before);
        for summary in [
            c.text_summaries().next().unwrap().summary(),
            other.pending_summary(),
        ] {
            assert_eq!(summary.recovered_bytes(), Some(skipped as u64));
            for (class, expected) in [
                (SetupLossClass::SkippedBeforePacket, u64::from(skipped > 0)),
                (SetupLossClass::UnconfirmedSize, u64::from(unconfirmed)),
            ] {
                let count = summary.loss(class);
                assert_eq!(count.count(), Some(expected));
                let origin = (expected == 1).then_some(o.origin);
                assert_eq!(count.first(), origin);
                assert_eq!(count.last(), origin);
                assert_eq!(
                    count.first().and_then(|v| v.packet_offset),
                    (expected == 1).then_some(skipped as u64)
                );
            }
            assert_eq!(
                summary.loss(SetupLossClass::UnreadableChannel).count(),
                Some(0)
            );
            assert_eq!(
                summary.loss(SetupLossClass::UnreadableSequence).count(),
                Some(0)
            );
            assert!(!summary.sideband_unavailable());
        }
        buf.clear();
        assert_eq!(buf.credits().pinned_capacity_bytes, 0);
        drop(buf);
        drop(r);
        drop(pool);
        let info = c.receipts().next().unwrap().packet_info().unwrap();
        assert_eq!(
            (info.offset, info.recovered_bytes),
            (skipped as u64, skipped as u64)
        );
        assert_eq!(b.charged(), c.managed_bytes().unwrap());
    }
}

#[test]
fn public_receipt_intervals_only_expose_their_own_transition_witnesses() {
    let (mut r, mut buf, pool) = reader(
        [
            frame(7, 10, 1, b"A:b;"),
            frame(7, 11, 1, b"B:c;"),
            frame(7, 12, 17, b""),
        ]
        .concat(),
    );
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = CoreSetupCandidate::admit(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    c.try_append_packet(p, observation(p), scope(), &mut b)
        .unwrap();
    let original_unknown = unknown();
    assert_eq!(
        c.try_observe_without_packet_info(original_unknown, &mut b)
            .unwrap()
            .kind(),
        K::Unavailable
    );
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    assert_eq!(
        c.try_append_packet(p, observation(p), scope(), &mut b)
            .unwrap()
            .kind(),
        K::Joined
    );
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    let stop = observation(p);
    assert_eq!(
        c.try_observe_packet(p, stop, &mut b).unwrap().kind(),
        K::Interrupted
    );
    buf.clear();
    drop(buf);
    drop(r);
    drop(pool);
    let views: Vec<_> = c.text_summaries().collect();
    assert_eq!(views.len(), 2);
    assert!(views[0].interval_closed());
    assert!(!views[1].interval_closed());
    let first: Vec<_> = views[0].witnesses().collect();
    let second: Vec<_> = views[1].witnesses().collect();
    assert_eq!(first.len(), 1);
    assert_eq!(second.len(), 1);
    assert_eq!(first[0].pair_count(), 1);
    assert_eq!(second[0].pair_count(), 2);
    assert_eq!(first[0].receipt().event().observation(), original_unknown);
    assert_eq!(second[0].receipt().event().observation(), stop);
    assert!(first[0].installs_first_unavailable());
    assert!(!first[0].installs_first_stop());
    assert!(!second[0].installs_first_unavailable());
    assert!(second[0].installs_first_stop());
    assert!(!first[0].installs_unavailable_barrier());
    assert!(!second[0].installs_unavailable_barrier());
    assert_eq!(first[0].receipt().packet_info().map(|i| i.offset), None);
    assert_eq!(
        second[0].receipt().packet_info().map(|i| i.offset),
        Some(64)
    );
    assert_eq!(first[0].receipt().scope(), None);
    assert_eq!(second[0].receipt().scope(), None);
    assert_eq!(
        c.receipts().map(|r| r.event().kind()).collect::<Vec<_>>(),
        [K::Started, K::Unavailable, K::Joined, K::Interrupted]
    );
    assert_eq!(
        views[0].summary().ordinary(C::UnknownChannel).count(),
        Some(1)
    );
    assert_eq!(
        views[1].summary().ordinary(C::UnknownChannel).count(),
        Some(0)
    );
    assert_eq!(b.charged(), c.managed_bytes().unwrap());
}

#[test]
fn public_candidate_and_borrowed_views_are_send_and_sync() {
    use irig106_tmats::{
        SetupCandidateReceipt, SetupCandidateWitness, SetupSummary, SetupSummaryCounter,
        SetupTextReceiptSummary,
    };
    fn both<T: Send + Sync>() {}
    both::<CoreSetupCandidate>();
    both::<SetupCandidateReceipt<'static>>();
    both::<SetupCandidateWitness<'static>>();
    both::<SetupSummary<'static>>();
    both::<SetupSummaryCounter<'static>>();
    both::<SetupTextReceiptSummary<'static>>();
}
