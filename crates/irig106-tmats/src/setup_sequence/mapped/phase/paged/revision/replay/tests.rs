use super::*;
use crate::setup_sequence::mapped::phase::{
    SessionStart, Work as PhaseWork,
    paged::{
        Producer,
        tests::{inventory, snapshot},
    },
    tests::{Stream, frame, in_context, setup, time},
};
use crate::{ManagedBudget, setup_layout::ExactSetupLayout};
use std::{
    io::{self, ErrorKind, Write},
    time::{Duration, Instant},
};
fn owner<'c>(
    c: &'c crate::setup_layout::SetupLayoutContext<'c>,
    b: &mut ManagedBudget,
) -> Producer<'c> {
    Producer::admit(
        c,
        SessionStart {
            label: Some("synthetic start"),
        },
        4,
        b,
    )
    .unwrap()
}
fn packet(s: &mut Stream, p: &mut Producer<'_>, b: &mut ManagedBudget) {
    let before = crate::replay::query_count();
    s.packet(|r| p.dispatch(r, b, &mut PhaseWork::default()).unwrap());
    assert_eq!(crate::replay::query_count(), before);
}
fn terminal(s: &mut Stream, p: &mut Producer<'_>, b: &mut ManagedBudget) {
    let before = crate::replay::query_count();
    let result = s
        .reader
        .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
    let observation = s.ingress.observe(&s.reader, &s.buf, &result).unwrap();
    p.terminal(&observation, b, &mut PhaseWork::default())
        .unwrap();
    assert_eq!(crate::replay::query_count(), before);
}
struct Sink {
    out: Vec<u8>,
    cap: usize,
    empty: usize,
    calls: usize,
    flush: usize,
}
impl Sink {
    fn new(cap: usize) -> Self {
        Self {
            out: Vec::new(),
            cap,
            empty: 0,
            calls: 0,
            flush: 0,
        }
    }
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        assert!(self.calls <= 65536, "unbounded paged sink retry");
        if b.is_empty() {
            self.empty += 1;
            return Ok(0);
        }
        let n = b.len().min(self.cap);
        self.out.extend_from_slice(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flush += 1;
        Err(ErrorKind::Unsupported.into())
    }
}
fn replay(p: &Producer<'_>, id: usize, expected: &[u8], b: &mut ManagedBudget) {
    let before = snapshot(p, b);
    let r = p.revision(id).unwrap().unwrap();
    let query_before = crate::replay::query_count();
    let charge = Workspace::charge::<Revision<'_, '_>>();
    #[cfg(target_pointer_width = "64")]
    assert_eq!(charge, 192);
    #[cfg(target_pointer_width = "32")]
    assert_eq!(charge, 100);
    let mut workspace = Workspace::admit::<Revision<'_, '_>>(b).unwrap();
    assert_eq!(b.charged(), inventory(p) + charge);
    b.try_set_limit(b.charged()).unwrap();
    for cap in [1, 3, usize::MAX] {
        let mut sink = Sink::new(cap);
        let mut work = Work::default();
        let raw = crate::work_counter::raw_count();
        let pages = crate::work_counter::page_count();
        r.replay_to(&mut sink, &mut workspace, &mut work).unwrap();
        assert_eq!(sink.out, expected);
        assert_eq!(sink.empty, 0);
        assert_eq!(sink.flush, 0);
        assert_eq!(work.accepted, expected.len());
        assert_eq!(
            crate::work_counter::raw_count() - raw,
            expected.len() + r.pair_count()
        );
        assert!(
            crate::work_counter::page_count() - pages
                <= r.pair_count() * (usize::BITS as usize / 4 + 1)
        );
        assert!(sink.calls <= expected.len());
    }
    assert_eq!(
        crate::replay::query_count() - query_before,
        3,
        "explicit replay counter is live"
    );
    b.try_release(charge).unwrap();
    assert_eq!(snapshot(p, b), before);
}
// Private qualification preservation; public qualification handoff (L3-WRT-005)
// remains open and is deliberately not a completion marker.
/// Requirements: L3-WRT-004, L3-WRT-009
#[test]
fn paged_replay_preserves_literal_body_partitions_empty_pairs_and_reader_drop() {
    in_context(ExactSetupLayout::V24R1, |c| {
        for text in [
            &b" \r\nG\\SHA:0;\0\xfftail"[..],
            &b"\xff\xfeA:\0;"[..],
            &b"A:b:c;;BROKEN;X:"[..],
            &b""[..],
        ] {
            for seam in 0..=text.len() {
                for tail in [false, true] {
                    let parts = [&text[..seam], &[][..], &text[seam..]];
                    let mut bytes: Vec<_> = parts
                        .iter()
                        .enumerate()
                        .flat_map(|(i, b)| setup(7, i as u8, 0, b))
                        .collect();
                    if tail {
                        bytes.extend([0u8; 40]);
                    }
                    let mut s = Stream::new(bytes, true);
                    let mut b = ManagedBudget::new(16 << 20);
                    let mut p = owner(c, &mut b);
                    for _ in 0..3 {
                        packet(&mut s, &mut p, &mut b);
                    }
                    assert!(p.revision(0).unwrap().is_none());
                    terminal(&mut s, &mut p, &mut b);
                    drop(s);
                    assert_eq!(b.charged(), inventory(&p));
                    replay(&p, 0, text, &mut b);
                }
            }
        }
    });
}
/// Requirements: L3-WRT-006
#[test]
fn paged_replay_keeps_selected_retired_owner_after_reuse_and_assessment_changes() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(
            [
                time(9, 0),
                setup(7, 0, 1, b"A:b;"),
                setup(8, 0, 1, b"Z:0;"),
                time(9, 1),
                setup(7, 1, 1, b"C:d;"),
                time(9, 2),
                frame(7, 2, 0x55, b"ordinary", false, false),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = owner(c, &mut b);
        for _ in 0..4 {
            packet(&mut s, &mut p, &mut b);
        }
        assert_eq!(p.owner_count(), 2);
        replay(&p, 0, b"A:b;", &mut b);
        replay(&p, 1, b"Z:0;", &mut b);
        // Explicit relief only increases the caller's limit, not the source charge.
        b.try_set_limit(16 << 20).unwrap();
        packet(&mut s, &mut p, &mut b);
        packet(&mut s, &mut p, &mut b);
        packet(&mut s, &mut p, &mut b);
        assert_eq!(p.owner_count(), 3);
        assert!(p.active_coordinate(0).is_none());
        replay(&p, 0, b"A:b;", &mut b);
        replay(&p, 1, b"Z:0;", &mut b);
        replay(&p, 2, b"C:d;", &mut b);
        assert!(
            p.assessment(0, None)
                .unwrap()
                .to_string()
                .contains("pending reviewed registry")
        );
    });
}
#[test]
fn paged_replay_work_is_selected_source_only_and_pins_radix_boundaries() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut sample = None;
        for history in [4usize, 4096] {
            let bytes = std::iter::once(setup(7, 0, 0, b"A:b;"))
                .chain((0..history).map(|i| setup(8, i as u8, 0, b"C:d;")))
                .flatten()
                .collect();
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(128 << 20);
            let mut p = owner(c, &mut b);
            for _ in 0..=history {
                packet(&mut s, &mut p, &mut b);
            }
            terminal(&mut s, &mut p, &mut b);
            let r = p.revision(0).unwrap().unwrap();
            let mut workspace = Workspace::admit::<Revision<'_, '_>>(&mut b).unwrap();
            let raw = crate::work_counter::raw_count();
            let pages = crate::work_counter::page_count();
            let mut work = Work::default();
            let mut sink = Sink::new(1);
            r.replay_to(&mut sink, &mut workspace, &mut work).unwrap();
            let measured = (
                crate::work_counter::raw_count() - raw,
                crate::work_counter::page_count() - pages,
                work.calls,
            );
            assert_eq!(measured, (5, 2, 4));
            if let Some(old) = sample {
                assert_eq!(old, measured)
            } else {
                sample = Some(measured)
            }
        }
        for n in [16usize, 17, 256, 257, 4096, 4097] {
            let bytes = (0..n)
                .flat_map(|i| setup(7, i as u8, 0, if i % 2 == 0 { b"A:b;" } else { b"" }))
                .collect();
            let expected = b"A:b;".repeat(n.div_ceil(2));
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(128 << 20);
            let mut p = owner(c, &mut b);
            for _ in 0..n {
                packet(&mut s, &mut p, &mut b);
            }
            terminal(&mut s, &mut p, &mut b);
            replay(&p, 0, &expected, &mut b);
        }
    });
}

