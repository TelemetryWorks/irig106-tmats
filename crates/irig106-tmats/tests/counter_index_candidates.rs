use irig106_tmats::{
    AsciiIndexPosition as P, AsciiNameShape as S, CounterIndexRead as R,
    CounterIndexSelection as Selection, CounterIndexSelectionError as E,
    DiagnosticParentCompatibility as C, DiagnosticParentPrefixRelation as Prefix, Group,
    IndexToken, ManagedBudget, NamePartPattern, NamePattern, ProjectionError, Span, TmatsDocument,
};
fn idx(d: &TmatsDocument) -> IndexToken<'_> {
    d.index_token(Span::new(0, d.source_bytes().len(), d.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}
fn part(i: usize) -> P {
    P::PartIndex { part: 0, index: i }
}
fn wp() -> [NamePartPattern<'static>; 1] {
    [NamePartPattern::new(b"WP", 4).unwrap()]
} // 106-24R1 Table 9-7 p.9-117.

/// Interpretations: INT-035, INT-038, INT-040
#[test]
fn every_physical_region_and_duplicate_keeps_its_literal_ordinal_span_and_value() {
    let raw=b";BROKEN;D-1\\WP-1-1-1-2:a;D-1\\WP-1-1-1-2:;G\\PN:z;D-1\\WP-1-1-1-2:\xff;D-1\\WP-1-1-1-2:a;D-1\\WP-1-1-1-2";
    let d = TmatsDocument::copy_source(raw).unwrap();
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence];
    let selection = Selection::new(pattern, &parents, part(3)).unwrap();
    let qd = TmatsDocument::copy_source(b"01").unwrap();
    let q = idx(&qd);
    let requested = [&q];
    let entries = d
        .counter_index_candidates(selection, &requested)
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 8);
    let expected = [
        (0, 1),
        (1, 7),
        (8, 17),
        (25, 16),
        (41, 7),
        (48, 17),
        (65, 17),
        (82, 14),
    ];
    for (i, (entry, (start, len))) in entries.iter().zip(expected).enumerate() {
        assert_eq!(entry.physical_ordinal(), i);
        assert_eq!(
            entry.raw_item().region().raw_span(),
            Span::new(start, len, raw.len()).unwrap()
        );
        assert_eq!(
            entry.raw_item().raw_bytes().as_ptr(),
            d.source_bytes()[start..].as_ptr()
        );
        match entry.read().unwrap() {
            R::Aligned(e) => {
                assert!([2, 3, 5, 6].contains(&i));
                assert_eq!(e.parent_compatibility(), C::Compatible);
                assert_eq!(e.governed().raw_bytes(), b"2");
            }
            R::Unaligned(p) => assert_eq!(
                p.shape(),
                if i == 4 {
                    S::LiteralMismatch
                } else {
                    S::NoFramedName
                }
            ),
        }
        assert_eq!(entry.prefix_constraint().unwrap(), None);
    }
    assert_eq!(entries[2].raw_item().raw_value(), Some(b"a".as_slice()));
    assert_eq!(entries[3].raw_item().raw_value(), Some(b"".as_slice()));
    assert_eq!(entries[5].raw_item().raw_value(), Some(b"\xff".as_slice()));
    assert_eq!(
        entries[6].raw_item().raw_bytes(),
        entries[2].raw_item().raw_bytes()
    );
    assert_eq!(d.source_bytes(), raw);
    assert_eq!(
        format!("{:?}", entries[2]),
        "CounterIndexCandidate { physical_ordinal: 2, raw_span: Span { start: 8, len: 17 }, read_ok: true, .. }"
    );
}

