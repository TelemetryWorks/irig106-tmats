//! INT-055 raw grammar only; no field-state, range, enum or registry dispatch.
use irig106_tmats::{DecimalRepresentation, DecimalTokenError, Span, TmatsDocument};

/// Interpretations: INT-055
#[test]
fn raw_digit_limit_and_canonical_values_use_literal_oracles() {
    let cases: &[(&[u8], &[u8], u64, bool)] = &[
        (b"0", b"0", 0, false),
        (b"00", b"0", 0, true),
        (b"0000000000", b"0", 0, true),
        (b"02", b"2", 2, true),
        (b"04", b"4", 4, true),
        (b"00042", b"42", 42, true),
        (b"0000000001", b"1", 1, true),
        (b"4294967295", b"4294967295", 4_294_967_295, false),
        (b"4294967296", b"4294967296", 4_294_967_296, false),
        (b"9999999999", b"9999999999", 9_999_999_999, false),
    ];
    for representation in [
        DecimalRepresentation::DecimalInteger,
        DecimalRepresentation::NumericEnumerationCode,
    ] {
        for &(raw, canonical, value, warning) in cases {
            let document = TmatsDocument::copy_source(raw).unwrap();
            let span = Span::new(0, raw.len(), raw.len()).unwrap();
            let token = document
                .raw_decimal_token(span, representation)
                .unwrap()
                .unwrap();
            assert_eq!(token.raw_span(), span);
            assert_eq!(token.raw_bytes(), raw);
            assert_eq!(token.raw_bytes().as_ptr(), document.source_bytes().as_ptr());
            assert_eq!(token.canonical_digits(), canonical);
            assert_eq!(
                token.canonical_digits().as_ptr(),
                document.source_bytes()[raw.len() - canonical.len()..].as_ptr()
            );
            assert_eq!(token.checked_u64(), Some(value));
            assert_eq!(token.representation(), representation);
            assert_eq!(token.has_leading_zeroes(), warning);
            assert_eq!(
                token.noncanonical_warning().map(|w| w.span()),
                warning.then_some(span)
            );
            assert_eq!(document.source_bytes(), raw);
        }
    }
}

/// Interpretations: INT-055
#[test]
fn rejected_grammar_never_trims_projects_or_labels_a_field_state() {
    let rejected: &[&[u8]] = &[
        b"",
        b"00000000000",
        b"10000000000",
        b" 04",
        b"04 ",
        b"0 4",
        b"+4",
        b"-4",
        b"4.0",
        b"4e0",
        b"4x",
        b"0\r\n4",
        b"0\t4",
        b"0\0",
        b"\x7f4",
        b"4\xff",
        b"\xd9\xa4",
        b"\xef\xbc\x94",
    ];
    for &raw in rejected {
        let document = TmatsDocument::copy_source(raw).unwrap();
        assert!(
            document
                .raw_decimal_token(
                    Span::new(0, raw.len(), raw.len()).unwrap(),
                    DecimalRepresentation::DecimalInteger
                )
                .unwrap()
                .is_none()
        );
        assert_eq!(document.source_bytes(), raw);
    }
    // Approved INT-055 / #96 analysis oracle: INT-036 general text projection
    // remains available but must never repair the numeric raw value.
    let document = TmatsDocument::copy_source(b"R-1\\NSB:0\r\n4;").unwrap();
    let value = document
        .raw_items()
        .next()
        .unwrap()
        .region()
        .value_span()
        .unwrap();
    assert_eq!(
        document
            .text_value_projection(value)
            .unwrap()
            .located_bytes()
            .map(|(_, b)| b)
            .collect::<Vec<_>>(),
        b"04"
    );
    assert!(
        document
            .raw_decimal_token(value, DecimalRepresentation::DecimalInteger)
            .unwrap()
            .is_none()
    );
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, b"R-1\\NSB:0\r\n4;");
}

