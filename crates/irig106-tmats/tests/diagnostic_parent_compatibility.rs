//! Caller-aligned canonical parent facts only; not parsed/scoped evidence discovery.
use irig106_tmats::{
    DiagnosticParentCompatibility as C, DiagnosticParentError as E, IndexToken, Span,
    TmatsDocument, diagnostic_parent_compatibility as compare,
};
fn token(document: &TmatsDocument) -> IndexToken<'_> {
    document
        .index_token(
            Span::new(
                0,
                document.source_bytes().len(),
                document.source_bytes().len(),
            )
            .unwrap(),
        )
        .unwrap()
        .unwrap()
}

/// Interpretations: INT-038, INT-040, INT-042
#[test]
fn signed_unknown_parent_example_never_borrows_the_governed_index() {
    // INT-040/#86's caller-established D-x\WP-y-n-m-e mapping. This test
    // supplies that alignment; the helper does not parse or infer it.
    let source = b"D-1\\WP-1-1-x-2:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let x = document
        .index_token(Span::new(2, 1, 17).unwrap())
        .unwrap()
        .unwrap();
    let y = document
        .index_token(Span::new(7, 1, 17).unwrap())
        .unwrap()
        .unwrap();
    let n = document
        .index_token(Span::new(9, 1, 17).unwrap())
        .unwrap()
        .unwrap();
    assert!(
        document
            .index_token(Span::new(11, 1, 17).unwrap())
            .unwrap()
            .is_none()
    );
    let governed = document
        .index_token(Span::new(13, 1, 17).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(governed.raw_bytes(), b"2");
    let facts = [Some(&x), Some(&y), Some(&n), None];
    let one_doc = TmatsDocument::copy_source(b"01").unwrap();
    let one = token(&one_doc);
    let two_doc = TmatsDocument::copy_source(b"2").unwrap();
    let two = token(&two_doc);
    for m in [&one, &two] {
        assert_eq!(compare(&facts, &[&one, &one, &one, m]), Ok(C::Compatible));
    }
    assert_eq!(
        compare(&facts, &[&two, &one, &one, &one]),
        Ok(C::Contradictory { position: 0 })
    );
    assert_eq!(document.source_bytes(), source);
    assert_eq!(x.raw_span(), Span::new(2, 1, 17).unwrap());
    assert_eq!(y.raw_bytes(), b"1");
    assert_eq!(n.raw_bytes(), b"1");
}

/// Interpretations: INT-038, INT-040, INT-042
#[test]
fn canonical_identity_is_unbounded_and_zero_never_means_unknown() {
    let cases: &[(&[u8], &[u8], C)] = &[
        (b"0", b"00", C::Compatible),
        (b"001", b"1", C::Compatible),
        (b"1\r\n0", b"10", C::Compatible),
        (b"0", b"1", C::Contradictory { position: 0 }),
        (
            b"18446744073709551616",
            b"0",
            C::Contradictory { position: 0 },
        ),
        (
            b"18446744073709551617",
            b"1",
            C::Contradictory { position: 0 },
        ),
        (
            b"18446744073709551616",
            b"18446744073709551617",
            C::Contradictory { position: 0 },
        ),
        (
            b"0018446744073709551616",
            b"18446744073709551616",
            C::Compatible,
        ),
    ];
    for &(raw, query, expected) in cases {
        let doc = TmatsDocument::copy_source(raw).unwrap();
        let fact = token(&doc);
        let query_doc = TmatsDocument::copy_source(query).unwrap();
        let requested = token(&query_doc);
        let before = (fact.raw_bytes().as_ptr(), fact.noncanonical_finding());
        assert_eq!(compare(&[Some(&fact)], &[&requested]), Ok(expected));
        assert_eq!(compare(&[None], &[&requested]), Ok(C::Compatible));
        assert_eq!(
            (fact.raw_bytes().as_ptr(), fact.noncanonical_finding()),
            before
        );
        assert_eq!(doc.source_bytes(), raw);
        assert_eq!(query_doc.source_bytes(), query);
    }
    // Parent positions cannot be flattened into a concatenated digit string.
    let docs = [b"1".as_slice(), b"23", b"12", b"3"]
        .map(|bytes| TmatsDocument::copy_source(bytes).unwrap());
    let tokens = docs.each_ref().map(token);
    assert_eq!(
        compare(
            &[Some(&tokens[0]), Some(&tokens[1])],
            &[&tokens[2], &tokens[3]]
        ),
        Ok(C::Contradictory { position: 0 })
    );
}

/// Interpretations: INT-040, INT-042
#[test]
fn every_aligned_known_contradiction_wins_over_unknowns_without_enumeration() {
    let one_doc = TmatsDocument::copy_source(b"1").unwrap();
    let one = token(&one_doc);
    let two_doc = TmatsDocument::copy_source(b"2").unwrap();
    let two = token(&two_doc);
    for encoded in 0..81usize {
        let mut n = encoded;
        let mut classes = [0usize; 4];
        for class in &mut classes {
            *class = n % 3;
            n /= 3;
        }
        let facts = classes.map(|class| match class {
            0 => None,
            1 => Some(&one),
            2 => Some(&two),
            _ => unreachable!(),
        });
        for bits in 0..16usize {
            let requested_classes =
                std::array::from_fn::<_, 4, _>(|i| if bits & (1 << i) == 0 { 1 } else { 2 });
            let requested = requested_classes.map(|class| if class == 1 { &one } else { &two });
            let expected = match classes
                .iter()
                .zip(requested_classes)
                .position(|(&fact, query)| fact != 0 && fact != query)
            {
                Some(position) => C::Contradictory { position },
                None => C::Compatible,
            };
            assert_eq!(
                compare(&facts, &requested),
                Ok(expected),
                "facts={classes:?} query={requested_classes:?}"
            );
        }
    }
}

#[test]
fn shape_mismatch_refuses_instead_of_zip_truncation_or_guessed_alignment() {
    let doc = TmatsDocument::copy_source(b"1").unwrap();
    let one = token(&doc);
    assert_eq!(
        compare(&[Some(&one)], &[]),
        Err(E::ArityMismatch {
            expected: 0,
            supplied: 1
        })
    );
    assert_eq!(
        compare(&[], &[&one]),
        Err(E::ArityMismatch {
            expected: 1,
            supplied: 0
        })
    );
    assert_eq!(
        compare(&[None, None], &[&one]),
        Err(E::ArityMismatch {
            expected: 1,
            supplied: 2
        })
    );
    assert_eq!(compare(&[], &[]), Ok(C::Compatible));
}
