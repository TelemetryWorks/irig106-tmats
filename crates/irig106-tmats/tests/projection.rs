//! Projection primitives; not field validity, numeric parsing or rendered text.

use irig106_tmats::{FramingFindingKind, ProjectionError, Span, TmatsDocument};

const OMITTED: &[u8] = b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\
    \x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";

fn span(source: &[u8], start: usize, len: usize) -> Span {
    Span::new(start, len, source.len()).unwrap()
}

fn unchanged(document: &TmatsDocument, original: &[u8]) {
    assert_eq!(document.source_bytes(), original);
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, original);
}

/// Requirements: L3-READ-011
/// Interpretations: INT-036
#[test]
fn control_projection_preserves_raw_spans() {
    let source = b"CO\r\nMMENT:a\tb;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let name_span = span(source, 0, 9);
    let name = document.code_name_projection(name_span).unwrap();
    assert_eq!(name.raw_span(), name_span);
    assert_eq!(name.raw_bytes(), b"CO\r\nMMENT");
    assert_eq!(name.raw_bytes().as_ptr(), document.source_bytes().as_ptr());
    assert_eq!(
        name.located_bytes().collect::<Vec<_>>(),
        [
            (0, b'C'),
            (1, b'O'),
            (4, b'M'),
            (5, b'M'),
            (6, b'E'),
            (7, b'N'),
            (8, b'T')
        ]
    );
    let value = document.text_value_projection(span(source, 10, 3)).unwrap();
    assert_eq!(value.raw_bytes(), b"a\tb");
    assert_eq!(
        value.located_bytes().collect::<Vec<_>>(),
        [(10, b'a'), (12, b'b')]
    );
    unchanged(&document, source);
    // Raw correspondence is covered, not READ-012's human-display renderer.
    // The independent internal-omission finding READ-017 remains later work.
}

/// Requirements: L3-READ-013
/// Interpretations: INT-036
#[test]
fn code_name_and_value_blanks_differ() {
    let source = b"  COMMENT :  value  ;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let name = document.code_name_projection(span(source, 0, 10)).unwrap();
    let value = document.text_value_projection(span(source, 11, 9)).unwrap();
    assert_eq!(name.raw_span(), span(source, 0, 10));
    assert_eq!(value.raw_span(), span(source, 11, 9));
    assert_eq!(name.raw_bytes(), b"  COMMENT ");
    assert_eq!(
        name.located_bytes()
            .map(|(_, byte)| byte)
            .collect::<Vec<_>>(),
        b"COMMENT"
    );
    assert_eq!(
        value
            .located_bytes()
            .map(|(_, byte)| byte)
            .collect::<Vec<_>>(),
        b"  value  "
    );
    assert!(!irig106_tmats::eq_ascii_case_insensitive(
        b" COMMENT",
        b"COMMENT"
    ));
    unchanged(&document, source);
}

/// Requirements: L3-READ-013
/// Interpretations: INT-036
#[test]
fn embedded_name_space_is_not_repaired() {
    let source = b" \tCOM MENT\r\n ";
    let document = TmatsDocument::copy_source(source).unwrap();
    let name = document
        .code_name_projection(span(source, 0, source.len()))
        .unwrap();
    assert_eq!(
        name.located_bytes()
            .map(|(_, byte)| byte)
            .collect::<Vec<_>>(),
        b"COM MENT"
    );
    assert_eq!(
        name.located_bytes()
            .map(|(offset, _)| offset)
            .collect::<Vec<_>>(),
        [2, 3, 4, 5, 6, 7, 8, 9]
    );
    unchanged(&document, source);
}

/// Requirements: L3-READ-011, L3-READ-013
/// Interpretations: INT-036
#[test]
fn controls_in_values_are_not_spaces() {
    for source in [&b"a\tb"[..], &b"a\r\nb"[..], &b"a\rb"[..], &b"a\x7fb"[..]] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let value = document
            .text_value_projection(span(source, 0, source.len()))
            .unwrap();
        assert_eq!(
            value
                .located_bytes()
                .map(|(_, byte)| byte)
                .collect::<Vec<_>>(),
            b"ab"
        );
        unchanged(&document, source);
    }
}

/// Requirements: L3-READ-011, L3-READ-013
/// Interpretations: INT-036
#[test]
fn projected_empty_value_is_still_present() {
    for source in [&b"COMMENT:\0;"[..], &b"COMMENT:;"[..]] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let region = document.framed_regions().next().unwrap();
        let raw = region.value_span().expect("physically present value");
        let value = document.text_value_projection(raw).unwrap();
        assert_eq!(value.raw_span(), raw);
        assert!(value.located_bytes().next().is_none());
        unchanged(&document, source);
    }
    let source = b" \t:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let name = document.code_name_projection(span(source, 0, 2)).unwrap();
    assert_eq!(name.raw_span(), span(source, 0, 2));
    assert!(name.located_bytes().next().is_none());
    assert!(
        document
            .framing_findings()
            .any(|f| f.kind() == FramingFindingKind::EmptyCodeName)
    );
    // READ-018's per-field NUL finding is not implemented by this primitive.
}

