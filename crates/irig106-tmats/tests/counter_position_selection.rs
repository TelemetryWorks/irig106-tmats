use irig106_tmats::{
    AsciiIndexPosition as P, AsciiNameShape as S, CounterIndexRead as R,
    CounterIndexSelection as Selection, CounterIndexSelectionError as E,
    DiagnosticParentCompatibility as C, Group, IndexToken, ManagedBudget, NamePartPattern,
    NamePattern, ProjectionError, Span, TmatsDocument,
};
fn idx(d: &TmatsDocument) -> IndexToken<'_> {
    d.index_token(Span::new(0, d.source_bytes().len(), d.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}
fn wp() -> [NamePartPattern<'static>; 1] {
    [NamePartPattern::new(b"WP", 4).unwrap()]
} // 106-24R1 Table 9-7 p.9-117.
fn p(i: usize) -> P {
    P::PartIndex { part: 0, index: i }
}

/// Interpretations: INT-038, INT-040
#[test]
fn signed_unknown_parent_never_borrows_the_governed_index() {
    let raw = b"D-1\\WP-1-1-x-2:v;";
    let d = TmatsDocument::copy_source(raw).unwrap();
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence, p(0), p(1), p(2)];
    let selection = Selection::new(pattern, &parents, p(3)).unwrap();
    assert_eq!(selection.parent_positions().as_ptr(), parents.as_ptr());
    assert_eq!(selection.governed_position(), p(3));
    let docs = [b"01".as_slice(), b"2"].map(|r| TmatsDocument::copy_source(r).unwrap());
    let one = idx(&docs[0]);
    let two = idx(&docs[1]);
    for m in [&one, &two] {
        let read = d
            .raw_items()
            .next()
            .unwrap()
            .select_counter_indices(&selection, &[&one, &one, &one, m])
            .unwrap();
        let R::Aligned(e) = read else {
            panic!("unaligned")
        };
        assert_eq!(e.parent_compatibility(), C::Compatible);
        assert_eq!(e.unreadable_parent_count(), 1);
        assert_eq!(
            format!("{e:?}"),
            "CounterIndexEvidence { raw_span: Span { start: 0, len: 17 }, parent_count: 4, unreadable_parents: 1, parent_compatibility: Compatible, .. }"
        );
        let slots = e.parent_slots().collect::<Result<Vec<_>, _>>().unwrap();
        let expected = [
            (P::Occurrence, 2, b"1".as_slice()),
            (p(0), 7, b"1"),
            (p(1), 9, b"1"),
            (p(2), 11, b"x"),
        ];
        for (slot, (position, start, bytes)) in slots.iter().zip(expected) {
            assert_eq!(slot.position(), position);
            assert_eq!(
                slot.raw_span(),
                Span::new(start, bytes.len(), raw.len()).unwrap()
            );
            assert_eq!(slot.raw_bytes(), bytes);
            assert_eq!(
                slot.raw_bytes().as_ptr(),
                d.source_bytes()[start..].as_ptr()
            );
        }
        assert_eq!(slots.len(), 4);
        assert!(slots[3].token().is_none());
        assert_eq!(e.governed().position(), p(3));
        assert_eq!(e.governed().raw_bytes(), b"2");
        assert_eq!(
            e.governed().raw_bytes().as_ptr(),
            d.source_bytes()[13..].as_ptr()
        );
        assert_eq!(
            e.governed().raw_span(),
            Span::new(13, 1, raw.len()).unwrap()
        );
        assert_eq!(e.raw_span(), Span::new(0, raw.len(), raw.len()).unwrap());
        assert_eq!(e.name_span(), Span::new(0, 14, raw.len()).unwrap());
        assert_eq!(e.raw_bytes(), raw);
        let mut slots = e.parent_slots();
        for _ in 0..4 {
            assert!(slots.next().unwrap().is_ok());
        }
        assert!(slots.next().is_none());
        assert!(slots.next().is_none());
    }
    let R::Aligned(e) = d
        .raw_items()
        .next()
        .unwrap()
        .select_counter_indices(&selection, &[&two, &one, &one, &one])
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(e.parent_compatibility(), C::Contradictory { position: 0 });
    assert_eq!(e.unreadable_parent_count(), 1);
    assert_eq!(d.source_bytes(), raw);
}

