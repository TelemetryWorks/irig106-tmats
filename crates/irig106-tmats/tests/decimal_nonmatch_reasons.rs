//! Raw facts for later INT-041 composition, not Invalid/unavailable field states.
use irig106_tmats::{
    DecimalNoTokenReasonKind as Kind, DecimalRepresentation as Repr, DecimalTokenError,
    RawDecimalRead, Span, TmatsDocument,
};

/// Interpretations: INT-055
#[test]
fn typed_reasons_have_literal_source_spans_without_selecting_a_field_state() {
    type ReasonRow = (Kind, usize, usize);
    type Case<'a> = (&'a [u8], &'a [ReasonRow], usize);
    let cases: &[Case<'_>] = &[
        (b"", &[(Kind::Empty, 0, 0)], 0),
        (b"  ", &[(Kind::LeadingBlank, 0, 2)], 0),
        (b"  04", &[(Kind::LeadingBlank, 0, 2)], 2),
        (b"04 ", &[(Kind::NonDigit, 2, 1)], 2),
        (b"0 4", &[(Kind::NonDigit, 1, 1)], 2),
        (b"\0\r4", &[(Kind::Control, 0, 1)], 1),
        (b"+-4", &[(Kind::Sign, 0, 1)], 1),
        (b"-4", &[(Kind::Sign, 0, 1)], 1),
        (b"4+", &[(Kind::Sign, 1, 1)], 1),
        (b"xy4", &[(Kind::NonDigit, 0, 1)], 1),
        (b"\0 4", &[(Kind::Control, 0, 1), (Kind::NonDigit, 1, 1)], 1),
        (b"0000000000\0", &[(Kind::Control, 10, 1)], 10),
        (b"4\xff\xfe", &[(Kind::HighByte, 1, 1)], 1),
        (b"4x", &[(Kind::NonDigit, 1, 1)], 1),
        (b"4\xff", &[(Kind::HighByte, 1, 1)], 1),
        (b"00000000000", &[(Kind::TooLong, 0, 11)], 11),
        // Byte length 11 is NOT proof of eleven digits after a leading blank.
        (b" 0000000000", &[(Kind::LeadingBlank, 0, 1)], 10),
        (
            b" 00000000000",
            &[(Kind::TooLong, 0, 12), (Kind::LeadingBlank, 0, 1)],
            11,
        ),
    ];
    for &(raw, expected, digits) in cases {
        let document = TmatsDocument::copy_source(raw).unwrap();
        let span = Span::new(0, raw.len(), raw.len()).unwrap();
        let RawDecimalRead::NoToken(evidence) = document
            .inspect_raw_decimal(span, Repr::DecimalInteger)
            .unwrap()
        else {
            panic!("unexpected token")
        };
        assert_eq!(evidence.raw_span(), span);
        assert_eq!(evidence.representation(), Repr::DecimalInteger);
        assert_eq!(evidence.ascii_digit_count(), digits);
        let actual = evidence
            .reasons()
            .map(|r| (r.kind(), r.span().start(), r.span().len()))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
        assert!(
            document
                .raw_decimal_token(span, Repr::DecimalInteger)
                .unwrap()
                .is_none()
        );
        assert_eq!(document.source_bytes(), raw);
    }
}

/// Interpretations: INT-055
#[test]
fn mixed_failures_beyond_the_digit_limit_are_retained_at_nonzero_offsets() {
    let source = b"X: \0-00000000000x\xff ;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let span = Span::new(2, 17, source.len()).unwrap();
    let RawDecimalRead::NoToken(evidence) = document
        .inspect_raw_decimal(span, Repr::NumericEnumerationCode)
        .unwrap()
    else {
        panic!("unexpected token")
    };
    let expected = [
        (Kind::TooLong, 2, 17),
        (Kind::LeadingBlank, 2, 1),
        (Kind::Control, 3, 1),
        (Kind::Sign, 4, 1),
        (Kind::NonDigit, 16, 1),
        (Kind::HighByte, 17, 1),
    ];
    assert_eq!(evidence.ascii_digit_count(), 11);
    assert_eq!(evidence.representation(), Repr::NumericEnumerationCode);
    assert_eq!(
        evidence
            .reasons()
            .map(|r| (r.kind(), r.span().start(), r.span().len()))
            .collect::<Vec<_>>(),
        expected
    );
    for (kind, start, len) in expected {
        assert_eq!(
            evidence.reason(kind).unwrap().span(),
            Span::new(start, len, source.len()).unwrap()
        );
    }
    assert!(evidence.reason(Kind::Empty).is_none());
    assert_eq!(
        format!("{evidence:?}"),
        "DecimalNoTokenEvidence { raw_span: Span { start: 2, len: 17 }, representation: NumericEnumerationCode, ascii_digit_count: 11, reason_count: 6, .. }"
    );
    assert_eq!(document.source_bytes(), source);
}