// INT-039 identical repeats remain separate; WP syntax: 106-24R1 Table 9-7 p.9-117.
#[test]
fn adjacent_identical_items_keep_both_aligned_and_wrong_shape_occurrences() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence];
    let selection = Selection::new(pattern, &parents, part(3)).unwrap();
    let query_source = TmatsDocument::copy_source(b"1").unwrap();
    let query = idx(&query_source);
    let requested = [&query];
    for (raw, spans, aligned) in [
        (
            b";D-1\\WP-1-1-1-2:a;D-1\\WP-1-1-1-2:a;".as_slice(),
            [(1, 17), (18, 17)],
            true,
        ),
        (
            b";D-2\\WP-1-1-1:v;D-2\\WP-1-1-1:v;".as_slice(),
            [(1, 15), (16, 15)],
            false,
        ),
    ] {
        let doc = TmatsDocument::copy_source(raw).unwrap();
        let entries = doc
            .counter_index_candidates(selection, &requested)
            .unwrap()
            .collect::<Vec<_>>();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].physical_ordinal(), 0);
        assert_eq!(entries[0].raw_item().raw_bytes(), b";");
        assert_eq!(
            entries[1].raw_item().raw_bytes(),
            entries[2].raw_item().raw_bytes()
        );
        assert_ne!(
            entries[1].raw_item().raw_bytes().as_ptr(),
            entries[2].raw_item().raw_bytes().as_ptr()
        );
        for (i, (start, len)) in spans.into_iter().enumerate() {
            let entry = &entries[i + 1];
            assert_eq!(entry.physical_ordinal(), i + 1);
            assert_eq!(
                entry.raw_item().region().raw_span(),
                Span::new(start, len, raw.len()).unwrap()
            );
            assert_eq!(
                entry.raw_item().raw_bytes().as_ptr(),
                doc.source_bytes()[start..].as_ptr()
            );
            if aligned {
                assert!(matches!(entry.read(), Ok(R::Aligned(_))));
                assert_eq!(entry.prefix_constraint().unwrap(), None);
            } else {
                assert!(
                    matches!(entry.read(), Ok(R::Unaligned(probe)) if probe.shape() == S::WrongShape)
                );
                assert_eq!(
                    entry.prefix_constraint().unwrap(),
                    Some(Prefix::ExcludedParent {
                        parent: 0,
                        source_span: Span::new(start + 2, 1, raw.len()).unwrap(),
                    })
                );
            }
        }
        assert_eq!(doc.source_bytes(), raw);
    }
}

/// Interpretations: INT-038, INT-040
#[test]
fn proved_prefix_exclusions_survive_wrong_arity_and_damage_without_aligning_slots() {
    let raw=b"D-2\\WP-1-1-1:v;D-2\\W\xff-1-1-1-2:v;T-1\\W\xff-1-1-1-2:v;D-1\\W\xff-1-1-1-2:v;D-1\\WP-1-1-x-2:v;";
    let d = TmatsDocument::copy_source(raw).unwrap();
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence];
    let selection = Selection::new(pattern, &parents, part(3)).unwrap();
    let qd = TmatsDocument::copy_source(b"1").unwrap();
    let q = idx(&qd);
    let requested = [&q];
    let entries = d
        .counter_index_candidates(selection, &requested)
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 5);
    for (i, entry) in entries.iter().enumerate() {
        assert_eq!(entry.physical_ordinal(), i);
        if i < 4 {
            assert!(matches!(entry.read().unwrap(), R::Unaligned(_)));
        }
    }
    assert_eq!(
        entries[0].prefix_constraint().unwrap(),
        Some(Prefix::ExcludedParent {
            parent: 0,
            source_span: Span::new(2, 1, raw.len()).unwrap()
        })
    );
    assert_eq!(
        entries[1].prefix_constraint().unwrap(),
        Some(Prefix::ExcludedParent {
            parent: 0,
            source_span: Span::new(17, 1, raw.len()).unwrap()
        })
    );
    assert_eq!(
        entries[2].prefix_constraint().unwrap(),
        Some(Prefix::ExcludedGroup)
    );
    assert_eq!(
        entries[3].prefix_constraint().unwrap(),
        Some(Prefix::NoContradiction)
    );
    assert_eq!(entries[4].prefix_constraint().unwrap(), None);
}

/// Interpretations: INT-035, INT-040
#[test]
fn no_name_and_unrelated_paths_never_import_eof_prefix_or_presence_wildcards() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence];
    let selection = Selection::new(pattern, &parents, part(3)).unwrap();
    let qd = TmatsDocument::copy_source(b"1").unwrap();
    let q = idx(&qd);
    let requested = [&q];
    for raw in [
        b"D-2\\WP-1-1-1-2".as_slice(),
        b"D-2\\WP-1-1-1-2;",
        b"D-2\\ID:v;",
        b"X:D-1\\WP-1-1-1-2;",
    ] {
        let d = TmatsDocument::copy_source(raw).unwrap();
        let entry = d
            .counter_index_candidates(selection, &requested)
            .unwrap()
            .next()
            .unwrap();
        assert!(matches!(entry.read().unwrap(), R::Unaligned(_)));
        assert_eq!(entry.prefix_constraint().unwrap(), None);
        assert_eq!(entry.raw_item().raw_bytes(), raw);
    }
}

