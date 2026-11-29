//! INT-038 token prerequisites; full L3-READ-023 pattern integration is deferred.

use std::hash::{Hash, Hasher};

use irig106_tmats::{IndexToken, ProjectionError, Span, TmatsDocument};

fn whole_token(document: &TmatsDocument) -> IndexToken<'_> {
    let len = document.source_bytes().len();
    document
        .index_token(Span::new(0, len, len).unwrap())
        .unwrap()
        .unwrap()
}

#[derive(Default)]
struct HashInput(Vec<u8>);
impl Hasher for HashInput {
    fn finish(&self) -> u64 {
        0 // Inspect input bytes, never assume unequal values have unequal hashes.
    }
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}

/// Interpretations: INT-038
#[test]
fn canonical_string_equality_and_hashing() {
    let cases: &[(&[u8], &[u8])] = &[
        (b"0", b"0"),
        (b"00", b"0"),
        (b"000", b"0"),
        (b"1", b"1"),
        (b"01", b"1"),
        (b"001", b"1"),
        (b"10", b"10"),
        (b"010", b"10"),
        (b"100", b"100"),
        // Distinct from 0/1 despite colliding under a wrapping u64 conversion.
        (b"18446744073709551616", b"18446744073709551616"),
        (b"18446744073709551617", b"18446744073709551617"),
        (
            b"1234567890123456789012345678901234567890",
            b"1234567890123456789012345678901234567890",
        ),
        (
            b"001234567890123456789012345678901234567890",
            b"1234567890123456789012345678901234567890",
        ),
        (b"00000000000", b"0"),
    ];
    for &(left_raw, left_identity) in cases {
        let left_doc = TmatsDocument::copy_source(left_raw).unwrap();
        let left = whole_token(&left_doc);
        assert_eq!(left.raw_bytes(), left_raw);
        assert_eq!(left.canonical_digits().collect::<Vec<_>>(), left_identity);
        assert_eq!(left.has_leading_zeroes(), left_raw != left_identity);
        let mut hash = HashInput::default();
        left.hash(&mut hash);
        let mut expected = left_identity.to_vec();
        expected.push(255); // Prefix-free token boundary; not a wire/hash algorithm choice.
        assert_eq!(hash.0, expected);
        for &(right_raw, right_identity) in cases {
            let right_doc = TmatsDocument::copy_source(right_raw).unwrap();
            let right = whole_token(&right_doc);
            assert_eq!(left == right, left_identity == right_identity);
            let mut right_hash = HashInput::default();
            right.hash(&mut right_hash);
            if left_identity == right_identity {
                assert_eq!(hash.0, right_hash.0);
            } else {
                // Compare recorded Hash INPUT, not a collision-free digest promise.
                assert_ne!(hash.0, right_hash.0);
            }
        }
    }
}

/// Interpretations: INT-036, INT-038
#[test]
fn projected_index_controls_keep_locations() {
    // R-x TK1-n: 106-24R1 Ch9 Table 9-4 TRACK NUMBER/CHANNEL ID, p. 9-48.
    let source = b"R-1\r\n0\\TK1-1:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let span = Span::new(2, 4, source.len()).unwrap();
    let token = document.index_token(span).unwrap().unwrap();
    assert_eq!(token.raw_span(), span);
    assert_eq!(token.raw_bytes(), b"1\r\n0");
    assert_eq!(
        token.raw_bytes().as_ptr(),
        document.source_bytes()[2..].as_ptr()
    );
    assert_eq!(
        token.located_digits().collect::<Vec<_>>(),
        [(2, b'1'), (5, b'0')]
    );
    assert_eq!(token.canonical_digits().collect::<Vec<_>>(), b"10");
    assert!(!token.has_leading_zeroes());
    let canonical_document = TmatsDocument::copy_source(b"10").unwrap();
    assert_eq!(token, whole_token(&canonical_document));
    let mut hash = HashInput::default();
    token.hash(&mut hash);
    assert_eq!(hash.0, b"10\xff");
    let findings: Vec<_> = document.character_findings().collect();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].span(), Span::new(3, 2, source.len()).unwrap());
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, source);
}

/// Interpretations: INT-038
#[test]
fn index_token_grammar_is_not_value_numeric_grammar() {
    for raw in [
        &b""[..],
        b"+1",
        b"-1",
        b"1.0",
        b"1e2",
        b"x",
        b" 1",
        b"1 ",
        b"0 1",
        b"1-2",
        b"1\\2",
        b"\r\n",
        b"\0",
        b"\t ",
    ] {
        let document = TmatsDocument::copy_source(raw).unwrap();
        assert!(
            document
                .index_token(Span::new(0, raw.len(), raw.len()).unwrap())
                .unwrap()
                .is_none()
        );
        assert_eq!(document.source_bytes(), raw);
    }
    for byte in 0..=255 {
        let document = TmatsDocument::copy_source(&[byte]).unwrap();
        let result = document.index_token(Span::new(0, 1, 1).unwrap());
        match byte {
            b'0'..=b'9' => assert_eq!(
                result
                    .unwrap()
                    .unwrap()
                    .canonical_digits()
                    .collect::<Vec<_>>(),
                [byte]
            ),
            128..=255 => assert!(matches!(result, Err(ProjectionError::NonAsciiByte(_)))),
            _ => assert!(result.unwrap().is_none()),
        }
    }
}

