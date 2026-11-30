//! Slice 4b: completed prefix components constrain scopes without a scoped verdict.
use irig106_tmats::{
    AsciiIndexPosition as P, DiagnosticParentPrefixError as E, DiagnosticParentPrefixRelation as R,
    Group, NamePartPattern, NamePattern, ProjectionError, Span, TmatsDocument,
};
fn wp() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Table 9-7 p.9-117.
    [NamePartPattern::new(b"WP", 4).unwrap()]
}
const PARENTS: [P; 4] = [
    P::Occurrence,
    P::PartIndex { part: 0, index: 0 },
    P::PartIndex { part: 0, index: 1 },
    P::PartIndex { part: 0, index: 2 },
];

/// Interpretations: INT-035, INT-038, INT-040, INT-042
#[test]
fn complete_name_keeps_bad_parent_in_position_and_never_borrows_governed_suffix() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let queries = TmatsDocument::copy_source(b"D-1\\WP-1-1-1-1:v;D-2\\WP-2-2-2-2:v;").unwrap();
    let keys = queries
        .raw_items()
        .map(|i| i.match_name(&pattern).unwrap().unwrap())
        .collect::<Vec<_>>();
    let one = keys[0].occurrence().unwrap();
    let two = keys[1].occurrence().unwrap();
    for source in [b"D-1\\WP-1-1-x-2:v;".as_slice(), b"D-1\\WP-1-1-x-2:v"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        for m in [one, two] {
            assert_eq!(
                item.diagnostic_parent_prefix(&pattern, &PARENTS, &[one, one, one, m]),
                Ok(Some(R::NoContradiction))
            );
        }
        assert_eq!(
            item.diagnostic_parent_prefix(&pattern, &PARENTS, &[one, two, one, one]),
            Ok(Some(R::ExcludedParent {
                parent: 1,
                source_span: Span::new(7, 1, source.len()).unwrap()
            }))
        );
        // Reordered caller selection, not source order/flat tuple guessing.
        assert_eq!(
            item.diagnostic_parent_prefix(
                &pattern,
                &[PARENTS[3], PARENTS[2], PARENTS[0]],
                &[one, two, two]
            ),
            Ok(Some(R::ExcludedParent {
                parent: 1,
                source_span: Span::new(9, 1, source.len()).unwrap()
            }))
        );
        assert_eq!(doc.source_bytes(), source);
        if !source.ends_with(b";") {
            assert!(item.raw_code_name().is_none());
        }
    }
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn earlier_completed_components_exclude_before_later_unknowns_without_resynchronising() {
    // API-only explicit parts, no added Chapter 9 definition.
    let parts = [
        NamePartPattern::new(b"A", 1).unwrap(),
        NamePartPattern::new(b"B", 1).unwrap(),
        NamePartPattern::new(b"C", 1).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let queries =
        TmatsDocument::copy_source(b"D-1\\A-1\\B-1\\C-1:v;D-2\\A-2\\B-2\\C-2:v;").unwrap();
    let keys = queries
        .raw_items()
        .map(|i| i.match_name(&pattern).unwrap().unwrap())
        .collect::<Vec<_>>();
    let one = keys[0].occurrence().unwrap();
    let two = keys[1].occurrence().unwrap();
    let positions = [
        P::Occurrence,
        P::PartIndex { part: 0, index: 0 },
        P::PartIndex { part: 1, index: 0 },
        P::PartIndex { part: 2, index: 0 },
    ];
    for source in [
        b"D-1\\A-1\\B-1-2\\C-2:v;".as_slice(),
        b"D-1\\A-1\\B-\xff\\C-2:v;",
        b"D-1\\A-1\\WRONG-2\\C-2:v;",
        b"D-1\\A-1\\B-2",
        b"D-1\\A-1\\B-2\\C-2",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        assert_eq!(
            item.diagnostic_parent_prefix(&pattern, &positions, &[one, two, one, one]),
            Ok(Some(R::ExcludedParent {
                parent: 1,
                source_span: Span::new(6, 1, source.len()).unwrap()
            }))
        );
        // C cannot be taken from a later apparent suffix after B's failed proof.
        if source != b"D-1\\A-1\\B-2\\C-2" {
            assert_eq!(
                item.diagnostic_parent_prefix(&pattern, &positions[2..], &[one, one]),
                Ok(Some(R::NoContradiction))
            );
        } else {
            // B was closed by '\', but C at EOF remains unclosed.
            assert_eq!(
                item.diagnostic_parent_prefix(&pattern, &positions[2..], &[one, one]),
                Ok(Some(R::ExcludedParent {
                    parent: 0,
                    source_span: Span::new(10, 1, source.len()).unwrap()
                }))
            );
            assert_eq!(
                item.diagnostic_parent_prefix(&pattern, &positions[3..], &[one]),
                Ok(Some(R::NoContradiction))
            );
        }
    }
    // Wrong header arity must not be skipped just because later parts look exact.
    let doc = TmatsDocument::copy_source(b"D--1\\A-2\\B-2\\C-2:v;").unwrap();
    assert_eq!(
        doc.raw_items().next().unwrap().diagnostic_parent_prefix(
            &pattern,
            &positions[1..],
            &[one, one, one]
        ),
        Ok(Some(R::NoContradiction))
    );
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn exact_prior_arity_is_required_even_when_extra_token_looks_like_the_parent() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"D-2\\WP-2-2-2-2:v;").unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let two = key.occurrence().unwrap();
    for source in [
        b"D-1\\WP-1-1-2:v;".as_slice(),
        b"D-1\\WP-1-1-x-2-3:v;",
        b"D-1\\WP-1-1-2-3",
        b"D-1\\WP-1-1-2\xff-3:v;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        assert_eq!(
            item.diagnostic_parent_prefix(&pattern, &PARENTS, &[two, two, two, two]),
            Ok(Some(R::ExcludedParent {
                parent: 0,
                source_span: Span::new(2, 1, source.len()).unwrap()
            }))
        );
        assert_eq!(
            item.diagnostic_parent_prefix(&pattern, &PARENTS[1..], &[two, two, two]),
            Ok(Some(R::NoContradiction))
        );
    }
}