#[test]
fn query_arity_and_markers_refuse_before_even_an_empty_scan() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence];
    let selection = Selection::new(pattern, &parents, part(3)).unwrap();
    let qd = TmatsDocument::copy_source(b"1").unwrap();
    let q = idx(&qd);
    for raw in [b"".as_slice(), b";", b"BROKEN;", b" \t\r\n", b"G\\PN:v;"] {
        let d = TmatsDocument::copy_source(raw).unwrap();
        assert_eq!(
            d.counter_index_candidates(selection, &[]).err(),
            Some(E::ParentArityMismatch {
                expected: 1,
                supplied: 0
            })
        );
        assert_eq!(
            d.counter_index_candidates(selection, &[&q, &q]).err(),
            Some(E::ParentArityMismatch {
                expected: 1,
                supplied: 2
            })
        );
    }
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xff\xfe\0\0",
        b"\xfe\xff",
        b"\0\0\xfe\xff",
    ] {
        let d = TmatsDocument::copy_source(marker).unwrap();
        assert!(matches!(
            d.counter_index_candidates(selection, &[]).err(),
            Some(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))
        ));
    }
    let empty = TmatsDocument::copy_source(b"").unwrap();
    let query = [&q];
    let mut cursor = empty.counter_index_candidates(selection, &query).unwrap();
    assert!(cursor.next().is_none());
    assert!(cursor.next().is_none());
}

/// Interpretations: INT-038, INT-040
#[test]
fn signed_unknown_parent_and_original_source_facts_remain_associated_without_query_retention() {
    let mut budget = ManagedBudget::new(4096);
    let raw = b";D-1\\WP-1-1-x-2:v;";
    let d = TmatsDocument::admit_source(raw, &mut budget).unwrap();
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let before = budget.charged();
    let entry = {
        let parts = wp();
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let selection = Selection::new(pattern, &parents, part(3)).unwrap();
        let qd = TmatsDocument::copy_source(b"01").unwrap();
        let q = idx(&qd);
        let query = [&q, &q, &q, &q];
        let mut scan = d.counter_index_candidates(selection, &query).unwrap();
        assert_eq!(format!("{scan:?}"), "CounterIndexCandidates { .. }");
        assert_eq!(scan.next().unwrap().physical_ordinal(), 0);
        let entry = scan.next().unwrap();
        assert!(scan.next().is_none());
        assert!(scan.next().is_none());
        entry
    };
    assert_eq!(entry.physical_ordinal(), 1);
    let R::Aligned(e) = entry.read().unwrap() else {
        panic!()
    };
    assert_eq!(e.unreadable_parent_count(), 1);
    assert_eq!(e.parent_compatibility(), C::Compatible);
    assert_eq!(
        e.governed().raw_span(),
        Span::new(14, 1, raw.len()).unwrap()
    );
    assert_eq!(
        e.governed().raw_bytes().as_ptr(),
        d.source_bytes()[14..].as_ptr()
    );
    assert_eq!(
        entry.raw_item().raw_bytes().as_ptr(),
        d.source_bytes()[1..].as_ptr()
    );
    assert_eq!(budget.charged(), before);
    assert_eq!(d.source_bytes(), raw);
}

/// Interpretations: INT-040
#[test]
fn independent_scans_are_fused_and_large_payload_never_expands_debug() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let selection = Selection::new(pattern, &[], part(3)).unwrap();
    let mut raw = b"D-1\\WP-1-1-1-2:".to_vec();
    raw.extend(std::iter::repeat_n(0xff, 1 << 20));
    raw.extend_from_slice(b";D-1\\WP-1-1-1-2:;");
    let d = TmatsDocument::copy_source(&raw).unwrap();
    let mut first = d.counter_index_candidates(selection, &[]).unwrap();
    let mut second = d.counter_index_candidates(selection, &[]).unwrap();
    let large = first.next().unwrap();
    assert_eq!(large.physical_ordinal(), 0);
    assert!(format!("{large:?}").len() < 250);
    assert!(format!("{large:#?}").len() < 350);
    assert_eq!(second.next().unwrap().physical_ordinal(), 0);
    let entry = first.next().unwrap();
    assert_eq!(entry.physical_ordinal(), 1);
    assert!(format!("{entry:?}").len() < 250);
    assert!(format!("{entry:#?}").len() < 350);
    assert!(first.next().is_none());
    assert!(first.next().is_none());
    assert_eq!(second.next().unwrap().physical_ordinal(), 1);
    assert!(second.next().is_none());
    assert_eq!(d.source_bytes(), raw);
}
