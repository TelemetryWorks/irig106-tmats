//! EOF diagnostic coordinates, never explicit fields, presence or repaired keys.
use irig106_tmats::{
    DiagnosticLiteralEnd as End, FramingFindingKind as F, ProjectionError, Span, TmatsDocument,
};

/// Interpretations: INT-035, INT-042
#[test]
fn owner_eof_examples_retain_source_and_name_boundary_without_framed_fields() {
    type Case<'a> = (&'a [u8], usize, usize, Option<usize>, End);
    let cases: &[Case<'_>] = &[
        (b"COMMENT:x;T-1\\I", 5, 5, None, End::EofSuffix),
        (b"COMMENT:x;T-1\\I\0\x1a ", 8, 8, None, End::EofSuffix),
        (b"COMMENT:x;T-1\\", 4, 4, None, End::EofSuffix),
        (b"COMMENT:x;T-1\\ID:a", 8, 6, Some(16), End::Complete),
        (b"COMMENT:x;T-1\\I:a", 7, 5, Some(15), End::Complete),
        (b"COMMENT:x;T-1\\ID:a:b", 10, 6, Some(16), End::Complete),
    ];
    for &(source, raw_len, name_len, colon, end) in cases {
        let document = TmatsDocument::copy_source(source).unwrap();
        let item = document.raw_items().nth(1).unwrap();
        let evidence = item.diagnostic_eof_name().unwrap().unwrap();
        assert_eq!(
            evidence.raw_span(),
            Span::new(10, raw_len, source.len()).unwrap()
        );
        assert_eq!(evidence.raw_bytes(), &source[10..]);
        assert_eq!(
            evidence.raw_bytes().as_ptr(),
            document.source_bytes()[10..].as_ptr()
        );
        assert_eq!(
            evidence.name().raw_span(),
            Span::new(10, name_len, source.len()).unwrap()
        );
        assert_eq!(evidence.name().raw_bytes(), &source[10..10 + name_len]);
        assert_eq!(
            evidence.name().raw_bytes().as_ptr(),
            document.source_bytes()[10..].as_ptr()
        );
        assert_eq!(
            evidence.colon_span(),
            colon.map(|start| Span::new(start, 1, source.len()).unwrap())
        );
        assert_eq!(evidence.name_end(), end);
        assert_eq!(item.region().code_name_span(), None);
        assert_eq!(item.region().value_span(), None);
        assert_eq!(item.region().semicolon_span(), None);
        assert!(item.diagnostic_code_name_projection().unwrap().is_none());
        assert!(
            document
                .literal_name_candidates(b"T-1\\ID")
                .unwrap()
                .next()
                .is_none()
        );
        let finding = document
            .framing_findings()
            .find(|finding| finding.kind() == F::MissingTerminator)
            .unwrap();
        assert_eq!(finding.span(), evidence.raw_span());
        let mut replay = Vec::new();
        document.write_to(&mut replay).unwrap();
        assert_eq!(replay, source);
    }
}

/// Interpretations: INT-035, INT-036, INT-037, INT-042
#[test]
fn projected_diagnostic_name_keeps_high_bytes_and_absolute_gaps() {
    let source = b"X:v; \tT-1\\I\xff\rD :a:tail\0\x1a";
    let document = TmatsDocument::copy_source(source).unwrap();
    let evidence = {
        let item = document.raw_items().nth(1).unwrap();
        item.diagnostic_eof_name().unwrap().unwrap()
    };
    assert_eq!(evidence.raw_bytes(), &source[4..]);
    assert_eq!(evidence.name_end(), End::Complete);
    assert_eq!(evidence.name().raw_span(), Span::new(4, 11, 24).unwrap());
    assert_eq!(evidence.colon_span(), Some(Span::new(15, 1, 24).unwrap()));
    assert_eq!(
        evidence.name().located_bytes().collect::<Vec<_>>(),
        [
            (6, b'T'),
            (7, b'-'),
            (8, b'1'),
            (9, b'\\'),
            (10, b'I'),
            (11, 0xff),
            (13, b'D')
        ]
    );
    assert_eq!(
        evidence.name().located_bytes().collect::<Vec<_>>(),
        [
            (6, b'T'),
            (7, b'-'),
            (8, b'1'),
            (9, b'\\'),
            (10, b'I'),
            (11, 0xff),
            (13, b'D')
        ]
    );
    assert_eq!(document.source_bytes(), source);
}

