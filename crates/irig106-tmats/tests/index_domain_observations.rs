use irig106_tmats::{
    DecimalRepresentation, IndexDomainRelation, IndexDomainRequestError, IndexToken, ManagedBudget,
    RawDecimalToken, SortedIndexWitnesses, Span, TmatsDocument,
};

fn whole(d: &TmatsDocument) -> Span {
    Span::new(0, d.source_bytes().len(), d.source_bytes().len()).unwrap()
}
fn index(d: &TmatsDocument) -> IndexToken<'_> {
    d.index_token(whole(d)).unwrap().unwrap()
}
fn upper(d: &TmatsDocument) -> RawDecimalToken<'_> {
    d.raw_decimal_token(whole(d), DecimalRepresentation::DecimalInteger)
        .unwrap()
        .unwrap()
}

/// Interpretations: INT-038, INT-040, INT-055
#[test]
fn literal_positive_domain_retains_every_zero_within_and_above_witness() {
    use IndexDomainRelation::{Above, Within, Zero};
    let raw: &[&[u8]] = &[
        b"0",
        b"00",
        b"1",
        b"01",
        b"0\r\n1",
        b"2",
        b"03",
        b"3",
        b"18446744073709551616",
    ];
    let docs = raw
        .iter()
        .map(|r| TmatsDocument::copy_source(r).unwrap())
        .collect::<Vec<_>>();
    let ts = docs.iter().map(index).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    let view = SortedIndexWitnesses::new(&refs).unwrap();
    let ud = TmatsDocument::copy_source(b"0002").unwrap();
    let u = upper(&ud);
    let expected = [
        (0..2, Zero),
        (2..5, Within),
        (5..6, Within),
        (6..8, Above),
        (8..9, Above),
    ];
    let mut classified = view.positive_domain_groups(&u).unwrap();
    for (range, relation) in expected {
        let g = classified.next().unwrap();
        assert_eq!(g.relation(), relation);
        assert_eq!(g.witnesses().as_ptr(), refs[range.clone()].as_ptr());
        assert_eq!(g.witnesses().len(), range.len());
        for (retained, original) in g.witnesses().iter().zip(&refs[range]) {
            assert!(std::ptr::eq(*retained, *original));
        }
        assert_eq!(
            format!("{g:?}"),
            format!(
                "IndexDomainGroup {{ relation: {relation:?}, witness_count: {} }}",
                g.witnesses().len()
            )
        );
    }
    assert!(classified.next().is_none());
    assert!(classified.next().is_none());
    assert_eq!(view.positive_domain_groups(&u).unwrap().count(), 5);
    assert_eq!(u.raw_bytes(), b"0002");
    assert!(u.noncanonical_warning().is_some());
}

/// Interpretations: INT-038, INT-040
#[test]
fn zero_bound_and_empty_inventory_never_invent_a_positive_member_or_success() {
    use IndexDomainRelation::{Above, Within, Zero};
    let docs =
        [b"0".as_slice(), b"00", b"1", b"01", b"2"].map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(index).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    let view = SortedIndexWitnesses::new(&refs).unwrap();
    for (bytes, expected) in [
        (b"0".as_slice(), [Zero, Above, Above]),
        (b"01", [Zero, Within, Above]),
    ] {
        let d = TmatsDocument::copy_source(bytes).unwrap();
        let u = upper(&d);
        assert_eq!(
            view.positive_domain_groups(&u)
                .unwrap()
                .map(|g| g.relation())
                .collect::<Vec<_>>(),
            expected
        );
        let empty = [];
        let ev = SortedIndexWitnesses::new(&empty).unwrap();
        let mut cursor = ev.positive_domain_groups(&u).unwrap();
        assert!(cursor.next().is_none());
        assert!(cursor.next().is_none());
    }
}

/// Interpretations: INT-040
#[test]
fn cardinality_domain_and_interior_gaps_remain_independent_observations() {
    use IndexDomainRelation::{Above, Within};
    let docs = [b"1".as_slice(), b"03", b"3"].map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(index).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    for (raw, expected) in [(b"2".as_slice(), [Within, Above]), (b"3", [Within, Within])] {
        let d = TmatsDocument::copy_source(raw).unwrap();
        let u = upper(&d);
        assert_eq!(v.distinct_count(), 2);
        assert_eq!(
            v.positive_domain_groups(&u)
                .unwrap()
                .map(|g| g.relation())
                .collect::<Vec<_>>(),
            expected
        );
        let mut gaps = v.interior_gaps();
        let gap = gaps.next().unwrap();
        assert_eq!(gap.lower_digits().collect::<Vec<_>>(), b"2");
        assert_eq!(gap.upper_digits().collect::<Vec<_>>(), b"2");
        assert!(gaps.next().is_none());
    }
}