/// Interpretations: INT-037, INT-040, INT-042
#[test]
fn all_request_positions_are_validated_before_any_exclusion_and_unproved_is_not_undeclared() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"D-2\\WP-2-2-2-2:v;").unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let two = key.occurrence().unwrap();
    let doc = TmatsDocument::copy_source(b"D-1\\WP-1-1-2:v;").unwrap();
    let item = doc.raw_items().next().unwrap();
    assert_eq!(
        item.diagnostic_parent_prefix(&pattern, &PARENTS, &[two]),
        Err(E::ArityMismatch {
            expected: 4,
            supplied: 1
        })
    );
    assert_eq!(
        item.diagnostic_parent_prefix(&pattern, &[], &[two]),
        Err(E::ArityMismatch {
            expected: 0,
            supplied: 1
        })
    );
    for position in [
        P::PartIndex { part: 9, index: 0 },
        P::PartIndex { part: 0, index: 4 },
    ] {
        assert_eq!(
            item.diagnostic_parent_prefix(&pattern, &[P::Occurrence, position], &[two, two]),
            Err(E::UndeclaredPosition {
                parent: 1,
                position
            })
        );
    }
    let gp = [NamePartPattern::new(b"106", 0).unwrap()];
    let gp = NamePattern::new(Group::G, false, &gp).unwrap();
    assert_eq!(
        item.diagnostic_parent_prefix(&gp, &[P::Occurrence], &[two]),
        Err(E::UndeclaredPosition {
            parent: 0,
            position: P::Occurrence
        })
    );
    let hp = [NamePartPattern::new(b"WP", usize::MAX).unwrap()];
    let hp = NamePattern::new(Group::D, true, &hp).unwrap();
    assert_eq!(
        item.diagnostic_parent_prefix(
            &hp,
            &[P::PartIndex {
                part: 0,
                index: usize::MAX - 1
            }],
            &[two]
        ),
        Ok(Some(R::NoContradiction))
    );
    for source in [b"BROKEN;".as_slice(), b"\r\n\x00\x1a"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_parent_prefix(&pattern, &[], &[]),
            Ok(None)
        );
    }
    let doc = TmatsDocument::copy_source(b"R-\xff\\N:v;").unwrap();
    assert_eq!(
        doc.raw_items().next().unwrap().diagnostic_parent_prefix(
            &pattern,
            &PARENTS,
            &[two, two, two, two]
        ),
        Ok(Some(R::ExcludedGroup))
    );
    let doc = TmatsDocument::copy_source(b"\xffD-1\\WP-1-1-1-1:v;").unwrap();
    assert_eq!(
        doc.raw_items().next().unwrap().diagnostic_parent_prefix(
            &pattern,
            &PARENTS,
            &[two, two, two, two]
        ),
        Ok(Some(R::NoContradiction))
    );
    let doc = TmatsDocument::copy_source(b"\xef\xbb\xbf;D-1\\WP-1-1-1-1:v;").unwrap();
    for item in doc.raw_items() {
        assert!(matches!(
            item.diagnostic_parent_prefix(&pattern, &[], &[two]),
            Err(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))
        ));
    }
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn independent_known_unknown_scope_matrix_keeps_completed_components_only() {
    // API-only shape. Expected canonical classes and proof cutoffs are literal
    // fixture data, not parsed/derived with production helpers.
    let parts = [
        NamePartPattern::new(b"a", 2).unwrap(),
        NamePartPattern::new(b"B", 1).unwrap(),
        NamePartPattern::new(b"C", 1).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let positions = [
        P::Occurrence,
        P::PartIndex { part: 0, index: 0 },
        P::PartIndex { part: 0, index: 1 },
        P::PartIndex { part: 1, index: 0 },
        P::PartIndex { part: 2, index: 0 },
    ];
    let query_parts = [NamePartPattern::new(b"TK1", 1).unwrap()]; // Table 9-4 p.9-48.
    let query_pattern = NamePattern::new(Group::R, true, &query_parts).unwrap();
    let queries=TmatsDocument::copy_source(b"R-0\\TK1-1:v;R-10\\TK1-1:v;R-18446744073709551616\\TK1-1:v;R-18446744073709551617\\TK1-1:v;R-3\\TK1-1:v;R-9\\TK1-1:v;").unwrap();
    let keys = queries
        .raw_items()
        .map(|i| i.match_name(&query_pattern).unwrap().unwrap())
        .collect::<Vec<_>>();
    for (source, known) in [
        (
            b"d-00\\A-1\r\n0-x\\B-18446744073709551616\\C-3:v;".as_slice(),
            [Some(0), Some(1), None, Some(2), Some(4)],
        ),
        (
            b"D-00\\A-1\r\n0-x\\B-18446744073709551616\\C-3:v",
            [Some(0), Some(1), None, Some(2), Some(4)],
        ),
        (
            b"D-00\\A-1\r\n0-x\\B-18446744073709551616\\C-3",
            [Some(0), Some(1), None, Some(2), None],
        ),
        (
            b"D-00\\A-1\r\n0-x\\B-18\xff\\C-3:v;",
            [Some(0), Some(1), None, None, None],
        ),
        (
            b"D-00\\A-1\r\n0-x\\WRONG-2\\C-3:v;",
            [Some(0), Some(1), None, None, None],
        ),
        (
            b"D-00\\A-1\r\n0-x-2\\B-2\\C-3:v;",
            [Some(0), None, None, None, None],
        ),
        (b"D-00\\A-1\r\n0-x:v;", [Some(0), None, None, None, None]),
        (
            b"D--00\\A-1\r\n0-x\\B-2\\C-3:v;",
            [None, None, None, None, None],
        ),
        (
            b"D-00\\ A-1\r\n0-x\\B-2\\C-3:v;",
            [Some(0), None, None, None, None],
        ),
        (
            b"D-00\\AB-1\r\n0-x\\B-2\\C-3:v;",
            [Some(0), None, None, None, None],
        ),
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        // A different caller order must determine the first contradiction.
        for order in [[0, 1, 2, 3, 4], [4, 3, 2, 1, 0]] {
            let selected = order.map(|i| positions[i]);
            for mask in 0..32 {
                let indices = order.map(|i| {
                    if mask & (1 << i) == 0 {
                        known[i].unwrap_or(0)
                    } else {
                        if i == 3 { 3 } else { 5 }
                    }
                });
                let requested = indices.map(|i| keys[i].occurrence().unwrap());
                let first = order
                    .iter()
                    .zip(indices)
                    .position(|(&i, q)| known[i].is_some_and(|fact| fact != q));
                let result = item
                    .diagnostic_parent_prefix(&pattern, &selected, &requested)
                    .unwrap()
                    .unwrap();
                match (first, result) {
                    (None, R::NoContradiction) => {}
                    (
                        Some(expected),
                        R::ExcludedParent {
                            parent,
                            source_span,
                        },
                    ) => {
                        assert_eq!(parent, expected, "{source:?} mask={mask}");
                        let raw = source_span.get(source).unwrap();
                        let expected_raw = match order[expected] {
                            0 => b"00".as_slice(),
                            1 => b"1\r\n0",
                            3 => b"18446744073709551616",
                            4 => b"3",
                            _ => panic!("unusable position became a fact"),
                        };
                        assert_eq!(raw, expected_raw);
                    }
                    other => panic!("{source:?} mask={mask} {other:?}"),
                }
            }
        }
        assert_eq!(doc.source_bytes(), source);
        let mut replay = Vec::new();
        doc.write_to(&mut replay).unwrap();
        assert_eq!(replay, source);
    }
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn nested_standard_parts_keep_zero_index_literal_parts_and_exact_raw_coordinates() {
    // 106-24R1 Table 9-7 p.9-117. MNF has no attached index; N has three.
    let parts = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let source = b"COMMENT:x; \td-01\\m\rnf\\n-002-3-0004 :v;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let query = TmatsDocument::copy_source(b"D-2\\MNF\\N-2-2-2:v;").unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let two = key.occurrence().unwrap();
    let item = doc.raw_items().nth(1).unwrap();
    assert_eq!(
        item.diagnostic_parent_prefix(&pattern, &[P::PartIndex { part: 1, index: 0 }], &[two]),
        Ok(Some(R::NoContradiction))
    );
    assert_eq!(
        item.diagnostic_parent_prefix(&pattern, &[P::PartIndex { part: 1, index: 2 }], &[two]),
        Ok(Some(R::ExcludedParent {
            parent: 0,
            source_span: Span::new(30, 4, source.len()).unwrap()
        }))
    );
    // A Complete name end can close only the declared final path component.
    let doc = TmatsDocument::copy_source(b"D-1\\MNF\\N-2-3:v;").unwrap();
    assert_eq!(
        doc.raw_items().next().unwrap().diagnostic_parent_prefix(
            &pattern,
            &[P::PartIndex { part: 1, index: 0 }],
            &[two]
        ),
        Ok(Some(R::NoContradiction))
    );
    let doc = TmatsDocument::copy_source(b"D-1:v;").unwrap();
    assert_eq!(
        doc.raw_items().next().unwrap().diagnostic_parent_prefix(
            &pattern,
            &[P::Occurrence],
            &[two]
        ),
        Ok(Some(R::NoContradiction))
    );
    // API-only G/A/B metadata: absence of an occurrence is not a default zero.
    let no_occ_parts = [
        NamePartPattern::new(b"A", 1).unwrap(),
        NamePartPattern::new(b"B", 1).unwrap(),
    ];
    let no_occ = NamePattern::new(Group::G, false, &no_occ_parts).unwrap();
    let gdoc = TmatsDocument::copy_source(b"G\\A-00\\B-2").unwrap();
    let gitem = gdoc.raw_items().next().unwrap();
    assert_eq!(
        gitem.diagnostic_parent_prefix(&no_occ, &[P::PartIndex { part: 0, index: 0 }], &[two]),
        Ok(Some(R::ExcludedParent {
            parent: 0,
            source_span: Span::new(4, 2, 10).unwrap()
        }))
    );
    assert_eq!(
        gitem.diagnostic_parent_prefix(&no_occ, &[P::PartIndex { part: 1, index: 0 }], &[two]),
        Ok(Some(R::NoContradiction))
    );
    let doc = TmatsDocument::copy_source(b"R-1\\MNF\\N-2-3:v;").unwrap();
    let missing = P::PartIndex { part: 4, index: 0 };
    assert_eq!(
        doc.raw_items().next().unwrap().diagnostic_parent_prefix(
            &pattern,
            &[P::Occurrence, missing],
            &[two, two]
        ),
        Err(E::UndeclaredPosition {
            parent: 1,
            position: missing
        })
    );
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn high_byte_and_control_tables_pin_component_boundaries_without_suffix_recovery() {
    // API-only A/B parts; query TK1 identity uses Table 9-4 p.9-48.
    let parts = [
        NamePartPattern::new(b"A", 1).unwrap(),
        NamePartPattern::new(b"B", 1).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let qp = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let qp = NamePattern::new(Group::R, true, &qp).unwrap();
    let q = TmatsDocument::copy_source(b"R-2\\TK1-2:v;").unwrap();
    let key = q
        .raw_items()
        .next()
        .unwrap()
        .match_name(&qp)
        .unwrap()
        .unwrap();
    let two = key.occurrence().unwrap();
    let a = P::PartIndex { part: 0, index: 0 };
    let b = P::PartIndex { part: 1, index: 0 };
    for high in 0x80..=0xff {
        for (source, a_proven) in [
            ([b"D-1\\A-1\\B-".as_slice(), &[high], b":v;"].concat(), true),
            (
                [b"D-1\\A-1\\B".as_slice(), &[high], b"-2:v;"].concat(),
                true,
            ),
            (
                [b"D-1\\A-".as_slice(), &[high], b"\\B-2:v;"].concat(),
                false,
            ),
        ] {
            let doc = TmatsDocument::copy_source(&source).unwrap();
            let item = doc.raw_items().next().unwrap();
            assert_eq!(
                item.diagnostic_parent_prefix(&pattern, &[a], &[two]),
                Ok(Some(if a_proven {
                    R::ExcludedParent {
                        parent: 0,
                        source_span: Span::new(6, 1, source.len()).unwrap(),
                    }
                } else {
                    R::NoContradiction
                }))
            );
            assert_eq!(
                item.diagnostic_parent_prefix(&pattern, &[b], &[two]),
                Ok(Some(R::NoContradiction))
            );
        }
        let source = [&[high][..], b"D-1\\A-1\\B-1:v;"].concat();
        let doc = TmatsDocument::copy_source(&source).unwrap();
        assert_eq!(
            doc.raw_items().next().unwrap().diagnostic_parent_prefix(
                &pattern,
                &[P::Occurrence, a, b],
                &[two, two, two]
            ),
            Ok(Some(R::NoContradiction))
        );
    }
    const CONTROLS:&[u8]=b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";
    for &c in CONTROLS {
        let source = [
            b'D', b'-', b'1', b'\\', b'A', c, b'-', c, b'0', c, b'1', c, b'\\', b'B', c, b'-',
            b'2', b':', b'v', b';',
        ];
        let doc = TmatsDocument::copy_source(&source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_parent_prefix(&pattern, &[a], &[two]),
            Ok(Some(R::ExcludedParent {
                parent: 0,
                source_span: Span::new(7, 5, 20).unwrap()
            }))
        );
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_parent_prefix(&pattern, &[b], &[two]),
            Ok(Some(R::NoContradiction))
        );
    }
    for source in [
        b"D-1/A-1\\B-1:v;".as_slice(),
        b"D-1\\A -1\\B-1:v;",
        b"D-1\\A-1/B-1:v;",
        b"D-1\\\\A-1\\B-1:v;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(
            doc.raw_items().next().unwrap().diagnostic_parent_prefix(
                &pattern,
                &[a, b],
                &[two, two]
            ),
            Ok(Some(R::NoContradiction))
        );
    }
}

#[test]
fn no_name_never_hides_invalid_parent_requests() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"D-1\\WP-1-1-1-1:v;").unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let one = key.occurrence().unwrap();
    let missing = P::PartIndex { part: 9, index: 0 };
    for source in [b"BROKEN;".as_slice(), b";", b" \r\n;", b" \r\n\x00\x1a"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        assert_eq!(
            item.diagnostic_parent_prefix(&pattern, &[P::Occurrence], &[]),
            Err(E::ArityMismatch {
                expected: 1,
                supplied: 0
            })
        );
        assert_eq!(
            item.diagnostic_parent_prefix(&pattern, &[], &[one]),
            Err(E::ArityMismatch {
                expected: 0,
                supplied: 1
            })
        );
        assert_eq!(
            item.diagnostic_parent_prefix(&pattern, &[missing], &[one]),
            Err(E::UndeclaredPosition {
                parent: 0,
                position: missing
            })
        );
        assert_eq!(item.diagnostic_parent_prefix(&pattern, &[], &[]), Ok(None));
        assert_eq!(doc.source_bytes(), source);
    }
}
