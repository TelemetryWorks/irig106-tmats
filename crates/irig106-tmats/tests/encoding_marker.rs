//! L3-READ-015 prerequisite only: no assembler, projection or semantic lookup.

use irig106_tmats::{Span, TmatsDocument};

fn check(source: &[u8], expected: Option<usize>) {
    let document = TmatsDocument::copy_source(source).unwrap();
    let result = document.check_leading_encoding_marker();
    match expected {
        Some(len) => {
            let marker = result.expect_err("recognized unsupported prefix");
            assert_eq!(marker.span(), Span::new(0, len, source.len()).unwrap());
            assert_eq!(document.raw_bytes(marker.span()), Some(&source[..len]));
        }
        None => assert_eq!(result, Ok(())), // Not an ASCII/validity verdict.
    }
    let _ = document.framed_regions().count();
    let _ = document.framing_findings().count();
    assert_eq!(document.check_leading_encoding_marker(), result);
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, source);
    assert_eq!(document.source_bytes(), source);
}

// No L3-READ-015 marker until actual semantic access/provenance is covered.
/// Interpretations: INT-037
#[test]
fn leading_marker_guard_keeps_original_spans_and_bytes() {
    for (prefix, len) in [
        (&b"\xef\xbb\xbf"[..], 3),
        (&b"\xfe\xff"[..], 2),
        (&b"\xff\xfe"[..], 2),
        (&b"\x00\x00\xfe\xff"[..], 4),
        (&b"\xff\xfe\x00\x00"[..], 2),
    ] {
        check(prefix, Some(len));
        let mut source = prefix.to_vec();
        source.extend_from_slice(b"COMMENT:v;");
        check(&source, Some(len));
    }
}

/// Interpretations: INT-037
#[test]
fn ff_fe_prefix_never_guesses_the_rest_of_the_encoding() {
    for source in [
        &b"\xff\xfe"[..],
        &b"\xff\xfe\x00"[..],
        &b"\xff\xfe\x00\x00"[..],
        &b"\xff\xfeASCII"[..],
    ] {
        check(source, Some(2));
    }
}

/// Interpretations: INT-037
#[test]
fn incomplete_marker_prefixes_do_not_match() {
    for source in [
        &b""[..],
        &b"\xef"[..],
        &b"\xef\xbb"[..],
        &b"\xfe"[..],
        &b"\xff"[..],
        &b"\x00"[..],
        &b"\x00\x00"[..],
        &b"\x00\x00\xfe"[..],
    ] {
        check(source, None);
    }
}

/// Interpretations: INT-037
#[test]
fn leading_marker_guard_never_skips_padding_or_searches_midstream() {
    for padding in [
        &b"\r\n"[..],
        &b"\x00"[..],
        &b" "[..],
        &b"\t"[..],
        &b"\x7f"[..],
        &b"COMMENT:v;"[..],
    ] {
        for marker in [&b"\xef\xbb\xbf"[..], &b"\xfe\xff"[..], &b"\xff\xfe"[..], &b"\x00\x00\xfe\xff"[..]] {
            let mut source = padding.to_vec();
            source.extend_from_slice(marker);
            check(&source, None);
        }
    }
}

/// Interpretations: INT-037
#[test]
fn unmarked_zero_patterns_do_not_select_an_encoding() {
    check(b"C\0O\0M\0M\0E\0N\0T\0:\0v\0;\0", None);
    check(b"\0C\0O\0M\0M\0E\0N\0T\0:\0v\0;", None);
    check(b"COMMENT:Temp \xb0C;", None); // High-byte validity is separate.
}

/// Interpretations: INT-037
#[test]
fn every_single_bit_difference_in_a_signature_is_not_a_marker() {
    for marker in [&b"\xef\xbb\xbf"[..], &b"\xfe\xff"[..], &b"\xff\xfe"[..], &b"\x00\x00\xfe\xff"[..]] {
        for index in 0..marker.len() {
            for bit in 0..8 {
                let mut source = marker.to_vec();
                source[index] ^= 1 << bit;
                check(&source, None);
            }
        }
    }
}

/// Interpretations: INT-037
#[test]
fn marker_recognition_does_not_validate_or_transcode_following_bytes() {
    for (prefix, len) in [
        (&b"\xef\xbb\xbf"[..], 3),
        (&b"\xfe\xff"[..], 2),
        (&b"\xff\xfe"[..], 2),
        (&b"\x00\x00\xfe\xff"[..], 4),
    ] {
        for byte in 0..=u8::MAX {
            let mut source = prefix.to_vec();
            source.push(byte);
            check(&source, Some(len));
        }
    }
}

/// Interpretations: INT-037
#[test]
fn caller_assembled_text_marker_is_independent_of_the_split_point() {
    let source = b"\x00\x00\xfe\xffCOMMENT:v;";
    for split in 1..4 {
        let mut assembled = source[..split].to_vec();
        assembled.extend_from_slice(&source[split..]);
        assert_eq!(assembled, source);
        check(&assembled, Some(4));
    }
    // This is caller-side text assembly, not packet/CSDW/provenance coverage.
}