/// Interpretations: INT-035, INT-036
#[test]
fn terminated_and_layout_only_material_do_not_become_suffix_name_evidence() {
    for source in [
        b"T-1\\ID:a;".as_slice(),
        b"BROKEN;",
        b";;",
        b"X:v;\r\n\0\x1a \x7f",
    ] {
        let document = TmatsDocument::copy_source(source).unwrap();
        for item in document.raw_items() {
            assert!(item.diagnostic_eof_name().unwrap().is_none());
        }
    }
    // Every approved layout byte is silent; no locale/Unicode whitespace rule.
    let layout=b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x20\x7f";
    for &byte in layout {
        let document = TmatsDocument::copy_source(&[byte]).unwrap();
        assert!(
            document
                .raw_items()
                .next()
                .unwrap()
                .diagnostic_eof_name()
                .unwrap()
                .is_none()
        );
    }
    for byte in 0x80..=0xff {
        let document = TmatsDocument::copy_source(&[byte]).unwrap();
        let item = document.raw_items().next().unwrap();
        let evidence = item.diagnostic_eof_name().unwrap().unwrap();
        assert_eq!(
            evidence.name().located_bytes().collect::<Vec<_>>(),
            [(0, byte)]
        );
        assert_eq!(evidence.name_end(), End::EofSuffix);
    }
    // Present ':' is substantive but does not create an actual field.
    let document = TmatsDocument::copy_source(b":a").unwrap();
    let item = document.raw_items().next().unwrap();
    let evidence = item.diagnostic_eof_name().unwrap().unwrap();
    assert_eq!(evidence.name().raw_span(), Span::new(0, 0, 2).unwrap());
    assert_eq!(evidence.name_end(), End::Complete);
    assert_eq!(item.raw_code_name(), None);
}

/// Interpretations: INT-037
#[test]
fn marker_guard_precedes_no_evidence_cases_and_debug_is_metadata_only() {
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xfe\xff",
        b"\xff\xfe",
        b"\0\0\xfe\xff",
        b"\xff\xfe\0\0",
    ] {
        for suffix in [b"".as_slice(), b"X:v;", b"ID:a"] {
            let source = [marker, suffix].concat();
            let document = TmatsDocument::copy_source(&source).unwrap();
            for item in document.raw_items() {
                assert!(matches!(
                    item.diagnostic_eof_name(),
                    Err(ProjectionError::UnsupportedLeadingMarker(_))
                ));
            }
        }
    }
    // Marker bytes after layout or a previous item are damage, not a new BOM.
    for source in [b" \xef\xbb\xbfI".as_slice(), b"X:v;\xef\xbb\xbfI"] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let item = document.raw_items().last().unwrap();
        let evidence = item.diagnostic_eof_name().unwrap().unwrap();
        assert_eq!(
            evidence
                .name()
                .located_bytes()
                .map(|(_, byte)| byte)
                .collect::<Vec<_>>(),
            b"\xef\xbb\xbfI"
        );
        assert_eq!(evidence.name_end(), End::EofSuffix);
    }
    let document = TmatsDocument::copy_source(b"COMMENT:x;T-1\\ID:a:b").unwrap();
    let item = document.raw_items().nth(1).unwrap();
    let evidence = item.diagnostic_eof_name().unwrap().unwrap();
    assert_eq!(
        format!("{evidence:?}"),
        "DiagnosticEofName { raw_span: Span { start: 10, len: 10 }, name_span: Span { start: 10, len: 6 }, colon_span: Some(Span { start: 16, len: 1 }), name_end: Complete }"
    );
}
