use super::*;
use crate::checksum_domain::Raw;

struct Sink {
    output: Vec<u8>,
    cap: usize,
    fail: Option<usize>,
    kind: ErrorKind,
    calls: usize,
    flushes: usize,
    empty: usize,
    oversized: bool,
    panic: bool,
    irregular: bool,
}
impl Sink {
    fn new(cap: usize) -> Self {
        Self {
            output: Vec::new(),
            cap,
            fail: None,
            kind: ErrorKind::BrokenPipe,
            calls: 0,
            flushes: 0,
            empty: 0,
            oversized: false,
            panic: false,
            irregular: false,
        }
    }
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        assert!(self.calls <= 128, "unbounded sink retry");
        if b.is_empty() {
            self.empty += 1;
            return Ok(0);
        }
        if self.oversized {
            return Ok(b.len() + 1);
        }
        if self.fail == Some(self.output.len()) {
            if self.panic {
                panic!("synthetic sink panic");
            }
            return Err(self.kind.into());
        }
        let n = b
            .len()
            .min(if self.irregular {
                1 + (self.calls * 7 % 5)
            } else {
                self.cap
            })
            .min(self.fail.map_or(usize::MAX, |n| n - self.output.len()));
        self.output.extend_from_slice(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        Err(ErrorKind::Unsupported.into())
    }
}
fn fixture<'a>(chunks: &'a [&'a [u8]]) -> (Raw<'a>, Workspace, ManagedBudget) {
    let source = Raw::new(chunks).unwrap();
    let mut b = ManagedBudget::new(1 << 20);
    let w = Workspace::admit::<Raw<'_>>(&mut b).unwrap();
    (source, w, b)
}
/// Requirements: L3-WRT-004, L3-WRT-006, L3-WRT-007, L3-WRT-010
#[test]
fn replay_literal_bytes_survive_all_short_partitions_and_short_accepts() {
    for raw in [
        &b" \r\nA:0;\0\xfftail"[..],
        &b"G\\SHA:0;"[..],
        &b"A:;A:1;A:1;"[..],
        &b"C:001;\r"[..],
        &b""[..],
    ] {
        let patterns = if raw.is_empty() {
            1
        } else {
            1usize << (raw.len() - 1)
        };
        for mask in 0..patterns {
            let mut chunks = vec![&[][..]];
            let mut start = 0;
            for end in 1..=raw.len() {
                if end == raw.len() || mask & (1 << (end - 1)) != 0 {
                    chunks.push(&raw[start..end]);
                    chunks.push(&[]);
                    start = end;
                }
            }
            let (source, mut workspace, b) = fixture(&chunks);
            let charge = b.charged();
            for cap in [0, 1, 2, 5, usize::MAX] {
                let mut sink = Sink::new(cap);
                sink.irregular = cap == 0;
                let mut work = Work::default();
                emit(&source, &mut sink, &mut workspace, &mut work).unwrap();
                assert_eq!(sink.output, raw);
                assert_eq!(sink.empty, 0);
                assert_eq!(sink.flushes, 0);
                assert_eq!(work.accepted, raw.len());
                assert_eq!(work.bytes, raw.len());
                assert_eq!(work.chunks, chunks.len());
                assert_eq!(work.calls, sink.calls);
                assert!(sink.calls <= raw.len());
                assert_eq!(b.charged(), charge);
            }
        }
    }
}
// Private #290 coverage complements the public ADR-0045 retry policy.
// Public qualification handoff remains the separate L3-WRT-005 gate.
/// Requirements: L3-WRT-007, L3-WRT-008
#[test]
fn replay_errors_keep_exact_prefix_stop_once_and_never_probe_after_completion() {
    let chunks: [&[u8]; 5] = [b"A:", b"", b"b;G\\SHA:0;", b"tail", b""];
    let expected = b"A:b;G\\SHA:0;tail";
    let (source, mut workspace, b) = fixture(&chunks);
    let charge = b.charged();
    for cut in 0..=expected.len() {
        for kind in [
            ErrorKind::Interrupted,
            ErrorKind::WouldBlock,
            ErrorKind::BrokenPipe,
        ] {
            let mut sink = Sink::new(3);
            sink.fail = Some(cut);
            sink.kind = kind;
            let mut work = Work::default();
            let result = emit(&source, &mut sink, &mut workspace, &mut work);
            if cut == expected.len() {
                assert!(result.is_ok());
            } else {
                assert_eq!(result.unwrap_err().kind(), kind);
            }
            assert_eq!(sink.output, &expected[..cut]);
            assert_eq!(work.accepted, cut);
            assert_eq!(sink.empty, 0);
            assert_eq!(sink.flushes, 0);
            // Literal fixture pair lengths, independent of the source cursor.
            let mut left = cut;
            let mut exact_calls = usize::from(cut < expected.len());
            for len in [2usize, 10, 4] {
                let accepted = left.min(len);
                exact_calls += accepted.div_ceil(3);
                left -= accepted;
            }
            assert_eq!(left, 0);
            assert_eq!(sink.calls, exact_calls, "stop once at prefix {cut}");
            // Explicit fresh-sink retry starts at byte zero, not at prior progress.
            let mut retry = Sink::new(usize::MAX);
            emit(&source, &mut retry, &mut workspace, &mut Work::default()).unwrap();
            assert_eq!(retry.output, expected);
            assert_eq!(b.charged(), charge);
        }
    }
    let mut zero = Sink::new(0);
    assert_eq!(
        emit(&source, &mut zero, &mut workspace, &mut Work::default())
            .unwrap_err()
            .kind(),
        ErrorKind::WriteZero
    );
    assert_eq!(zero.calls, 1);
    let mut oversized = Sink::new(1);
    oversized.oversized = true;
    assert_eq!(
        emit(
            &source,
            &mut oversized,
            &mut workspace,
            &mut Work::default()
        )
        .unwrap_err()
        .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(oversized.calls, 1);
    let mut panic = Sink::new(1);
    panic.fail = Some(1);
    panic.panic = true;
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| emit(
            &source,
            &mut panic,
            &mut workspace,
            &mut Work::default()
        )))
        .is_err()
    );
    assert_eq!(panic.output, b"A");
    assert_eq!(b.charged(), charge);
}
#[test]
fn replay_workspace_inventory_refuses_before_factory_and_never_refunds_on_drop() {
    let expected = size_of::<Workspace>()
        + size_of::<Raw<'_>>()
        + size_of::<Flight<'_, Raw<'_>>>()
        + size_of::<Work>()
        + size_of::<io::Result<()>>()
        + size_of::<Admission>()
        + size_of::<crate::budget::BudgetReservation<'_>>();
    assert_eq!(Workspace::charge::<Raw<'_>>(), expected);
    let mut b = ManagedBudget::new(expected - 1);
    let e = Workspace::admit_with::<Raw<'_>>(&mut b, |_| panic!("factory before full reserve"))
        .err()
        .unwrap();
    match e {
        Admission::Budget(e) => {
            assert_eq!(e.requested(), expected);
            assert_eq!(e.charged(), 0);
        }
        _ => panic!(),
    };
    assert_eq!(b.charged(), 0);
    b.try_set_limit(expected).unwrap();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Workspace::admit_with::<
            Raw<'_>,
        >(
            &mut b, |_| panic!(
            "factory unwind"
        )
        )))
        .is_err()
    );
    assert_eq!(b.charged(), 0);
    assert!(matches!(
        Workspace::admit_with::<Raw<'_>>(&mut b, |paid| Workspace { paid: paid - 1 }),
        Err(Admission::Inconsistent)
    ));
    assert_eq!(b.charged(), 0);
    {
        let mut w = Workspace::admit::<Raw<'_>>(&mut b).unwrap();
        assert_eq!(b.charged(), expected);
        b.try_set_limit(expected + 1).unwrap();
        let chunks: [&[u8]; 1] = [b"A:b;"];
        let source = Raw::new(&chunks).unwrap();
        w.paid -= 1;
        let mut sink = Sink::new(1);
        assert_eq!(
            emit(&source, &mut sink, &mut w, &mut Work::default())
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(sink.calls, 0);
    }
    assert_eq!(b.charged(), expected);
    #[cfg(target_pointer_width = "64")]
    assert_eq!(expected, 192);
    #[cfg(target_pointer_width = "32")]
    assert_eq!(expected, 100);
    eprintln!("replay {}-bit controls={expected}", usize::BITS);
}

