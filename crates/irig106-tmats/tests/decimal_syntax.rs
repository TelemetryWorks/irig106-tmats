//! Local INT-041/055 composition, not effective field/default/record resolution.
use irig106_tmats::{
    DecimalNoTokenReasonKind as Kind, DecimalRepresentation as Repr, DecimalSyntax,
    DecimalTokenError, Span, TmatsDocument,
};

/// Interpretations: INT-041, INT-055
#[test]
fn only_leading_blank_without_an_independent_failure_is_unavailable() {
    let unavailable: &[&[u8]] = &[b" ", b"  ", b" 04", b"   0000000000"];
    let invalid: &[&[u8]] = &[
        b"",
        b"\t12",
        b"12 ",
        b"1 2",
        b"+12",
        b"-12",
        b"1.2",
        b"1e2",
        b"00000000000",
        b" \t12",
        b" 12 ",
        b" 1 2",
        b" +12",
        b" -12",
        b" 1.2",
        b" 1e2",
        b" \xff12",
        b" 00000000000",
        b"\0 12",
    ];
    for representation in [Repr::DecimalInteger, Repr::NumericEnumerationCode] {
        for (values, expected_invalid) in [(unavailable, false), (invalid, true)] {
            for &value in values {
                let mut source = b"X:".to_vec();
                source.extend_from_slice(value);
                source.push(b';');
                let document = TmatsDocument::copy_source(&source).unwrap();
                let span = Span::new(2, value.len(), source.len()).unwrap();
                let read = document.inspect_raw_decimal(span, representation).unwrap();
                let before = match &read {
                    irig106_tmats::RawDecimalRead::NoToken(evidence) => *evidence,
                    _ => panic!("unexpected token for {value:?}"),
                };
                let after = match read.classify_syntax() {
                    DecimalSyntax::Invalid(evidence) if expected_invalid => evidence,
                    DecimalSyntax::Unavailable(evidence) if !expected_invalid => evidence,
                    other => panic!("wrong syntax for {value:?}: {other:?}"),
                };
                assert_eq!(after, before);
                assert_eq!(after.raw_span(), span);
                assert_eq!(after.representation(), representation);
                assert_eq!(document.source_bytes(), source);
            }
        }
    }
}

/// Interpretations: INT-041, INT-055
#[test]
fn each_control_high_byte_and_sign_beats_leading_blank_and_keeps_locations() {
    // Literal independent byte sets: no implementation classification predicates.
    let controls = b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";
    let offenders = controls
        .iter()
        .map(|&b| (b, Kind::Control))
        .chain((0x80..=0xff).map(|b| (b, Kind::HighByte)))
        .chain([
            (b'+', Kind::Sign),
            (b'-', Kind::Sign),
            (b'x', Kind::NonDigit),
        ]);
    for (byte, kind) in offenders {
        for position in [3, 4, 5] {
            let mut source = *b"X: 123;";
            source[position] = byte;
            let document = TmatsDocument::copy_source(&source).unwrap();
            let syntax = document
                .inspect_raw_decimal(Span::new(2, 4, 7).unwrap(), Repr::DecimalInteger)
                .unwrap()
                .classify_syntax();
            let DecimalSyntax::Invalid(evidence) = syntax else {
                panic!("{byte} at {position}")
            };
            assert_eq!(
                evidence.reason(Kind::LeadingBlank).unwrap().span(),
                Span::new(2, 1, 7).unwrap()
            );
            assert_eq!(
                evidence.reason(kind).unwrap().span(),
                Span::new(position, 1, 7).unwrap()
            );
            assert_eq!(document.source_bytes(), source);
        }
    }
}

/// Interpretations: INT-055
#[test]
fn accepted_digits_keep_the_token_warning_and_original_borrow() {
    for raw in [b"0".as_slice(), b"00", b"00042", b"9999999999"] {
        let document = TmatsDocument::copy_source(raw).unwrap();
        let span = Span::new(0, raw.len(), raw.len()).unwrap();
        let read = document
            .inspect_raw_decimal(span, Repr::NumericEnumerationCode)
            .unwrap();
        let before = match &read {
            irig106_tmats::RawDecimalRead::Token(token) => (
                token.raw_bytes().as_ptr(),
                token.canonical_digits().as_ptr(),
                token.checked_u64(),
                token.noncanonical_warning(),
            ),
            _ => panic!("digits rejected"),
        };
        let DecimalSyntax::Digits(token) = read.classify_syntax() else {
            panic!("not digits")
        };
        assert_eq!(
            (
                token.raw_bytes().as_ptr(),
                token.canonical_digits().as_ptr(),
                token.checked_u64(),
                token.noncanonical_warning()
            ),
            before
        );
        assert_eq!(token.raw_bytes(), raw);
        assert_eq!(document.source_bytes(), raw);
    }
}

/// Interpretations: INT-037
#[test]
fn refusal_guards_still_precede_syntax_classification() {
    let source = b"\xef\xbb\xbf 12";
    let document = TmatsDocument::copy_source(source).unwrap();
    assert!(matches!(
        document.inspect_raw_decimal(Span::new(3, 3, 6).unwrap(), Repr::DecimalInteger),
        Err(DecimalTokenError::DocumentEncodingMarker(_))
    ));
    let plain = TmatsDocument::copy_source(b" 12").unwrap();
    assert!(matches!(
        plain.inspect_raw_decimal(Span::new(0, 4, 4).unwrap(), Repr::DecimalInteger),
        Err(DecimalTokenError::OutOfBounds { .. })
    ));
}
