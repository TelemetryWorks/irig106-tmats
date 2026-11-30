use irig106_tmats::{
    DecimalRepresentation, IndexDomainRelation, IndexDomainRequestError, IndexToken, ManagedBudget,
    PositiveIndexGap, RawDecimalToken, SortedIndexWitnesses, Span, TmatsDocument,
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
fn bounds(g: &PositiveIndexGap<'_, '_>) -> (Vec<u8>, Vec<u8>) {
    (g.lower_digits().collect(), g.upper_digits().collect())
}

/// Interpretations: INT-038, INT-040, INT-055
#[test]
fn literal_leading_interior_and_trailing_gaps_keep_complete_neighbor_groups() {
    let raw: &[&[u8]] = &[
        b"0",
        b"00",
        b"02",
        b"2",
        b"0\r\n5",
        b"05",
        b"9",
        b"11",
        b"18446744073709551616",
    ];
    let docs = raw
        .iter()
        .map(|r| TmatsDocument::copy_source(r).unwrap())
        .collect::<Vec<_>>();
    let ts = docs.iter().map(index).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    let view = SortedIndexWitnesses::new(&refs).unwrap();
    let nd = TmatsDocument::copy_source(b"0010").unwrap();
    let n = upper(&nd);
    let expected = [
        (b"1".as_slice(), b"1".as_slice(), None, Some(2..4)),
        (b"3", b"4", Some(2..4), Some(4..6)),
        (b"6", b"8", Some(4..6), Some(6..7)),
        (b"10", b"10", Some(6..7), None),
    ];
    let mut gaps = view.positive_domain_gaps(&n).unwrap();
    for (lo, hi, before, after) in expected {
        let g = gaps.next().unwrap();
        assert_eq!(bounds(&g), (lo.to_vec(), hi.to_vec()));
        for (group, range) in [(g.before_witnesses(), before), (g.after_witnesses(), after)] {
            match (group, range) {
                (Some(group), Some(range)) => {
                    assert_eq!(group.as_ptr(), refs[range.clone()].as_ptr());
                    assert_eq!(group.len(), range.len());
                    for (t, original) in group.iter().zip(&refs[range]) {
                        assert!(std::ptr::eq(*t, *original));
                    }
                }
                (None, None) => {}
                _ => panic!("wrong boundary witnesses"),
            }
        }
        assert_eq!(format!("{g:?}"), "PositiveIndexGap { .. }");
    }
    assert!(gaps.next().is_none());
    assert!(gaps.next().is_none());
    assert_eq!(view.positive_domain_gaps(&n).unwrap().count(), 4);
    assert_eq!(view.witnesses().len(), 9);
}

/// Interpretations: INT-038, INT-040
#[test]
fn empty_zero_and_excess_inventories_obey_only_the_supplied_mathematical_domain() {
    let raw: &[&[u8]] = &[b"0", b"00", b"11", b"18446744073709551617"];
    let docs = raw
        .iter()
        .map(|r| TmatsDocument::copy_source(r).unwrap())
        .collect::<Vec<_>>();
    let ts = docs.iter().map(index).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    for supplied in [&refs[..0], &refs[..2], &refs[2..], refs.as_slice()] {
        let v = SortedIndexWitnesses::new(supplied).unwrap();
        for (text, expected) in [
            (b"0".as_slice(), None),
            (b"01", Some((b"1".as_slice(), b"1".as_slice()))),
            (b"10", Some((b"1".as_slice(), b"10".as_slice()))),
        ] {
            let nd = TmatsDocument::copy_source(text).unwrap();
            let n = upper(&nd);
            let mut gaps = v.positive_domain_gaps(&n).unwrap();
            if let Some((lo, hi)) = expected {
                let g = gaps.next().unwrap();
                assert_eq!(bounds(&g), (lo.to_vec(), hi.to_vec()));
                assert!(g.before_witnesses().is_none());
                assert!(g.after_witnesses().is_none());
            }
            assert!(gaps.next().is_none());
            assert!(gaps.next().is_none());
            assert_eq!(v.witnesses().len(), supplied.len());
        }
    }
}

/// Interpretations: INT-038, INT-040, INT-055
#[test]
fn all_bounded_subsets_and_bounds_match_independent_integer_missing_runs() {
    for mask in 0..512_u16 {
        let values = (0..9_u32)
            .filter(|v| mask & (1 << v) != 0)
            .collect::<Vec<_>>();
        let texts = values
            .iter()
            .flat_map(|v| [format!("00{v}"), v.to_string()])
            .collect::<Vec<_>>();
        let docs = texts
            .iter()
            .map(|r| TmatsDocument::copy_source(r.as_bytes()).unwrap())
            .collect::<Vec<_>>();
        let ts = docs.iter().map(index).collect::<Vec<_>>();
        let refs = ts.iter().collect::<Vec<_>>();
        let v = SortedIndexWitnesses::new(&refs).unwrap();
        for n in 0..=9_u32 {
            let nd = TmatsDocument::copy_source(format!("000{n}").as_bytes()).unwrap();
            let bound = upper(&nd);
            let mut missing = (1..=n).filter(|i| !values.contains(i)).peekable();
            let mut expected = Vec::new();
            while let Some(lo) = missing.next() {
                let mut hi = lo;
                while missing.peek() == Some(&(hi + 1)) {
                    hi = missing.next().unwrap();
                }
                expected.push((lo, hi));
            }
            let gaps = v.positive_domain_gaps(&bound).unwrap().collect::<Vec<_>>();
            assert_eq!(gaps.len(), expected.len(), "mask {mask}, n={n}");
            for (g, (lo, hi)) in gaps.iter().zip(expected) {
                assert_eq!(
                    bounds(g),
                    (lo.to_string().into_bytes(), hi.to_string().into_bytes())
                );
                for (group, neighbor) in [
                    (g.before_witnesses(), lo.checked_sub(1).filter(|&i| i >= 1)),
                    (g.after_witnesses(), (hi < n).then_some(hi + 1)),
                ] {
                    if let Some(neighbor) = neighbor {
                        let i = values.iter().position(|&v| v == neighbor).unwrap();
                        let group = group.unwrap();
                        assert_eq!(group.len(), 2);
                        assert_eq!(group.as_ptr(), refs[2 * i..].as_ptr());
                    } else {
                        assert!(group.is_none());
                    }
                }
            }
        }
    }
}

/// Interpretations: INT-038, INT-040
#[test]
fn no_missing_interval_does_not_clear_domain_or_coverage_obligations() {
    let docs = [b"0".as_slice(), b"01", b"1", b"02", b"2", b"03", b"3", b"4"]
        .map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(index).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    let nd = TmatsDocument::copy_source(b"3").unwrap();
    let n = upper(&nd);
    let mut gaps = v.positive_domain_gaps(&n).unwrap();
    assert!(gaps.next().is_none());
    assert!(gaps.next().is_none());
    assert_eq!(
        v.positive_domain_groups(&n)
            .unwrap()
            .map(|g| g.relation())
            .collect::<Vec<_>>(),
        [
            IndexDomainRelation::Zero,
            IndexDomainRelation::Within,
            IndexDomainRelation::Within,
            IndexDomainRelation::Within,
            IndexDomainRelation::Above
        ]
    );
    assert_eq!(v.distinct_count(), 5);
}

/// Interpretations: INT-038, INT-055
#[test]
fn huge_excess_and_maximum_raw_upper_never_expand_or_wrap() {
    let huge = vec![b'9'; 10_000];
    for raw in [huge.as_slice(), b"18446744073709551617", b"10000000000"] {
        let d = TmatsDocument::copy_source(raw).unwrap();
        let t = index(&d);
        let refs = [&t];
        let v = SortedIndexWitnesses::new(&refs).unwrap();
        let nd = TmatsDocument::copy_source(b"9999999999").unwrap();
        let n = upper(&nd);
        let mut gaps = v.positive_domain_gaps(&n).unwrap();
        let g = gaps.next().unwrap();
        assert_eq!(bounds(&g), (b"1".to_vec(), b"9999999999".to_vec()));
        assert!(gaps.next().is_none());
        assert!(g.before_witnesses().is_none());
        assert!(g.after_witnesses().is_none());
        assert_eq!(format!("{g:?}"), "PositiveIndexGap { .. }");
        assert!(format!("{g:#?}").len() < 80);
        assert_eq!(
            v.witnesses()[0].raw_bytes().as_ptr(),
            d.source_bytes().as_ptr()
        );
    }
    // The last usable member leaves a single, inclusive trailing point.
    let d = TmatsDocument::copy_source(b"9999999998").unwrap();
    let t = index(&d);
    let refs = [&t];
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    let nd = TmatsDocument::copy_source(b"9999999999").unwrap();
    let n = upper(&nd);
    let gaps = v.positive_domain_gaps(&n).unwrap().collect::<Vec<_>>();
    assert_eq!(gaps.len(), 2);
    assert_eq!(
        bounds(&gaps[1]),
        (b"9999999999".to_vec(), b"9999999999".to_vec())
    );
}

#[test]
fn enum_upper_refuses_even_for_zero_or_empty_inventory() {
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
                v.positive_domain_gaps(&n).err(),
                Some(IndexDomainRequestError::RepresentationMismatch {
                    actual: DecimalRepresentation::NumericEnumerationCode
                })
            );
        }
    }
}

