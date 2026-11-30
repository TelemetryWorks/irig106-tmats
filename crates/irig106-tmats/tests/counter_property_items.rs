//! #200/#201 slice 4b. MNF/WP/WI: 106-24R1 Table 9-7 p.9-117.
use irig106_tmats::{
    AsciiIndexPosition as P, AsciiNameShape as Shape, CounterIndexRead as R,
    CounterIndexSelection as Selection, CounterIndexSelectionError as E, CounterPropertySet,
    DiagnosticParentCompatibility as Compatibility, DiagnosticParentPrefixRelation as Prefix,
    Group, IndexToken, ManagedBudget, NamePartPattern, NamePattern, ProjectionError, Span,
    TmatsDocument,
};
fn part(index: usize) -> P {
    P::PartIndex { part: 0, index }
}
fn token(doc: &TmatsDocument) -> IndexToken<'_> {
    doc.index_token(Span::new(0, doc.source_bytes().len(), doc.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}
fn pattern<'a>(parts: &'a [NamePartPattern<'a>]) -> NamePattern<'a> {
    NamePattern::new(Group::D, true, parts).unwrap()
}

#[test]
fn seven_physical_wp_wi_items_keep_all_fourteen_property_relations_and_raw_values() {
    let pieces: &[&[u8]] = &[
        b"D-1\\MNF\\N-1-1-1:2;",
        b"D-1\\WP-1-1-1-1:\xff;",
        b"D-1\\WI-1-1-1-01:0;",
        b"D-1\\WP-1-1-1-2:14;",
        b"D-1\\WI-1-1-1-2:;",
        b"D-1\\WP-1-1-1-2:14;",
        b"D-1\\WP-1-1-1-2:14;",
    ];
    let raw = pieces.concat();
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(&raw, &mut budget).unwrap();
    let before = budget.charged();
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let properties = [
        Selection::new(pattern(&wp), &parents, part(3)).unwrap(),
        Selection::new(pattern(&wi), &parents, part(3)).unwrap(),
    ];
    let set = CounterPropertySet::new(Group::D, 4, &properties).unwrap();
    let qdoc = TmatsDocument::copy_source(b"1").unwrap();
    let q = token(&qdoc);
    let query = [&q; 4];
    let mut scan = doc.counter_property_items(set, &query).unwrap();
    assert_eq!(format!("{scan:?}"), "CounterPropertyItems { .. }");
    let mut offset = 0;
    let mut aligned = Vec::new();
    let mut relations = 0;
    for (physical, &piece) in pieces.iter().enumerate() {
        let row = scan.next().unwrap();
        assert_eq!(row.physical_ordinal(), physical);
        assert_eq!(row.raw_item().raw_bytes(), piece);
        assert_eq!(
            row.raw_item().raw_bytes().as_ptr(),
            doc.source_bytes()[offset..].as_ptr()
        );
        let span = Span::new(offset, piece.len(), raw.len()).unwrap();
        assert_eq!(row.raw_item().region().raw_span(), span);
        let assessments = row.assessments().collect::<Vec<_>>();
        assert_eq!(assessments.len(), 2);
        for (property, assessment) in assessments.iter().enumerate() {
            relations += 1;
            assert_eq!(assessment.physical_ordinal(), physical);
            assert_eq!(assessment.property_ordinal(), property);
            assert_eq!(assessment.raw_span(), span);
            assert_eq!(assessment.prefix_constraint().unwrap(), None);
            let expected = match physical {
                0 => None,
                2 | 4 => Some(1),
                _ => Some(0),
            };
            match assessment.read().unwrap() {
                R::Aligned(e) => {
                    assert_eq!(expected, Some(property));
                    assert_eq!(e.raw_span(), span);
                    assert_eq!(e.parent_compatibility(), Compatibility::Compatible);
                    assert_eq!(e.unreadable_parent_count(), 0);
                    aligned.push((
                        physical,
                        property,
                        e.governed()
                            .token()
                            .unwrap()
                            .canonical_digits()
                            .collect::<Vec<_>>(),
                    ));
                    if physical == 2 {
                        assert_eq!(e.governed().raw_bytes(), b"01");
                        assert!(
                            e.governed()
                                .token()
                                .unwrap()
                                .noncanonical_finding()
                                .is_some()
                        );
                    }
                }
                R::Unaligned(p) => {
                    assert_ne!(expected, Some(property));
                    assert_eq!(p.shape(), Shape::LiteralMismatch);
                }
            }
        }
        if physical == 1 {
            assert_eq!(row.raw_item().raw_value(), Some(b"\xff".as_slice()));
        }
        if physical == 4 {
            assert_eq!(row.raw_item().raw_value(), Some(b"".as_slice()));
        }
        offset += piece.len();
    }
    assert_eq!(relations, 14);
    assert_eq!(
        aligned,
        vec![
            (1, 0, b"1".to_vec()),
            (2, 1, b"1".to_vec()),
            (3, 0, b"2".to_vec()),
            (4, 1, b"2".to_vec()),
            (5, 0, b"2".to_vec()),
            (6, 0, b"2".to_vec())
        ]
    );
    assert!(scan.next().is_none());
    assert!(scan.next().is_none());
    let rows = doc
        .counter_property_items(set, &query)
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(
        rows[5].raw_item().raw_bytes(),
        rows[6].raw_item().raw_bytes()
    );
    assert_ne!(
        rows[5].raw_item().raw_bytes().as_ptr(),
        rows[6].raw_item().raw_bytes().as_ptr()
    );
    assert_eq!(doc.source_bytes(), raw);
    assert_eq!(budget.charged(), before);
}

#[test]
fn unknown_unassigned_and_proved_exclusions_stay_property_specific() {
    let pieces: &[&[u8]] = &[
        b"D-1\\WP-1-1-x-2:v;",
        b"D-2\\WP-1-1-1:v;",
        b"D-1\\W\xff-1-1-1-2:v;",
        b"D-2\\W\xff-1-1-1-2:v;",
        b"T-1\\W\xff-1-1-1-2:v;",
        b"D-1\\WI-1-1-1-x:v;",
    ];
    let raw = pieces.concat();
    let doc = TmatsDocument::copy_source(&raw).unwrap();
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let properties = [
        Selection::new(pattern(&wp), &parents, part(3)).unwrap(),
        Selection::new(pattern(&wi), &parents, part(3)).unwrap(),
    ];
    let set = CounterPropertySet::new(Group::D, 4, &properties).unwrap();
    let qdoc = TmatsDocument::copy_source(b"1").unwrap();
    let q = token(&qdoc);
    let query = [&q; 4];
    let rows = doc
        .counter_property_items(set, &query)
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 6);
    let mut offset = 0;
    for (physical, row) in rows.iter().enumerate() {
        let assessments = row.assessments().collect::<Vec<_>>();
        assert_eq!(assessments.len(), 2);
        for (property, a) in assessments.iter().enumerate() {
            assert_eq!(
                (a.physical_ordinal(), a.property_ordinal()),
                (physical, property)
            );
            assert_eq!(
                a.raw_span(),
                Span::new(offset, pieces[physical].len(), raw.len()).unwrap()
            );
            match physical {
                0 if property == 0 => {
                    let R::Aligned(e) = a.read().unwrap() else {
                        panic!("lost unknown parent")
                    };
                    assert_eq!(e.unreadable_parent_count(), 1);
                    assert_eq!(e.governed().raw_bytes(), b"2");
                    assert_eq!(e.parent_compatibility(), Compatibility::Compatible);
                    assert_eq!(a.prefix_constraint().unwrap(), None);
                }
                0 => assert!(
                    matches!(a.read(),Ok(R::Unaligned(p)) if p.shape()==Shape::LiteralMismatch)
                ),
                1 if property == 0 => {
                    assert!(matches!(a.read(),Ok(R::Unaligned(p)) if p.shape()==Shape::WrongShape));
                    assert_eq!(
                        a.prefix_constraint().unwrap(),
                        Some(Prefix::ExcludedParent {
                            parent: 0,
                            source_span: Span::new(offset + 2, 1, raw.len()).unwrap()
                        })
                    );
                }
                1 => {
                    assert!(
                        matches!(a.read(),Ok(R::Unaligned(p)) if p.shape()==Shape::LiteralMismatch)
                    );
                    assert_eq!(a.prefix_constraint().unwrap(), None);
                }
                2..=4 => {
                    assert!(
                        matches!(a.read(),Ok(R::Unaligned(p)) if matches!(p.shape(),Shape::NeedsDamageAnalysis {..}))
                    );
                    let expected = match physical {
                        2 => Prefix::NoContradiction,
                        3 => Prefix::ExcludedParent {
                            parent: 0,
                            source_span: Span::new(offset + 2, 1, raw.len()).unwrap(),
                        },
                        _ => Prefix::ExcludedGroup,
                    };
                    assert_eq!(a.prefix_constraint().unwrap(), Some(expected));
                }
                5 if property == 1 => {
                    let R::Aligned(e) = a.read().unwrap() else {
                        panic!("lost governed damage")
                    };
                    assert!(e.governed().token().is_none());
                    assert_eq!(e.unreadable_parent_count(), 0);
                    assert_eq!(a.prefix_constraint().unwrap(), None);
                }
                _ => assert!(
                    matches!(a.read(),Ok(R::Unaligned(p)) if p.shape()==Shape::LiteralMismatch)
                ),
            }
        }
        offset += pieces[physical].len();
    }
    assert_eq!(doc.source_bytes(), raw);
    // API-only negative-prefix role oracle: same damaged item, WP's occurrence
    // disproves the query while WI's selected part is still unproved.
    let occurrence = [P::Occurrence];
    let part_parent = [part(0)];
    let declared = [
        Selection::new(pattern(&wp), &occurrence, part(3)).unwrap(),
        Selection::new(pattern(&wi), &part_parent, part(3)).unwrap(),
    ];
    let damaged = b"D-2\\W\xff-1-1-1-2:v;";
    let damage_doc = TmatsDocument::copy_source(damaged).unwrap();
    for order in [[0, 1], [1, 0]] {
        let properties = [declared[order[0]], declared[order[1]]];
        let set = CounterPropertySet::new(Group::D, 1, &properties).unwrap();
        let query = [&q];
        let row = damage_doc
            .counter_property_items(set, &query)
            .unwrap()
            .next()
            .unwrap();
        let assessments = row.assessments().collect::<Vec<_>>();
        assert_eq!(assessments.len(), 2);
        for a in assessments {
            assert!(
                matches!(a.read(), Ok(R::Unaligned(p)) if matches!(p.shape(), Shape::NeedsDamageAnalysis { .. }))
            );
            let expected = if order[a.property_ordinal()] == 0 {
                Prefix::ExcludedParent {
                    parent: 0,
                    source_span: Span::new(2, 1, damaged.len()).unwrap(),
                }
            } else {
                Prefix::NoContradiction
            };
            assert_eq!(a.prefix_constraint().unwrap(), Some(expected));
        }
    }
    assert_eq!(damage_doc.source_bytes(), damaged);
}

#[test]
fn every_region_no_name_and_eof_stays_one_physical_row_with_all_assessments() {
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let properties = [
        Selection::new(pattern(&wp), &[], part(3)).unwrap(),
        Selection::new(pattern(&wi), &[], part(3)).unwrap(),
    ];
    let set = CounterPropertySet::new(Group::D, 0, &properties).unwrap();
    for (source, count) in [
        (b";BROKEN;G\\PN:v; \r\n".as_slice(), 4),
        (b";;", 2),
        (b"D-2\\WP-1-1-1-2", 1),
        (b"D-2\\WP-1-1-1-2;", 1),
        (b"D-1\\W\xff", 1),
        (b"X:D-1\\WP-1-1-1-2;", 1),
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let mut scan = doc.counter_property_items(set, &[]).unwrap();
        for ordinal in 0..count {
            let row = scan.next().unwrap();
            assert_eq!(row.physical_ordinal(), ordinal);
            let original = doc.raw_items().nth(ordinal).unwrap();
            assert_eq!(
                row.raw_item().raw_bytes().as_ptr(),
                original.raw_bytes().as_ptr()
            );
            let mut inner = row.assessments();
            for property in 0..2 {
                let a = inner.next().unwrap();
                assert_eq!(
                    (a.physical_ordinal(), a.property_ordinal()),
                    (ordinal, property)
                );
                assert!(matches!(a.read(), Ok(R::Unaligned(_))));
                assert_eq!(a.prefix_constraint().unwrap(), None);
            }
            assert!(inner.next().is_none());
            assert!(inner.next().is_none());
            assert_eq!(row.assessments().count(), 2);
        }
        assert!(scan.next().is_none());
        assert!(scan.next().is_none());
        assert_eq!(doc.source_bytes(), source);
    }
}

#[test]
fn marker_then_query_guards_precede_empty_or_no_name_success() {
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let parents = [P::Occurrence];
    let properties = [Selection::new(pattern(&wp), &parents, part(3)).unwrap()];
    let set = CounterPropertySet::new(Group::D, 1, &properties).unwrap();
    let qdoc = TmatsDocument::copy_source(b"1").unwrap();
    let q = token(&qdoc);
    for source in [b"".as_slice(), b"BROKEN;", b";", b" \r\n", b"G\\PN:v;"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        for query in [&[][..], &[&q, &q][..]] {
            assert!(
                matches!(doc.counter_property_items(set,query),Err(E::ParentArityMismatch {expected:1,supplied}) if supplied==query.len())
            );
        }
    }
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xfe\xff",
        b"\0\0\xfe\xff",
        b"\xff\xfe\0\0",
    ] {
        let doc = TmatsDocument::copy_source(marker).unwrap();
        assert!(matches!(
            doc.counter_property_items(set, &[]),
            Err(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))
        ));
    }
    let doc = TmatsDocument::copy_source(b"").unwrap();
    let valid_query = [&q];
    let mut empty = doc.counter_property_items(set, &valid_query).unwrap();
    assert!(empty.next().is_none());
    assert!(empty.next().is_none());
}