/// Interpretations: INT-055
#[test]
fn successful_tokens_and_guard_errors_keep_the_existing_contract() {
    let document = TmatsDocument::copy_source(b"X:00042;").unwrap();
    let span = Span::new(2, 5, 8).unwrap();
    let RawDecimalRead::Token(token) = document
        .inspect_raw_decimal(span, Repr::DecimalInteger)
        .unwrap()
    else {
        panic!("no token")
    };
    assert_eq!(token.canonical_digits(), b"42");
    assert_eq!(
        token.canonical_digits().as_ptr(),
        document.source_bytes()[5..].as_ptr()
    );
    assert_eq!(token.raw_bytes(), b"00042");
    assert_eq!(token.checked_u64(), Some(42));
    assert_eq!(token.noncanonical_warning().unwrap().span(), span);
    let bad = Span::new(usize::MAX, 0, usize::MAX).unwrap();
    assert_eq!(
        document
            .inspect_raw_decimal(bad, Repr::DecimalInteger)
            .err(),
        Some(DecimalTokenError::OutOfBounds {
            requested: bad,
            source_len: 8
        })
    );
    let marked = TmatsDocument::copy_source(b"\xef\xbb\xbf12").unwrap();
    let error = marked
        .inspect_raw_decimal(Span::new(3, 2, 5).unwrap(), Repr::DecimalInteger)
        .err()
        .unwrap();
    let DecimalTokenError::DocumentEncodingMarker(marker) = error else {
        panic!("marker not guarded")
    };
    assert_eq!(marker.span(), Span::new(0, 3, 5).unwrap());
}

/// Interpretations: INT-055
#[test]
fn every_byte_reason_uses_an_independent_literal_ascii_class_table() {
    // C control, N other ASCII nondigit, S sign, D digit, H high byte.
    let classes = concat!(
        "CCCCCCCCCCCCCCCC", // 00–0F
        "CCCCCCCCCCCCCCCC", // 10–1F
        "NNNNNNNNNNNSNSNN", // 20–2F
        "DDDDDDDDDDNNNNNN", // 30–3F
        "NNNNNNNNNNNNNNNN", // 40–4F
        "NNNNNNNNNNNNNNNN", // 50–5F
        "NNNNNNNNNNNNNNNN", // 60–6F
        "NNNNNNNNNNNNNNNC", // 70–7F
        "HHHHHHHHHHHHHHHH", // 80–8F
        "HHHHHHHHHHHHHHHH", // 90–9F
        "HHHHHHHHHHHHHHHH", // A0–AF
        "HHHHHHHHHHHHHHHH", // B0–BF
        "HHHHHHHHHHHHHHHH", // C0–CF
        "HHHHHHHHHHHHHHHH", // D0–DF
        "HHHHHHHHHHHHHHHH", // E0–EF
        "HHHHHHHHHHHHHHHH", // F0–FF
    )
    .as_bytes();
    assert_eq!(classes.len(), 256);
    // At the leading position ONLY literal SP is a blank. In particular TAB
    // remains a control; it must never acquire INT-041 leading-blank evidence.
    for byte in 0..=u8::MAX {
        let source = [byte, b'1'];
        let document = TmatsDocument::copy_source(&source).unwrap();
        let read = document
            .inspect_raw_decimal(Span::new(0, 2, 2).unwrap(), Repr::DecimalInteger)
            .unwrap();
        let expected = if byte == 0x20 {
            Some(Kind::LeadingBlank)
        } else {
            match classes[usize::from(byte)] {
                b'C' => Some(Kind::Control),
                b'N' => Some(Kind::NonDigit),
                b'S' => Some(Kind::Sign),
                b'H' => Some(Kind::HighByte),
                b'D' => None,
                _ => panic!("bad literal class"),
            }
        };
        match (read, expected) {
            (RawDecimalRead::Token(_), None) => {}
            (RawDecimalRead::NoToken(evidence), Some(kind)) => {
                assert_eq!(evidence.ascii_digit_count(), 1);
                let reasons = evidence.reasons().collect::<Vec<_>>();
                assert_eq!(reasons.len(), 1);
                assert_eq!(reasons[0].kind(), kind, "leading byte {byte}");
                assert_eq!(reasons[0].span(), Span::new(0, 1, 2).unwrap());
                assert_eq!(
                    evidence.reason(Kind::LeadingBlank).is_some(),
                    byte == 0x20,
                    "leading byte {byte}"
                );
            }
            _ => panic!("wrong outcome for leading byte {byte}"),
        }
        assert_eq!(document.source_bytes(), source);
    }
    for byte in 0..=u8::MAX {
        let source = [b'1', byte, b'2'];
        let document = TmatsDocument::copy_source(&source).unwrap();
        let read = document
            .inspect_raw_decimal(Span::new(0, 3, 3).unwrap(), Repr::DecimalInteger)
            .unwrap();
        let expected = match classes[usize::from(byte)] {
            b'C' => Some(Kind::Control),
            b'N' => Some(Kind::NonDigit),
            b'S' => Some(Kind::Sign),
            b'H' => Some(Kind::HighByte),
            b'D' => None,
            _ => panic!("bad literal class"),
        };
        match (read, expected) {
            (RawDecimalRead::Token(_), None) => {}
            (RawDecimalRead::NoToken(evidence), Some(kind)) => {
                assert_eq!(evidence.ascii_digit_count(), 2);
                let reasons = evidence.reasons().collect::<Vec<_>>();
                assert_eq!(reasons.len(), 1);
                assert_eq!(reasons[0].kind(), kind, "byte {byte}");
                assert_eq!(reasons[0].span(), Span::new(1, 1, 3).unwrap());
            }
            _ => panic!("wrong outcome for byte {byte}"),
        }
    }
}