/// Interpretations: INT-037, INT-038
#[test]
fn index_tokens_keep_marker_and_actual_source_bounds_guards() {
    for marker in [
        &b"\xef\xbb\xbf"[..],
        b"\xfe\xff",
        b"\xff\xfe",
        b"\0\0\xfe\xff",
    ] {
        let mut raw = marker.to_vec();
        raw.extend_from_slice(b"12");
        let document = TmatsDocument::copy_source(&raw).unwrap();
        let result = document.index_token(Span::new(marker.len(), 2, raw.len()).unwrap());
        assert!(matches!(
            result,
            Err(ProjectionError::UnsupportedLeadingMarker(_))
        ));
    }
    let document = TmatsDocument::copy_source(b"12").unwrap();
    assert!(matches!(
        document.index_token(Span::new(0, 3, 32).unwrap()),
        Err(ProjectionError::OutOfBounds)
    ));
    assert!(matches!(
        document.index_token(Span::new(usize::MAX, 0, usize::MAX).unwrap()),
        Err(ProjectionError::OutOfBounds)
    ));
    assert!(
        document
            .index_token(Span::new(2, 0, 2).unwrap())
            .unwrap()
            .is_none()
    );
}

/// Interpretations: INT-038
#[test]
fn noncanonical_index_is_visible_on_the_original_token_span() {
    // 106-24R1 Ch9 Table 9-4 TRACK NUMBER/CHANNEL ID, p. 9-48.
    let source = b"R-00\\TK1-01:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    for (start, expected) in [(2, &b"0"[..]), (9, &b"1"[..])] {
        let span = Span::new(start, 2, 14).unwrap();
        let token = document.index_token(span).unwrap().unwrap();
        assert_eq!(token.noncanonical_finding().unwrap().span(), span);
        assert_eq!(token.canonical_digits().collect::<Vec<_>>(), expected);
        assert_eq!(token.raw_bytes(), &source[start..start + 2]);
    }
    for raw in [&b"0"[..], b"1", b"10", b"1\r\n0", b"0\r\n"] {
        let document = TmatsDocument::copy_source(raw).unwrap();
        assert!(whole_token(&document).noncanonical_finding().is_none());
    }
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

/// Interpretations: INT-036, INT-038
#[test]
fn index_spelling_notice_keeps_controls_and_character_notices_independent() {
    let source = b"R-0\r\n1\\TK1-1:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let span = Span::new(2, 4, source.len()).unwrap();
    let token = document.index_token(span).unwrap().unwrap();
    assert_eq!(token.noncanonical_finding().unwrap().span(), span);
    assert_eq!(token.raw_bytes(), b"0\r\n1");
    assert_eq!(token.checked_u64(), Some(1));
    let findings: Vec<_> = document.character_findings().collect();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].span(), Span::new(3, 2, source.len()).unwrap());
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

/// Interpretations: INT-038
#[test]
fn checked_index_conversion_never_wraps_clips_or_invalidates_identity() {
    let cases: &[(&[u8], Option<u64>)] = &[
        (b"0", Some(0)),
        (b"00", Some(0)),
        (b"00000000000", Some(0)),
        (b"00042", Some(42)),
        (b"18446744073709551614", Some(18_446_744_073_709_551_614)),
        (b"18446744073709551615", Some(u64::MAX)),
        (b"0018446744073709551615", Some(u64::MAX)),
        (b"18446744073709551616", None),
        (b"18446744073709551617", None),
        (b"99999999999999999999", None),
        (b"1234567890123456789012345678901234567890", None),
        (b"001234567890123456789012345678901234567890", None),
    ];
    for &(raw, expected) in cases {
        let document = TmatsDocument::copy_source(raw).unwrap();
        let token = whole_token(&document);
        let before = token.canonical_digits().collect::<Vec<_>>();
        let notice = token.noncanonical_finding();
        if raw == b"001234567890123456789012345678901234567890" {
            assert_eq!(notice.unwrap().span(), Span::new(0, 42, 42).unwrap());
        }
        assert_eq!(token.checked_u64(), expected);
        assert_eq!(token.canonical_digits().collect::<Vec<_>>(), before);
        assert_eq!(token.noncanonical_finding(), notice);
        assert_eq!(token.raw_bytes(), raw);
    }
}

/// Interpretations: INT-038
#[test]
fn checked_index_conversion_matches_an_independent_small_counter() {
    for expected in 0_u64..1000 {
        // std formatting is independent of the checked decimal accumulation.
        let raw = format!("{expected:04}");
        let document = TmatsDocument::copy_source(raw.as_bytes()).unwrap();
        assert_eq!(whole_token(&document).checked_u64(), Some(expected));
        assert_eq!(document.source_bytes(), raw.as_bytes());
    }
}
