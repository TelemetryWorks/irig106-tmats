use irig106_tmats::{Group, ManagedBudget, NamePartPattern, NamePattern, TmatsDocument};
fn parts() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Ch9 Table 9-4 R-x\TK1-n p. 9-48.
    [NamePartPattern::new(b"TK1", 1).unwrap()]
}
/// Requirements: L3-READ-029
/// Interpretations: INT-038
#[test]
fn collision_lists_every_original_occurrence_with_exact_locations() {
    let raw = b";R-1\\TK1-3:a;T-1\\T\xffK1-3:v;R-2\\TK1-3:b;r-01\\tK1-03:;R-1\\TK1-3:a;R-002\\TK1-3:\xff;";
    let document = TmatsDocument::copy_source(raw).unwrap();
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let mut budget = ManagedBudget::default();
    let collection = document
        .admit_name_candidates(pattern, &mut budget)
        .unwrap();
    let charged = budget.charged();
    let mut findings = collection.index_spelling_collisions();
    assert_eq!(format!("{findings:?}"), "IndexSpellingCollisions { .. }");
    let first = findings.next().unwrap();
    assert_eq!(format!("{first:?}"), "IndexSpellingCollision { .. }");
    // Literal original item ordinals and whole name spans, not envelopes.
    assert_eq!(
        first
            .members()
            .map(|c| c.physical_ordinal())
            .collect::<Vec<_>>(),
        [1, 4, 5]
    );
    assert_eq!(
        first
            .locations()
            .map(|s| (s.start(), s.len()))
            .collect::<Vec<_>>(),
        [(1, 9), (38, 11), (51, 9)]
    );
    assert_eq!(
        first
            .members()
            .map(|c| c.matched_name().unwrap().noncanonical_findings().count())
            .collect::<Vec<_>>(),
        [0, 2, 0]
    );
    let members = first.members().collect::<Vec<_>>();
    assert_eq!(
        members
            .iter()
            .map(|c| c.raw_item().raw_value().unwrap())
            .collect::<Vec<_>>(),
        [&b"a"[..], &b""[..], &b"a"[..]]
    );
    for member in members {
        let start = member.raw_item().region().raw_span().start();
        assert_eq!(
            member.raw_item().raw_bytes().as_ptr(),
            document.source_bytes()[start..].as_ptr()
        );
    }
    let second = findings.next().unwrap();
    assert_eq!(
        second
            .members()
            .map(|c| c.physical_ordinal())
            .collect::<Vec<_>>(),
        [3, 6]
    );
    assert_eq!(
        second
            .locations()
            .map(|s| (s.start(), s.len()))
            .collect::<Vec<_>>(),
        [(26, 9), (63, 11)]
    );
    assert!(findings.next().is_none());
    assert!(findings.next().is_none());
    // The foreign-name error remains separately observable, never a key.
    assert!(collection.entries()[1].matched_name().is_err());
    assert_eq!(first.members().count(), 3); // repeat/partial traversal never drains
    assert_eq!(budget.charged(), charged);
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, raw);
}

fn groups(
    raw: &[u8],
    group: Group,
    occurrence: bool,
    parts: &[NamePartPattern<'_>],
) -> Vec<Vec<usize>> {
    let document = TmatsDocument::copy_source(raw).unwrap();
    let pattern = NamePattern::new(group, occurrence, parts).unwrap();
    let mut budget = ManagedBudget::default();
    let collection = document
        .admit_name_candidates(pattern, &mut budget)
        .unwrap();
    collection
        .index_spelling_collisions()
        .map(|finding| finding.members().map(|c| c.physical_ordinal()).collect())
        .collect()
}
/// Requirements: L3-READ-029
/// Interpretations: INT-038
#[test]
fn one_tuple_case_values_layout_and_unprojectable_names_do_not_trigger() {
    let parts = parts();
    for raw in [
        &b""[..],
        b"R-1\\TK1-3:a;R-1\\TK1-3:a;",
        b"R-01\\TK1-03:a;r-01\\tK1-03:b;",
        b" R-1\\TK1-3 :a;\tR-1\\TK1-3\r\n:b;",
        b"T-1\\TK1-3:v;R-1\\TK1-3:a;R-1\\T\xffK1-3:x;R-01\\TK1-03",
    ] {
        assert!(groups(raw, Group::R, true, &parts).is_empty());
    }
    // G\106 Table 9-2 p. 9-10: digit literal is not an index.
    let literal = [NamePartPattern::new(b"106", 0).unwrap()];
    assert!(groups(b"G\\106:24;g\\106:04;", Group::G, false, &literal).is_empty());
}
/// Requirements: L3-READ-029
/// Interpretations: INT-038
#[test]
fn controls_equal_length_spellings_large_keys_and_tuple_boundaries_stay_distinct() {
    let parts = parts();
    assert_eq!(
        groups(
            b"R-0010\\TK1-1:a;R-1\r\n0\\TK1-1:b;R-0010\\TK1-1:a;",
            Group::R,
            true,
            &parts
        ),
        [vec![0, 1, 2]]
    );
    assert_eq!(groups(b"R-18446744073709551616\\TK1-1:a;R-0\\TK1-1:b;R-018446744073709551616\\TK1-1:c;R-1\\TK1-1:d;R-18446744073709551617\\TK1-1:e;", Group::R, true, &parts), [vec![0, 2]]);
    assert_eq!(
        groups(b"R-00\\TK1-0:a;R-0\\TK1-00:b;", Group::R, true, &parts),
        [vec![0, 1]]
    );
    // Table 9-7 D-x\MN-y-n p. 9-115: index positions are not a flattened string.
    let nested = [NamePartPattern::new(b"MN", 2).unwrap()];
    assert_eq!(
        groups(
            b"D-1\\MN-1-23:a;D-01\\MN-01-023:b;D-1\\MN-12-3:c;D-1\\MN-23-1:d;",
            Group::D,
            true,
            &nested
        ),
        [vec![0, 1]]
    );
}
/// Requirements: L3-READ-029
/// Interpretations: INT-038
#[test]
fn permutations_keep_all_repeats_and_document_scope_is_never_extended() {
    let parts = parts();
    let items: [&[u8]; 3] = [b"R-1\\TK1-3:a;", b"R-01\\TK1-03:b;", b"R-1\\TK1-3:a;"];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let raw = order
            .iter()
            .flat_map(|i| items[*i].iter().copied())
            .collect::<Vec<_>>();
        assert_eq!(groups(&raw, Group::R, true, &parts), [vec![0, 1, 2]]);
    }
    assert!(groups(items[0], Group::R, true, &parts).is_empty());
    assert!(groups(items[1], Group::R, true, &parts).is_empty());
}
