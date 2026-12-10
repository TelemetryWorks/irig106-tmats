//! Literal source replay oracles; no parsing or conformance is asserted.

use std::fmt;
use std::io::{self, Write};

use irig106_tmats::TmatsDocument;

/// Requirements: L3-WRT-001
#[test]
fn unedited_output_is_original_source() {
    let fixtures: &[&[u8]] = &[
        b"",
        b"x",
        b"x\n",
        b"\r\nA:;A:two:colons;opaque;cut",
        b"\0\xff\xc3(\r\n; ;\x1a ",
    ];
    for &original in fixtures {
        let document = {
            let mut input = original.to_vec();
            let document = TmatsDocument::copy_source(&input).expect("copy fixture");
            input.fill(b'?');
            document
        };
        let mut output = Vec::new();
        document.write_to(&mut output).expect("replay source");
        assert_eq!(output, original);
        assert_eq!(document.source_bytes(), original);
    }
}

#[derive(Debug, Eq, PartialEq)]
struct StopReason;

impl fmt::Display for StopReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("deliberate sink stop")
    }
}

impl std::error::Error for StopReason {}

struct FailsAfter {
    accepted: Vec<u8>,
    remaining: usize,
    failures: usize,
}

impl Write for FailsAfter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        assert_eq!(self.failures, 0, "must not retry a terminal failure");
        if self.remaining == 0 {
            self.failures += 1;
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, StopReason));
        }
        let accepted = bytes.len().min(self.remaining);
        self.accepted.extend_from_slice(&bytes[..accepted]);
        self.remaining -= accepted;
        Ok(accepted)
    }

    fn flush(&mut self) -> io::Result<()> {
        panic!("flushing belongs to the caller")
    }
}

/// Requirements: L3-WRT-001, L3-WRT-008
#[test]
fn default_write_propagates_sink_failure() {
    let original = b"a\0\xff\r\n;cut";
    let document = TmatsDocument::copy_source(original).expect("copy fixture");
    for prefix in 0..original.len() {
        let mut sink = FailsAfter {
            accepted: Vec::new(),
            remaining: prefix,
            failures: 0,
        };
        let error = document
            .write_to(&mut sink)
            .expect_err("terminal sink failure");
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        let cause = error.get_ref().expect("original sink cause");
        assert!(cause.downcast_ref::<StopReason>().is_some());
        assert_eq!(sink.accepted, original[..prefix]);
        assert_eq!(sink.failures, 1);
        assert_eq!(document.source_bytes(), original);
        let mut fresh_sink = Vec::new();
        document
            .write_to(&mut fresh_sink)
            .expect("caller retries to fresh sink");
        assert_eq!(fresh_sink, original);
    }
}

struct ShortWrites {
    accepted: Vec<u8>,
    maximum: usize,
    writes: usize,
}

impl Write for ShortWrites {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        let count = bytes.len().min(self.maximum);
        self.accepted.extend_from_slice(&bytes[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        panic!("flushing belongs to the caller")
    }
}

/// Requirements: L3-WRT-001, L3-WRT-007
#[test]
fn replay_handles_short_acceptance_and_zero_progress() {
    let original = b"a\0\xff\r\n;cut";
    let document = TmatsDocument::copy_source(original).expect("copy fixture");
    for maximum in 1..=3 {
        let mut sink = ShortWrites {
            accepted: Vec::new(),
            maximum,
            writes: 0,
        };
        document
            .write_to(&mut sink)
            .expect("complete partial writes");
        assert_eq!(sink.accepted, original);
        assert_eq!(sink.writes, original.len().div_ceil(maximum));
    }
    let mut stopped = ShortWrites {
        accepted: Vec::new(),
        maximum: 0,
        writes: 0,
    };
    let error = document.write_to(&mut stopped).expect_err("zero progress");
    assert_eq!(error.kind(), io::ErrorKind::WriteZero);
    assert_eq!(stopped.writes, 1);
    assert!(stopped.accepted.is_empty());
    assert_eq!(document.source_bytes(), original);
    let empty = TmatsDocument::copy_source(b"").expect("empty source");
    empty.write_to(&mut stopped).expect("empty replay");
    assert_eq!(stopped.writes, 1);
}

/// Requirements: L3-WRT-001
#[test]
fn replay_retains_every_byte_value_and_the_callers_existing_prefix() {
    for byte in 0..=u8::MAX {
        let original = [byte, !byte];
        let document = TmatsDocument::copy_source(&original).expect("copy fixture");
        let mut output = b"prefix:".to_vec();
        document
            .write_to(&mut output)
            .expect("write into caller sink");
        assert_eq!(&output[..7], b"prefix:");
        assert_eq!(&output[7..], &original);
        assert_eq!(document.source_bytes(), original);
    }
}

struct TransientInterrupted {
    accepted: Vec<u8>,
    calls: usize,
}

impl Write for TransientInterrupted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        assert!(self.calls <= 6, "finite fixture must finish in six calls");
        if self.calls <= 3 {
            return Err(io::ErrorKind::Interrupted.into());
        }
        self.accepted.push(bytes[0]);
        Ok(1)
    }

    fn flush(&mut self) -> io::Result<()> {
        panic!("flushing belongs to the caller")
    }
}