/// Interpretations: INT-038, INT-055
#[test]
fn retained_intervals_borrow_original_sources_without_changing_notices_or_charge() {
    let mut budget = ManagedBudget::new(4096);
    let d = TmatsDocument::admit_source(b"R-0\r\n2\\TK1-1:v;", &mut budget).unwrap();
    let span = Span::new(2, 4, d.source_bytes().len()).unwrap();
    let t = d.index_token(span).unwrap().unwrap();
    let refs = [&t, &t];
    let nd = TmatsDocument::admit_source(b"0004", &mut budget).unwrap();
    let n = upper(&nd);
    let charged = budget.charged();
    let notice = t.noncanonical_finding();
    let warning = n.noncanonical_warning();
    let gaps = {
        let view = SortedIndexWitnesses::new(&refs).unwrap();
        view.positive_domain_gaps(&n).unwrap().collect::<Vec<_>>()
    };
    assert_eq!(gaps.len(), 2);
    assert_eq!(bounds(&gaps[0]), (b"1".to_vec(), b"1".to_vec()));
    assert_eq!(bounds(&gaps[1]), (b"3".to_vec(), b"4".to_vec()));
    assert_eq!(gaps[0].after_witnesses().unwrap().as_ptr(), refs.as_ptr());
    assert_eq!(gaps[1].before_witnesses().unwrap().len(), 2);
    assert_eq!(t.raw_span(), span);
    assert_eq!(t.raw_bytes().as_ptr(), d.source_bytes()[2..].as_ptr());
    assert_eq!(t.noncanonical_finding(), notice);
    assert_eq!(n.noncanonical_warning(), warning);
    assert_eq!(budget.charged(), charged);
    assert_eq!(d.source_bytes(), b"R-0\r\n2\\TK1-1:v;");
    assert_eq!(nd.source_bytes(), b"0004");
    let mut lower = gaps[1].lower_digits();
    assert_eq!(lower.next(), Some(b'3'));
    assert_eq!(lower.next(), None);
    assert_eq!(lower.next(), None);
    let mut upper = gaps[1].upper_digits();
    assert_eq!(upper.next(), Some(b'4'));
    assert_eq!(upper.next(), None);
    assert_eq!(upper.next(), None);
    assert_eq!(gaps[1].upper_digits().collect::<Vec<_>>(), b"4");
}