/// Interpretations: INT-038, INT-055
#[test]
fn bounded_integer_oracle_covers_every_member_against_every_upper_bound() {
    use IndexDomainRelation::{Above, Within, Zero};
    for n in 0..=64_u32 {
        let nd = TmatsDocument::copy_source(format!("000{n}").as_bytes()).unwrap();
        let u = upper(&nd);
        let docs = (0..=80_u32)
            .map(|i| TmatsDocument::copy_source(format!("00{i}").as_bytes()).unwrap())
            .collect::<Vec<_>>();
        let ts = docs.iter().map(index).collect::<Vec<_>>();
        let refs = ts.iter().flat_map(|t| [t, t]).collect::<Vec<_>>();
        let v = SortedIndexWitnesses::new(&refs).unwrap();
        let groups = v.positive_domain_groups(&u).unwrap().collect::<Vec<_>>();
        assert_eq!(groups.len(), 81);
        for (i, g) in (0..=80_u32).zip(groups) {
            assert_eq!(
                g.relation(),
                if i == 0 {
                    Zero
                } else if i <= n {
                    Within
                } else {
                    Above
                },
                "i={i}, n={n}"
            );
            assert_eq!(g.witnesses().len(), 2);
            assert!(std::ptr::eq(g.witnesses()[0], g.witnesses()[1]));
        }
    }
}

/// Interpretations: INT-038, INT-055
#[test]
fn full_raw_upper_width_never_narrows_or_wraps_an_index() {
    use IndexDomainRelation::{Above, Within};
    let raw: &[&[u8]] = &[
        b"4294967295",
        b"4294967296",
        b"4294967297",
        b"9999999999",
        b"10000000000",
        b"18446744073709551616",
        b"18446744073709551617",
    ];
    let docs = raw
        .iter()
        .map(|r| TmatsDocument::copy_source(r).unwrap())
        .collect::<Vec<_>>();
    let ts = docs.iter().map(index).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    for (n, expected) in [
        (
            b"4294967296".as_slice(),
            [Within, Within, Above, Above, Above, Above, Above],
        ),
        (
            b"9999999999",
            [Within, Within, Within, Within, Above, Above, Above],
        ),
    ] {
        let d = TmatsDocument::copy_source(n).unwrap();
        let u = upper(&d);
        assert_eq!(
            v.positive_domain_groups(&u)
                .unwrap()
                .map(|g| g.relation())
                .collect::<Vec<_>>(),
            expected
        );
    }
    let huge = vec![b'9'; 10_000];
    let doc = TmatsDocument::copy_source(&huge).unwrap();
    let t = index(&doc);
    let rr = [&t];
    let vv = SortedIndexWitnesses::new(&rr).unwrap();
    let nd = TmatsDocument::copy_source(b"9999999999").unwrap();
    let u = upper(&nd);
    let g = vv.positive_domain_groups(&u).unwrap().next().unwrap();
    assert_eq!(g.relation(), Above);
    assert_eq!(
        g.witnesses()[0].raw_bytes().as_ptr(),
        doc.source_bytes().as_ptr()
    );
    assert_eq!(
        format!("{g:?}"),
        "IndexDomainGroup { relation: Above, witness_count: 1 }"
    );
    assert!(format!("{g:#?}").len() < 120);
}

/// Interpretations: INT-038, INT-055
#[test]
fn raw_upper_is_never_repaired_with_the_index_projection() {
    for raw in [
        b"1\r\n0".as_slice(),
        b" 10",
        b"10 ",
        b"+10",
        b"",
        b"00000000000",
        b"1\xff0",
    ] {
        let d = TmatsDocument::copy_source(raw).unwrap();
        assert!(
            d.raw_decimal_token(whole(&d), DecimalRepresentation::DecimalInteger)
                .unwrap()
                .is_none()
        );
    }
    let d = TmatsDocument::copy_source(b"1\r\n0").unwrap();
    assert_eq!(index(&d).canonical_digits().collect::<Vec<_>>(), b"10");
    // An index identity cannot be substituted for the refused raw count token.
}