/// Requirements: L3-WRT-001, L3-WRT-007, L3-WRT-008
#[test]
fn replay_leaves_transient_interruption_retry_to_the_caller() {
    let original = b"ab;";
    let document = TmatsDocument::copy_source(original).expect("copy fixture");
    let mut sink = TransientInterrupted {
        accepted: Vec::new(),
        calls: 0,
    };
    for calls in 1..=3 {
        let error = document
            .write_to(&mut sink)
            .expect_err("caller sees interruption");
        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert_eq!(sink.calls, calls, "exactly one call per refused attempt");
        assert!(sink.accepted.is_empty());
        assert_eq!(document.source_bytes(), original);
    }
    document
        .write_to(&mut sink)
        .expect("explicit caller retry with short writes");
    assert_eq!(sink.accepted, original);
    assert_eq!(sink.calls, 6);
    assert_eq!(document.source_bytes(), original);
}

#[derive(Debug)]
struct SinkCause(usize);

impl fmt::Display for SinkCause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "caller sink cause {}", self.0)
    }
}

impl std::error::Error for SinkCause {}

struct AlwaysInterrupted {
    calls: usize,
    first: Option<io::Error>,
}

impl Write for AlwaysInterrupted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        assert!(!bytes.is_empty(), "never poll after completion");
        self.calls += 1;
        assert!(
            self.calls <= 4,
            "automatic Interrupted retry exceeded call bound"
        );
        Err(self
            .first
            .take()
            .unwrap_or_else(|| io::Error::new(io::ErrorKind::Interrupted, SinkCause(self.calls))))
    }

    fn flush(&mut self) -> io::Result<()> {
        panic!("flushing belongs to the caller")
    }
}

/// Requirements: L3-WRT-007, L3-WRT-008
#[test]
fn permanently_interrupted_writer_returns_the_original_error_without_retry() {
    let original = b"A:b;";
    let document = TmatsDocument::copy_source(original).unwrap();
    let first = io::Error::new(io::ErrorKind::Interrupted, SinkCause(71));
    let cause_identity = first.get_ref().unwrap() as *const _;
    let mut sink = AlwaysInterrupted {
        calls: 0,
        first: Some(first),
    };
    let error = document
        .write_to(&mut sink)
        .expect_err("interruption is returned");
    assert_eq!(error.kind(), io::ErrorKind::Interrupted);
    assert!(std::ptr::eq(error.get_ref().unwrap(), cause_identity));
    assert_eq!(
        error
            .get_ref()
            .unwrap()
            .downcast_ref::<SinkCause>()
            .unwrap()
            .0,
        71
    );
    assert_eq!(sink.calls, 1);
    assert_eq!(document.source_bytes(), original);
}

struct PrefixThenError<'a> {
    original: &'a [u8],
    accepted: Vec<u8>,
    written: usize,
    stop_after: usize,
    maximum: usize,
    calls: usize,
    error: Option<io::Error>,
}

impl Write for PrefixThenError<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        assert!(self.calls <= self.original.len() + 1, "bounded sink calls");
        assert!(!bytes.is_empty(), "never poll after completion");
        assert_eq!(
            bytes,
            &self.original[self.written..],
            "exact remaining source"
        );
        if self.written == self.stop_after {
            return Err(self.error.take().expect("must not retry the failure"));
        }
        let count = bytes
            .len()
            .min(self.maximum)
            .min(self.stop_after - self.written);
        self.accepted.extend_from_slice(&bytes[..count]);
        self.written += count;
        Ok(count)
    }

    fn write_all(&mut self, _: &[u8]) -> io::Result<()> {
        panic!("must not delegate to a writer's retry helper")
    }

    fn flush(&mut self) -> io::Result<()> {
        panic!("flushing belongs to the caller")
    }
}

