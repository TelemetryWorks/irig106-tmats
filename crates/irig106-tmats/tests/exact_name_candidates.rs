//! Canonical exact-key diagnostic scan; no registry/qualified-record access.
use irig106_tmats::{
    Group, KeyPatternMismatch, NameMatch, NameMatchError, NamePartPattern, NamePattern,
    ProjectionError, TmatsDocument,
};

fn tk1_parts() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Ch9 Table 9-4 R-x\TK1-n, p. 9-48.
    [NamePartPattern::new(b"TK1", 1).unwrap()]
}
fn key<'d>(document: &'d TmatsDocument, pattern: NamePattern<'_>) -> NameMatch<'d> {
    document
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap()
}

type ExpectedMatch<'a> = (usize, usize, usize, &'a [u8]);

#[test]
fn exact_key_keeps_all_literal_locations_values_and_spellings() {
    let source = b";;R-1\\TK1-3:a;R-2\\TK1-3:b;R-1\\TK1-4:c;r-01\\tk1-003:;R-1\\TK1-3:\xff;R-1\\TK1-3:a;R-1\\TK1-3";
    let document = TmatsDocument::copy_source(source).unwrap();
    let query = TmatsDocument::copy_source(b"r-01\\tK1-003:ignored;").unwrap();
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let target = key(&query, pattern);
    let expected: [ExpectedMatch<'_>; 4] = [
        (2, 2, 12, b"a"),
        (5, 38, 14, b""),
        (6, 52, 12, b"\xff"),
        (7, 64, 12, b"a"),
    ];
    for _ in 0..2 {
        let mut scan = document
            .name_candidates(pattern)
            .unwrap()
            .with_exact_key(&target)
            .unwrap();
        assert_eq!(format!("{scan:?}"), "ExactNameCandidates { .. }");
        for (ordinal, start, len, value) in expected {
            let candidate = scan.next().unwrap();
            assert_eq!(candidate.physical_ordinal(), ordinal);
            let item = candidate.raw_item();
            assert_eq!(
                (
                    item.region().raw_span().start(),
                    item.region().raw_span().len()
                ),
                (start, len)
            );
            assert_eq!(item.raw_bytes(), &source[start..start + len]);
            assert_eq!(
                item.raw_bytes().as_ptr(),
                document.source_bytes()[start..].as_ptr()
            );
            assert_eq!(item.raw_value(), Some(value));
            assert!(candidate.matched_name().is_ok());
        }
        assert!(scan.next().is_none());
        assert!(scan.next().is_none());
    }
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
    assert_eq!(query.source_bytes(), b"r-01\\tK1-003:ignored;");
}

#[test]
fn no_match_is_distinct_from_one_empty_value_and_other_documents() {
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"R-1\\TK1-3:q;").unwrap();
    let target = key(&query, pattern);
    let absent = TmatsDocument::copy_source(b"R-2\\TK1-3:a;").unwrap();
    let empty = TmatsDocument::copy_source(b"R-1\\TK1-3:;").unwrap();
    assert_eq!(
        absent
            .name_candidates(pattern)
            .unwrap()
            .with_exact_key(&target)
            .unwrap()
            .count(),
        0
    );
    let mut scan = empty
        .name_candidates(pattern)
        .unwrap()
        .with_exact_key(&target)
        .unwrap();
    let candidate = scan.next().unwrap();
    assert_eq!(candidate.raw_item().raw_value(), Some(&b""[..]));
    assert_eq!(candidate.physical_ordinal(), 0);
    assert!(scan.next().is_none());
    assert_eq!(absent.source_bytes(), b"R-2\\TK1-3:a;");
}

