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

/// Requirements: L3-WRT-001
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

/// Requirements: L3-WRT-001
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
        assert!(sink.writes > 1);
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

/// Requirements: L3-WRT-001
#[test]
fn replay_retries_transient_interrupted_without_changing_bytes() {
    let original = b"ab;";
    let document = TmatsDocument::copy_source(original).expect("copy fixture");
    let mut sink = TransientInterrupted {
        accepted: Vec::new(),
        calls: 0,
    };
    document
        .write_to(&mut sink)
        .expect("transient interruption");
    assert_eq!(sink.accepted, original);
    assert_eq!(sink.calls, 6);
    assert_eq!(document.source_bytes(), original);
}