/// Requirements: L3-WRT-007, L3-WRT-008
#[test]
fn errors_after_every_short_written_prefix_keep_cause_source_and_findings() {
    let original = b"A\0Z: \xff;opaque;B:cut";
    let document = TmatsDocument::copy_source(original).unwrap();
    let source_pointer = document.source_bytes().as_ptr();
    let observations = || {
        (
            document.source_bytes().to_vec(),
            document.storage_inventory(),
            document.framed_regions().collect::<Vec<_>>(),
            document.framing_findings().collect::<Vec<_>>(),
            document.non_ascii_findings().collect::<Vec<_>>(),
            document
                .character_findings()
                .map(|f| {
                    (
                        f.kind(),
                        f.field_kind(),
                        f.field_span(),
                        f.locations().collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>(),
        )
    };
    let before = observations();
    assert!(!before.3.is_empty() && !before.4.is_empty() && !before.5.is_empty());
    for kind in [
        io::ErrorKind::Interrupted,
        io::ErrorKind::WouldBlock,
        io::ErrorKind::PermissionDenied,
        io::ErrorKind::BrokenPipe,
    ] {
        for prefix in 0..original.len() {
            for maximum in 1..=3 {
                let fault = io::Error::new(kind, SinkCause(prefix));
                let cause_identity = fault.get_ref().unwrap() as *const _;
                let mut sink = PrefixThenError {
                    original,
                    accepted: b"external:".to_vec(),
                    written: 0,
                    stop_after: prefix,
                    maximum,
                    calls: 0,
                    error: Some(fault),
                };
                let error = document
                    .write_to(&mut sink)
                    .expect_err("original sink failure");
                assert_eq!(error.kind(), kind);
                assert!(std::ptr::eq(error.get_ref().unwrap(), cause_identity));
                assert_eq!(
                    error
                        .get_ref()
                        .unwrap()
                        .downcast_ref::<SinkCause>()
                        .unwrap()
                        .0,
                    prefix
                );
                assert_eq!(sink.calls, prefix.div_ceil(maximum) + 1);
                assert_eq!(&sink.accepted[..9], b"external:");
                assert_eq!(&sink.accepted[9..], &original[..prefix]);
                assert_eq!(observations(), before);
                assert_eq!(document.source_bytes().as_ptr(), source_pointer);
                let mut fresh = Vec::new();
                document
                    .write_to(&mut fresh)
                    .expect("caller chooses a fresh sink");
                assert_eq!(fresh, original, "retry starts at zero, not the old offset");
                assert_eq!(
                    &sink.accepted[9..],
                    &original[..prefix],
                    "no external rollback"
                );
                assert_eq!(observations(), before);
            }
        }
    }
}

/// Requirements: L3-WRT-007, L3-WRT-008
#[test]
fn an_error_armed_after_the_last_byte_is_never_polled() {
    for original in [b"".as_slice(), b"A:b;".as_slice()] {
        let document = TmatsDocument::copy_source(original).unwrap();
        for maximum in 1..=3 {
            let mut sink = PrefixThenError {
                original,
                accepted: Vec::new(),
                written: 0,
                stop_after: original.len(),
                maximum,
                calls: 0,
                error: Some(io::Error::new(io::ErrorKind::Interrupted, SinkCause(12))),
            };
            document.write_to(&mut sink).unwrap();
            assert_eq!(sink.accepted, original);
            assert_eq!(sink.calls, original.len().div_ceil(maximum));
            assert!(sink.error.is_some(), "never ask after full acceptance");
        }
    }
}

/// Requirements: L3-WRT-007, L3-WRT-008
#[test]
fn invalid_progress_after_short_writes_is_reported_without_panicking() {
    struct InvalidProgress {
        calls: usize,
        after: usize,
        oversized: bool,
        accepted: Vec<u8>,
    }
    impl Write for InvalidProgress {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.calls += 1;
            assert!(
                self.calls <= self.after + 1,
                "must stop on invalid progress"
            );
            if self.calls > self.after {
                return Ok(if self.oversized { bytes.len() + 1 } else { 0 });
            }
            self.accepted.push(bytes[0]);
            Ok(1)
        }
        fn flush(&mut self) -> io::Result<()> {
            panic!("no flush")
        }
    }
    let original = b"ABCD";
    let document = TmatsDocument::copy_source(original).unwrap();
    for oversized in [false, true] {
        for after in 0..original.len() {
            let mut sink = InvalidProgress {
                calls: 0,
                after,
                oversized,
                accepted: Vec::new(),
            };
            let error = document.write_to(&mut sink).expect_err("invalid progress");
            let expected = if oversized {
                io::ErrorKind::InvalidData
            } else {
                io::ErrorKind::WriteZero
            };
            assert_eq!(error.kind(), expected);
            assert_eq!(sink.calls, after + 1);
            assert_eq!(sink.accepted, original[..after]);
            assert_eq!(document.source_bytes(), original);
        }
    }
}
