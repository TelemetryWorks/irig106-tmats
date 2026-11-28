//! Literal framing oracles, not name/value validity or record eligibility.

use irig106_tmats::{FramedRegion, Span, TmatsDocument};

type Bounds = (usize, usize);

fn check(
    document: &TmatsDocument,
    region: &FramedRegion,
    raw: Bounds,
    name: Option<Bounds>,
    value: Option<Bounds>,
    colon: Option<Bounds>,
    semicolon: Option<Bounds>,
) {
    let span = |(start, len)| Span::new(start, len, document.source_bytes().len()).unwrap();
    assert_eq!(region.raw_span(), span(raw));
    assert_eq!(region.code_name_span(), name.map(span));
    assert_eq!(region.value_span(), value.map(span));
    assert_eq!(region.colon_span(), colon.map(span));
    assert_eq!(region.semicolon_span(), semicolon.map(span));
}

/// Requirements: L3-READ-004, L3-READ-005
/// Interpretations: INT-035
#[test]
fn first_colon_and_semicolon_keep_raw_ranges() {
    let document = TmatsDocument::copy_source(b"COMMENT:a:b;COMMENT:c;").unwrap();
    let regions: Vec<_> = document.framed_regions().collect();
    assert_eq!(regions.len(), 2);
    check(
        &document,
        &regions[0],
        (0, 12),
        Some((0, 7)),
        Some((8, 3)),
        Some((7, 1)),
        Some((11, 1)),
    );
    check(
        &document,
        &regions[1],
        (12, 10),
        Some((12, 7)),
        Some((20, 1)),
        Some((19, 1)),
        Some((21, 1)),
    );
    assert_eq!(
        document.raw_bytes(regions[0].value_span().unwrap()),
        Some(&b"a:b"[..])
    );
}

/// Requirements: L3-READ-004
/// Interpretations: INT-035
#[test]
fn framing_missing_colon_and_unterminated_suffix_keep_raw_only() {
    let document = TmatsDocument::copy_source(b"BROKEN;COMMENT:ok;X:cut").unwrap();
    let regions: Vec<_> = document.framed_regions().collect();
    assert_eq!(regions.len(), 3);
    check(
        &document,
        &regions[0],
        (0, 7),
        None,
        None,
        None,
        Some((6, 1)),
    );
    check(
        &document,
        &regions[1],
        (7, 11),
        Some((7, 7)),
        Some((15, 2)),
        Some((14, 1)),
        Some((17, 1)),
    );
    check(&document, &regions[2], (18, 5), None, None, None, None);
    assert_eq!(
        document.raw_bytes(regions[2].raw_span()),
        Some(&b"X:cut"[..])
    );
}

/// Requirements: L3-READ-004
/// Interpretations: INT-035
#[test]
fn empty_value_is_present() {
    let document = TmatsDocument::copy_source(b"X:;:v;").unwrap();
    let regions: Vec<_> = document.framed_regions().collect();
    assert_eq!(regions.len(), 2);
    check(
        &document,
        &regions[0],
        (0, 3),
        Some((0, 1)),
        Some((2, 0)),
        Some((1, 1)),
        Some((2, 1)),
    );
    check(
        &document,
        &regions[1],
        (3, 3),
        Some((3, 0)),
        Some((4, 1)),
        Some((3, 1)),
        Some((5, 1)),
    );
    assert_eq!(
        document.raw_bytes(regions[0].value_span().unwrap()),
        Some(&b""[..])
    );
}

/// Requirements: L3-READ-005
/// Interpretations: INT-035
#[test]
fn code_like_value_text_does_not_split() {
    let document = TmatsDocument::copy_source(b"COMMENT:a COMMENT:b;").unwrap();
    let regions: Vec<_> = document.framed_regions().collect();
    assert_eq!(regions.len(), 1);
    check(
        &document,
        &regions[0],
        (0, 20),
        Some((0, 7)),
        Some((8, 11)),
        Some((7, 1)),
        Some((19, 1)),
    );
    assert_eq!(
        document.raw_bytes(regions[0].value_span().unwrap()),
        Some(&b"a COMMENT:b"[..])
    );
}

/// Requirements: L3-READ-004, L3-READ-005
/// Interpretations: INT-035
#[test]
fn quoted_semicolon_does_not_escape_framing() {
    let document = TmatsDocument::copy_source(b"COMMENT:\"a;b\";").unwrap();
    let regions: Vec<_> = document.framed_regions().collect();
    assert_eq!(regions.len(), 2);
    check(
        &document,
        &regions[0],
        (0, 11),
        Some((0, 7)),
        Some((8, 2)),
        Some((7, 1)),
        Some((10, 1)),
    );
    check(
        &document,
        &regions[1],
        (11, 3),
        None,
        None,
        None,
        Some((13, 1)),
    );
}

/// Requirements: L3-READ-005
/// Interpretations: INT-035
#[test]
fn line_endings_are_not_terminators() {
    for original in [&b"COMMENT:a\r\nb;"[..], &b"COMMENT:a\rb;"[..]] {
        let document = TmatsDocument::copy_source(original).unwrap();
        let regions: Vec<_> = document.framed_regions().collect();
        assert_eq!(regions.len(), 1);
        assert_eq!(document.raw_bytes(regions[0].raw_span()), Some(original));
        assert_eq!(
            regions[0].value_span(),
            Span::new(8, original.len() - 9, original.len())
        );
        assert_eq!(document.source_bytes(), original);
    }
}

/// Requirements: L3-READ-004, L3-READ-005
/// Interpretations: INT-035
#[test]
fn framing_retains_every_byte_without_character_projection() {
    for byte in 0..=u8::MAX {
        if byte == b';' {
            continue; // The separate quote fixture pins literal terminators.
        }
        let original = [b'X', b':', byte, b';'];
        let document = TmatsDocument::copy_source(&original).unwrap();
        let regions: Vec<_> = document.framed_regions().collect();
        assert_eq!(regions.len(), 1);
        assert_eq!(
            document.raw_bytes(regions[0].value_span().unwrap()),
            Some(&[byte][..])
        );
        assert_eq!(document.source_bytes(), original);
    }
}

/// Requirements: L3-ROB-003
/// Interpretations: INT-035
#[test]
fn framing_cursor_terminates() {
    let alphabet = [b';', b':', b'\r', b'\n', 0, 255, b'A'];
    for len in 0..=4 {
        for mut word in 0..7_usize.pow(len) {
            let mut original = Vec::new();
            for _ in 0..len {
                original.push(alphabet[word % 7]);
                word /= 7;
            }
            let document = TmatsDocument::copy_source(&original).unwrap();
            let mut regions = document.framed_regions();
            let mut offset = 0;
            let mut reconstructed = Vec::new();
            let mut calls = 0;
            loop {
                calls += 1;
                assert!(calls <= original.len() + 1);
                let Some(region) = regions.next() else {
                    break;
                };
                let bytes = document.raw_bytes(region.raw_span()).unwrap();
                assert!(!bytes.is_empty());
                assert_eq!(
                    region.raw_span(),
                    Span::new(offset, bytes.len(), original.len()).unwrap()
                );
                offset += bytes.len();
                reconstructed.extend_from_slice(bytes);
            }
            assert_eq!(offset, original.len());
            assert_eq!(reconstructed, original);
            assert!(regions.next().is_none());
        }
    }
}