/// Interpretations: INT-038, INT-040
#[test]
fn explicit_reordered_nonlast_and_repeated_positions_are_not_guessed_roles() {
    let d = TmatsDocument::copy_source(b"D-01\\WP-1-2-3-4:v;").unwrap();
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [p(3), P::Occurrence, p(3)];
    let selection = Selection::new(pattern, &parents, p(0)).unwrap();
    let docs = [b"4".as_slice(), b"1", b"2"].map(|r| TmatsDocument::copy_source(r).unwrap());
    let ts = docs.iter().map(idx).collect::<Vec<_>>();
    let R::Aligned(e) = d
        .raw_items()
        .next()
        .unwrap()
        .select_counter_indices(&selection, &[&ts[0], &ts[1], &ts[2]])
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(e.parent_compatibility(), C::Contradictory { position: 2 });
    assert_eq!(e.unreadable_parent_count(), 0);
    assert_eq!(e.governed().raw_bytes(), b"1");
    assert_eq!(e.governed().position(), p(0));
    let slots = e.parent_slots().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(
        slots.iter().map(|s| s.raw_bytes()).collect::<Vec<_>>(),
        [b"4".as_slice(), b"01", b"4"]
    );
    assert_eq!(slots[0].raw_span(), slots[2].raw_span());
    // Syntax-only selection does not authenticate a semantic role mapping.
    let overlap = [p(3)];
    let selection = Selection::new(pattern, &overlap, p(3)).unwrap();
    let R::Aligned(e) = d
        .raw_items()
        .next()
        .unwrap()
        .select_counter_indices(&selection, &[&ts[0]])
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(e.parent_compatibility(), C::Compatible);
    assert_eq!(
        e.parent_slots().next().unwrap().unwrap().raw_span(),
        e.governed().raw_span()
    );
}

/// Interpretations: INT-036, INT-038, INT-040
#[test]
fn unusable_governed_and_parent_slots_keep_empty_controls_zero_and_huge_facts() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence, p(0), p(1), p(2)];
    let selection = Selection::new(pattern, &parents, p(3)).unwrap();
    let qd = TmatsDocument::copy_source(b"1").unwrap();
    let q = idx(&qd);
    for raw in [
        b"D-1\\WP-1-1--:v;".as_slice(),
        b"D-1\\WP-1-1-\t-\r:v;",
        b"D-1\\WP-1-1-x-+2:v;",
    ] {
        let d = TmatsDocument::copy_source(raw).unwrap();
        let R::Aligned(e) = d
            .raw_items()
            .next()
            .unwrap()
            .select_counter_indices(&selection, &[&q, &q, &q, &q])
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(e.unreadable_parent_count(), 1);
        assert_eq!(e.parent_compatibility(), C::Compatible);
        assert!(e.governed().token().is_none());
        assert_eq!(e.parent_slots().count(), 4);
    }
    let huge = b"18446744073709551616";
    let raw = b"D-00\\WP-01-02-18446744073709551616-0:v;";
    let d = TmatsDocument::copy_source(raw).unwrap();
    let docs = [b"0".as_slice(), b"1", b"2", huge.as_slice()]
        .map(|r| TmatsDocument::copy_source(r).unwrap());
    let qs = docs.iter().map(idx).collect::<Vec<_>>();
    let R::Aligned(e) = d
        .raw_items()
        .next()
        .unwrap()
        .select_counter_indices(&selection, &qs.iter().collect::<Vec<_>>())
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(e.unreadable_parent_count(), 0);
    assert_eq!(e.parent_compatibility(), C::Compatible);
    assert_eq!(
        e.governed()
            .token()
            .unwrap()
            .canonical_digits()
            .collect::<Vec<_>>(),
        b"0"
    );
    let different = TmatsDocument::copy_source(b"18446744073709551617").unwrap();
    let different = idx(&different);
    let R::Aligned(e) = d
        .raw_items()
        .next()
        .unwrap()
        .select_counter_indices(&selection, &[&qs[0], &qs[1], &qs[2], &different])
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(e.parent_compatibility(), C::Contradictory { position: 3 });
    assert_eq!(e.unreadable_parent_count(), 0);
}

