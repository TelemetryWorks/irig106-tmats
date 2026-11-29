//! Explicit reviewed-pattern bindings only, not registry wildcards or record use.
use irig106_tmats::{
    Group, IndexToken, NameBindingError, NameMatchError, NamePartPattern, NamePattern,
    ProjectionError, Span, TmatsDocument,
};

const RAW: &[u8] = b"R-1\\TK1-3:a;R-2\\TK1-3:b;R-1\\TK1-1:;r-01\\tk1-003:\xff;R-1\\TK1-3:a;R\\TK1-3:missing;COMMENT:R-1\\TK1-3;";
fn parts() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Ch9 Table 9-4 R-x\TK1-n, p. 9-48.
    [NamePartPattern::new(b"TK1", 1).unwrap()]
}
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
fn ordinals<'b>(
    document: &TmatsDocument,
    pattern: NamePattern<'_>,
    occurrence: Option<&'b IndexToken<'b>>,
    indices: &'b [Option<&'b IndexToken<'b>>],
) -> Vec<usize> {
    document
        .name_candidates(pattern)
        .unwrap()
        .with_bindings(occurrence, indices)
        .unwrap()
        .map(|candidate| {
            candidate.matched_name().unwrap();
            candidate.physical_ordinal()
        })
        .collect()
}

#[test]
fn unbound_partial_full_and_missing_bindings_have_literal_results() {
    let document = TmatsDocument::copy_source(RAW).unwrap();
    let one_doc = TmatsDocument::copy_source(b"01").unwrap();
    let three_doc = TmatsDocument::copy_source(b"003").unwrap();
    let one = token(&one_doc);
    let three = token(&three_doc);
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    assert_eq!(ordinals(&document, pattern, None, &[None]), [0, 1, 2, 3, 4]);
    assert_eq!(
        ordinals(&document, pattern, Some(&one), &[None]),
        [0, 2, 3, 4]
    );
    assert_eq!(
        ordinals(&document, pattern, None, &[Some(&three)]),
        [0, 1, 3, 4]
    );
    assert_eq!(
        ordinals(&document, pattern, Some(&one), &[Some(&three)]),
        [0, 3, 4]
    );
    assert!(ordinals(&document, pattern, Some(&three), &[None]).is_empty());
    assert_eq!(document.source_bytes(), RAW);
}

#[test]
fn fully_bound_results_agree_with_exact_and_independent_ranges() {
    let document = TmatsDocument::copy_source(RAW).unwrap();
    let query = TmatsDocument::copy_source(b"R-01\\TK1-003:q;").unwrap();
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let indices = [Some(&key.segments()[0].indices()[0])];
    let mut bound = document
        .name_candidates(pattern)
        .unwrap()
        .with_bindings(key.occurrence(), &indices)
        .unwrap();
    let mut exact = document
        .name_candidates(pattern)
        .unwrap()
        .with_exact_key(&key)
        .unwrap();
    assert_eq!(format!("{bound:?}"), "BoundNameCandidates { .. }");
    for (ordinal, start, len, value) in [
        (0, 0, 12, &b"a"[..]),
        (3, 35, 15, &b"\xff"[..]),
        (4, 50, 12, &b"a"[..]),
    ] {
        let candidate = bound.next().unwrap();
        assert_eq!(candidate.physical_ordinal(), ordinal);
        assert_eq!(candidate.raw_item().region().raw_span().start(), start);
        assert_eq!(candidate.raw_item().region().raw_span().len(), len);
        assert_eq!(candidate.raw_item().raw_value(), Some(value));
        assert_eq!(
            candidate.raw_item().raw_bytes().as_ptr(),
            document.source_bytes()[start..].as_ptr()
        );
        assert_eq!(exact.next().unwrap().physical_ordinal(), ordinal);
    }
    assert!(bound.next().is_none());
    assert!(bound.next().is_none());
    assert!(exact.next().is_none());
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, RAW);
}

#[test]
fn large_and_control_projected_bindings_use_canonical_string_identity() {
    let source = b"R-18446744073709551616\\TK1-1:a;R-0\\TK1-1:b;R-1\\TK1-18446744073709551616:c;R-1\\TK1-0:d;R-1\\TK1-1234567890123456789012345678901234567890:e;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let one_doc = TmatsDocument::copy_source(b"0\r\n1").unwrap();
    let big_doc = TmatsDocument::copy_source(b"0018446744073709551616").unwrap();
    let long_doc =
        TmatsDocument::copy_source(b"001234567890123456789012345678901234567890").unwrap();
    let one = token(&one_doc);
    let big = token(&big_doc);
    let long = token(&long_doc);
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    assert_eq!(ordinals(&document, pattern, Some(&big), &[None]), [0]);
    assert_eq!(ordinals(&document, pattern, Some(&one), &[Some(&big)]), [2]);
    assert_eq!(
        ordinals(&document, pattern, Some(&one), &[Some(&long)]),
        [4]
    );
    assert_eq!(document.source_bytes(), source);
    assert_eq!(one.raw_bytes(), b"0\r\n1");
}