/// Interpretations: INT-038, INT-055
#[test]
fn results_outlive_the_bound_and_preserve_source_spans_notices_and_accounting() {
    let mut budget = ManagedBudget::new(4096);
    // Occurrence x in R-x\\TK1-n: 106-24R1 Table 9-4 p.9-48.
    let d = TmatsDocument::admit_source(b"R-0\r\n1\\TK1-1:v;", &mut budget).unwrap();
    let span = Span::new(2, 4, d.source_bytes().len()).unwrap();
    let t = d.index_token(span).unwrap().unwrap();
    let refs = [&t, &t];
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    let charged = budget.charged();
    let notice = t.noncanonical_finding();
    let character = d
        .character_findings()
        .map(|f| (f.kind(), f.field_span(), f.locations().collect::<Vec<_>>()))
        .collect::<Vec<_>>();
    let g = {
        let nd = TmatsDocument::copy_source(b"01").unwrap();
        let u = upper(&nd);
        let mut cursor = v.positive_domain_groups(&u).unwrap();
        let g = cursor.next().unwrap();
        assert!(cursor.next().is_none());
        assert!(cursor.next().is_none());
        g
    };
    assert_eq!(g.relation(), IndexDomainRelation::Within);
    assert_eq!(g.witnesses().len(), 2);
    assert_eq!(g.witnesses().as_ptr(), refs.as_ptr());
    assert_eq!(t.raw_span(), span);
    assert_eq!(t.raw_bytes().as_ptr(), d.source_bytes()[2..].as_ptr());
    assert_eq!(t.noncanonical_finding(), notice);
    assert_eq!(
        d.character_findings()
            .map(|f| (f.kind(), f.field_span(), f.locations().collect::<Vec<_>>()))
            .collect::<Vec<_>>(),
        character
    );
    assert_eq!(d.source_bytes(), b"R-0\r\n1\\TK1-1:v;");
    assert_eq!(budget.charged(), charged);
}

#[test]
fn enum_tag_refuses_before_any_inventory_result_without_changing_the_token() {
    use irig106_tmats::{DecimalMembershipVerdict, DecimalRange, DecimalRangeVerdict};
    let mut budget = ManagedBudget::new(4096);
    let docs = [b"0".as_slice(), b"01", b"1", b"03", b"18446744073709551616"]
        .map(|raw| TmatsDocument::admit_source(raw, &mut budget).unwrap());
    let tokens = docs.iter().map(index).collect::<Vec<_>>();
    let refs = tokens.iter().collect::<Vec<_>>();
    for (raw, number) in [
        (b"0".as_slice(), 0_u64),
        (b"02", 2),
        (b"9999999999", 9_999_999_999),
    ] {
        let doc = TmatsDocument::admit_source(raw, &mut budget).unwrap();
        let bound = doc
            .raw_decimal_token(whole(&doc), DecimalRepresentation::NumericEnumerationCode)
            .unwrap()
            .unwrap();
        let raw_pointer = bound.raw_bytes().as_ptr();
        let canonical_pointer = bound.canonical_digits().as_ptr();
        let warning = bound.noncanonical_warning();
        let charge = budget.charged();
        for supplied in [&refs[..0], &refs[..1], &refs[1..3], refs.as_slice()] {
            let view = SortedIndexWitnesses::new(supplied).unwrap();
            let error = view.positive_domain_groups(&bound).err().unwrap();
            assert_eq!(
                error,
                IndexDomainRequestError::RepresentationMismatch {
                    actual: DecimalRepresentation::NumericEnumerationCode,
                }
            );
            assert_eq!(
                format!("{error:?}"),
                "RepresentationMismatch { actual: NumericEnumerationCode }"
            );
            assert_eq!(view.witnesses().as_ptr(), supplied.as_ptr());
            assert_eq!(view.witnesses().len(), supplied.len());
        }
        // A refused request leaves the enum's separate numeric mechanisms intact.
        assert_eq!(bound.checked_u64(), Some(number));
        assert_eq!(
            bound.check_membership(&[number]).unwrap(),
            DecimalMembershipVerdict::Member
        );
        assert_eq!(
            bound
                .check_range(DecimalRange::new(number, number).unwrap())
                .unwrap(),
            DecimalRangeVerdict::Within
        );
        assert_eq!(bound.raw_bytes(), raw);
        assert_eq!(bound.raw_bytes().as_ptr(), raw_pointer);
        assert_eq!(bound.canonical_digits().as_ptr(), canonical_pointer);
        assert_eq!(bound.raw_span(), whole(&doc));
        assert_eq!(
            bound.representation(),
            DecimalRepresentation::NumericEnumerationCode
        );
        assert_eq!(bound.noncanonical_warning(), warning);
        assert_eq!(doc.source_bytes(), raw);
        assert_eq!(budget.charged(), charge);
        let integer = upper(&doc);
        let view = SortedIndexWitnesses::new(&refs).unwrap();
        let classified = view
            .positive_domain_groups(&integer)
            .unwrap()
            .collect::<Vec<_>>();
        assert_eq!(classified.len(), 4);
        assert_eq!(classified[0].relation(), IndexDomainRelation::Zero);
        assert_eq!(classified[3].relation(), IndexDomainRelation::Above);
        assert_eq!(budget.charged(), charge);
    }
}