#[test]
fn paged_replay_errors_and_unwind_preserve_the_revision_and_all_assessments() {
    struct Fail {
        out: Vec<u8>,
        at: usize,
        kind: ErrorKind,
        panic: bool,
        calls: usize,
    }
    impl Write for Fail {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.calls += 1;
            assert!(self.calls <= 64);
            assert!(!bytes.is_empty());
            if self.out.len() == self.at {
                assert!(!self.panic, "synthetic paged sink panic");
                return Err(self.kind.into());
            }
            let n = bytes.len().min(2).min(self.at - self.out.len());
            self.out.extend_from_slice(&bytes[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            panic!("never flush");
        }
    }
    in_context(ExactSetupLayout::V24R1, |c| {
        // Unknown encoding + malformed cut remain replayable, not Complete.
        // Literal oracle exists before any packet or assessment is built.
        let expected = b"\xff\xfeA:\0;G\\SHA:0;cut";
        let wire = [
            setup(7, 0, 0, &expected[..5]),
            setup(7, 1, 0, b""),
            setup(7, 2, 0, &expected[5..]),
        ]
        .concat();
        let mut s = Stream::new(wire, true);
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = owner(c, &mut b);
        for _ in 0..3 {
            packet(&mut s, &mut p, &mut b);
        }
        terminal(&mut s, &mut p, &mut b);
        drop(s);
        let r = p.revision(0).unwrap().unwrap();
        let charge = Workspace::charge::<Revision<'_, '_>>();
        let mut workspace = Workspace::admit::<Revision<'_, '_>>(&mut b).unwrap();
        b.try_set_limit(b.charged()).unwrap();
        let before = snapshot(&p, &b);
        let assessment = p.assessment(0, None).unwrap().to_string();
        for at in 0..=expected.len() {
            for kind in [
                ErrorKind::Interrupted,
                ErrorKind::WouldBlock,
                ErrorKind::BrokenPipe,
            ] {
                let mut sink = Fail {
                    out: Vec::new(),
                    at,
                    kind,
                    panic: false,
                    calls: 0,
                };
                let result = r.replay_to(&mut sink, &mut workspace, &mut Work::default());
                if at == expected.len() {
                    result.unwrap();
                } else {
                    assert_eq!(result.unwrap_err().kind(), kind);
                }
                assert_eq!(sink.out, &expected[..at]);
                assert_eq!(snapshot(&p, &b), before);
                assert_eq!(p.assessment(0, None).unwrap().to_string(), assessment);
                let mut retry = Sink::new(1);
                r.replay_to(&mut retry, &mut workspace, &mut Work::default())
                    .unwrap();
                assert_eq!(retry.out, expected);
            }
        }
        let mut sink = Fail {
            out: Vec::new(),
            at: 3,
            kind: ErrorKind::Other,
            panic: true,
            calls: 0,
        };
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                r.replay_to(&mut sink, &mut workspace, &mut Work::default())
            }))
            .is_err()
        );
        assert_eq!(sink.out, &expected[..3]);
        assert_eq!(snapshot(&p, &b), before);
        assert_eq!(b.charged(), inventory(&p) + charge);
        let mut retry = Sink::new(usize::MAX);
        r.replay_to(&mut retry, &mut workspace, &mut Work::default())
            .unwrap();
        assert_eq!(retry.out, expected);
    });
}