#[test]
fn invalid_metadata_is_data_independent_and_hostile_arity_never_sizes_a_read() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let bad = P::PartIndex {
        part: usize::MAX,
        index: 0,
    };
    assert_eq!(
        Selection::new(pattern, &[bad], p(3)).err(),
        Some(E::UndeclaredParent {
            parent: 0,
            position: bad
        })
    );
    assert_eq!(
        Selection::new(pattern, &[P::Occurrence, bad], p(3)).err(),
        Some(E::UndeclaredParent {
            parent: 1,
            position: bad
        })
    );
    assert_eq!(
        Selection::new(pattern, &[p(4)], p(3)).err(),
        Some(E::UndeclaredParent {
            parent: 0,
            position: p(4)
        })
    );
    assert_eq!(
        Selection::new(pattern, &[], p(4)).err(),
        Some(E::UndeclaredGoverned { position: p(4) })
    );
    let gp = [NamePartPattern::new(b"106", 0).unwrap()];
    let g = NamePattern::new(Group::G, false, &gp).unwrap();
    assert_eq!(
        Selection::new(g, &[], P::Occurrence).err(),
        Some(E::UndeclaredGoverned {
            position: P::Occurrence
        })
    );
    let parents = [P::Occurrence];
    let s = Selection::new(pattern, &parents, p(3)).unwrap();
    for raw in [
        b";".as_slice(),
        b"BROKEN;",
        b" \t\r\n",
        b"D-1\\WP-1-1-1-2",
        b"R-1\\ID:v;",
    ] {
        let d = TmatsDocument::copy_source(raw).unwrap();
        for item in d.raw_items() {
            assert_eq!(
                item.select_counter_indices(&s, &[]).err(),
                Some(E::ParentArityMismatch {
                    expected: 1,
                    supplied: 0
                })
            );
        }
    }
    let query_doc = TmatsDocument::copy_source(b"1").unwrap();
    let query = idx(&query_doc);
    for raw in [b";".as_slice(), b"BROKEN;", b" \t\r\n", b"R-1\\ID:v;"] {
        let doc = TmatsDocument::copy_source(raw).unwrap();
        for item in doc.raw_items() {
            assert_eq!(
                item.select_counter_indices(&s, &[&query, &query]).err(),
                Some(E::ParentArityMismatch {
                    expected: 1,
                    supplied: 2
                })
            );
        }
    }
    let hp = [NamePartPattern::new(b"WP", usize::MAX).unwrap()];
    let h = NamePattern::new(Group::D, true, &hp).unwrap();
    let s = Selection::new(h, &[], p(usize::MAX - 1)).unwrap();
    let d = TmatsDocument::copy_source(b"D-1\\WP-1:v;").unwrap();
    let R::Unaligned(probe) = d
        .raw_items()
        .next()
        .unwrap()
        .select_counter_indices(&s, &[])
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(probe.shape(), S::WrongShape);
}

