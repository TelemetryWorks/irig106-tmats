use irig106_tmats::{
    IndexToken, ManagedBudget, ObservedIndexGap, SortedIndexWitnesses, Span, TmatsDocument,
};

fn token(doc: &TmatsDocument) -> IndexToken<'_> {
    doc.index_token(Span::new(0, doc.source_bytes().len(), doc.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}
fn bounds(gap: &ObservedIndexGap<'_, '_, '_>) -> (Vec<u8>, Vec<u8>) {
    (gap.lower_digits().collect(), gap.upper_digits().collect())
}

/// Interpretations: INT-038
#[test]
fn literal_inclusive_gaps_keep_both_complete_witness_groups() {
    let raw: &[&[u8]] = &[b"0", b"00", b"1", b"3", b"03", b"4", b"7", b"10"];
    let docs = raw
        .iter()
        .map(|r| TmatsDocument::copy_source(r).unwrap())
        .collect::<Vec<_>>();
    let ts = docs.iter().map(token).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    let view = SortedIndexWitnesses::new(&refs).unwrap();
    let mut gaps = view.interior_gaps();
    for (before, after, lo, hi) in [
        (2..3, 3..5, b"2".as_slice(), b"2".as_slice()),
        (5..6, 6..7, b"5", b"6"),
        (6..7, 7..8, b"8", b"9"),
    ] {
        let gap = gaps.next().unwrap();
        assert_eq!(bounds(&gap), (lo.to_vec(), hi.to_vec()));
        assert_eq!(
            gap.before_witnesses().as_ptr(),
            refs[before.clone()].as_ptr()
        );
        assert_eq!(gap.after_witnesses().as_ptr(), refs[after.clone()].as_ptr());
        assert_eq!(gap.before_witnesses().len(), before.len());
        assert_eq!(gap.after_witnesses().len(), after.len());
        for (original, retained) in refs[before].iter().zip(gap.before_witnesses()) {
            assert!(std::ptr::eq(*original, *retained));
        }
        for (original, retained) in refs[after].iter().zip(gap.after_witnesses()) {
            assert!(std::ptr::eq(*original, *retained));
        }
        assert_eq!(format!("{gap:?}"), "ObservedIndexGap { .. }");
    }
    assert!(gaps.next().is_none());
    assert!(gaps.next().is_none());
    assert_eq!(view.interior_gaps().count(), 3);
    assert_eq!(view.witnesses().len(), 8);
}

/// Interpretations: INT-038
#[test]
fn no_interior_gap_never_implies_leading_trailing_or_domain_coverage() {
    let docs = [b"0".as_slice(), b"00", b"1", b"3", b"03", b"4"]
        .map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(token).collect::<Vec<_>>();
    for indices in [&[][..], &[0], &[3], &[3, 4], &[0, 1, 2], &[3, 4, 5]] {
        let refs = indices.iter().map(|&i| &ts[i]).collect::<Vec<_>>();
        let v = SortedIndexWitnesses::new(&refs).unwrap();
        let mut gaps = v.interior_gaps();
        assert!(gaps.next().is_none());
        assert!(gaps.next().is_none());
        assert_eq!(v.witnesses().len(), refs.len());
    }
    let refs = [&ts[0], &ts[3]];
    let gap = SortedIndexWitnesses::new(&refs)
        .unwrap()
        .interior_gaps()
        .next()
        .unwrap();
    assert_eq!(bounds(&gap), (b"1".to_vec(), b"2".to_vec()));
    assert_eq!(gap.before_witnesses()[0].raw_bytes(), b"0");
}

/// Interpretations: INT-038
#[test]
fn every_small_subset_matches_an_independent_integer_missing_interval_oracle() {
    for mask in 0..128_u16 {
        let values = (0..7_u16)
            .filter(|v| mask & (1 << v) != 0)
            .collect::<Vec<_>>();
        let raw = values
            .iter()
            .flat_map(|n| [n.to_string(), format!("00{n}")])
            .collect::<Vec<_>>();
        let docs = raw
            .iter()
            .map(|r| TmatsDocument::copy_source(r.as_bytes()).unwrap())
            .collect::<Vec<_>>();
        let ts = docs.iter().map(token).collect::<Vec<_>>();
        let refs = ts.iter().collect::<Vec<_>>();
        let view = SortedIndexWitnesses::new(&refs).unwrap();
        let mut expected = Vec::<(Vec<u8>, Vec<u8>)>::new();
        if let (Some(&min), Some(&max)) = (values.first(), values.last()) {
            let mut missing = (min..=max).filter(|n| !values.contains(n)).peekable();
            while let Some(start) = missing.next() {
                let mut end = start;
                while missing.peek() == Some(&(end + 1)) {
                    end = missing.next().unwrap();
                }
                expected.push((start.to_string().into_bytes(), end.to_string().into_bytes()));
            }
        }
        let actual = view.interior_gaps().map(|g| bounds(&g)).collect::<Vec<_>>();
        assert_eq!(actual, expected, "mask {mask}");
        for g in view.interior_gaps() {
            assert_eq!(g.before_witnesses().len(), 2);
            assert_eq!(g.after_witnesses().len(), 2);
        }
    }
}

/// Interpretations: INT-038
#[test]
fn carry_borrow_and_above_u64_intervals_remain_exact() {
    type Case = (&'static [u8], &'static [u8], &'static [u8], &'static [u8]);
    let cases: &[Case] = &[
        (b"8", b"11", b"9", b"10"),
        (b"99", b"101", b"100", b"100"),
        (b"1098", b"1101", b"1099", b"1100"),
        (
            b"18446744073709551615",
            b"18446744073709551617",
            b"18446744073709551616",
            b"18446744073709551616",
        ),
        (
            b"18446744073709551616",
            b"18446744073709551618",
            b"18446744073709551617",
            b"18446744073709551617",
        ),
        (b"0", b"18446744073709551616", b"1", b"18446744073709551615"),
        // These gaps vanish under an incorrect modulo-2^64 adjacency test.
        (b"0", b"18446744073709551617", b"1", b"18446744073709551616"),
        (b"1", b"18446744073709551618", b"2", b"18446744073709551617"),
        (b"0\r9\n9", b"1\r0\n1", b"100", b"100"),
    ];
    for &(left, right, lo, hi) in cases {
        let docs = [left, right].map(|r| TmatsDocument::copy_source(r).unwrap());
        let ts = docs.iter().map(token).collect::<Vec<_>>();
        let refs = ts.iter().collect::<Vec<_>>();
        let mut gaps = SortedIndexWitnesses::new(&refs).unwrap().interior_gaps();
        assert_eq!(bounds(&gaps.next().unwrap()), (lo.to_vec(), hi.to_vec()));
        assert!(gaps.next().is_none());
    }
}

/// Interpretations: INT-038
#[test]
fn enormous_gap_is_one_borrowed_view_with_fresh_bounded_endpoint_iterators() {
    let huge = vec![b'9'; 10_000];
    let docs = [b"0".as_slice(), huge.as_slice()].map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(token).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    let gap = {
        let view = SortedIndexWitnesses::new(&refs).unwrap();
        let mut gaps = view.interior_gaps();
        let gap = gaps.next().unwrap();
        assert!(gaps.next().is_none());
        assert!(gaps.next().is_none());
        gap
    };
    assert_eq!(gap.lower_digits().collect::<Vec<_>>(), b"1");
    let mut hi = gap.upper_digits();
    for _ in 0..9_999 {
        assert_eq!(hi.next(), Some(b'9'));
    }
    assert_eq!(hi.next(), Some(b'8'));
    assert_eq!(hi.next(), None);
    assert_eq!(hi.next(), None);
    assert_eq!(gap.upper_digits().count(), 10_000);
    assert_eq!(
        gap.after_witnesses()[0].raw_bytes().as_ptr(),
        docs[1].source_bytes().as_ptr()
    );
    assert_eq!(format!("{gap:?}"), "ObservedIndexGap { .. }");
    assert!(format!("{gap:#?}").len() < 80);
}

/// Interpretations: INT-038
#[test]
fn original_spans_spelling_notices_and_ledger_survive_gap_traversal() {
    let mut budget = ManagedBudget::new(4096);
    // Occurrence syntax R-x\\TK1-n: 106-24R1 Table 9-4 p.9-48.
    let doc = TmatsDocument::admit_source(b"R-0\r\n1\\TK1-1:v;", &mut budget).unwrap();
    let left = doc
        .index_token(Span::new(2, 4, doc.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap();
    let right_doc = TmatsDocument::admit_source(b"003", &mut budget).unwrap();
    let right = token(&right_doc);
    let refs = [&left, &left, &right];
    let before = budget.charged();
    let spelling = left.noncanonical_finding();
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    let gap = v.interior_gaps().next().unwrap();
    assert_eq!(bounds(&gap), (b"2".to_vec(), b"2".to_vec()));
    assert_eq!(gap.before_witnesses().len(), 2);
    assert!(std::ptr::eq(gap.before_witnesses()[0], &left));
    assert!(std::ptr::eq(gap.before_witnesses()[1], &left));
    assert_eq!(
        left.raw_span(),
        Span::new(2, 4, doc.source_bytes().len()).unwrap()
    );
    assert_eq!(left.raw_bytes().as_ptr(), doc.source_bytes()[2..].as_ptr());
    assert_eq!(left.noncanonical_finding(), spelling);
    assert_eq!(budget.charged(), before);
    assert_eq!(doc.source_bytes(), b"R-0\r\n1\\TK1-1:v;");
    assert_eq!(right_doc.source_bytes(), b"003");
}

/// Interpretations: INT-038
#[test]
fn canonical_aliases_and_adjacent_above_u64_values_never_create_a_gap() {
    let cases: &[&[&[u8]]] = &[
        &[b"2", b"03"],
        &[b"2", b"0\r\n3", b"3"],
        &[
            b"018446744073709551616",
            b"18446744073709551616",
            b"18446744073709551617",
            b"018446744073709551617",
        ],
    ];
    for &raw in cases {
        let docs = raw
            .iter()
            .map(|r| TmatsDocument::copy_source(r).unwrap())
            .collect::<Vec<_>>();
        let ts = docs.iter().map(token).collect::<Vec<_>>();
        let refs = ts.iter().collect::<Vec<_>>();
        let view = SortedIndexWitnesses::new(&refs).unwrap();
        assert_eq!(view.distinct_count(), 2);
        let mut gaps = view.interior_gaps();
        assert!(gaps.next().is_none(), "raw witnesses {raw:?}");
        assert!(gaps.next().is_none());
        assert_eq!(view.witnesses().len(), raw.len());
        for ((retained, original), bytes) in view.witnesses().iter().zip(&ts).zip(raw) {
            assert!(std::ptr::eq(*retained, original));
            assert_eq!(retained.raw_bytes(), *bytes);
        }
    }
}