#[test]
fn paged_replay_reuses_only_controls_between_equal_empty_and_foreign_revisions() {
    in_context(ExactSetupLayout::V24R1, |c| {
        for text in [&b""[..], &b"A:b;"[..]] {
            let wire = [setup(7, 0, 0, text), setup(8, 0, 0, text)].concat();
            let mut s = Stream::new(wire.clone(), true);
            let mut other_s = Stream::new(wire, true);
            let mut b = ManagedBudget::new(16 << 20);
            let mut other_b = ManagedBudget::new(16 << 20);
            let mut p = owner(c, &mut b);
            let mut other = owner(c, &mut other_b);
            for _ in 0..2 {
                packet(&mut s, &mut p, &mut b);
                packet(&mut other_s, &mut other, &mut other_b);
            }
            terminal(&mut s, &mut p, &mut b);
            terminal(&mut other_s, &mut other, &mut other_b);
            drop((s, other_s));
            let first = p.revision(0).unwrap().unwrap();
            let second = p.revision(1).unwrap().unwrap();
            let foreign = other.revision(0).unwrap().unwrap();
            assert!(!first.same_revision(&second));
            assert!(!first.same_revision(&foreign));
            let mut workspace = Workspace::admit::<Revision<'_, '_>>(&mut b).unwrap();
            let before = snapshot(&p, &b);
            let other_before = snapshot(&other, &other_b);
            for r in [first, foreign, second, p.revision(0).unwrap().unwrap()] {
                let mut sink = Sink::new(1);
                r.replay_to(&mut sink, &mut workspace, &mut Work::default())
                    .unwrap();
                assert_eq!(sink.out, text);
                assert_eq!(sink.empty, 0);
                assert_eq!(sink.flush, 0);
            }
            assert_eq!(snapshot(&p, &b), before);
            assert_eq!(snapshot(&other, &other_b), other_before);
        }
    });
}

// INT-034/048: the same-channel gap AFTER a substantive semicolon establishes
// structural ambiguity. That qualification never withholds already-retained bytes.
#[test]
fn paged_replay_structurally_ambiguous_owner_keeps_exact_bytes_and_assessment() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let original = b"A:b;";
        let mut s = Stream::new(
            [
                setup(7, 0, 0, original),
                setup(7, 2, 0, b"C:d;"),
                time(9, 0),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = owner(c, &mut b);
        for _ in 0..3 {
            packet(&mut s, &mut p, &mut b);
        }
        let before = p.assessment(0, None).unwrap().to_string();
        assert!(p.assessment(0, None).unwrap().snapshot().structural_split);
        assert_eq!(
            p.assessment(0, None).unwrap().snapshot().aggregate(),
            crate::setup_sequence::mapped::phase::paged::assessment::Aggregate::Ambiguous
        );
        assert!(before.contains("Ambiguous — structural split"));
        drop(s);
        // The helper checks exact bytes, full snapshot, ledger and all short
        // accepts. A refusal fails at unwrap BEFORE any work-counter assertion.
        replay(&p, 0, original, &mut b);
        assert_eq!(p.assessment(0, None).unwrap().to_string(), before);
        assert_eq!(b.charged(), inventory(&p));
    });
}
