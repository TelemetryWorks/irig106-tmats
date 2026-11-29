//! Local decimal pipeline, not scalar multiplicity/default/basis/record resolution.
use irig106_tmats::{
    DecimalLocalError, DecimalLocalInvalid as I, DecimalLocalRead as R, DecimalLocalRule,
    DecimalMembershipError, DecimalNoTokenReasonKind as K, DecimalRange, DecimalRangeVerdict as V,
    DecimalRepresentation as Repr, DecimalTokenError, Span, TmatsDocument,
};

/// Interpretations: INT-041, INT-055
#[test]
fn range_pipeline_keeps_syntax_failures_unavailability_and_constraint_failures_distinct() {
    // NSB bounds: 106-24R1 Chapter 9 Table 9-4 p.9-33 (0..13).
    // Caller fixture only: no active definition or field Explicit result.
    let document = TmatsDocument::copy_source(b"X:014;Y:00;Z: 04;W: \t4;").unwrap();
    let rule = DecimalLocalRule::range(DecimalRange::new(0, 13).unwrap());
    let R::Invalid(I::Range {
        token,
        range,
        verdict,
    }) = document
        .read_decimal_local(Span::new(2, 3, 23).unwrap(), rule)
        .unwrap()
    else {
        panic!("expected range failure")
    };
    assert_eq!(verdict, V::Above);
    assert_eq!((range.min(), range.max()), (0, 13));
    assert_eq!(token.raw_bytes(), b"014");
    assert_eq!(token.canonical_digits(), b"14");
    assert_eq!(
        token.raw_bytes().as_ptr(),
        document.source_bytes()[2..].as_ptr()
    );
    assert_eq!(
        token.noncanonical_warning().unwrap().span(),
        Span::new(2, 3, 23).unwrap()
    );
    let R::Accepted(token) = document
        .read_decimal_local(Span::new(8, 2, 23).unwrap(), rule)
        .unwrap()
    else {
        panic!("not locally accepted")
    };
    assert_eq!(token.canonical_digits(), b"0");
    assert_eq!(token.representation(), Repr::DecimalInteger);
    assert_eq!(token.raw_bytes(), b"00");
    assert_eq!(
        token.noncanonical_warning().unwrap().span(),
        Span::new(8, 2, 23).unwrap()
    );
    let R::Unavailable(evidence) = document
        .read_decimal_local(Span::new(13, 3, 23).unwrap(), rule)
        .unwrap()
    else {
        panic!("not unavailable")
    };
    assert_eq!(
        evidence.reason(K::LeadingBlank).unwrap().span(),
        Span::new(13, 1, 23).unwrap()
    );
    let R::Invalid(I::Syntax(evidence)) = document
        .read_decimal_local(Span::new(19, 3, 23).unwrap(), rule)
        .unwrap()
    else {
        panic!("not syntax invalid")
    };
    assert_eq!(
        evidence.reason(K::LeadingBlank).unwrap().span(),
        Span::new(19, 1, 23).unwrap()
    );
    assert_eq!(
        evidence.reason(K::Control).unwrap().span(),
        Span::new(20, 1, 23).unwrap()
    );
    assert_eq!(document.source_bytes(), b"X:014;Y:00;Z: 04;W: \t4;");
    // TK1 Table 9-4 p.9-48 lower bound 1: accepted spelling is still out of range.
    let zero = TmatsDocument::copy_source(b"00").unwrap();
    let R::Invalid(I::Range { token, verdict, .. }) = zero
        .read_decimal_local(
            Span::new(0, 2, 2).unwrap(),
            DecimalLocalRule::range(DecimalRange::new(1, 65535).unwrap()),
        )
        .unwrap()
    else {
        panic!("lower-bound failure lost")
    };
    assert_eq!(verdict, V::Below);
    assert_eq!(token.raw_bytes(), b"00");
    assert!(token.noncanonical_warning().is_some());
}

