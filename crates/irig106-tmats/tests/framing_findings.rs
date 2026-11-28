//! Located framing findings; these are not field validation or rendered reports.

use irig106_tmats::FramingFindingKind::{
    EmptyCodeName, EmptyRegionRunInformation, MissingColon, MissingTerminator,
};
use irig106_tmats::{FramingFindingKind, Span, TmatsDocument};

fn check(source: &[u8], expected: &[(FramingFindingKind, usize, usize)]) -> TmatsDocument {
    let document = TmatsDocument::copy_source(source).unwrap();
    let actual: Vec<_> = document
        .framing_findings()
        .map(|finding| (finding.kind(), finding.span()))
        .collect();
    let expected: Vec<_> = expected
        .iter()
        .map(|&(kind, start, len)| (kind, Span::new(start, len, source.len()).unwrap()))
        .collect();
    assert_eq!(actual, expected);
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, source);
    assert_eq!(document.source_bytes(), source);
    document
}

/// Requirements: L3-READ-006, L3-READ-007
/// Interpretations: INT-035
#[test]
fn missing_colon_recovers_at_semicolon() {
    let source = b"BROKEN;COMMENT:ok;BROKEN;";
    let document = check(source, &[(MissingColon, 0, 7), (MissingColon, 18, 7)]);
    let regions: Vec<_> = document.framed_regions().collect();
    assert_eq!(regions.len(), 3);
    assert!(regions[0].value_span().is_none());
    assert_eq!(
        document.raw_bytes(regions[1].value_span().unwrap()),
        Some(&b"ok"[..])
    );
}

/// Requirements: L3-READ-006, L3-READ-007
/// Interpretations: INT-035
#[test]
fn unterminated_suffix_is_retained() {
    let document = check(b"COMMENT:ok;BROKEN", &[(MissingTerminator, 11, 6)]);
    let suffix = document.framed_regions().last().unwrap();
    assert!(suffix.value_span().is_none());
    assert!(suffix.semicolon_span().is_none());
    check(b"G\\SHA:2-incomplete", &[(MissingTerminator, 0, 18)]);
    check(b"X:cut\0\x1a ", &[(MissingTerminator, 0, 8)]);
}

/// Requirements: L3-READ-007
/// Interpretations: INT-035, INT-036
#[test]
fn empty_code_name_is_reported() {
    check(b":v;X:;", &[(EmptyCodeName, 0, 0)]);
    check(b" \r\n\t:v;", &[(EmptyCodeName, 0, 4)]);
    check(b"X:;", &[]); // Present empty value, not an empty name or empty run.
}

/// Requirements: L3-READ-009, L3-READ-014
/// Interpretations: INT-035, INT-036
#[test]
fn empty_region_run_has_one_information_finding() {
    for (source, len) in [
        (&b";;;;"[..], 4),
        (&b";;"[..], 2),
        (&b"\r\n;"[..], 3),
        (&b";;\r\n;"[..], 5),
    ] {
        check(source, &[(EmptyRegionRunInformation, 0, len)]);
    }
}

/// Requirements: L3-READ-009
/// Interpretations: INT-035
#[test]
fn nonempty_region_separates_empty_runs() {
    check(
        b";;COMMENT:x;;;",
        &[
            (EmptyRegionRunInformation, 0, 2),
            (EmptyRegionRunInformation, 12, 2),
        ],
    );
    check(
        b";BROKEN;;",
        &[
            (EmptyRegionRunInformation, 0, 1),
            (MissingColon, 1, 7),
            (EmptyRegionRunInformation, 8, 1),
        ],
    );
    check(
        b";;:v;;;",
        &[
            (EmptyRegionRunInformation, 0, 2),
            (EmptyCodeName, 2, 0),
            (EmptyRegionRunInformation, 5, 2),
        ],
    );
}

/// Requirements: L3-READ-010, L3-READ-014
/// Interpretations: INT-035, INT-036
#[test]
fn unterminated_layout_at_eof_is_silent() {
    for source in [
        &b""[..],
        &b"\r\n"[..],
        &b"\0\x1a \x7f"[..],
        &b"X:;\0\x1a "[..],
    ] {
        check(source, &[]);
    }
    check(b";;\r\n\0\x1a ", &[(EmptyRegionRunInformation, 0, 2)]);
}

/// Requirements: L3-READ-006, L3-READ-009, L3-READ-010, L3-READ-014
/// Interpretations: INT-035, INT-036
#[test]
fn layout_membership_is_exact_for_every_byte() {
    // Independent literal membership oracle, not a production predicate.
    let layout = b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\
        \x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x20\x7f";
    for byte in 0..=u8::MAX {
        if layout.contains(&byte) {
            check(&[byte], &[]);
            check(&[byte, b';'], &[(EmptyRegionRunInformation, 0, 2)]);
        } else if byte == b';' {
            check(&[byte], &[(EmptyRegionRunInformation, 0, 1)]);
            check(&[byte, b';'], &[(EmptyRegionRunInformation, 0, 2)]);
        } else {
            check(&[byte], &[(MissingTerminator, 0, 1)]);
            let expected = if byte == b':' {
                (EmptyCodeName, 0, 0)
            } else {
                (MissingColon, 0, 2)
            };
            check(&[byte, b';'], &[expected]);
        }
    }
}

/// Requirements: L3-READ-007
/// Interpretations: INT-035, INT-036
#[test]
fn framing_retains_findings_and_source() {
    let source = b";;BROKEN;:v;X:;cut";
    let document = check(
        source,
        &[
            (EmptyRegionRunInformation, 0, 2),
            (MissingColon, 2, 7),
            (EmptyCodeName, 9, 0),
            (MissingTerminator, 15, 3),
        ],
    );
    let mut reconstructed = Vec::new();
    for region in document.framed_regions() {
        reconstructed.extend_from_slice(document.raw_bytes(region.raw_span()).unwrap());
    }
    assert_eq!(reconstructed, source);
    let mut findings = document.framing_findings();
    for _ in 0..4 {
        assert!(findings.next().is_some());
    }
    assert!(findings.next().is_none());
    assert!(findings.next().is_none());
}

/// Requirements: L3-READ-009, L3-READ-010, L3-READ-014
/// Interpretations: INT-035, INT-036
#[test]
fn empty_runs_generated_have_exact_spans() {
    for repeats in 1..=32 {
        let run = b";\r\n;".repeat(repeats);
        let mut source = run.clone();
        source.extend_from_slice(b"COMMENT:x;");
        source.extend_from_slice(&run);
        source.extend_from_slice(b" \0");
        check(
            &source,
            &[
                (EmptyRegionRunInformation, 0, 4 * repeats),
                (EmptyRegionRunInformation, 4 * repeats + 10, 4 * repeats),
            ],
        );
    }
}