#[test]
fn property_mappings_permutations_replay_and_assessment_lifetimes_are_explicit() {
    let source = b"D-1\\WP-2-7-8-3:v;D-9\\WI-8-1-2-4:v;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let wp_parents = [P::Occurrence, part(0)];
    let wi_parents = [part(1), part(2)];
    let retained = {
        // API-only role mappings: selected parents map (1,2), governed is not
        // inferred from a common position; this is not an active MNF rule.
        let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
        let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
        let declared = [
            Selection::new(pattern(&wp), &wp_parents, part(3)).unwrap(),
            Selection::new(pattern(&wi), &wi_parents, P::Occurrence).unwrap(),
        ];
        let qdoc1 = TmatsDocument::copy_source(b"01").unwrap();
        let qdoc2 = TmatsDocument::copy_source(b"2").unwrap();
        let q1 = token(&qdoc1);
        let q2 = token(&qdoc2);
        let query = [&q1, &q2];
        for order in [[0, 1], [1, 0]] {
            let properties = [declared[order[0]], declared[order[1]]];
            let set = CounterPropertySet::new(Group::D, 2, &properties).unwrap();
            for row in doc.counter_property_items(set, &query).unwrap() {
                for a in row.assessments() {
                    if order[a.property_ordinal()] == row.physical_ordinal() {
                        let R::Aligned(e) = a.read().unwrap() else {
                            panic!("wrong property's mapping")
                        };
                        assert_eq!(e.parent_compatibility(), Compatibility::Compatible);
                        assert_eq!(e.unreadable_parent_count(), 0);
                        assert_eq!(
                            e.governed().raw_bytes(),
                            if row.physical_ordinal() == 0 {
                                b"3"
                            } else {
                                b"9"
                            }
                        );
                    } else {
                        assert!(
                            matches!(a.read(),Ok(R::Unaligned(p)) if p.shape()==Shape::LiteralMismatch)
                        );
                    }
                }
            }
        }
        let set = CounterPropertySet::new(Group::D, 2, &declared).unwrap();
        let row = {
            let mut outer = doc.counter_property_items(set, &query).unwrap();
            outer.next().unwrap()
        };
        let mut partial = row.assessments();
        let first = partial.next().unwrap();
        assert_eq!(first.property_ordinal(), 0);
        assert_eq!(
            row.assessments()
                .map(|a| a.property_ordinal())
                .collect::<Vec<_>>(),
            [0, 1]
        );
        first
    };
    assert_eq!(retained.physical_ordinal(), 0);
    assert_eq!(retained.property_ordinal(), 0);
    let R::Aligned(e) = retained.read().unwrap() else {
        panic!("lost retained source proof")
    };
    assert_eq!(e.governed().raw_bytes(), b"3");
    assert_eq!(e.raw_bytes().as_ptr(), doc.source_bytes().as_ptr());
    assert_eq!(doc.source_bytes(), source);
}