/// Interpretations: INT-035, INT-037, INT-040
#[test]
fn unaligned_actual_fields_never_supply_slots_or_borrow_value_and_eof_names() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let s = Selection::new(pattern, &[], p(3)).unwrap();
    for (raw, expected) in [
        (b"D-1\\WP-1-1-2:v;".as_slice(), S::WrongShape),
        (b"D-1\\ID:v;", S::LiteralMismatch),
        (b"D-1\\WP-1-1-1-2\\X:v;", S::LiteralMismatch),
        (b"X:D-1\\WP-1-1-1-2;", S::LiteralMismatch),
        (b"D-1\\WP-1-1-1-2", S::NoFramedName),
        (b"D-1\\WP-1-1-1-2;", S::NoFramedName),
        (b";", S::NoFramedName),
    ] {
        let d = TmatsDocument::copy_source(raw).unwrap();
        let item = d.raw_items().next().unwrap();
        let R::Unaligned(probe) = item.select_counter_indices(&s, &[]).unwrap() else {
            panic!("{raw:?}")
        };
        assert_eq!(probe.shape(), expected);
        assert_eq!(probe.raw_span(), item.region().raw_span());
        assert_eq!(d.source_bytes(), raw);
    }
    let d = TmatsDocument::copy_source(b"D-1\\WP-1-1-\xff-2:v;").unwrap();
    let R::Unaligned(probe) = d
        .raw_items()
        .next()
        .unwrap()
        .select_counter_indices(&s, &[])
        .unwrap()
    else {
        panic!()
    };
    assert!(matches!(probe.shape(), S::NeedsDamageAnalysis { .. }));
    let body = TmatsDocument::copy_source(b"X:v;\xef\xbb\xbfD-1\\WP-1-1-1-2:v;").unwrap();
    let R::Unaligned(probe) = body
        .raw_items()
        .nth(1)
        .unwrap()
        .select_counter_indices(&s, &[])
        .unwrap()
    else {
        panic!()
    };
    assert!(matches!(probe.shape(), S::NeedsDamageAnalysis { .. }));
    let qd = TmatsDocument::copy_source(b"1").unwrap();
    let q = idx(&qd);
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xff\xfe\0\0",
        b"\xfe\xff",
        b"\0\0\xfe\xff",
    ] {
        let d = TmatsDocument::copy_source(marker).unwrap();
        let error = d
            .raw_items()
            .next()
            .unwrap()
            .select_counter_indices(&s, &[&q])
            .err()
            .unwrap();
        assert!(matches!(
            error,
            E::Projection(ProjectionError::UnsupportedLeadingMarker(_))
        ));
    }
}

/// Interpretations: INT-036, INT-038, INT-040
#[test]
fn fresh_source_proof_value_independence_lifetimes_and_accounting_are_preserved() {
    let mut budget = ManagedBudget::new(4096);
    let raw = b";D-0\r\n1\\WP-1-1-1-02:\xff;";
    let d = TmatsDocument::admit_source(raw, &mut budget).unwrap();
    let parents = [P::Occurrence, p(0), p(1), p(2)];
    let qd = TmatsDocument::copy_source(b"1").unwrap();
    let q = idx(&qd);
    let charge = budget.charged();
    let evidence = {
        let parts = wp();
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let s = Selection::new(pattern, &parents, p(3)).unwrap();
        let item = d.raw_items().nth(1).unwrap();
        let R::Aligned(e) = item.select_counter_indices(&s, &[&q, &q, &q, &q]).unwrap() else {
            panic!()
        };
        e
    };
    assert_eq!(evidence.parent_compatibility(), C::Compatible);
    assert_eq!(evidence.unreadable_parent_count(), 0);
    assert_eq!(evidence.raw_bytes(), &raw[1..]);
    assert_eq!(
        evidence.raw_bytes().as_ptr(),
        d.source_bytes()[1..].as_ptr()
    );
    assert_eq!(evidence.governed().raw_bytes(), b"02");
    assert!(
        evidence
            .governed()
            .token()
            .unwrap()
            .noncanonical_finding()
            .is_some()
    );
    for slot in evidence.parent_slots() {
        let slot = slot.unwrap();
        assert_eq!(
            slot.raw_bytes().as_ptr(),
            d.source_bytes()[slot.raw_span().start()..].as_ptr()
        );
    }
    assert_eq!(budget.charged(), charge);
    assert_eq!(d.source_bytes(), raw);
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let s = Selection::new(pattern, &parents, p(3)).unwrap();
    let other = TmatsDocument::copy_source(b"R-1\\WP-1-1-1-2:v;").unwrap();
    assert!(matches!(
        other
            .raw_items()
            .next()
            .unwrap()
            .select_counter_indices(&s, &[&q, &q, &q, &q])
            .unwrap(),
        R::Unaligned(_)
    ));
    assert_eq!(
        format!("{s:?}"),
        "CounterIndexSelection { parent_count: 4, governed: PartIndex { part: 0, index: 3 }, .. }"
    );
    assert!(format!("{evidence:?}").len() < 250);
}

