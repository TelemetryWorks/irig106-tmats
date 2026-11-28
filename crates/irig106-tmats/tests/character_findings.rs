//! Raw-field information notices, not validity or report rendering.

use irig106_tmats::CharacterFieldKind::{CodeName, Value};
use irig106_tmats::CharacterFindingKind::{InternalNameOmissionInformation, NulFieldInformation};
use irig106_tmats::{CharacterFieldKind, CharacterFindingKind, Span, TmatsDocument};

type Expected<'a> = (
    CharacterFindingKind,
    CharacterFieldKind,
    usize,
    usize,
    &'a [(usize, usize)],
);

fn check(source: &[u8], expected: &[Expected<'_>]) -> TmatsDocument {
    let document = TmatsDocument::copy_source(source).unwrap();
    let actual: Vec<_> = document.character_findings().collect();
    assert_eq!(actual.len(), expected.len());
    for &(kind, field, start, len, sites) in expected {
        let field_span = Span::new(start, len, source.len()).unwrap();
        let matching: Vec<_> = actual
            .iter()
            .filter(|f| f.kind() == kind && f.field_kind() == field && f.field_span() == field_span)
            .collect();
        assert_eq!(matching.len(), 1, "one notice for this kind and field");
        let finding = matching[0];
        let expected_sites: Vec<_> = sites
            .iter()
            .map(|&(start, len)| Span::new(start, len, source.len()).unwrap())
            .collect();
        assert_eq!(finding.locations().collect::<Vec<_>>(), expected_sites);
        let (first, _) = sites[0];
        let (last, last_len) = sites[sites.len() - 1];
        assert_eq!(
            finding.span(),
            Span::new(first, last + last_len - first, source.len()).unwrap()
        );
    }
    drop(actual);
    assert_eq!(document.source_bytes(), source);
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, source);
    document
}

/// Requirements: L3-READ-017
/// Interpretations: INT-036
#[test]
fn internal_name_control_is_located() {
    check(
        b"CO\r\nMMENT:a\tb;",
        &[(InternalNameOmissionInformation, CodeName, 0, 9, &[(2, 2)])],
    );
    check(
        b"C\rO\tMMENT:v;",
        &[(
            InternalNameOmissionInformation,
            CodeName,
            0,
            9,
            &[(1, 1), (3, 1)],
        )],
    );
    check(
        b" C\r \tO :v;",
        &[(
            InternalNameOmissionInformation,
            CodeName,
            0,
            7,
            &[(2, 1), (4, 1)],
        )],
    );
}

/// Requirements: L3-READ-017
/// Interpretations: INT-036
#[test]
fn name_edge_layout_stays_silent() {
    check(b"\tCOMMENT\r\n:v;", &[]);
    check(b" \tCOMMENT\r\n :v;", &[]);
    check(b"\t\r \x7f:v;", &[]);
    check(b"COMMENT:a\tb\r\n\x7f;", &[]);
}

/// Requirements: L3-READ-018
/// Interpretations: INT-036
#[test]
fn nul_fields_have_one_information_finding_each() {
    check(
        b"\0\0COMMENT:v\0x\0;",
        &[
            (NulFieldInformation, CodeName, 0, 9, &[(0, 2)]),
            (NulFieldInformation, Value, 10, 4, &[(11, 1), (13, 1)]),
        ],
    );
    check(
        b"X:\0a\0\0b\0;",
        &[(NulFieldInformation, Value, 2, 6, &[(2, 1), (4, 2), (7, 1)])],
    );
}

/// Requirements: L3-READ-017, L3-READ-018
/// Interpretations: INT-036
#[test]
fn internal_name_nul_rules_both_apply() {
    check(
        b"CO\0MMENT:v;",
        &[
            (InternalNameOmissionInformation, CodeName, 0, 8, &[(2, 1)]),
            (NulFieldInformation, CodeName, 0, 8, &[(2, 1)]),
        ],
    );
    check(
        b"\0COMMENT\0:v\0;",
        &[
            (NulFieldInformation, CodeName, 0, 9, &[(0, 1), (8, 1)]),
            (NulFieldInformation, Value, 10, 2, &[(11, 1)]),
        ],
    );
    let document = check(
        b"\0:\0;",
        &[
            (NulFieldInformation, CodeName, 0, 1, &[(0, 1)]),
            (NulFieldInformation, Value, 2, 1, &[(2, 1)]),
        ],
    );
    let raw = Span::new(2, 1, 4).unwrap();
    assert!(
        document
            .text_value_projection(raw)
            .unwrap()
            .located_bytes()
            .next()
            .is_none()
    );
}

