//! Explicit numeric code-set mechanism, not registry or effective-field resolution.
use irig106_tmats::{
    DecimalMembershipError as E, DecimalMembershipVerdict as V, DecimalRepresentation as Repr,
    RawDecimalRead, Span, TmatsDocument,
};

/// Interpretations: INT-055
#[test]
fn canonical_numeric_codes_keep_raw_spelling_and_warnings_on_nonmembership() {
    // 106-24R1 Chapter 9 Table 9-4 SHTF p.9-51: numeric enumeration 0/1/2.
    // Fixture only; this supplies no active definition, applicability or default.
    let cases: &[(&[u8], V, bool)] = &[
        (b"0", V::Member, false),
        (b"00", V::Member, true),
        (b"01", V::Member, true),
        (b"02", V::Member, true),
        (b"2", V::Member, false),
        (b"3", V::NotMember, false),
        (b"03", V::NotMember, true),
        (b"10", V::NotMember, false),
    ];
    for &(raw, expected, warning) in cases {
        let source = [b"X:".as_slice(), raw, b";"].concat();
        let document = TmatsDocument::copy_source(&source).unwrap();
        let span = Span::new(2, raw.len(), source.len()).unwrap();
        let RawDecimalRead::Token(token) = document
            .inspect_raw_decimal(span, Repr::NumericEnumerationCode)
            .unwrap()
        else {
            panic!("not a token")
        };
        let before = (
            token.raw_bytes().as_ptr(),
            token.canonical_digits().as_ptr(),
            token.noncanonical_warning(),
        );
        for codes in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            assert_eq!(token.check_membership(&codes), Ok(expected), "{raw:?}");
        }
        assert_eq!(
            (
                token.raw_bytes().as_ptr(),
                token.canonical_digits().as_ptr(),
                token.noncanonical_warning()
            ),
            before
        );
        assert_eq!(token.raw_bytes(), raw);
        assert_eq!(before.2.is_some(), warning);
        if let Some(warning) = before.2 {
            assert_eq!(warning.span(), span);
        }
        assert_eq!(document.source_bytes(), source);
    }
}

/// Interpretations: INT-055
#[test]
fn sparse_full_width_sets_use_exact_membership_not_an_enclosing_range() {
    // Integer-only mechanism oracles, not additional Chapter 9 code definitions.
    let cases: &[(&[u8], &[u64], V)] = &[
        (b"1", &[0, 2], V::NotMember),
        (b"2", &[0, 2], V::Member),
        (b"2", &[2], V::Member),
        (b"0", &[2], V::NotMember),
        (b"02", &[2, 2, 2], V::Member),
        (b"1", &[2, 2, 2], V::NotMember),
        (b"4294967296", &[0], V::NotMember),
        (b"0", &[4294967296], V::NotMember),
        (b"4294967296", &[4294967296], V::Member),
        (b"9999999999", &[u64::MAX, 9999999999], V::Member),
        (b"9999999999", &[u64::MAX], V::NotMember),
    ];
    for &(raw, codes, expected) in cases {
        let document = TmatsDocument::copy_source(raw).unwrap();
        let RawDecimalRead::Token(token) = document
            .inspect_raw_decimal(
                Span::new(0, raw.len(), raw.len()).unwrap(),
                Repr::NumericEnumerationCode,
            )
            .unwrap()
        else {
            panic!("not a token")
        };
        assert_eq!(token.check_membership(codes), Ok(expected), "{raw:?}");
    }
}

#[test]
fn empty_or_wrong_representation_requests_do_not_make_data_findings() {
    let document = TmatsDocument::copy_source(b"02").unwrap();
    let span = Span::new(0, 2, 2).unwrap();
    let RawDecimalRead::Token(numeric) = document
        .inspect_raw_decimal(span, Repr::NumericEnumerationCode)
        .unwrap()
    else {
        panic!("not a token")
    };
    assert_eq!(numeric.check_membership(&[]), Err(E::EmptyCodeSet));
    assert_eq!(numeric.check_membership(&[2]), Ok(V::Member));
    assert_eq!(numeric.noncanonical_warning().unwrap().span(), span);
    let RawDecimalRead::Token(integer) = document
        .inspect_raw_decimal(span, Repr::DecimalInteger)
        .unwrap()
    else {
        panic!("not a token")
    };
    assert_eq!(
        integer.check_membership(&[2]),
        Err(E::RepresentationMismatch {
            actual: Repr::DecimalInteger
        })
    );
    assert_eq!(integer.raw_bytes(), b"02");
    assert_eq!(integer.noncanonical_warning().unwrap().span(), span);
    assert_eq!(document.source_bytes(), b"02");
}