/// Interpretations: INT-055
#[test]
fn membership_pipeline_uses_the_actual_set_and_retains_warnings() {
    // Numeric SHTF fixture: 106-24R1 Chapter 9 Table 9-4 p.9-51, 0/1/2.
    let document = TmatsDocument::copy_source(b"02;03;01").unwrap();
    let result = {
        let codes = vec![0, 1, 2];
        document
            .read_decimal_local(
                Span::new(0, 2, 8).unwrap(),
                DecimalLocalRule::numeric_codes(&codes).unwrap(),
            )
            .unwrap()
    }; // The result does not borrow the caller's code set.
    let R::Accepted(token) = result else {
        panic!("02 not member")
    };
    assert_eq!(token.canonical_digits(), b"2");
    assert_eq!(token.representation(), Repr::NumericEnumerationCode);
    assert_eq!(
        token.noncanonical_warning().unwrap().span(),
        Span::new(0, 2, 8).unwrap()
    );
    let rule = DecimalLocalRule::numeric_codes(&[0, 1, 2]).unwrap();
    let R::Invalid(I::Membership { token }) = document
        .read_decimal_local(Span::new(3, 2, 8).unwrap(), rule)
        .unwrap()
    else {
        panic!("03 not rejected")
    };
    assert_eq!(token.raw_bytes(), b"03");
    assert_eq!(token.canonical_digits(), b"3");
    assert_eq!(
        token.noncanonical_warning().unwrap().span(),
        Span::new(3, 2, 8).unwrap()
    );
    // Sparse integer-only API fixture: never substitute an enclosing range.
    let R::Invalid(I::Membership { token }) = document
        .read_decimal_local(
            Span::new(6, 2, 8).unwrap(),
            DecimalLocalRule::numeric_codes(&[0, 2]).unwrap(),
        )
        .unwrap()
    else {
        panic!("sparse hole accepted")
    };
    assert_eq!(token.raw_bytes(), b"01");
    assert!(token.noncanonical_warning().is_some());
    assert_eq!(document.source_bytes(), b"02;03;01");
}

/// Interpretations: INT-041, INT-055
#[test]
fn both_rule_branches_use_raw_grammar_and_do_not_repair_or_default() {
    let cases: &[(&[u8], bool)] = &[
        (b"", false),
        (b"  ", true),
        (b" 02", true),
        (b"02 ", false),
        (b"0 2", false),
        (b"\t02", false),
        (b"0\r\n2", false),
        (b"+2", false),
        (b" \xff2", false),
        (b"00000000000", false),
    ];
    for &(raw, unavailable) in cases {
        let document = TmatsDocument::copy_source(raw).unwrap();
        for rule in [
            DecimalLocalRule::range(DecimalRange::new(0, 13).unwrap()),
            DecimalLocalRule::numeric_codes(&[0, 1, 2]).unwrap(),
        ] {
            let result = document
                .read_decimal_local(Span::new(0, raw.len(), raw.len()).unwrap(), rule)
                .unwrap();
            match &result {
                R::Unavailable(evidence) | R::Invalid(I::Syntax(evidence)) => assert_eq!(
                    evidence.raw_span(),
                    Span::new(0, raw.len(), raw.len()).unwrap()
                ),
                _ => {}
            }
            match result {
                R::Unavailable(_) if unavailable => {}
                R::Invalid(I::Syntax(_)) if !unavailable => {}
                other => panic!("wrong local result for {raw:?}: {other:?}"),
            }
            assert_eq!(document.source_bytes(), raw);
        }
    }
}

#[test]
fn request_and_guard_refusals_stay_distinct_and_rule_debug_is_bounded() {
    assert_eq!(
        DecimalLocalRule::numeric_codes(&[]).unwrap_err(),
        DecimalMembershipError::EmptyCodeSet
    );
    let range_rule = DecimalLocalRule::range(DecimalRange::new(1, 65535).unwrap());
    assert_eq!(
        format!("{range_rule:?}"),
        "DecimalLocalRule { range: DecimalRange { min: 1, max: 65535 }, .. }"
    );
    let codes = vec![u64::MAX; 65536];
    let rule = DecimalLocalRule::numeric_codes(&codes).unwrap();
    assert_eq!(
        format!("{rule:?}"),
        "DecimalLocalRule { numeric_code_count: 65536, .. }"
    );
    let marker = TmatsDocument::copy_source(b"\xef\xbb\xbf02").unwrap();
    assert!(matches!(
        marker.read_decimal_local(Span::new(3, 2, 5).unwrap(), rule),
        Err(DecimalLocalError::Token(
            DecimalTokenError::DocumentEncodingMarker(_)
        ))
    ));
    let plain = TmatsDocument::copy_source(b"02").unwrap();
    assert!(matches!(
        plain.read_decimal_local(Span::new(0, 3, 3).unwrap(), rule),
        Err(DecimalLocalError::Token(
            DecimalTokenError::OutOfBounds { .. }
        ))
    ));
}
