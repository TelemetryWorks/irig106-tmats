use irig106_tmats::{
    DefinitionCardinality as C, Group, ManagedBudget, NamePartPattern, NamePattern,
    ScalarDuplicateRefusal as E, TmatsDocument,
};

/// Requirements: L3-READ-031
/// Interpretations: INT-038, INT-039
#[test]
fn identical_empty_and_invalid_values_are_all_located_without_a_winner() {
    // PROGRAM NAME G\PN, 106-24R1 Table 9-2 p.9-10; scalar under INT-039.
    let parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let pattern = NamePattern::new(Group::G, false, &parts).unwrap();
    let source = b";G\\PN:a;T-1\\T\xffK1-3:v;g\\pn:;G\\PN:\xff;G\\PN:a;";
    let mut budget = ManagedBudget::default();
    let document = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let candidates = document
        .admit_name_candidates(pattern, &mut budget)
        .unwrap();
    let before = budget.charged();
    let mut groups = candidates.scalar_duplicates(C::SingleEntry).unwrap();
    assert_eq!(format!("{groups:?}"), "ScalarDuplicates { .. }");
    let group = groups.next().unwrap();
    assert_eq!(format!("{group:?}"), "ScalarDuplicate { .. }");
    assert_eq!(
        group
            .members()
            .map(|c| c.physical_ordinal())
            .collect::<Vec<_>>(),
        [1, 3, 4, 5]
    );
    assert_eq!(
        group
            .locations()
            .map(|s| (s.start(), s.len()))
            .collect::<Vec<_>>(),
        [(1, 4), (21, 4), (27, 4), (34, 4)]
    );
    assert_eq!(
        group
            .members()
            .map(|c| c.raw_item().raw_value().unwrap())
            .collect::<Vec<_>>(),
        [&b"a"[..], &b""[..], &b"\xff"[..], &b"a"[..]]
    );
    for member in group.members() {
        let raw = member.raw_item();
        assert_eq!(
            raw.raw_bytes().as_ptr(),
            document.source_bytes()[raw.region().raw_span().start()..].as_ptr()
        );
    }
    assert!(groups.next().is_none());
    assert!(groups.next().is_none());
    assert_eq!(group.members().count(), 4);
    assert_eq!(group.members().count(), 4);
    assert_eq!(candidates.entries().len(), 5);
    assert!(candidates.entries()[1].matched_name().is_err());
    assert_eq!(budget.charged(), before);
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

/// Requirements: L3-READ-031
/// Interpretations: INT-038, INT-039
#[test]
fn each_numbered_slot_is_separate_with_all_repeats_in_source_order() {
    // R-x\TK1-n, 106-24R1 Table 9-4 p.9-48; one scalar track/channel ID per slot.
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let source =
        b"R-1\\TK1-3:a;R-2\\TK1-3:b;r-01\\tk1-003:c;R-1\\TK1-3:a;R-2\\TK1-3:b;R-1\\TK1-4:d;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let mut budget = ManagedBudget::default();
    let candidates = doc.admit_name_candidates(pattern, &mut budget).unwrap();
    let groups = candidates
        .scalar_duplicates(C::SingleEntry)
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(groups.len(), 2);
    assert_eq!(
        groups[0]
            .members()
            .map(|c| c.physical_ordinal())
            .collect::<Vec<_>>(),
        [0, 2, 3]
    );
    assert_eq!(
        groups[1]
            .members()
            .map(|c| c.physical_ordinal())
            .collect::<Vec<_>>(),
        [1, 4]
    );
    assert_eq!(candidates.index_spelling_collisions().count(), 1);
    assert_eq!(
        groups[0]
            .members()
            .map(|c| c.matched_name().unwrap().noncanonical_findings().count())
            .collect::<Vec<_>>(),
        [0, 2, 0]
    );
}

/// Interpretations: INT-039
#[test]
fn cardinality_is_explicit_and_group_com_is_not_a_comment_collection() {
    // COMMENTS G\COM, Table 9-2 p.9-13, and R-x\COM Table 9-4 p.9-84.
    for (group, occurrence, source) in [
        (
            Group::G,
            false,
            &b"G\\COM:one;G\\COM:two;COMMENT:standalone;COMMENT:again;"[..],
        ),
        (
            Group::R,
            true,
            &b"R-1\\COM:one;R-1\\COM:two;COMMENT:standalone;COMMENT:again;"[..],
        ),
    ] {
        let parts = [NamePartPattern::new(b"COM", 0).unwrap()];
        let p = NamePattern::new(group, occurrence, &parts).unwrap();
        let d = TmatsDocument::copy_source(source).unwrap();
        let mut budget = ManagedBudget::default();
        let entries = d.admit_name_candidates(p, &mut budget).unwrap();
        assert_eq!(entries.entries().len(), 2);
        assert_eq!(
            entries.scalar_duplicates(C::Unreviewed).unwrap_err(),
            E::UnreviewedCardinality
        );
        assert_eq!(
            entries.scalar_duplicates(C::OrderedCollection).unwrap_err(),
            E::OrderedCollection
        );
        assert_eq!(
            entries
                .scalar_duplicates(C::SingleEntry)
                .unwrap()
                .next()
                .unwrap()
                .members()
                .count(),
            2
        );
        // No call remembers the scalar choice or changes the raw collection.
        assert_eq!(
            entries.scalar_duplicates(C::Unreviewed).unwrap_err(),
            E::UnreviewedCardinality
        );
        assert_eq!(
            d.raw_items()
                .filter(|i| i.is_standalone_comment() == Ok(true))
                .count(),
            2
        );
        assert_eq!(d.source_bytes(), source);
    }
}

/// Requirements: L3-READ-031
/// Interpretations: INT-039
#[test]
fn all_six_orders_keep_equal_repeats_without_value_selection() {
    let parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let p = NamePattern::new(Group::G, false, &parts).unwrap();
    let chunks = [&b"G\\PN:a;"[..], &b"G\\PN:a;"[..], &b"g\\pn:\xff;"[..]];
    let values = [&b"a"[..], &b"a"[..], &b"\xff"[..]];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let source = order
            .iter()
            .flat_map(|&i| chunks[i].iter().copied())
            .collect::<Vec<_>>();
        let d = TmatsDocument::copy_source(&source).unwrap();
        let mut budget = ManagedBudget::default();
        let c = d.admit_name_candidates(p, &mut budget).unwrap();
        let mut groups = c.scalar_duplicates(C::SingleEntry).unwrap();
        let group = groups.next().unwrap();
        assert_eq!(
            group
                .members()
                .map(|c| c.physical_ordinal())
                .collect::<Vec<_>>(),
            [0, 1, 2]
        );
        assert_eq!(
            group
                .locations()
                .map(|s| (s.start(), s.len()))
                .collect::<Vec<_>>(),
            [(0, 4), (7, 4), (14, 4)]
        );
        assert_eq!(
            group
                .members()
                .map(|c| c.raw_item().raw_value().unwrap())
                .collect::<Vec<_>>(),
            order.map(|i| values[i])
        );
        assert!(groups.next().is_none());
        assert_eq!(c.index_spelling_collisions().count(), 0); // duplicates need no spelling difference
        let mut replay = Vec::new();
        d.write_to(&mut replay).unwrap();
        assert_eq!(replay, source);
    }
}