/// Requirements: L3-READ-018
/// Interpretations: INT-035, INT-036
#[test]
fn nul_padding_and_unframed_material_are_not_fields() {
    check(b";\0\r\n;\0\x1a ", &[]);
    check(b"BROKEN\0;COMMENT:ok;cut:\0", &[]);
    check(
        b"X:\0;X:\0;",
        &[
            (NulFieldInformation, Value, 2, 1, &[(2, 1)]),
            (NulFieldInformation, Value, 6, 1, &[(6, 1)]),
        ],
    );
    check(
        b"R-1\\NSB:0\r\n4\0;",
        &[(NulFieldInformation, Value, 8, 5, &[(12, 1)])],
    ); // Numeric parsing remains a separate raw-byte operation.
}

/// Requirements: L3-READ-017, L3-READ-018
/// Interpretations: INT-036, INT-037
#[test]
fn blocked_projection_does_not_erase_independent_raw_notices() {
    let document = check(
        b"\xef\xbb\xbfCO\0MMENT:v\0;",
        &[
            (InternalNameOmissionInformation, CodeName, 0, 11, &[(5, 1)]),
            (NulFieldInformation, CodeName, 0, 11, &[(5, 1)]),
            (NulFieldInformation, Value, 12, 2, &[(13, 1)]),
        ],
    );
    assert!(document.check_leading_encoding_marker().is_err());
    assert!(
        document
            .code_name_projection(Span::new(0, 11, 15).unwrap())
            .is_err()
    );
    check(b"A\xff\rB:v;", &[]); // A high-byte neighbour is not printable ASCII.
    check(
        b"A\rB\xff:v;",
        &[(InternalNameOmissionInformation, CodeName, 0, 4, &[(1, 1)])],
    );
}

/// Requirements: L3-READ-017, L3-READ-018
/// Interpretations: INT-036
#[test]
fn character_notice_classes_use_literal_control_membership() {
    const CONTROLS: &[u8] = b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\
        \x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";
    for byte in 0..=u8::MAX {
        if byte == b':' || byte == b';' {
            continue; // Actual delimiters change field bounds, not character class.
        }
        let source = [b'A', byte, b'B', b':', byte, b';'];
        let mut expected: Vec<Expected<'_>> = Vec::new();
        if CONTROLS.contains(&byte) {
            expected.push((InternalNameOmissionInformation, CodeName, 0, 3, &[(1, 1)]));
        }
        if byte == 0 {
            expected.push((NulFieldInformation, CodeName, 0, 3, &[(1, 1)]));
            expected.push((NulFieldInformation, Value, 4, 1, &[(4, 1)]));
        }
        check(&source, &expected);
    }
}

/// Requirements: L3-READ-017, L3-READ-018
/// Interpretations: INT-036
#[test]
fn generated_control_runs_keep_all_locations_and_field_aggregation() {
    for len in 1..=32 {
        let mut source = b"A".to_vec();
        source.resize(len + 1, 0);
        source.extend_from_slice(b"B:");
        let value_start = len + 3;
        source.resize(value_start + len, 0);
        source.push(b';');
        check(
            &source,
            &[
                (
                    InternalNameOmissionInformation,
                    CodeName,
                    0,
                    len + 2,
                    &[(1, len)],
                ),
                (NulFieldInformation, CodeName, 0, len + 2, &[(1, len)]),
                (
                    NulFieldInformation,
                    Value,
                    value_start,
                    len,
                    &[(value_start, len)],
                ),
            ],
        );
        let document = TmatsDocument::copy_source(&source).unwrap();
        let mut findings = document.character_findings();
        for _ in 0..3 {
            assert!(findings.next().is_some());
        }
        assert!(findings.next().is_none());
        assert!(findings.next().is_none());
    }
}