/// Interpretations: INT-038, INT-040
#[test]
fn adjacent_digit_length_transitions_never_emit_inverted_intervals() {
    type Case = (
        &'static [u8],
        &'static [u8],
        &'static [u8],
        &'static [u8],
        &'static [u8],
    );
    let cases: &[Case] = &[
        (b"9", b"010", b"9", b"10", b"8"),
        (b"099", b"100", b"99", b"100", b"98"),
        (b"0\r9", b"1\r0", b"09", b"0010", b"8"),
    ];
    for &(left, right, n_left, n_right, hi) in cases {
        let docs = [left, right].map(|r| TmatsDocument::copy_source(r).unwrap());
        let ts = docs.iter().map(index).collect::<Vec<_>>();
        let refs = ts.iter().collect::<Vec<_>>();
        let view = SortedIndexWitnesses::new(&refs).unwrap();
        for text in [n_left, n_right] {
            let nd = TmatsDocument::copy_source(text).unwrap();
            let n = upper(&nd);
            let mut gaps = view.positive_domain_gaps(&n).unwrap();
            let g = gaps.next().unwrap();
            assert_eq!(bounds(&g), (b"1".to_vec(), hi.to_vec()));
            assert!(
                gaps.next().is_none(),
                "left={left:?}, right={right:?}, N={text:?}"
            );
        }
    }
}
