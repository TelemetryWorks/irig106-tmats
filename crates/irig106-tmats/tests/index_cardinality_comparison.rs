use irig106_tmats::{
    DecimalRepresentation, IndexDomainRelation, IndexDomainRequestError, IndexToken, ManagedBudget,
    RawDecimalToken, SortedIndexWitnesses, Span, TmatsDocument,
};
use std::cmp::Ordering;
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
fn literal_canonical_cardinality_keeps_zero_excess_and_every_witness() {
    let raw: &[&[u8]] = &[
        b"0",
        b"00",
        b"01",
        b"1",
        b"0\r\n1",
        b"3",
        b"03",
        b"18446744073709551616",
    ];
    let docs = raw
        .iter()
        .map(|r| TmatsDocument::copy_source(r).unwrap())
        .collect::<Vec<_>>();
    let tokens = docs.iter().map(index).collect::<Vec<_>>();
    let refs = tokens.iter().collect::<Vec<_>>();
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    for (n, expected) in [
        (b"3".as_slice(), Ordering::Greater),
        (b"0004", Ordering::Equal),
        (b"5", Ordering::Less),
    ] {
        let nd = TmatsDocument::copy_source(n).unwrap();
        let n = upper(&nd);
        let result = v.compare_distinct_count(&n).unwrap();
        assert_eq!(result.observed_count(), 4);
        assert_eq!(result.ordering(), expected);
        assert_eq!(
            format!("{result:?}"),
            format!("IndexCardinalityComparison {{ observed_count: 4, ordering: {expected:?} }}")
        );
        assert_eq!(v.witnesses().as_ptr(), refs.as_ptr());
        assert_eq!(v.witnesses().len(), raw.len());
        for (retained, original) in v.witnesses().iter().zip(&tokens) {
            assert!(std::ptr::eq(*retained, original));
        }
    }
}

/// Interpretations: INT-038, INT-040
#[test]
fn empty_and_zero_only_sets_never_share_the_same_cardinality() {
    let d = TmatsDocument::copy_source(b"000").unwrap();
    let t = index(&d);
    let refs = [&t, &t];
    for supplied in [&refs[..0], refs.as_slice()] {
        let v = SortedIndexWitnesses::new(supplied).unwrap();
        for raw in [b"0".as_slice(), b"01"] {
            let nd = TmatsDocument::copy_source(raw).unwrap();
            let n = upper(&nd);
            let result = v.compare_distinct_count(&n).unwrap();
            let expected = match (supplied.is_empty(), raw) {
                (true, b"0") | (false, b"01") => Ordering::Equal,
                (true, _) => Ordering::Less,
                (false, _) => Ordering::Greater,
            };
            assert_eq!(result.ordering(), expected);
            assert_eq!(result.observed_count(), usize::from(!supplied.is_empty()));
        }
    }
}

/// Interpretations: INT-040
#[test]
fn equal_count_never_substitutes_for_domain_or_missing_interval_checks() {
    for raw in [&[b"1".as_slice(), b"3"][..], &[b"0".as_slice(), b"2"]] {
        let docs = raw
            .iter()
            .map(|r| TmatsDocument::copy_source(r).unwrap())
            .collect::<Vec<_>>();
        let tokens = docs.iter().map(index).collect::<Vec<_>>();
        let refs = tokens.iter().collect::<Vec<_>>();
        let v = SortedIndexWitnesses::new(&refs).unwrap();
        let nd = TmatsDocument::copy_source(b"2").unwrap();
        let n = upper(&nd);
        assert_eq!(
            v.compare_distinct_count(&n).unwrap().ordering(),
            Ordering::Equal
        );
        assert!(
            v.positive_domain_groups(&n)
                .unwrap()
                .any(|g| g.relation() != IndexDomainRelation::Within)
        );
        let gaps = v.positive_domain_gaps(&n).unwrap().collect::<Vec<_>>();
        assert_eq!(gaps.len(), 1);
    }
    let docs = [b"0".as_slice(), b"1", b"2"].map(|r| TmatsDocument::copy_source(r).unwrap());
    let tokens = docs.iter().map(index).collect::<Vec<_>>();
    let refs = tokens.iter().collect::<Vec<_>>();
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    let nd = TmatsDocument::copy_source(b"2").unwrap();
    let n = upper(&nd);
    assert!(v.positive_domain_gaps(&n).unwrap().next().is_none());
    assert_eq!(
        v.compare_distinct_count(&n).unwrap().ordering(),
        Ordering::Greater
    );
}

