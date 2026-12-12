//! Copied-source ONLY: ignored release harness. No hook is added to the library.
use crate::core_host::*;
macro_rules! assert_eq {
 ($a:expr,$b:expr $(,)?)=>{std::assert_eq!($a,$b,"PolicyFailure: measurement oracle")};
 ($a:expr,$b:expr,$($args:tt)+)=>{std::assert_eq!($a,$b,"PolicyFailure: {}",format_args!($($args)+))};
}
macro_rules! assert {
 ($cond:expr $(,)?)=>{std::assert!($cond,"PolicyFailure: measurement oracle")};
 ($cond:expr,$($args:tt)+)=>{std::assert!($cond,"PolicyFailure: {}",format_args!($($args)+))};
}
use crate::*;
use irig106_core::{BLOCK_BYTES, BlockPool, PacketBuf, WholeEvent, WholePacketReader, WholePolicy};
use measure_gate as g;
use std::{
    hint::black_box,
    io::Cursor,
    time::{Duration, Instant},
};
#[derive(Clone)]
struct Step {
    ch: u16,
    kind: u8,
    text: usize,
    new: bool,
    r: usize,
    k: usize,
    f: usize,
}
struct Fixture {
    wire: Vec<u8>,
    steps: Vec<Step>,
    text: Vec<Vec<u8>>,
    receipts: Vec<usize>,
    channels: Vec<u16>,
    pieces: Vec<Vec<(usize, usize, usize, usize)>>,
}
// RCC106-24R1 Ch11 11.2.1.1 pp11-5..10, 11.2.1.4 pp11-11..12,
// 11.2.7.2 pp11-50..51, 11.2.3.2 pp11-23..25. Synthetic, no dictionary claims.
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
    if kind == 0x11 {
        b[24..28].copy_from_slice(&0x11u32.to_le_bytes());
        b[32..34].copy_from_slice(&1u16.to_le_bytes())
    }
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
    b
}
fn push(
    x: &mut Fixture,
    ch: u16,
    seq: u8,
    kind: u8,
    srcc: bool,
    body: &[u8],
    new: bool,
    r: usize,
    k: usize,
    f: usize,
) {
    x.wire.extend(frame(ch, seq, kind, srcc, body));
    x.steps.push(Step {
        ch,
        kind,
        text: if kind == 1 { body.len() } else { 0 },
        new,
        r,
        k,
        f,
    });
}
fn setup(x: &mut Fixture, id: usize, ch: u16, seq: u8, srcc: bool, body: &[u8], new: bool) {
    if new {
        x.text.push(Vec::new());
        x.receipts.push(0);
        x.channels.push(ch);
        x.pieces.push(Vec::new());
    }
    x.pieces[id].push((x.steps.len(), x.wire.len(), x.text[id].len(), body.len()));
    x.text[id].extend_from_slice(body);
    x.receipts[id] += 1;
    push(x, ch, seq, 1, srcc, body, new, 0, 0, 0);
}
fn mark(x: &mut Fixture, k: usize) {
    push(x, 0xfffd, 0, 0x11, false, &[0; 6], false, 0, k, k)
}
fn ordinary(x: &mut Fixture, ch: u16, r: usize) {
    push(x, ch, 1, 2, false, b"", false, r, 0, 0)
}
fn fixture(family: &str, n: usize) -> Fixture {
    let mut x = Fixture {
        wire: Vec::new(),
        steps: Vec::new(),
        text: Vec::new(),
        receipts: Vec::new(),
        channels: Vec::new(),
        pieces: Vec::new(),
    };
    match family {
        "single" => {
            for i in 0..n {
                let body = if i == 0 {
                    b"A:b;".repeat(BLOCK_BYTES / 4 + 1)
                } else if i == 1 {
                    b"A:b;A:b;".to_vec()
                } else if i % 31 == 0 {
                    vec![]
                } else {
                    b"A:b;".to_vec()
                };
                setup(&mut x, 0, 7, i as u8, false, &body, i == 0);
                if i % 64 == 0 {
                    ordinary(&mut x, 0xfffe, 0)
                }
            }
        }
        "interleaved" => {
            mark(&mut x, 0);
            let h = match n {
                2 => 2,
                64 => 128,
                _ => 2048,
            };
            for i in 0..h {
                for id in 0..2 {
                    setup(&mut x, id, 7 + id as u16, i as u8, true, b"A:b;", i == 0)
                }
            }
            mark(&mut x, 2);
            ordinary(&mut x, 0xfffe, 0);
            for id in 2..n {
                setup(&mut x, id, 7 + id as u16, 0, true, b"A:b;", true);
                mark(&mut x, 1);
                ordinary(&mut x, 0xfffe, 0)
            }
        }
        "q" => {
            for id in 0..n - 1 {
                setup(&mut x, id, id as u16, 0, true, b"A:b;", true);
                mark(&mut x, 1)
            }
            for _ in 0..if n == 4097 { 65536 } else { 64 } {
                ordinary(&mut x, 0xfffe, 0)
            }
            setup(&mut x, n - 1, 0xfffc, 0, true, b"C:d;", true);
            mark(&mut x, 1);
            ordinary(&mut x, 0xfffe, 0);
            ordinary(&mut x, 7, 1);
            ordinary(&mut x, 7, 0)
        }
        _ => panic!("unknown fixture"),
    };
    assert!(x.wire.len() <= 16 << 20);
    assert!(x.text.iter().map(Vec::len).sum::<usize>() <= 4 << 20);
    assert!(x.receipts.iter().sum::<usize>() <= 8192);
    assert!(x.text.len() <= 4097);
    x
}
struct Stable<'a>(Cursor<&'a [u8]>);
impl std::io::Read for Stable<'_> {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let n = std::io::Read::read(&mut self.0, b)?;
        g::transport(n);
        Ok(n)
    }
}
impl std::io::Seek for Stable<'_> {
    fn seek(&mut self, p: std::io::SeekFrom) -> std::io::Result<u64> {
        std::io::Seek::seek(&mut self.0, p)
    }
}
// Immutable synthetic resident bytes, explicitly asserted stable; no packet parsing.
impl irig106_core::StableSource for Stable<'_> {
    fn source_stamp(&mut self) -> std::io::Result<irig106_core::SourceStamp> {
        Ok(irig106_core::SourceStamp::new(
            self.0.get_ref().len() as u64,
            1,
            0,
        ))
    }
}
fn reader(wire: &[u8]) -> (WholePacketReader<Stable<'_>>, PacketBuf, BlockPool) {
    let pool = BlockPool::new(8 * BLOCK_BYTES).unwrap();
    {
        let mut a = pool.try_begin(2).unwrap();
        let first = a.try_next_block().unwrap();
        let second = a.try_next_block().unwrap();
        drop((first, second));
    }
    let buf = PacketBuf::new(pool.clone()).unwrap();
    let r = WholePacketReader::seek_checked(
        Stable(Cursor::new(wire)),
        WholePolicy::new(),
        pool.clone(),
    )
    .unwrap();
    (r, buf, pool)
}
fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}
fn fold(bytes: &[u8], sum: &mut u64) {
    for b in bytes {
        *sum = sum.wrapping_mul(33).wrapping_add(*b as u64)
    }
}
fn host_views(h: &Host<'_>) -> (u64, usize, usize) {
    let mut sum = 0;
    let mut frames = 0;
    let mut receipts = 0;
    for r in h.records() {
        for b in r.text_spans() {
            fold(b, &mut sum)
        }
        let span = Span::new(0, r.text_len(), r.text_len()).expect("PolicyFailure: Host");
        for b in r.text_range(span).expect("PolicyFailure: Host") {
            fold(b, &mut sum)
        }
        for m in r.map_range(span).expect("PolicyFailure: Host") {
            sum = sum.wrapping_add(m.assembled.len() as u64)
        }
        for f in r.frames() {
            frames += 1;
            black_box(f);
        }
        for c in r.receipts() {
            receipts += 1;
            black_box((c.event(), c.packet_info(), c.summary(), c.closed_by()));
        }
        for e in r.evidence() {
            for v in e.readings() {
                black_box((v.status(), v.kind(), v.label()));
            }
        }
        black_box((r.seal(), r.continuity(), r.phase()));
    }
    (sum, frames, receipts)
}
fn check_host(h: &Host<'_>, x: &Fixture) {
    assert_eq!(h.record_count(), x.text.len());
    for (id, expected) in x.text.iter().enumerate() {
        let r = h.record(id).expect("PolicyFailure: Host");
        assert_eq!(r.channel(), x.channels[id]);
        assert_eq!(
            r.text_spans().flatten().copied().collect::<Vec<_>>(),
            *expected
        );
        assert_eq!(r.receipts().count(), x.receipts[id]);
        for (receipt, (_, _, before, len)) in r.receipts().zip(&x.pieces[id]) {
            assert_eq!(receipt.before(), *before);
            assert_eq!(receipt.after(), before + len);
        }
        assert!(!r.is_active());
        let frames = r
            .frames()
            .enumerate()
            .map(|(i, f)| {
                assert_eq!(
                    f.raw_span(),
                    Span::new(i * 4, 4, expected.len()).expect("PolicyFailure: Host")
                );
                assert_eq!(f.code_name_span().expect("PolicyFailure: Host").len(), 1);
                assert_eq!(f.value_span().expect("PolicyFailure: Host").len(), 1);
                1usize
            })
            .sum::<usize>();
        assert_eq!(frames, expected.len() / 4);
        let span = Span::new(0, expected.len(), expected.len()).expect("PolicyFailure: Host");
        let mut at = 0;
        let mut split_piece = false;
        for m in r.map_range(span).expect("PolicyFailure: Host") {
            split_piece |= m.piece_ordinal > 0;
            let (ordinal, offset, before, len) = x.pieces[id][m.fragment_ordinal];
            assert_eq!(m.observation.origin.packet_ordinal, Some(ordinal as u64));
            assert_eq!(m.observation.origin.packet_offset, Some(offset as u64));
            assert_eq!(m.packet_span.start(), 28 + at - before);
            assert!(m.packet_span.len() <= len);
            assert_eq!(m.assembled.start(), at);
            at += m.assembled.len()
        }
        assert_eq!(at, expected.len());
        if x.text.len() == 1 {
            assert!(
                split_piece,
                "PolicyFailure: declared multi-span refill geometry"
            );
        }
    }
    assert_eq!(
        h.terminal().expect("PolicyFailure: Host").position(),
        x.wire.len() as u64
    );
}
fn delta(a: g::Counts, b: g::Counts) -> [usize; 3] {
    [
        b.alloc - a.alloc,
        b.zeroed - a.zeroed,
        b.realloc - a.realloc,
    ]
}
fn host(
    x: &Fixture,
    views: bool,
    paired: bool,
    timed: bool,
) -> (u128, g::Counts, [usize; 4], u128) {
    let premises = [Premise::supported(
        PacketLayout::V24R1,
        None,
        "synthetic measurement",
    )];
    let mut b = ManagedBudget::default();
    g::start(paired);
    let start = timed.then(Instant::now);
    let context = Context::explicit(&premises);
    let (mut r, mut buf, pool) = reader(&x.wire);
    let mut h = Host::admit(
        &context,
        Some("asserted start"),
        if x.text.len() == 1 { 1 } else { 2 },
        &mut b,
    )
    .expect("PolicyFailure: Host");
    let mut a = 0;
    let mut pending = 0;
    {
        let mut scope = h
            .try_scope(&mut r, &mut buf, Some(1), Some(2), &mut b)
            .expect("PolicyFailure: Host");
        for step in x.steps.iter().chain(std::iter::once(&Step {
            ch: 0,
            kind: 0,
            text: 0,
            new: false,
            r: if x.text.len() == 1 {
                0
            } else {
                x.text.len() - usize::from(x.channels.last() == Some(&0xfffc))
            },
            k: 0,
            f: if x.text.len() == 1 { 1 } else { 0 },
        })) {
            let model = if paired && !views {
                Some(g::pause(|| {
                    crate::setup_sequence::mapped::phase::paged::host::measurement_before(
                        scope.host(),
                        step.ch,
                        step.kind == 0,
                        step.r,
                    )
                }))
            } else {
                None
            };
            let before = g::observer(g::counts);
            let aux = g::phase_count();
            let raw = crate::work_counter::raw_count();
            let pages = crate::work_counter::page_count();
            let cat = crate::work_counter::catalog_count();
            let freeze = crate::work_counter::freeze_count();
            let assessment = crate::work_counter::assessment_counts();
            let (reader, packet, _) = scope
                .read_access()
                .expect("PolicyFailure: Host")
                .into_parts();
            let actual = reader.next_packet_into(packet, deadline());
            let mut p = scope.project(&actual).expect("PolicyFailure: Host");
            assert_eq!(
                p.outcome().expect("PolicyFailure: Host"),
                if step.kind == 0 {
                    Outcome::Terminal
                } else {
                    Outcome::Packet
                }
            );
            p.try_apply(&mut b).expect("PolicyFailure: Host");
            black_box(p.changes().expect("PolicyFailure: Host").count());
            if paired && !views {
                if step.kind != 1 {
                    g::observer(g::inject_observer_fault);
                }
                let now = g::observer(g::counts);
                g::check_observer();
                if step.kind != 1 {
                    g::observer(|| g::note_steady(delta(before, now)));
                    g::check_observer();
                    assert_eq!(g::steady(), [0; 3], "Host steady nonsetup Q9");
                }
                crate::setup_sequence::mapped::phase::paged::host::measurement_work(
                    p.host(),
                    step.text,
                    a,
                    step.r,
                    step.k,
                    step.f,
                    step.new,
                    (raw, pages, cat, freeze, assessment, aux),
                );
                g::pause(|| {
                    crate::setup_sequence::mapped::phase::paged::host::measurement_versions(
                        p.host(),
                        model.unwrap(),
                        assessment,
                    )
                });
            }
            if step.new {
                a += 1
            }
            a -= step.f;
            pending += step.k;
            pending -= step.r;
            assert!(pending <= x.text.len());
        }
    }
    let elapsed = start.map_or(0, |s| s.elapsed().as_nanos());
    let counts = g::counts();
    let copies = g::copies();
    g::stop();
    assert_eq!(
        b.charged(),
        crate::setup_sequence::mapped::phase::paged::host::measurement_inventory(&h)
    );
    assert_eq!(h.managed_bytes(), Some(b.charged()));
    println!(
        "INVENTORY\t{}\t{}",
        b.charged(),
        crate::setup_sequence::mapped::phase::paged::host::measurement_inventory(&h)
    );
    let source_drop = timed.then(Instant::now);
    if paired {
        g::resume();
    }
    drop((r, buf, pool));
    if paired {
        g::stop();
    }
    let source_drop = source_drop.map_or(0, |s| s.elapsed().as_nanos());
    check_host(&h, x); // Q22: no reader/buffer/pool survives.
    let mut result = (elapsed, counts, copies, 0);
    if views {
        let mut expected = 0;
        for bytes in &x.text {
            fold(bytes, &mut expected);
            fold(bytes, &mut expected);
            expected = expected.wrapping_add(bytes.len() as u64);
        }
        g::reset_window(paired);
        let start = timed.then(Instant::now);
        let observed = black_box(host_views(&h));
        result = (
            start.map_or(0, |s| s.elapsed().as_nanos()),
            g::counts(),
            g::copies(),
            0,
        );
        g::stop();
        assert_eq!([result.1.alloc, result.1.zeroed, result.1.realloc], [0; 3]);
        assert_eq!(
            observed,
            (
                expected,
                x.text.iter().map(|b| b.len() / 4).sum(),
                x.receipts.iter().sum()
            )
        );
    }
    if paired {
        if views {
            assert_eq!(result.2, [0; 4])
        } else {
            assert_eq!(copies, [0, x.text.iter().map(Vec::len).sum(), 0, 0]);
        }
    }
    let end = timed.then(Instant::now);
    let before_drop = g::counts();
    if paired {
        g::resume();
    }
    drop(h);
    if paired {
        g::stop();
        assert_eq!(g::counts().live, 0);
    }
    result.3 = source_drop + end.map_or(0, |s| s.elapsed().as_nanos());
    println!(
        "TEARDOWN\t{}\t{}",
        g::counts().dealloc - before_drop.dealloc,
        source_drop
    );
    b.try_release(b.charged()).expect("PolicyFailure: Host");
    assert_eq!(b.charged(), 0);
    result
}
fn observation(p: CorePacketSource<'_>, ordinal: usize) -> SetupPacketObservation {
    let f = p.packet_facts();
    let setup = f.data_type() == 1;
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(1),
            input: Some(2),
            packet_ordinal: Some(ordinal as u64),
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
fn flat(
    x: &Fixture,
    views: bool,
    paired: bool,
    timed: bool,
) -> (u128, g::Counts, [usize; 4], u128) {
    let mut b = ManagedBudget::default();
    g::start(paired);
    let start = timed.then(Instant::now);
    let (mut r, mut buf, pool) = reader(&x.wire);
    let mut c = CoreSetupCandidate::admit(7, &mut b).expect("PolicyFailure: flat");
    for (i, step) in x.steps.iter().enumerate() {
        assert!(matches!(
            r.next_packet_into(&mut buf, deadline()).unwrap(),
            Some(WholeEvent::Packet)
        ));
        let p = CorePacketSource::new(&buf).expect("PolicyFailure: flat");
        let o = observation(p, i);
        if step.kind == 1 {
            c.try_append_packet(
                p,
                o,
                SetupJoinScope {
                    same_reviewed_binding: Some(true),
                    same_candidate_phase: Some(true),
                },
                &mut b,
            )
            .expect("PolicyFailure: flat");
        } else {
            c.try_observe_packet(p, o, &mut b)
                .expect("PolicyFailure: flat");
        }
    }
    assert!(r.next_packet_into(&mut buf, deadline()).unwrap().is_none());
    let mut result = (
        start.map_or(0, |s| s.elapsed().as_nanos()),
        g::counts(),
        g::copies(),
        0,
    );
    g::stop();
    assert_eq!(c.managed_bytes(), Some(b.charged()));
    assert_eq!(
        b.charged(),
        crate::setup_sequence::mapped::public::measurement_inventory(&c)
    );
    let source_drop = timed.then(Instant::now);
    if paired {
        g::resume();
    }
    drop((r, buf, pool));
    if paired {
        g::stop();
    }
    let source_drop = source_drop.map_or(0, |s| s.elapsed().as_nanos());
    assert_eq!(
        c.sequence()
            .text_spans()
            .flatten()
            .copied()
            .collect::<Vec<_>>(),
        x.text[0]
    );
    assert_eq!(c.receipts().count(), x.receipts[0]);
    println!(
        "INVENTORY\t{}\t{}",
        b.charged(),
        crate::setup_sequence::mapped::public::measurement_inventory(&c)
    );
    if views {
        let mut expected = 0;
        fold(&x.text[0], &mut expected);
        fold(&x.text[0], &mut expected);
        g::reset_window(paired);
        let start = timed.then(Instant::now);
        let mut mapped = 0;
        let mut receipts = 0;
        let mut sum = 0;
        for b in c.sequence().text_spans() {
            fold(b, &mut sum)
        }
        let n = c.sequence().text_len();
        let s = Span::new(0, n, n).expect("PolicyFailure: flat");
        for b in c.sequence().text_range(s).expect("PolicyFailure: flat") {
            fold(b, &mut sum)
        }
        for m in c.sequence().map_range(s).expect("PolicyFailure: flat") {
            assert_eq!(m.assembled.start(), mapped);
            mapped += m.assembled.len();
            black_box(m);
        }
        for r in c.receipts() {
            receipts += 1;
            black_box(r);
        }
        black_box(sum);
        result = (
            start.map_or(0, |s| s.elapsed().as_nanos()),
            g::counts(),
            g::copies(),
            0,
        );
        g::stop();
        assert_eq!([result.1.alloc, result.1.zeroed, result.1.realloc], [0; 3]);
        assert_eq!(
            (sum, mapped, receipts),
            (expected, x.text[0].len(), x.receipts[0])
        );
    }
    if paired {
        assert_eq!(
            result.2,
            if views {
                [0; 4]
            } else {
                [0, x.text[0].len(), 0, 0]
            }
        )
    }
    let end = timed.then(Instant::now);
    let before_drop = g::counts();
    if paired {
        g::resume();
    }
    drop(c);
    if paired {
        g::stop();
        assert_eq!(g::counts().live, 0);
    }
    result.3 = source_drop + end.map_or(0, |s| s.elapsed().as_nanos());
    println!(
        "TEARDOWN\t{}\t{}",
        g::counts().dealloc - before_drop.dealloc,
        source_drop
    );
    b.try_release(b.charged()).expect("PolicyFailure: flat");
    result
}
fn core(x: &Fixture, paired: bool, timed: bool) -> (u128, g::Counts, [usize; 4], u128) {
    g::start(paired);
    let start = timed.then(Instant::now);
    let (mut r, mut buf, pool) = reader(&x.wire);
    let mut n = 0;
    while let Some(e) = r.next_packet_into(&mut buf, deadline()).unwrap() {
        assert!(matches!(e, WholeEvent::Packet));
        n += 1;
        black_box(buf.info());
    }
    let out = (
        start.map_or(0, |s| s.elapsed().as_nanos()),
        g::counts(),
        g::copies(),
        0,
    );
    g::stop();
    assert_eq!(n, x.steps.len());
    let source_drop = timed.then(Instant::now);
    if paired {
        g::resume();
    }
    drop((r, buf, pool));
    if paired {
        g::stop();
    }
    let source_drop = source_drop.map_or(0, |s| s.elapsed().as_nanos());
    (out.0, out.1, out.2, source_drop)
}
fn document(
    n: usize,
    admit: bool,
    views: bool,
    paired: bool,
    timed: bool,
) -> (u128, g::Counts, [usize; 4], u128) {
    let input = b"A:b;".repeat(n / 4);
    let mut b = ManagedBudget::default();
    g::start(paired);
    let start = timed.then(Instant::now);
    let d = if admit || views {
        TmatsDocument::admit_source(&input, &mut b).expect("PolicyFailure: document")
    } else {
        TmatsDocument::copy_source(&input).expect("PolicyFailure: document")
    };
    let mut out = (
        start.map_or(0, |s| s.elapsed().as_nanos()),
        g::counts(),
        g::copies(),
        0,
    );
    g::stop();
    assert_eq!(d.source_bytes(), input);
    assert_eq!(d.framed_regions().count(), n / 4);
    if admit || views {
        assert_eq!(
            d.storage_inventory().managed_document_bytes(),
            Some(b.charged())
        );
    }
    println!(
        "INVENTORY\t{}\t{}",
        if admit || views {
            b.charged().to_string()
        } else {
            "unbudgeted".to_string()
        },
        d.storage_inventory()
            .managed_document_bytes()
            .expect("PolicyFailure: document")
    );
    if views {
        g::reset_window(paired);
        let start = timed.then(Instant::now);
        let mut regions = 0;
        let mut items = 0;
        for region in d.framed_regions() {
            assert_eq!(region.raw_span().start(), regions * 4);
            regions += 1;
            black_box(region);
        }
        for r in d.raw_items() {
            items += 1;
            black_box(r);
        }
        out = (
            start.map_or(0, |s| s.elapsed().as_nanos()),
            g::counts(),
            g::copies(),
            0,
        );
        g::stop();
        assert_eq!([out.1.alloc, out.1.zeroed, out.1.realloc], [0; 3]);
        assert_eq!((regions, items), (n / 4, n / 4));
    }
    if paired {
        assert_eq!(out.2, if views { [0; 4] } else { [n, 0, 0, 0] })
    }
    let end = timed.then(Instant::now);
    let before_drop = g::counts();
    if paired {
        g::resume();
    }
    drop(d);
    if paired {
        g::stop();
        assert_eq!(g::counts().live, 0);
    }
    out.3 = end.map_or(0, |s| s.elapsed().as_nanos());
    println!(
        "TEARDOWN\t{}\t{}",
        g::counts().dealloc - before_drop.dealloc,
        out.3
    );
    b.try_release(b.charged()).expect("PolicyFailure: document");
    out
}
#[test]
#[ignore]
fn cell() {
    g::set_fault(
        std::env::var("MEASURE_FAULT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0),
    );
    let name = std::env::var("MEASURE_CELL").unwrap();
    let timed = std::env::var("MEASURE_TIMING").as_deref() == Ok("1");
    assert!(
        !timed || std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true"),
        "heavy timings only in GitHub CI"
    );
    let parts: Vec<_> = name.split(':').collect();
    let view = parts[0] == "view";
    let route = parts[usize::from(view)];
    let kind = parts[usize::from(view) + 1];
    let n = parts[usize::from(view) + 2].parse::<usize>().unwrap();
    let x = if route == "document" {
        None
    } else {
        Some(fixture(kind, n))
    };
    if let Some(x) = &x {
        if let Ok(dir) = std::env::var("MEASURE_OUTPUT") {
            std::fs::write(format!("{dir}/wire.bin"), &x.wire).unwrap();
            std::fs::write(
                format!("{dir}/oracle.bin"),
                x.text.iter().flatten().copied().collect::<Vec<_>>(),
            )
            .unwrap();
        }
    }
    let rounds = if timed { 8 } else { 1 };
    for i in 0..rounds {
        let paired = !timed || i == 7;
        let timing = timed && (2..7).contains(&i);
        let work = (
            crate::work_counter::raw_count(),
            crate::work_counter::page_count(),
            crate::work_counter::catalog_count(),
            crate::work_counter::freeze_count(),
            crate::work_counter::assessment_counts(),
        );
        let out = match route {
            "document" => document(n, kind == "admit", view, paired, timing),
            "host" => host(x.as_ref().unwrap(), view, paired, timing),
            "flat" => flat(x.as_ref().unwrap(), view, paired, timing),
            "core" => core(x.as_ref().unwrap(), paired, timing),
            _ => panic!("route"),
        };
        println!(
            "MEASURE\t{name}\t{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            out.0,
            out.1.alloc,
            out.1.zeroed,
            out.1.realloc,
            out.1.dealloc,
            out.1.requested,
            out.1.peak,
            out.1.live,
            out.2[0],
            out.2[1],
            out.2[2],
            out.2[3],
            out.3,
            paired
        );
        println!(
            "STEADY\t{}\t{}\t{}",
            g::steady()[0],
            g::steady()[1],
            g::steady()[2]
        );
        println!(
            "OBSERVER\t{}\t{}\t{}",
            g::observer_allocations()[0],
            g::observer_allocations()[1],
            g::observer_allocations()[2]
        );
        println!("TRANSPORT\t{}", g::transport_count());
        if paired && route != "document" && !view {
            assert!(
                g::transport_count() >= x.as_ref().unwrap().wire.len(),
                "InvalidInstrumentation: core transport coverage"
            );
        }
        println!("PHASE\t{}", g::phase_count());
        println!(
            "WORK\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            crate::work_counter::raw_count() - work.0,
            crate::work_counter::page_count() - work.1,
            crate::work_counter::catalog_count() - work.2,
            crate::work_counter::freeze_count() - work.3,
            crate::work_counter::assessment_counts().0 - work.4.0,
            crate::work_counter::assessment_counts().1 - work.4.1,
            crate::work_counter::assessment_counts().2 - work.4.2
        );
    }
}
#[test]
fn refusal_controls() {
    let bytes = b"A:b;";
    let source = *bytes;
    let planned = TmatsDocument::copy_source(bytes)
        .unwrap()
        .storage_inventory()
        .managed_document_bytes()
        .unwrap();
    let mut b = ManagedBudget::new(0);
    g::start(true);
    assert!(matches!(
        TmatsDocument::admit_source(bytes, &mut b),
        Err(DocumentAdmissionError::BudgetExhausted {
            phase: AdmissionPhase::Preflight,
            ..
        })
    ));
    assert_eq!(g::copies(), [0; 4]);
    g::stop();
    assert_eq!(b.charged(), 0);
    b.try_set_limit(planned).unwrap();
    g::start(true);
    let result = crate::admission::admit_with_builder(bytes, &mut b, |s, n| {
        let mut d = TmatsDocument::copy_source_counted(s, n)?;
        crate::document::measurement_slack(&mut d)?;
        Ok(d)
    });
    assert!(matches!(
        result,
        Err(DocumentAdmissionError::BudgetExhausted {
            phase: AdmissionPhase::ActualCapacity,
            ..
        })
    ));
    assert_eq!(g::copies(), [4, 0, 0, 0]);
    g::stop();
    assert_eq!(b.charged(), 0);
    assert_eq!(*bytes, source);
    b.try_set_limit(planned + 4096).unwrap();
    g::start(true);
    let d = TmatsDocument::admit_source(bytes, &mut b).unwrap();
    assert_eq!(g::copies(), [4, 0, 0, 0]);
    g::stop();
    assert_eq!(d.source_bytes(), source);
    drop(d);
    b.try_release(b.charged()).unwrap();
    b.try_set_limit(512 << 20).unwrap();
    // Public same-Pending preflight refusal, explicit relief, exactly one retry.
    let ps = [Premise::supported(PacketLayout::V24R1, None, "refusal")];
    let context = Context::explicit(&ps);
    let wire = frame(7, 0, 1, false, bytes);
    let (mut r, mut buf, pool) = reader(&wire);
    let mut h = Host::admit(&context, Some("start"), 1, &mut b).unwrap();
    b.try_set_limit(b.charged()).unwrap();
    let prior = b.charged();
    {
        let mut scope = h
            .try_scope(&mut r, &mut buf, Some(1), Some(2), &mut b)
            .unwrap();
        let (reader, packet, _) = scope.read_access().unwrap().into_parts();
        let actual = reader.next_packet_into(packet, deadline());
        let mut p = scope.project(&actual).unwrap();
        g::start(true);
        let e = p.try_apply(&mut b).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::BudgetExhausted);
        assert_eq!(g::copies(), [0; 4]);
        g::stop();
        assert_eq!(b.charged(), prior);
        assert_eq!(p.host().record_count(), 0);
        b.try_set_limit(512 << 20).unwrap();
        g::start(true);
        p.try_apply(&mut b).unwrap();
        assert_eq!(g::copies(), [0, 4, 0, 0]);
        g::stop();
        assert_eq!(
            p.try_apply(&mut b).unwrap_err().kind(),
            ErrorKind::AlreadyAccepted
        );
    }
    drop((h, r, buf, pool));
    b.try_release(b.charged()).unwrap();
    assert_eq!(b.charged(), 0);
}

#[test]
fn observer_window_control() {
    g::set_fault(
        std::env::var("MEASURE_FAULT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0),
    );
    g::start(true);
    g::observer(g::inject_observer_fault);
    let observed = g::observer_allocations();
    // Detection must precede any library Q9 check. With fault 5 this is an
    // actual allocation in an otherwise empty operation, not a Python flag.
    g::stop();
    assert_eq!(observed, [0; 3]);
}
#[test]
#[ignore]
fn plain_assert_policy_control() {
    assert!(false);
}

#[test]
#[ignore]
fn unmarked_variant_policy_control() {
    std::assert!(false);
}

#[test]
#[ignore]
fn library_error_policy_control() {
    let mut budget = ManagedBudget::new(0);
    TmatsDocument::admit_source(b"A:b;", &mut budget)
        .expect("PolicyFailure: expected fixture document admission");
}