#[test]
fn owner_and_assessment_debug_never_expand_a_large_payload() {
    let mut source = b"D-1\\WP-1-1-1-2:".to_vec();
    source.resize(source.len() + 1024 * 1024, 0xff);
    source.push(b';');
    let doc = TmatsDocument::copy_source(&source).unwrap();
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let properties = [
        Selection::new(pattern(&wp), &[], part(3)).unwrap(),
        Selection::new(pattern(&wi), &[], part(3)).unwrap(),
    ];
    let set = CounterPropertySet::new(Group::D, 0, &properties).unwrap();
    let budget = ManagedBudget::new(0);
    let mut scan = doc.counter_property_items(set, &[]).unwrap();
    let row = scan.next().unwrap();
    assert_eq!(
        format!("{row:?}"),
        format!(
            "CounterPropertyItem {{ physical_ordinal: 0, raw_span: Span {{ start: 0, len: {} }}, property_count: 2, .. }}",
            source.len()
        )
    );
    assert!(format!("{row:#?}").len() < 250);
    for assessment in row.assessments() {
        assert_eq!(
            format!("{assessment:?}"),
            format!(
                "CounterPropertyAssessment {{ physical_ordinal: 0, property_ordinal: {}, raw_span: Span {{ start: 0, len: {} }}, read_ok: true, .. }}",
                assessment.property_ordinal(),
                source.len()
            )
        );
        assert!(format!("{assessment:#?}").len() < 300);
    }
    assert_eq!(
        row.raw_item().raw_value().unwrap().as_ptr(),
        doc.raw_items()
            .next()
            .unwrap()
            .raw_value()
            .unwrap()
            .as_ptr()
    );
    assert_eq!(budget.charged(), 0);
    assert_eq!(doc.source_bytes(), source);
}