#[test]
fn nested_binding_positions_do_not_flatten_or_reorder_tuples() {
    // 106-24R1 Ch9 Table 9-7 D-x\MNF\N-y-n-m, p. 9-117.
    let parts = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let source = b"D-1\\MNF\\N-1-2-30:a;D-1\\MNF\\N-1-99-30:b;D-1\\MNF\\N-12-3-0:c;D-1\\MNF\\N-1-23-0:d;D-2\\MNF\\N-1-2-30:e;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let one_doc = TmatsDocument::copy_source(b"1").unwrap();
    let thirty_doc = TmatsDocument::copy_source(b"030").unwrap();
    let one = token(&one_doc);
    let thirty = token(&thirty_doc);
    assert_eq!(
        ordinals(
            &document,
            pattern,
            Some(&one),
            &[Some(&one), None, Some(&thirty)]
        ),
        [0, 1]
    );
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn invalid_binding_shapes_refuse_instead_of_returning_empty_success() {
    let document = TmatsDocument::copy_source(b"G\\PN:x;").unwrap();
    let one_doc = TmatsDocument::copy_source(b"1").unwrap();
    let one = token(&one_doc);
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for indices in [&[][..], &[None, None][..]] {
        assert_eq!(
            document
                .name_candidates(pattern)
                .unwrap()
                .with_bindings(None, indices)
                .unwrap_err(),
            NameBindingError::IndexCountMismatch {
                expected: 1,
                supplied: indices.len()
            }
        );
    }
    // G\PN has no occurrence/index: 106-24R1 Table 9-2 p. 9-10.
    let g_parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let g = NamePattern::new(Group::G, false, &g_parts).unwrap();
    assert_eq!(
        document
            .name_candidates(g)
            .unwrap()
            .with_bindings(Some(&one), &[])
            .unwrap_err(),
        NameBindingError::OccurrenceNotInPattern
    );
    assert_eq!(ordinals(&document, g, None, &[]), [0]);
    // Synthetic unsupported metadata only; no large source/allocation.
    let overflow_parts = [
        NamePartPattern::new(b"A", usize::MAX).unwrap(),
        NamePartPattern::new(b"B", 1).unwrap(),
    ];
    let overflow = NamePattern::new(Group::R, true, &overflow_parts).unwrap();
    assert_eq!(
        document
            .name_candidates(overflow)
            .unwrap()
            .with_bindings(None, &[])
            .unwrap_err(),
        NameBindingError::IndexArityOverflow
    );
}

#[test]
fn foreign_name_errors_pass_through_and_document_marker_still_refuses() {
    let source = b"T-1\\T\xffK1-3:v;R-2\\TK1-3:b;R-1\\TK1-3:a;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let one_doc = TmatsDocument::copy_source(b"1").unwrap();
    let one = token(&one_doc);
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let indices = [None];
    let mut bound = document
        .name_candidates(pattern)
        .unwrap()
        .with_bindings(Some(&one), &indices)
        .unwrap();
    let failed = bound.next().unwrap();
    assert_eq!(failed.physical_ordinal(), 0);
    match failed.matched_name().unwrap_err() {
        NameMatchError::Projection(ProjectionError::NonAsciiByte(span)) => {
            assert_eq!((span.start(), span.len()), (5, 1))
        }
        error => panic!("unexpected scan error {error:?}"),
    }
    assert_eq!(bound.next().unwrap().physical_ordinal(), 2);
    assert!(bound.next().is_none());
    let marked = TmatsDocument::copy_source(b"\xef\xbb\xbf").unwrap();
    assert_eq!(marked.name_candidates(pattern).unwrap_err().span().len(), 3);
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn permutations_preserve_adjacent_and_nonadjacent_duplicates() {
    let entries: [&[u8]; 3] = [b"R-1\\TK1-3:a;", b"R-2\\TK1-3:b;", b"R-1\\TK1-3:a;"];
    let one_doc = TmatsDocument::copy_source(b"1").unwrap();
    let one = token(&one_doc);
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for (order, expected) in [
        ([0, 1, 2], [0, 2]),
        ([0, 2, 1], [0, 1]),
        ([1, 0, 2], [1, 2]),
        ([1, 2, 0], [1, 2]),
        ([2, 0, 1], [0, 1]),
        ([2, 1, 0], [0, 2]),
    ] {
        let source: Vec<_> = order
            .iter()
            .flat_map(|&i| entries[i].iter().copied())
            .collect();
        let document = TmatsDocument::copy_source(&source).unwrap();
        assert_eq!(ordinals(&document, pattern, Some(&one), &[None]), expected);
        assert_eq!(document.source_bytes(), source);
    }
}

#[test]
fn explicit_zero_is_not_unbound_or_a_default_occurrence() {
    let source = b"R-0\\TK1-0:a;R-1\\TK1-1:b;R\\TK1-0:c;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let zero_doc = TmatsDocument::copy_source(b"000").unwrap();
    let zero = token(&zero_doc);
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    assert_eq!(ordinals(&document, pattern, None, &[None]), [0, 1]);
    assert_eq!(
        ordinals(&document, pattern, Some(&zero), &[Some(&zero)]),
        [0]
    );
    assert_eq!(document.source_bytes(), source);
}