/// Interpretations: INT-038, INT-040
#[test]
fn independent_parent_fact_matrix_keeps_first_contradiction_and_all_unknowns() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence, p(0), p(1), p(2)];
    let selection = Selection::new(pattern, &parents, p(3)).unwrap();
    let docs = [b"1".as_slice(), b"02"].map(|r| TmatsDocument::copy_source(r).unwrap());
    let q = docs.iter().map(idx).collect::<Vec<_>>();
    for unknown in 0..16_u32 {
        let fields = (0..4)
            .map(|i| if unknown & (1 << i) != 0 { "x" } else { "01" })
            .collect::<Vec<_>>();
        let raw = format!(
            "d-{}\\wP-{}-{}-{}-7:v;",
            fields[0], fields[1], fields[2], fields[3]
        );
        let d = TmatsDocument::copy_source(raw.as_bytes()).unwrap();
        for different in 0..16_u32 {
            let requested = (0..4)
                .map(|i| &q[usize::from(different & (1 << i) != 0)])
                .collect::<Vec<_>>();
            let R::Aligned(e) = d
                .raw_items()
                .next()
                .unwrap()
                .select_counter_indices(&selection, &requested)
                .unwrap()
            else {
                panic!()
            };
            let expected = (0..4).find(|&i| unknown & (1 << i) == 0 && different & (1 << i) != 0);
            assert_eq!(
                e.parent_compatibility(),
                expected.map_or(C::Compatible, |position| C::Contradictory { position }),
                "unknown={unknown}, different={different}"
            );
            assert_eq!(e.unreadable_parent_count(), unknown.count_ones() as usize);
            assert_eq!(e.governed().raw_bytes(), b"7");
            let selected = e.parent_slots().collect::<Result<Vec<_>, _>>().unwrap();
            assert_eq!(selected.len(), 4);
            for (slot, expected) in selected.iter().zip(&fields) {
                assert_eq!(slot.raw_bytes(), expected.as_bytes());
            }
        }
    }
}

/// Interpretations: INT-040
#[test]
fn empty_and_large_opaque_values_do_not_affect_selection_or_expand_debug() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let selection = Selection::new(pattern, &[], P::Occurrence).unwrap();
    for value_len in [0, 1 << 20] {
        let mut raw = b"D-01\\WP-1-1-1-2:".to_vec();
        raw.extend(std::iter::repeat_n(0xff, value_len));
        raw.push(b';');
        let d = TmatsDocument::copy_source(&raw).unwrap();
        let read = d
            .raw_items()
            .next()
            .unwrap()
            .select_counter_indices(&selection, &[])
            .unwrap();
        assert!(format!("{read:?}").len() < 512);
        assert!(format!("{read:#?}").len() < 512);
        let R::Aligned(e) = read else { panic!() };
        assert_eq!(e.governed().position(), P::Occurrence);
        assert_eq!(e.governed().raw_bytes(), b"01");
        assert_eq!(
            e.governed()
                .token()
                .unwrap()
                .canonical_digits()
                .collect::<Vec<_>>(),
            b"1"
        );
        assert_eq!(e.parent_compatibility(), C::Compatible);
        assert_eq!(e.unreadable_parent_count(), 0);
        let mut parents = e.parent_slots();
        assert!(parents.next().is_none());
        assert!(parents.next().is_none());
        assert_eq!(e.raw_bytes().as_ptr(), d.source_bytes().as_ptr());
        assert_eq!(d.source_bytes(), raw);
    }
}
