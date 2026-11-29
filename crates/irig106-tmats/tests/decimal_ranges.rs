//! INT-055 range mechanism only; metadata dispatch and effective fields stay separate.
use irig106_tmats::{
    DecimalRange, DecimalRangeError, DecimalRangeVerdict as V, DecimalRepresentation as Repr,
    RawDecimalRead, Span, TmatsDocument,
};

/// Interpretations: INT-055
#[test]
fn cited_local_ranges_follow_raw_syntax_and_preserve_spelling_warnings() {
    // 106-24R1 Chapter 9 Table 9-4: NSB p.9-33, TK1 p.9-48, R\N p.9-32.
    // These literal fixtures do not activate registry definitions or yield Explicit.
    let cases: &[(&[u8], u64, u64, V, bool)] = &[
        (b"00", 0, 13, V::Within, true),
        (b"0", 0, 13, V::Within, false),
        (b"13", 0, 13, V::Within, false),
        (b"014", 0, 13, V::Above, true),
        (b"00", 1, 65535, V::Below, true),
        (b"1", 1, 65535, V::Within, false),
        (b"65535", 1, 65535, V::Within, false),
        (b"65536", 1, 65535, V::Above, false),
        (b"0", 1, 65536, V::Below, false),
        (b"65536", 1, 65536, V::Within, false),
        (b"65537", 1, 65536, V::Above, false),
    ];
    for &(raw, min, max, expected, warning) in cases {
        let source = [b"X:".as_slice(), raw, b";"].concat();
        let document = TmatsDocument::copy_source(&source).unwrap();
        let span = Span::new(2, raw.len(), source.len()).unwrap();
        let RawDecimalRead::Token(token) = document
            .inspect_raw_decimal(span, Repr::DecimalInteger)
            .unwrap()
        else {
            panic!("not a token")
        };
        let ptr = token.raw_bytes().as_ptr();
        let before = token.noncanonical_warning();
        let range = DecimalRange::new(min, max).unwrap();
        assert_eq!((range.min(), range.max()), (min, max));
        assert_eq!(token.check_range(range), Ok(expected), "{raw:?}");
        assert_eq!(token.check_range(range), Ok(expected));
        assert_eq!(token.raw_bytes().as_ptr(), ptr);
        assert_eq!(token.raw_bytes(), raw);
        assert_eq!(token.noncanonical_warning(), before);
        assert_eq!(before.is_some(), warning);
        if let Some(warning) = before {
            assert_eq!(warning.span(), span);
        }
        assert_eq!(document.source_bytes(), source);
    }
}

/// Interpretations: INT-055
#[test]
fn full_width_bounds_singletons_and_ten_digit_values_never_narrow_to_u32() {
    // Integer-only API oracles, not additional Chapter 9 field definitions.
    let cases: &[(&[u8], u64, u64, V)] = &[
        (b"4294967296", 0, 4294967295, V::Above),
        (b"4294967296", 4294967296, 4294967296, V::Within),
        (b"4294967296", 4294967297, u64::MAX, V::Below),
        (b"9999999999", 9999999999, u64::MAX, V::Within),
        (b"9999999999", 10000000000, u64::MAX, V::Below),
        (b"0", 0, 0, V::Within),
        (b"1", 0, 0, V::Above),
        (b"0", u64::MAX, u64::MAX, V::Below),
        (b"0000000000", 0, u64::MAX, V::Within),
    ];
    for &(raw, min, max, expected) in cases {
        let document = TmatsDocument::copy_source(raw).unwrap();
        let RawDecimalRead::Token(token) = document
            .inspect_raw_decimal(
                Span::new(0, raw.len(), raw.len()).unwrap(),
                Repr::DecimalInteger,
            )
            .unwrap()
        else {
            panic!("not a token")
        };
        assert_eq!(
            token.check_range(DecimalRange::new(min, max).unwrap()),
            Ok(expected),
            "{raw:?}"
        );
    }
}

#[test]
fn reversed_bounds_are_request_errors_never_an_empty_range_or_data_invalidity() {
    for (min, max) in [(1, 0), (14, 13), (u64::MAX, 0), (u64::MAX, u64::MAX - 1)] {
        assert_eq!(
            DecimalRange::new(min, max),
            Err(DecimalRangeError::InvertedBounds { min, max })
        );
    }
    assert!(DecimalRange::new(u64::MAX, u64::MAX).is_ok());
}