/// Interpretations: INT-038, INT-055
#[test]
fn every_bounded_cardinality_and_bound_matches_an_independent_integer_oracle() {
    for count in 0..=128_u32 {
        let docs = (0..count)
            .map(|i| TmatsDocument::copy_source(format!("00{i}").as_bytes()).unwrap())
            .collect::<Vec<_>>();
        let tokens = docs.iter().map(index).collect::<Vec<_>>();
        let refs = tokens.iter().flat_map(|t| [t, t, t]).collect::<Vec<_>>();
        let v = SortedIndexWitnesses::new(&refs).unwrap();
        for n in 0..=128_u32 {
            let nd = TmatsDocument::copy_source(format!("000{n}").as_bytes()).unwrap();
            let upper = upper(&nd);
            let result = v.compare_distinct_count(&upper).unwrap();
            assert_eq!(result.observed_count(), usize::try_from(count).unwrap());
            assert_eq!(result.ordering(), count.cmp(&n), "count={count}, n={n}");
        }
    }
}

/// Interpretations: INT-038, INT-055
#[test]
fn large_identity_magnitude_does_not_change_count_or_narrow_the_bound() {
    let huge = vec![b'9'; 10_000];
    let docs = [
        b"18446744073709551616".as_slice(),
        b"18446744073709551617",
        huge.as_slice(),
    ]
    .map(|r| TmatsDocument::copy_source(r).unwrap());
    let tokens = docs.iter().map(index).collect::<Vec<_>>();
    let refs = tokens.iter().flat_map(|t| [t, t]).collect::<Vec<_>>();
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    for (raw, expected) in [
        (b"1".as_slice(), Ordering::Greater),
        (b"3", Ordering::Equal),
        (b"4294967296", Ordering::Less),
        (b"9999999999", Ordering::Less),
    ] {
        let nd = TmatsDocument::copy_source(raw).unwrap();
        let n = upper(&nd);
        let result = v.compare_distinct_count(&n).unwrap();
        assert_eq!(result.observed_count(), 3);
        assert_eq!(result.ordering(), expected);
        assert!(format!("{result:#?}").len() < 120);
    }
    assert_eq!(
        v.witnesses()[4].raw_bytes().as_ptr(),
        docs[2].source_bytes().as_ptr()
    );
}

#[test]
fn enum_tagged_count_refuses_before_empty_or_nonempty_result() {
    let d = TmatsDocument::copy_source(b"0").unwrap();
    let t = index(&d);
    let refs = [&t];
    for supplied in [&refs[..0], refs.as_slice()] {
        let v = SortedIndexWitnesses::new(supplied).unwrap();
        for raw in [b"0".as_slice(), b"02"] {
            let nd = TmatsDocument::copy_source(raw).unwrap();
            let n = nd
                .raw_decimal_token(whole(&nd), DecimalRepresentation::NumericEnumerationCode)
                .unwrap()
                .unwrap();
            assert_eq!(
                v.compare_distinct_count(&n).err(),
                Some(IndexDomainRequestError::RepresentationMismatch {
                    actual: DecimalRepresentation::NumericEnumerationCode
                })
            );
        }
    }
}

/// Interpretations: INT-038, INT-055
#[test]
fn result_is_owned_metadata_while_original_sources_notices_and_charge_stay_intact() {
    let mut budget = ManagedBudget::new(4096);
    let d = TmatsDocument::admit_source(b"R-0\r\n1\\TK1-1:v;", &mut budget).unwrap();
    let span = Span::new(2, 4, d.source_bytes().len()).unwrap();
    let t = d.index_token(span).unwrap().unwrap();
    let refs = [&t, &t];
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    let notice = t.noncanonical_finding();
    let charged = budget.charged();
    let result = {
        let nd = TmatsDocument::copy_source(b"0001").unwrap();
        let n = upper(&nd);
        v.compare_distinct_count(&n).unwrap()
    };
    assert_eq!(result.observed_count(), 1);
    assert_eq!(result.ordering(), Ordering::Equal);
    assert_eq!(budget.charged(), charged);
    assert_eq!(t.raw_span(), span);
    assert_eq!(t.raw_bytes().as_ptr(), d.source_bytes()[2..].as_ptr());
    assert_eq!(t.noncanonical_finding(), notice);
    assert_eq!(d.source_bytes(), b"R-0\r\n1\\TK1-1:v;");
    // No token or view borrow survives in the Copy result.
    let result2 = {
        let docs = [b"1".as_slice(), b"2"].map(|r| TmatsDocument::copy_source(r).unwrap());
        let tokens = docs.iter().map(index).collect::<Vec<_>>();
        let refs = tokens.iter().collect::<Vec<_>>();
        let view = SortedIndexWitnesses::new(&refs).unwrap();
        let nd = TmatsDocument::copy_source(b"1").unwrap();
        let n = upper(&nd);
        view.compare_distinct_count(&n).unwrap()
    };
    assert_eq!(result2.observed_count(), 2);
    assert_eq!(result2.ordering(), Ordering::Greater);
}
