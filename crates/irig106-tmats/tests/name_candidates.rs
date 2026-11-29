//! Diagnostic candidate prerequisites; no registry, effective value or record use.
use irig106_tmats::{
    Group, NameMatchError, NamePartPattern, NamePattern, ProjectionError, TmatsDocument,
};

fn tk1_parts() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Ch9 Table 9-4 TRACK NUMBER R-x\TK1-n, p. 9-48.
    [NamePartPattern::new(b"TK1", 1).unwrap()]
}

type ExpectedCandidate<'a> = (usize, usize, usize, &'a [u8], &'a [u8], &'a [u8]);

#[test]
fn candidates_keep_literal_ordinals_ranges_duplicates_and_raw_values() {
    let source = b";;R-1\\TK1-3:a;R-2\\TK1-1:;r-01\\tK1-03:\xff;R-1\\TK1-3:a;R-1\\TK1-3";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let expected: [ExpectedCandidate<'_>; 4] = [
        (2, 2, 12, b"a", b"1", b"3"),
        (3, 14, 11, b"", b"2", b"1"),
        (4, 25, 14, b"\xff", b"1", b"3"),
        (5, 39, 12, b"a", b"1", b"3"),
    ];
    for _ in 0..2 {
        let mut scan = document.name_candidates(pattern).unwrap();
        for (ordinal, start, len, value, occurrence, entry) in expected {
            let candidate = scan.next().unwrap();
            assert_eq!(candidate.physical_ordinal(), ordinal);
            assert_eq!(
                format!("{candidate:?}"),
                format!(
                    "NameCandidate {{ physical_ordinal: {ordinal}, raw_span: Span {{ start: {start}, len: {len} }}, matched: true, .. }}"
                )
            );
            let item = candidate.raw_item();
            assert_eq!(item.region().raw_span().start(), start);
            assert_eq!(item.region().raw_span().len(), len);
            assert_eq!(item.raw_bytes(), &source[start..start + len]);
            assert_eq!(
                item.raw_bytes().as_ptr(),
                document.source_bytes()[start..].as_ptr()
            );
            assert_eq!(item.raw_value(), Some(value));
            let name = candidate.matched_name().unwrap();
            assert_eq!(
                name.occurrence()
                    .unwrap()
                    .canonical_digits()
                    .collect::<Vec<_>>(),
                occurrence
            );
            assert_eq!(
                name.segments()[0].indices()[0]
                    .canonical_digits()
                    .collect::<Vec<_>>(),
                entry
            );
        }
        assert!(scan.next().is_none());
        assert!(scan.next().is_none());
    }
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

#[test]
fn value_lookalikes_wrong_group_and_malformed_names_do_not_match() {
    let source = b"COMMENT:R-1\\TK1-3:v;T-1\\TK1-3:v;R-1/TK1-3:v;R-1XTK1-3:v;R-1\\TK1-3-4:v;R-1\\TK1-3\\X:v;R-1\\TK1-3 extra:v;R-1\\TK1-3; R-1\\TK1-3";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    assert_eq!(document.name_candidates(pattern).unwrap().count(), 0);
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn matching_errors_keep_the_raw_item_and_do_not_become_empty_success() {
    let source = b"R-1\\T\xffK1-3:v;R-1\\TK1-3:\xff;R-1\\TK1-3";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let mut scan = document.name_candidates(pattern).unwrap();
    let failed = scan.next().unwrap();
    assert_eq!(failed.physical_ordinal(), 0);
    assert_eq!(
        failed.raw_item().raw_code_name(),
        Some(&b"R-1\\T\xffK1-3"[..])
    );
    match failed.matched_name().unwrap_err() {
        NameMatchError::Projection(ProjectionError::NonAsciiByte(span)) => {
            assert_eq!((span.start(), span.len()), (5, 1));
        }
        error => panic!("unexpected matching error {error:?}"),
    }
    let matched = scan.next().unwrap();
    assert_eq!(matched.physical_ordinal(), 1);
    assert!(matched.matched_name().is_ok());
    assert_eq!(matched.raw_item().raw_value(), Some(&b"\xff"[..]));
    assert!(scan.next().is_none()); // Unterminated suffix cannot fabricate a name.
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn document_marker_blocks_before_iteration_without_removing_raw_access() {
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for (source, len) in [
        (&b"\xef\xbb\xbf"[..], 3),
        (&b"\xfe\xffR-1\\TK1-3:v;"[..], 2),
        (&b"\xff\xfe\0\0"[..], 2),
        (&b"\0\0\xfe\xff"[..], 4),
    ] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let error = document.name_candidates(pattern).unwrap_err();
        assert_eq!((error.span().start(), error.span().len()), (0, len));
        assert_eq!(document.source_bytes(), source);
    }
}

#[test]
fn name_projection_keeps_character_findings_and_canonical_index_evidence() {
    let source = b" \tr\r\n-01\\tK1-0\0\x003:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let candidate = document.name_candidates(pattern).unwrap().next().unwrap();
    let name = candidate.matched_name().unwrap();
    assert_eq!(
        name.occurrence()
            .unwrap()
            .canonical_digits()
            .collect::<Vec<_>>(),
        b"1"
    );
    assert_eq!(
        name.segments()[0].indices()[0]
            .canonical_digits()
            .collect::<Vec<_>>(),
        b"3"
    );
    assert_eq!(name.noncanonical_findings().count(), 2);
    assert!(document.character_findings().count() > 0);
    assert_eq!(
        candidate.raw_item().raw_code_name(),
        Some(&source[..source.len() - 3])
    );
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn candidate_order_follows_source_permutations_and_scope_is_document_local() {
    let entries: [&[u8]; 3] = [b"R-2\\TK1-9:a;", b"R-1\\TK1-3:b;", b"R-2\\TK1-9:a;"];
    let parts = tk1_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let bytes: Vec<_> = order
            .iter()
            .flat_map(|&i| entries[i].iter().copied())
            .collect();
        let document = TmatsDocument::copy_source(&bytes).unwrap();
        let candidates: Vec<_> = document.name_candidates(pattern).unwrap().collect();
        assert_eq!(candidates.len(), 3);
        for (ordinal, &index) in order.iter().enumerate() {
            assert_eq!(candidates[ordinal].physical_ordinal(), ordinal);
            assert_eq!(candidates[ordinal].raw_item().raw_bytes(), entries[index]);
        }
        let other = TmatsDocument::copy_source(b"G\\PN:other;").unwrap();
        assert_eq!(other.name_candidates(pattern).unwrap().count(), 0);
        assert_eq!(document.source_bytes(), bytes);
    }
}

#[test]
fn foreign_group_high_bytes_remain_errors_in_every_scan() {
    let source = b"T-1\\T\xffK1-3:v;G\\P\xffN:v;\xffX:v;R-1\\TK1-3:a;G\\PN:b;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let r_parts = tk1_parts();
    // 106-24R1 Ch9 Table 9-2 PROGRAM NAME G\PN, p. 9-10.
    let g_parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let patterns = [
        (NamePattern::new(Group::R, true, &r_parts).unwrap(), 3),
        (NamePattern::new(Group::G, false, &g_parts).unwrap(), 4),
    ];
    for (pattern, matched_ordinal) in patterns {
        let mut scan = document.name_candidates(pattern).unwrap();
        let expected_errors = [(0, 0, 13, 5), (1, 13, 8, 16), (2, 21, 5, 21)];
        for (ordinal, start, len, high_byte) in expected_errors {
            let candidate = scan.next().unwrap();
            assert_eq!(candidate.physical_ordinal(), ordinal);
            assert_eq!(
                candidate.raw_item().raw_bytes(),
                &source[start..start + len]
            );
            match candidate.matched_name().unwrap_err() {
                NameMatchError::Projection(ProjectionError::NonAsciiByte(span)) => {
                    assert_eq!((span.start(), span.len()), (high_byte, 1));
                }
                error => panic!("unexpected matching error {error:?}"),
            }
        }
        let matched = scan.next().unwrap();
        assert_eq!(matched.physical_ordinal(), matched_ordinal);
        assert!(matched.matched_name().is_ok());
        assert!(scan.next().is_none());
        assert!(scan.next().is_none());
    }
    assert_eq!(document.source_bytes(), source);
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}
