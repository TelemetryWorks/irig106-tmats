//! INT-038 pair relation only; no duplicate grouping or record qualification.
use irig106_tmats::{
    Group, IndexSpellingRelation, NameMatch, NamePartPattern, NamePattern, TmatsDocument,
};
fn name<'d>(document: &'d TmatsDocument, pattern: NamePattern<'_>) -> NameMatch<'d> {
    document
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap()
}

#[test]
fn pair_matrix_uses_literal_key_and_raw_tuple_classes() {
    // 106-24R1 Ch9 Table 9-7 D-x\MN-y-n, p. 9-115.
    let parts = [NamePartPattern::new(b"MN", 2).unwrap()];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let sources: [&[u8]; 10] = [
        b"D-1\\MN-1-2:a;",
        b"d-1\\mn-1-2:other;",
        b"D-01\\MN-001-02:a;",
        b"D-01\\MN-001-02:a;",
        b"D-1\\MN-1\r\n-2:a;",
        b"D-2\\MN-1-2:a;",
        b"D-1\\MN-2-1:a;",
        b"D-1\\MN-1-23:a;",
        b"D-1\\MN-12-3:a;",
        b"D-1\\MN-1-2:\xff;",
    ];
    // Independently assigned full canonical key / ORIGINAL tuple classes.
    let classes = [
        (0, 0),
        (0, 0),
        (0, 1),
        (0, 1),
        (0, 2),
        (1, 3),
        (2, 4),
        (3, 5),
        (4, 6),
        (0, 0),
    ];
    let documents: Vec<_> = sources
        .iter()
        .map(|s| TmatsDocument::copy_source(s).unwrap())
        .collect();
    let names: Vec<_> = documents.iter().map(|d| name(d, pattern)).collect();
    for (i, left) in names.iter().enumerate() {
        for (j, right) in names.iter().enumerate() {
            let expected = if classes[i].0 != classes[j].0 {
                IndexSpellingRelation::DifferentCanonicalKeys
            } else if classes[i].1 == classes[j].1 {
                IndexSpellingRelation::SameTuple
            } else {
                IndexSpellingRelation::DistinctTuples
            };
            assert_eq!(
                left.compare_index_spellings(right),
                expected,
                "pair {i}/{j}"
            );
        }
    }
    for (document, source) in documents.iter().zip(sources) {
        assert_eq!(document.source_bytes(), source);
        let mut replay = Vec::new();
        document.write_to(&mut replay).unwrap();
        assert_eq!(replay, source);
    }
}