/// Interpretations: INT-055
#[test]
fn all_256_bytes_are_checked_raw_at_every_value_position() {
    let digits = b"0123456789"; // independent literal allowed-byte oracle
    for byte in 0..=u8::MAX {
        for position in 0..3 {
            let mut raw = *b"123";
            raw[position] = byte;
            let document = TmatsDocument::copy_source(&raw).unwrap();
            let result = document
                .raw_decimal_token(
                    Span::new(0, 3, 3).unwrap(),
                    DecimalRepresentation::DecimalInteger,
                )
                .unwrap();
            assert_eq!(
                result.is_some(),
                digits.contains(&byte),
                "byte {byte}, position {position}"
            );
            assert_eq!(document.source_bytes(), raw);
        }
    }
}

/// Interpretations: INT-055
#[test]
fn warning_locations_survive_later_constraints_and_guards_recheck_the_actual_source() {
    // 106-24R1 Table 9-4, NUMBER OF SOURCE BITS R-x\NSB, p. 9-33:
    // Range 0 to 13. Only the test supplies this reviewed range; no dispatcher
    // or built-in range implementation is activated by this lexical primitive.
    let document = TmatsDocument::copy_source(b"R-1\\NSB:014;").unwrap();
    let value = Span::new(8, 3, 12).unwrap();
    let token = document
        .raw_decimal_token(value, DecimalRepresentation::DecimalInteger)
        .unwrap()
        .unwrap();
    assert_eq!(token.canonical_digits(), b"14");
    assert!(token.checked_u64().unwrap() > 13);
    assert_eq!(token.noncanonical_warning().unwrap().span(), value);
    assert_eq!(
        format!("{token:?}"),
        "RawDecimalToken { raw_span: Span { start: 8, len: 3 }, representation: DecimalInteger, noncanonical: true, .. }"
    );
    for bad in [
        Span::new(13, 0, 13).unwrap(),
        Span::new(11, 2, 13).unwrap(),
        Span::new(usize::MAX, 0, usize::MAX).unwrap(),
    ] {
        assert_eq!(
            document
                .raw_decimal_token(bad, DecimalRepresentation::DecimalInteger)
                .err(),
            Some(DecimalTokenError::OutOfBounds {
                requested: bad,
                source_len: 12
            })
        );
    }
    for (raw, length) in [
        (b"\xef\xbb\xbf123".as_slice(), 3),
        (b"\xff\xfe\0\0", 2),
        (b"\xfe\xff", 2),
        (b"\0\0\xfe\xff", 4),
    ] {
        let document = TmatsDocument::copy_source(raw).unwrap();
        let error = document
            .raw_decimal_token(
                Span::new(raw.len(), 0, raw.len()).unwrap(),
                DecimalRepresentation::DecimalInteger,
            )
            .err()
            .unwrap();
        let DecimalTokenError::DocumentEncodingMarker(marker) = error else {
            panic!("expected marker guard")
        };
        assert_eq!(marker.span(), Span::new(0, length, raw.len()).unwrap());
        assert_eq!(document.source_bytes(), raw);
    }
}

/// Interpretations: INT-055
#[test]
fn leading_blank_nonmatch_keeps_independently_located_raw_damage() {
    let source = b"R-1\\NSB: \0\xff4;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let value = document
        .raw_items()
        .next()
        .unwrap()
        .region()
        .value_span()
        .unwrap();
    let before_character = document
        .character_findings()
        .map(|f| f.locations().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let before_high = document
        .non_ascii_findings()
        .map(|f| f.span())
        .collect::<Vec<_>>();
    assert_eq!(
        before_character,
        [vec![Span::new(9, 1, source.len()).unwrap()]]
    );
    assert_eq!(before_high, [Span::new(10, 1, source.len()).unwrap()]);
    assert!(
        document
            .raw_decimal_token(value, DecimalRepresentation::DecimalInteger)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        document
            .character_findings()
            .map(|f| f.locations().collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        before_character
    );
    assert_eq!(
        document
            .non_ascii_findings()
            .map(|f| f.span())
            .collect::<Vec<_>>(),
        before_high
    );
    assert_eq!(document.source_bytes(), source);
}