/// Requirements: L3-READ-011, L3-READ-013
/// Interpretations: INT-036, INT-037
#[test]
fn projection_byte_classes_use_literal_omission_membership() {
    for byte in 0..=u8::MAX {
        let source = [b'X', b':', byte, b';'];
        let document = TmatsDocument::copy_source(&source).unwrap();
        let raw = span(&source, 2, 1);
        if byte >= 128 {
            assert_eq!(
                document.text_value_projection(raw).unwrap_err(),
                ProjectionError::NonAsciiByte(raw)
            );
            assert_eq!(
                document.code_name_projection(raw).unwrap_err(),
                ProjectionError::NonAsciiByte(raw)
            );
            assert!(document.code_name_projection(span(&source, 0, 1)).is_ok());
        } else {
            let value = document.text_value_projection(raw).unwrap();
            let expected = if OMITTED.contains(&byte) {
                vec![]
            } else {
                vec![(2, byte)]
            };
            assert_eq!(value.located_bytes().collect::<Vec<_>>(), expected);
            let name = document.code_name_projection(raw).unwrap();
            let expected = if byte == b' ' { vec![] } else { expected };
            assert_eq!(name.located_bytes().collect::<Vec<_>>(), expected);
        }
        unchanged(&document, &source);
    }
}

/// Interpretations: INT-036, INT-037
#[test]
fn projection_guards_apply_to_the_document_and_actual_range() {
    for (prefix, marker_len) in [
        (&b"\xef\xbb\xbf"[..], 3),
        (&b"\xfe\xff"[..], 2),
        (&b"\xff\xfe\0\0"[..], 2),
        (&b"\0\0\xfe\xff"[..], 4),
    ] {
        let mut source = prefix.to_vec();
        source.extend_from_slice(b"X:v;");
        let document = TmatsDocument::copy_source(&source).unwrap();
        for result in [
            document.code_name_projection(span(&source, prefix.len(), 1)),
            document.text_value_projection(span(&source, prefix.len() + 2, 1)),
        ] {
            let ProjectionError::UnsupportedLeadingMarker(marker) = result.unwrap_err() else {
                panic!("expected original document prefix guard");
            };
            assert_eq!(marker.span(), span(&source, 0, marker_len));
        }
        unchanged(&document, &source);
    }
    let document = TmatsDocument::copy_source(b"abc").unwrap();
    for raw in [
        Span::new(0, 4, 32).unwrap(),
        Span::new(usize::MAX, 0, usize::MAX).unwrap(),
    ] {
        assert_eq!(
            document.text_value_projection(raw).unwrap_err(),
            ProjectionError::OutOfBounds
        );
    }
    let end = Span::new(3, 0, 3).unwrap();
    assert!(
        document
            .code_name_projection(end)
            .unwrap()
            .located_bytes()
            .next()
            .is_none()
    );
    let document = TmatsDocument::copy_source(b"\r\n\xef\xbb\xbfX").unwrap();
    let invalid_byte = Span::new(2, 1, 6).unwrap();
    assert_eq!(
        document
            .code_name_projection(Span::new(0, 6, 6).unwrap())
            .unwrap_err(),
        ProjectionError::NonAsciiByte(invalid_byte)
    );
    assert!(
        document
            .code_name_projection(Span::new(5, 1, 6).unwrap())
            .is_ok()
    );
}

/// Requirements: L3-READ-011, L3-READ-013
/// Interpretations: INT-036
#[test]
fn generated_projections_preserve_independent_source_offsets() {
    let alphabet = [b' ', b'\t', 0, b'\r', b'A', b':', 127];
    for len in 0..=4 {
        for mut word in 0..7_usize.pow(len) {
            let mut source = b"X:".to_vec();
            let mut expected = Vec::new();
            for _ in 0..len {
                let byte = alphabet[word % 7];
                word /= 7;
                if !OMITTED.contains(&byte) {
                    expected.push((source.len(), byte));
                }
                source.push(byte);
            }
            source.push(b';');
            let document = TmatsDocument::copy_source(&source).unwrap();
            let raw = span(&source, 2, source.len() - 3);
            let value = document.text_value_projection(raw).unwrap();
            assert_eq!(value.located_bytes().collect::<Vec<_>>(), expected);
            while expected.first().is_some_and(|&(_, byte)| byte == b' ') {
                expected.remove(0);
            }
            while expected.last().is_some_and(|&(_, byte)| byte == b' ') {
                expected.pop();
            }
            let name = document.code_name_projection(raw).unwrap();
            assert_eq!(name.located_bytes().collect::<Vec<_>>(), expected);
            unchanged(&document, &source);
        }
    }
}

/// Interpretations: INT-037
#[test]
fn projection_refuses_high_bytes_without_decoding_text() {
    for (source, start, len, bad) in [
        (&b"X:ab\xffcd;"[..], 2, 5, 4),
        (&b"X:\xc3\xa9;"[..], 2, 2, 2),
        (&b"COMMENT:Temp \xb0C;"[..], 8, 7, 13),
    ] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let raw = span(source, start, len);
        let expected = ProjectionError::NonAsciiByte(span(source, bad, 1));
        assert_eq!(document.text_value_projection(raw).unwrap_err(), expected);
        assert_eq!(document.code_name_projection(raw).unwrap_err(), expected);
        unchanged(&document, source);
    }
}