#[test]
fn raw_tuple_keeps_order_original_spans_and_borrowed_bytes() {
    // 106-24R1 Ch9 Table 9-7 D-x\MNF\N-y-n-m, p. 9-117.
    let source = b"D-01\\MNF\\N-002-3-0004:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let matched = name(&document, pattern);
    for _ in 0..2 {
        let mut tuple = matched.raw_index_spellings();
        for (start, end, bytes) in [
            (2, 4, &b"01"[..]),
            (11, 14, &b"002"[..]),
            (15, 16, &b"3"[..]),
            (17, 21, &b"0004"[..]),
        ] {
            let got = tuple.next().unwrap();
            assert_eq!(got, bytes);
            assert_eq!(got, &source[start..end]);
            assert_eq!(got.as_ptr(), document.source_bytes()[start..].as_ptr());
        }
        assert!(tuple.next().is_none());
    }
    assert_eq!(matched.noncanonical_findings().count(), 3);
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn index_controls_are_spelling_but_name_layout_is_not_a_tuple_member() {
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let plain = TmatsDocument::copy_source(b"R-10\\TK1-0:a;").unwrap();
    let control = TmatsDocument::copy_source(b"R-1\r\n0\\TK1-0:a;").unwrap();
    let layout = TmatsDocument::copy_source(b"\r\n r-10\\tk1-0 \t:other;").unwrap();
    let plain_name = name(&plain, pattern);
    let control_name = name(&control, pattern);
    let layout_name = name(&layout, pattern);
    assert_eq!(
        control_name.raw_index_spellings().collect::<Vec<_>>(),
        [&b"1\r\n0"[..], &b"0"[..]]
    );
    assert_eq!(
        plain_name.compare_index_spellings(&control_name),
        IndexSpellingRelation::DistinctTuples
    );
    assert_eq!(
        plain_name.compare_index_spellings(&layout_name),
        IndexSpellingRelation::SameTuple
    );
    assert_eq!(control_name.noncanonical_findings().count(), 0);
    assert!(control.character_findings().count() > 0);
    assert_eq!(control.source_bytes(), b"R-1\r\n0\\TK1-0:a;");
    assert_eq!(layout.source_bytes(), b"\r\n r-10\\tk1-0 \t:other;");
}

#[test]
fn no_index_keys_and_literal_digits_are_not_false_tuple_collisions() {
    // G\PN / G\106 / G\TA: 106-24R1 Table 9-2 p. 9-10.
    // H\TA: section 9.5.12 p. 9-171 / approved INT-006.
    let pn_parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let edition_parts = [NamePartPattern::new(b"106", 0).unwrap()];
    let ta_parts = [NamePartPattern::new(b"TA", 0).unwrap()];
    let pn = NamePattern::new(Group::G, false, &pn_parts).unwrap();
    let edition = NamePattern::new(Group::G, false, &edition_parts).unwrap();
    let g_ta = NamePattern::new(Group::G, false, &ta_parts).unwrap();
    let h_ta = NamePattern::new(Group::H, false, &ta_parts).unwrap();
    let a = TmatsDocument::copy_source(b"G\\PN:a;").unwrap();
    let b = TmatsDocument::copy_source(b"g\\pn:b;").unwrap();
    let c = TmatsDocument::copy_source(b"G\\106:24;").unwrap();
    let g = TmatsDocument::copy_source(b"G\\TA:tank;").unwrap();
    let h = TmatsDocument::copy_source(b"H\\TA:tank;").unwrap();
    let first = name(&a, pn);
    let second = name(&b, pn);
    let year = name(&c, edition);
    assert_eq!(first.raw_index_spellings().count(), 0);
    assert_eq!(year.raw_index_spellings().count(), 0);
    assert_eq!(
        first.compare_index_spellings(&second),
        IndexSpellingRelation::SameTuple
    );
    assert_eq!(
        first.compare_index_spellings(&year),
        IndexSpellingRelation::DifferentCanonicalKeys
    );
    assert_eq!(
        name(&g, g_ta).compare_index_spellings(&name(&h, h_ta)),
        IndexSpellingRelation::DifferentCanonicalKeys
    );
}

#[test]
fn large_index_identity_and_raw_zero_spellings_remain_separate() {
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for (plain, padded, unequal) in [
        (
            &b"R-18446744073709551616\\TK1-1:a;"[..],
            &b"R-0018446744073709551616\\TK1-1:a;"[..],
            &b"R-0\\TK1-1:a;"[..],
        ),
        (
            &b"R-1\\TK1-1234567890123456789012345678901234567890:a;"[..],
            &b"R-1\\TK1-001234567890123456789012345678901234567890:a;"[..],
            &b"R-1\\TK1-1:a;"[..],
        ),
    ] {
        let a = TmatsDocument::copy_source(plain).unwrap();
        let b = TmatsDocument::copy_source(padded).unwrap();
        let c = TmatsDocument::copy_source(unequal).unwrap();
        let first = name(&a, pattern);
        assert_eq!(
            first.compare_index_spellings(&name(&b, pattern)),
            IndexSpellingRelation::DistinctTuples
        );
        assert_eq!(
            first.compare_index_spellings(&name(&c, pattern)),
            IndexSpellingRelation::DifferentCanonicalKeys
        );
        assert_eq!(a.source_bytes(), plain);
        assert_eq!(b.source_bytes(), padded);
    }
}

#[test]
fn raw_tuple_boundaries_survive_all_zero_spellings() {
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let a = TmatsDocument::copy_source(b"R-00\\TK1-0:a;").unwrap();
    let b = TmatsDocument::copy_source(b"R-0\\TK1-00:a;").unwrap();
    let left = name(&a, pattern);
    let right = name(&b, pattern);
    assert_eq!(left, right); // Both canonical keys have occurrence/index zero.
    assert_eq!(
        left.raw_index_spellings().collect::<Vec<_>>(),
        [&b"00"[..], &b"0"[..]]
    );
    assert_eq!(
        right.raw_index_spellings().collect::<Vec<_>>(),
        [&b"0"[..], &b"00"[..]]
    );
    assert_eq!(
        left.compare_index_spellings(&right),
        IndexSpellingRelation::DistinctTuples
    );
}

#[test]
fn equal_length_index_spellings_compare_bytes_not_lengths() {
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let padded = TmatsDocument::copy_source(b"R-0010\\TK1-1:a;").unwrap();
    let control = TmatsDocument::copy_source(b"R-1\r\n0\\TK1-1:a;").unwrap();
    let left = name(&padded, pattern);
    let right = name(&control, pattern);
    assert_eq!(left, right); // Canonical occurrence 10, entry 1.
    assert_eq!(
        left.raw_index_spellings().collect::<Vec<_>>(),
        [&b"0010"[..], &b"1"[..]]
    );
    assert_eq!(
        right.raw_index_spellings().collect::<Vec<_>>(),
        [&b"1\r\n0"[..], &b"1"[..]]
    );
    assert_eq!(
        left.compare_index_spellings(&right),
        IndexSpellingRelation::DistinctTuples
    );
    assert_eq!(
        right.compare_index_spellings(&left),
        IndexSpellingRelation::DistinctTuples
    );
    assert_eq!(padded.source_bytes(), b"R-0010\\TK1-1:a;");
    assert_eq!(control.source_bytes(), b"R-1\r\n0\\TK1-1:a;");
}