#[test]
fn replay_all_finite_short_accept_compositions_on_short_partitioned_text() {
    struct Schedule {
        sizes: Vec<usize>,
        at: usize,
        output: Vec<u8>,
    }
    impl Write for Schedule {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            assert!(!b.is_empty());
            let n = b.len().min(self.sizes[self.at % self.sizes.len()]);
            self.at += 1;
            assert!(self.at <= 8, "unbounded short-write schedule");
            self.output.extend_from_slice(&b[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            panic!("no flush")
        }
    }
    let literal = b"A:;\xff";
    for partition in 0usize..8 {
        let mut chunks = vec![&[][..]];
        let mut start = 0;
        for end in 1..=literal.len() {
            if end == literal.len() || partition & (1 << (end - 1)) != 0 {
                chunks.push(&literal[start..end]);
                chunks.push(&[]);
                start = end;
            }
        }
        let (source, mut workspace, _) = fixture(&chunks);
        // All compositions of four acknowledgements; clipping at a pair seam
        // also exercises every possible smaller legal acceptance at that seam.
        for composition in 0usize..8 {
            let mut sizes = Vec::new();
            let mut start = 0;
            for end in 1..=literal.len() {
                if end == literal.len() || composition & (1 << (end - 1)) != 0 {
                    sizes.push(end - start);
                    start = end;
                }
            }
            let mut sink = Schedule {
                sizes,
                at: 0,
                output: Vec::new(),
            };
            emit(&source, &mut sink, &mut workspace, &mut Work::default()).unwrap();
            assert_eq!(sink.output, literal);
            assert!(sink.at <= literal.len());
        }
    }
}

#[test]
fn replay_oversized_progress_after_short_accept_refuses_without_indexing() {
    struct LateOversize {
        calls: usize,
        output: Vec<u8>,
    }
    impl Write for LateOversize {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.calls += 1;
            match self.calls {
                1 => {
                    assert_eq!(bytes, b"ABCD");
                    self.output.push(bytes[0]);
                    Ok(1)
                }
                2 => {
                    assert_eq!(bytes, b"BCD");
                    Ok(4)
                }
                _ => panic!("no call after invalid progress"),
            }
        }
        fn flush(&mut self) -> io::Result<()> {
            panic!("no flush")
        }
    }
    let chunks: [&[u8]; 1] = [b"ABCD"];
    let (source, mut workspace, b) = fixture(&chunks);
    let before = b.charged();
    let mut sink = LateOversize {
        calls: 0,
        output: Vec::new(),
    };
    let mut work = Work::default();
    let result = emit(&source, &mut sink, &mut workspace, &mut work);
    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidData);
    assert_eq!(sink.calls, 2);
    assert_eq!(sink.output, b"A");
    assert_eq!(work.accepted, 1);
    assert_eq!(b.charged(), before);
}