/// Interpretations: INT-038, INT-039
#[test]
fn nested_tuple_positions_and_above_u64_identities_are_never_flattened_or_narrowed() {
    // D-x\MN-y-n: 106-24R1 Table 9-7 p.9-117; approved #86 key oracle.
    let parts = [NamePartPattern::new(b"MN", 2).unwrap()];
    let p = NamePattern::new(Group::D, true, &parts).unwrap();
    let raw=b"D-1\\MN-1-23:a;D-1\\MN-12-3:b;D-01\\MN-01-023:c;D-18446744073709551616\\MN-1-2:d;D-0\\MN-1-2:e;D-018446744073709551616\\MN-01-02:f;D-18446744073709551617\\MN-1-2:g;D-1\\MN-23-1:h;";
    let d = TmatsDocument::copy_source(raw).unwrap();
    let mut budget = ManagedBudget::default();
    let c = d.admit_name_candidates(p, &mut budget).unwrap();
    assert_eq!(
        c.scalar_duplicates(C::SingleEntry)
            .unwrap()
            .map(|g| g
                .members()
                .map(|c| c.physical_ordinal())
                .collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [vec![0, 2], vec![3, 5]]
    );
    assert_eq!(c.index_spelling_collisions().count(), 2);
    assert_eq!(d.source_bytes(), raw);
}

/// Interpretations: INT-039
#[test]
fn empty_singleton_and_error_only_scans_do_not_infer_scalar_uniqueness() {
    let parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let p = NamePattern::new(Group::G, false, &parts).unwrap();
    for (source, entries, errors) in [
        (&b""[..], 0, 0),
        (&b"G\\PN:v;"[..], 1, 0),
        (&b"G\\P\xffN:v;"[..], 1, 1),
        (&b"G\\P\xffN:v;G\\PN:v;"[..], 2, 1),
    ] {
        let d = TmatsDocument::copy_source(source).unwrap();
        let mut budget = ManagedBudget::default();
        let c = d.admit_name_candidates(p, &mut budget).unwrap();
        let before = budget.charged();
        let mut scan = c.scalar_duplicates(C::SingleEntry).unwrap();
        fn fused<T: std::iter::FusedIterator>(_: &T) {}
        fused(&scan);
        assert!(scan.next().is_none());
        assert!(scan.next().is_none());
        assert_eq!(c.entries().len(), entries);
        assert_eq!(
            c.entries()
                .iter()
                .filter(|c| c.matched_name().is_err())
                .count(),
            errors
        );
        // Request classification stays explicit even with no data or only errors.
        assert_eq!(
            c.scalar_duplicates(C::Unreviewed).unwrap_err(),
            E::UnreviewedCardinality
        );
        assert_eq!(
            c.scalar_duplicates(C::OrderedCollection).unwrap_err(),
            E::OrderedCollection
        );
        assert_eq!(budget.charged(), before);
    }
}

/// Requirements: L3-READ-031
/// Interpretations: INT-039
#[test]
fn errors_before_and_between_distinct_duplicate_groups_never_stop_the_scan() {
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let p = NamePattern::new(Group::R, true, &parts).unwrap();
    let raw =
        b"T-1\\T\xffK1-3:e;R-1\\TK1-3:a;R-2\\TK1-3:b;T-1\\T\xffK1-3:e;R-1\\TK1-3:a;R-2\\TK1-3:b;";
    let d = TmatsDocument::copy_source(raw).unwrap();
    let mut budget = ManagedBudget::default();
    let c = d.admit_name_candidates(p, &mut budget).unwrap();
    let mut scan = c.scalar_duplicates(C::SingleEntry).unwrap();
    let first = scan.next().unwrap();
    assert_eq!(
        first
            .members()
            .map(|c| c.physical_ordinal())
            .collect::<Vec<_>>(),
        [1, 4]
    );
    assert_eq!(first.members().take(1).count(), 1);
    assert_eq!(first.members().count(), 2); // partial traversal never drains it
    let second = scan.next().unwrap();
    assert_eq!(
        second
            .members()
            .map(|c| c.physical_ordinal())
            .collect::<Vec<_>>(),
        [2, 5]
    );
    assert!(scan.next().is_none());
    assert!(scan.next().is_none());
    assert_eq!(
        c.entries()
            .iter()
            .filter(|c| c.matched_name().is_err())
            .map(|c| c.physical_ordinal())
            .collect::<Vec<_>>(),
        [0, 3]
    );
    assert_eq!(d.source_bytes(), raw);
}
