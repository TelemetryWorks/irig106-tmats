use irig106_tmats::{IndexToken, ManagedBudget, SortedIndexWitnesses, Span, TmatsDocument};
fn token(d: &TmatsDocument) -> IndexToken<'_> {
    d.index_token(Span::new(0, d.source_bytes().len(), d.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}

/// Interpretations: INT-038
#[test]
fn canonical_groups_retain_all_supplied_witnesses_and_the_original_reference_slice() {
    let raw: &[&[u8]] = &[
        b"0",
        b"000",
        b"1",
        b"01",
        b"\r1\n",
        b"9",
        b"09",
        b"10",
        b"010",
        b"18446744073709551616",
        b"0018446744073709551616",
    ];
    let docs = raw
        .iter()
        .map(|r| TmatsDocument::copy_source(r).unwrap())
        .collect::<Vec<_>>();
    let tokens = docs.iter().map(token).collect::<Vec<_>>();
    let refs = tokens.iter().collect::<Vec<_>>();
    let view = SortedIndexWitnesses::new(&refs).unwrap();
    assert_eq!(view.witnesses().as_ptr(), refs.as_ptr());
    assert_eq!(view.witnesses().len(), 11);
    assert_eq!(view.distinct_count(), 5);
    assert_eq!(
        format!("{view:?}"),
        "SortedIndexWitnesses { witness_count: 11, .. }"
    );
    let mut groups = view.groups();
    for (start, end, expected) in [
        (0, 2, &b"0"[..]),
        (2, 5, &b"1"[..]),
        (5, 7, &b"9"[..]),
        (7, 9, &b"10"[..]),
        (9, 11, &b"18446744073709551616"[..]),
    ] {
        let g = groups.next().unwrap();
        assert_eq!(g.len(), end - start);
        assert_eq!(g.as_ptr(), refs[start..].as_ptr());
        for (i, t) in g.iter().enumerate() {
            assert!(std::ptr::eq(*t, &tokens[start + i]));
            assert_eq!(t.raw_bytes(), raw[start + i]);
            assert_eq!(t.canonical_digits().collect::<Vec<_>>(), expected);
        }
    }
    assert!(groups.next().is_none());
    assert!(groups.next().is_none());
    assert_eq!(view.groups().count(), 5);
    assert_eq!(view.distinct_count(), 5);
}

/// Interpretations: INT-038
#[test]
fn first_numeric_inversion_is_a_request_error_not_a_sorted_or_partial_view() {
    let docs =
        [b"0".as_slice(), b"1", b"2", b"9", b"10"].map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(token).collect::<Vec<_>>();
    for (order, position) in [
        (&[2, 1][..], 1),
        (&[1, 4, 2][..], 2),
        (&[0, 1, 1, 0][..], 3),
        (&[4, 3][..], 1),
    ] {
        let refs = order.iter().map(|&i| &ts[i]).collect::<Vec<_>>();
        let original = refs.clone();
        let e = SortedIndexWitnesses::new(&refs).unwrap_err();
        assert_eq!(e.position(), position);
        assert_eq!(
            format!("{e:?}"),
            format!("IndexWitnessOrderError {{ position: {position} }}")
        );
        assert!(
            refs.iter()
                .zip(&original)
                .all(|(a, b)| std::ptr::eq(*a, *b))
        );
    }
    // Numeric 9 < 10 even though raw lexical order says otherwise.
    assert_eq!(
        SortedIndexWitnesses::new(&[&ts[3], &ts[4]])
            .unwrap()
            .distinct_count(),
        2
    );
}

/// Interpretations: INT-038
#[test]
fn all_six_orders_are_validated_against_literal_numeric_expectations() {
    let docs = [b"1".as_slice(), b"2", b"10"].map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(token).collect::<Vec<_>>();
    for (order, bad) in [
        ([0, 1, 2], None),
        ([0, 2, 1], Some(2)),
        ([1, 0, 2], Some(1)),
        ([1, 2, 0], Some(2)),
        ([2, 0, 1], Some(1)),
        ([2, 1, 0], Some(1)),
    ] {
        let refs = order.map(|i| &ts[i]);
        match (SortedIndexWitnesses::new(&refs), bad) {
            (Ok(v), None) => assert_eq!(v.distinct_count(), 3),
            (Err(e), Some(position)) => assert_eq!(e.position(), position),
            other => panic!("unexpected order result {other:?}"),
        }
    }
}

/// Interpretations: INT-038
#[test]
fn empty_singleton_and_repeated_references_have_fresh_fused_groups() {
    let empty = [];
    let view = SortedIndexWitnesses::new(&empty).unwrap();
    assert_eq!(view.distinct_count(), 0);
    let mut groups = view.groups();
    assert!(groups.next().is_none());
    assert!(groups.next().is_none());
    let doc = TmatsDocument::copy_source(b"001").unwrap();
    let t = token(&doc);
    let refs = [&t, &t, &t];
    let singleton = [&t];
    assert_eq!(
        SortedIndexWitnesses::new(&singleton)
            .unwrap()
            .distinct_count(),
        1
    );
    // The cursor borrows the reference slice, rather than the temporary view.
    let mut cursor = SortedIndexWitnesses::new(&refs).unwrap().groups();
    let group = cursor.next().unwrap();
    assert_eq!(group.len(), 3);
    assert_eq!(group.as_ptr(), refs.as_ptr());
    assert!(group.iter().all(|r| std::ptr::eq(*r, &t)));
    assert!(cursor.next().is_none());
    assert!(cursor.next().is_none());
    assert_eq!(
        SortedIndexWitnesses::new(&refs).unwrap().groups().count(),
        1
    );
}

/// Interpretations: INT-038
#[test]
fn bounded_integer_oracle_checks_every_order_and_distinct_count() {
    use std::collections::BTreeSet;
    let numbers = [0_u16, 1, 2, 10];
    let docs =
        [b"000".as_slice(), b"01", b"2", b"010"].map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(token).collect::<Vec<_>>();
    for len in 0..=4 {
        for mut code in 0..4_usize.pow(len) {
            let indices = (0..len)
                .map(|_| {
                    let i = code % 4;
                    code /= 4;
                    i
                })
                .collect::<Vec<_>>();
            let values = indices.iter().map(|&i| numbers[i]).collect::<Vec<_>>();
            let refs = indices.iter().map(|&i| &ts[i]).collect::<Vec<_>>();
            let first_bad = values.windows(2).position(|w| w[0] > w[1]).map(|i| i + 1);
            match (SortedIndexWitnesses::new(&refs), first_bad) {
                (Err(e), Some(position)) => assert_eq!(e.position(), position),
                (Ok(view), None) => {
                    let expected = values.iter().copied().collect::<BTreeSet<_>>();
                    assert_eq!(view.distinct_count(), expected.len());
                    let mut offset = 0;
                    for (g, n) in view.groups().zip(expected) {
                        let count = values.iter().filter(|&&v| v == n).count();
                        assert_eq!(g.len(), count);
                        assert_eq!(g.as_ptr(), refs[offset..].as_ptr());
                        offset += count;
                    }
                    assert_eq!(offset, refs.len());
                }
                other => panic!("unexpected result {other:?} for {values:?}"),
            }
        }
    }
}

/// Interpretations: INT-038
#[test]
fn zero_missing_values_and_unbounded_identities_are_observations_not_a_pass() {
    let huge = vec![b'9'; 10_000];
    let docs = [
        b"0".as_slice(),
        b"1",
        b"3",
        b"18446744073709551616",
        b"18446744073709551617",
        huge.as_slice(),
    ]
    .map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(token).collect::<Vec<_>>();
    let refs = ts.iter().collect::<Vec<_>>();
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    assert_eq!(v.distinct_count(), 6);
    assert_eq!(v.groups().map(|g| g.len()).collect::<Vec<_>>(), [1; 6]);
    assert_eq!(v.witnesses()[0].raw_bytes(), b"0");
    assert!(v.witnesses()[3].checked_u64().is_none());
    assert!(v.witnesses()[4].checked_u64().is_none());
    assert_eq!(
        v.witnesses()[5].raw_bytes().as_ptr(),
        docs[5].source_bytes().as_ptr()
    );
    assert_eq!(
        format!("{v:?}"),
        "SortedIndexWitnesses { witness_count: 6, .. }"
    );
    // A mathematical count of two never fills the absent 2 or proves a legal domain.
    let hole = [&ts[1], &ts[2]];
    assert_eq!(
        SortedIndexWitnesses::new(&hole).unwrap().distinct_count(),
        2
    );
}

/// Interpretations: INT-038
#[test]
fn source_spans_notices_and_aggregate_charge_are_unchanged() {
    let mut budget = ManagedBudget::new(4096);
    let doc = TmatsDocument::admit_source(b"R-0\r\n1\\TK1-3:v;", &mut budget).unwrap();
    let span = Span::new(2, 4, doc.source_bytes().len()).unwrap();
    let t = doc.index_token(span).unwrap().unwrap();
    let alias_doc = TmatsDocument::admit_source(b"1", &mut budget).unwrap();
    let alias = token(&alias_doc);
    let charge = budget.charged();
    let finding = t.noncanonical_finding().unwrap();
    let refs = [&t, &alias, &t];
    let v = SortedIndexWitnesses::new(&refs).unwrap();
    assert_eq!(v.distinct_count(), 1);
    assert_eq!(v.groups().next().unwrap().len(), 3);
    assert_eq!(budget.charged(), charge);
    assert_eq!(t.raw_span(), span);
    assert_eq!(t.raw_bytes(), b"0\r\n1");
    assert_eq!(t.raw_bytes().as_ptr(), doc.source_bytes()[2..].as_ptr());
    assert_eq!(t.noncanonical_finding(), Some(finding));
    assert_eq!(doc.source_bytes(), b"R-0\r\n1\\TK1-3:v;");
    assert_eq!(alias_doc.source_bytes(), b"1");
}