#[test]
fn exact_filter_preserves_foreign_group_scan_errors_and_continues() {
    let source = b"T-1\\T\xffK1-3:v;R-2\\TK1-3:b;R-1\\TK1-3:a;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let query = TmatsDocument::copy_source(b"R-1\\TK1-3:q;").unwrap();
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let target = key(&query, pattern);
    let mut scan = document
        .name_candidates(pattern)
        .unwrap()
        .with_exact_key(&target)
        .unwrap();
    let failed = scan.next().unwrap();
    assert_eq!(failed.physical_ordinal(), 0);
    assert_eq!(failed.raw_item().raw_bytes(), &source[..13]);
    match failed.matched_name().unwrap_err() {
        NameMatchError::Projection(ProjectionError::NonAsciiByte(span)) => {
            assert_eq!((span.start(), span.len()), (5, 1));
        }
        error => panic!("unexpected matching error {error:?}"),
    }
    let matched = scan.next().unwrap();
    assert_eq!(matched.physical_ordinal(), 2);
    assert_eq!(matched.raw_item().raw_value(), Some(&b"a"[..]));
    assert!(matched.matched_name().is_ok());
    assert!(scan.next().is_none());
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn key_pattern_mismatches_are_typed_refusals_not_empty_queries() {
    let parts = tk1_parts();
    let valid = NamePattern::new(Group::R, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"R-1\\TK1-3:q;").unwrap();
    let target = key(&query, valid);
    let document = TmatsDocument::copy_source(b"R-1\\TK1-3:v;").unwrap();
    // Deliberately unsupported metadata shapes, not standard code definitions.
    let wrong_literal = [NamePartPattern::new(b"TK2", 1).unwrap()];
    let wrong_arity = [NamePartPattern::new(b"TK1", 2).unwrap()];
    let extra_part = [
        NamePartPattern::new(b"TK1", 1).unwrap(),
        NamePartPattern::new(b"X", 0).unwrap(),
    ];
    for pattern in [
        NamePattern::new(Group::T, true, &parts).unwrap(),
        NamePattern::new(Group::R, false, &parts).unwrap(),
        NamePattern::new(Group::R, true, &wrong_literal).unwrap(),
        NamePattern::new(Group::R, true, &wrong_arity).unwrap(),
        NamePattern::new(Group::R, true, &extra_part).unwrap(),
    ] {
        assert_eq!(
            document
                .name_candidates(pattern)
                .unwrap()
                .with_exact_key(&target)
                .unwrap_err(),
            KeyPatternMismatch
        );
    }
    let lowercase_parts = [NamePartPattern::new(b"tk1", 1).unwrap()];
    let lowercase = NamePattern::new(Group::R, true, &lowercase_parts).unwrap();
    let mut scan = document
        .name_candidates(lowercase)
        .unwrap()
        .with_exact_key(&target)
        .unwrap();
    let candidate = scan.next().unwrap();
    assert_eq!(candidate.physical_ordinal(), 0);
    assert!(candidate.matched_name().is_ok());
    assert!(scan.next().is_none());
    assert_eq!(document.source_bytes(), b"R-1\\TK1-3:v;");
}

#[test]
fn exact_identity_never_wraps_above_u64_or_defaults_an_occurrence() {
    let source = b"R-18446744073709551616\\TK1-1:a;R-0\\TK1-1:b;R-18446744073709551617\\TK1-1:c;R-1\\TK1-1:d;R\\TK1-1:e;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for (query, ordinal, value) in [
        (&b"R-0018446744073709551616\\TK1-01:q;"[..], 0, &b"a"[..]),
        (&b"R-18446744073709551617\\TK1-1:q;"[..], 2, &b"c"[..]),
        (&b"R-1\\TK1-1:q;"[..], 3, &b"d"[..]),
    ] {
        let query = TmatsDocument::copy_source(query).unwrap();
        let target = key(&query, pattern);
        let mut scan = document
            .name_candidates(pattern)
            .unwrap()
            .with_exact_key(&target)
            .unwrap();
        let candidate = scan.next().unwrap();
        assert_eq!(candidate.physical_ordinal(), ordinal);
        assert_eq!(candidate.raw_item().raw_value(), Some(value));
        assert!(scan.next().is_none());
    }
}

#[test]
fn source_permutations_keep_exact_repeat_multiplicity() {
    let entries: [&[u8]; 3] = [b"R-1\\TK1-3:a;", b"R-2\\TK1-3:b;", b"R-1\\TK1-3:a;"];
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"R-1\\TK1-3:q;").unwrap();
    let target = key(&query, pattern);
    for (order, ordinals) in [
        ([0, 1, 2], [0, 2]),
        ([0, 2, 1], [0, 1]),
        ([1, 0, 2], [1, 2]),
        ([1, 2, 0], [1, 2]),
        ([2, 0, 1], [0, 1]),
        ([2, 1, 0], [0, 2]),
    ] {
        let bytes: Vec<_> = order
            .iter()
            .flat_map(|&i| entries[i].iter().copied())
            .collect();
        let document = TmatsDocument::copy_source(&bytes).unwrap();
        let mut scan = document
            .name_candidates(pattern)
            .unwrap()
            .with_exact_key(&target)
            .unwrap();
        for ordinal in ordinals {
            let candidate = scan.next().unwrap();
            assert_eq!(candidate.physical_ordinal(), ordinal);
            assert_eq!(candidate.raw_item().raw_bytes(), entries[order[ordinal]]);
        }
        assert!(scan.next().is_none());
        assert_eq!(document.source_bytes(), bytes);
    }
}

#[test]
fn marker_gating_cannot_be_bypassed_to_construct_an_exact_scan() {
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let document = TmatsDocument::copy_source(b"\xef\xbb\xbfR-1\\TK1-3:v;").unwrap();
    let error = document.name_candidates(pattern).unwrap_err();
    assert_eq!((error.span().start(), error.span().len()), (0, 3));
    assert_eq!(document.source_bytes(), b"\xef\xbb\xbfR-1\\TK1-3:v;");
}

#[test]
fn nested_path_order_and_attached_index_positions_are_preserved() {
    // 106-24R1 Ch9 Table 9-7 D-x\MNF\N-y-n-m, p. 9-117.
    let parts = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"D-01\\MNF\\N-01-2-30:q;").unwrap();
    let target = key(&query, pattern);
    let source =
        b"D-1\\MNF\\N-1-2-30:a;D-1\\MNF\\N-12-3-0:b;D-1\\MNF\\N-1-23-0:c;D-1\\MNF\\N-1-2-4:d;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let mut scan = document
        .name_candidates(pattern)
        .unwrap()
        .with_exact_key(&target)
        .unwrap();
    let candidate = scan.next().unwrap();
    assert_eq!(candidate.physical_ordinal(), 0);
    assert_eq!(candidate.raw_item().raw_value(), Some(&b"a"[..]));
    assert!(scan.next().is_none());
    // Unsupported literal order, keeping arity positions unchanged.
    let swapped = [
        NamePartPattern::new(b"N", 0).unwrap(),
        NamePartPattern::new(b"MNF", 3).unwrap(),
    ];
    let unsupported = NamePattern::new(Group::D, true, &swapped).unwrap();
    assert_eq!(
        document
            .name_candidates(unsupported)
            .unwrap()
            .with_exact_key(&target)
            .unwrap_err(),
        KeyPatternMismatch
    );
    assert_eq!(document.source_bytes(), source);
}
