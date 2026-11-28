//! INT-037 raw evidence; effective field states and rendering remain separate.

use irig106_tmats::{ProjectionError, Span, TmatsDocument};

fn check(source: &[u8], expected: &[(usize, usize)]) -> TmatsDocument {
    let document = TmatsDocument::copy_source(source).unwrap();
    let actual: Vec<_> = document.non_ascii_findings().map(|f| f.span()).collect();
    let expected: Vec<_> = expected
        .iter()
        .map(|&(at, len)| Span::new(at, len, source.len()).unwrap())
        .collect();
    assert_eq!(actual, expected);
    for span in actual {
        assert!(
            document
                .raw_bytes(span)
                .unwrap()
                .iter()
                .all(|&byte| byte >= 128)
        );
    }
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, source);
    assert_eq!(document.source_bytes(), source);
    document
}

// No READ-016 marker yet: effective-field Invalid is not implemented.
/// Interpretations: INT-037
#[test]
fn non_ascii_runs_keep_every_original_location() {
    let document = check(b"X:\x80a\xb0\xff;", &[(2, 1), (4, 2)]);
    let raw = Span::new(2, 4, 7).unwrap();
    assert_eq!(
        document.text_value_projection(raw).unwrap_err(),
        ProjectionError::NonAsciiByte(Span::new(2, 1, 7).unwrap())
    );
    assert!(
        document
            .code_name_projection(Span::new(0, 1, 7).unwrap())
            .is_ok()
    );
    let document = check(b"\xff;X:v;\xfe", &[(0, 1), (6, 1)]);
    assert!(
        document
            .code_name_projection(Span::new(2, 1, 7).unwrap())
            .is_ok()
    );
}

/// Interpretations: INT-037
#[test]
fn latin1_and_valid_utf8_are_not_semantic_decoding() {
    let document = check(b"COMMENT:Temp \xb0C;", &[(13, 1)]);
    assert_eq!(
        document
            .text_value_projection(Span::new(8, 7, 16).unwrap())
            .unwrap_err(),
        ProjectionError::NonAsciiByte(Span::new(13, 1, 16).unwrap())
    );
    let document = check(b"X:\xc3\xa9;", &[(2, 2)]);
    assert_eq!(
        document
            .text_value_projection(Span::new(2, 2, 5).unwrap())
            .unwrap_err(),
        ProjectionError::NonAsciiByte(Span::new(2, 1, 5).unwrap())
    );
}

/// Interpretations: INT-037
#[test]
fn recognized_leading_marker_is_excluded_but_body_is_not() {
    for (prefix, prefix_len) in [
        (&b"\xef\xbb\xbf"[..], 3),
        (&b"\xfe\xff"[..], 2),
        (&b"\xff\xfe"[..], 2),
        (&b"\0\0\xfe\xff"[..], 4),
        (&b"\xff\xfe\0\0"[..], 4),
    ] {
        let document = check(prefix, &[]);
        assert!(document.check_leading_encoding_marker().is_err());
        let mut source = prefix.to_vec();
        source.extend_from_slice(b"\x80X:\xff;");
        let document = check(&source, &[(prefix_len, 1), (prefix_len + 3, 1)]);
        assert!(document.check_leading_encoding_marker().is_err());
    }
    // The shared FF FE prefix excludes exactly two bytes, not a guessed body.
    check(b"\xff\xfe\xff", &[(2, 1)]);
}

/// Interpretations: INT-037
#[test]
fn partial_and_midstream_markers_are_raw_non_ascii() {
    for (source, at, len) in [
        (&b"\xef"[..], 0, 1),
        (&b"\xef\xbb"[..], 0, 2),
        (&b"\xfe"[..], 0, 1),
        (&b"\xff"[..], 0, 1),
        (&b"\0\0\xfe"[..], 2, 1),
        (&b"\r\n\xef\xbb\xbfCOMMENT:v;"[..], 2, 3),
        (&b"\0\xef\xbb\xbfCOMMENT:v;"[..], 1, 3),
        (&b"COMMENT:v;\xef\xbb\xbf"[..], 10, 3),
    ] {
        let document = check(source, &[(at, len)]);
        assert_eq!(document.check_leading_encoding_marker(), Ok(()));
    }
}

/// Interpretations: INT-037
#[test]
fn non_ascii_evidence_does_not_erase_other_findings_or_guess_encoding() {
    let document = check(b"CO\0MMENT:\xff\0;", &[(9, 1)]);
    assert_eq!(document.character_findings().count(), 3);
    assert_eq!(document.framing_findings().count(), 0);
    check(b"C\0O\0M\0M\0E\0N\0T:v\0;", &[]);
    check(b"BROKEN\xff;\x80", &[(6, 1), (8, 1)]);
}

/// Interpretations: INT-037
#[test]
fn all_byte_values_use_the_exact_seven_bit_boundary() {
    for byte in 0..=u8::MAX {
        let source = [b'X', b':', byte, b';'];
        let expected: &[(usize, usize)] = if byte < 128 { &[] } else { &[(2, 1)] };
        check(&source, expected);
    }
    let source: Vec<_> = (0..=u8::MAX).collect();
    check(&source, &[(128, 128)]);
}

/// Interpretations: INT-037
#[test]
fn generated_runs_match_independent_literal_membership() {
    let alphabet = [0, 127, 128, 176, 195, 169, 255];
    const HIGH: &[u8] = b"\x80\xb0\xc3\xa9\xff";
    for len in 0..=4 {
        for mut word in 0..7_usize.pow(len) {
            let mut source = b"X:".to_vec();
            let mut expected: Vec<(usize, usize)> = Vec::new();
            for _ in 0..len {
                let byte = alphabet[word % 7];
                word /= 7;
                if HIGH.contains(&byte) {
                    let position = source.len();
                    if let Some((_, size)) =
                        expected.last_mut().filter(|(at, n)| *at + *n == position)
                    {
                        *size += 1;
                    } else {
                        expected.push((position, 1));
                    }
                }
                source.push(byte);
            }
            source.push(b';');
            let document = check(&source, &expected);
            let mut findings = document.non_ascii_findings();
            for _ in 0..expected.len() {
                assert!(findings.next().is_some());
            }
            assert!(findings.next().is_none());
            assert!(findings.next().is_none());
        }
    }
}
