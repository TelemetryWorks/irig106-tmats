//! Necessary exclusions only, never full relevance, coverage or presence.
use irig106_tmats::{
    AsciiIndexPosition as P, AsciiNameShape, DiagnosticFamilyConstraint as R,
    DiagnosticParentPrefixRelation as PR, Group, ManagedBudget, NamePartPattern, NamePattern,
    ProjectionError, Span, TmatsDocument,
};
fn parts() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Table 9-3 p.9-18, T-x\AN1's ID presence condition.
    [NamePartPattern::new(b"ID", 0).unwrap()]
}

/// Interpretations: INT-035, INT-036, INT-040, INT-042
#[test]
fn readable_literals_and_closed_short_boundaries_exclude_without_prefix_matching() {
    let parts = parts();
    let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
    for (source, expected) in [
        (
            b"T-1\\I:v;".as_slice(),
            R::ExcludedLiteral {
                part: 0,
                source_span: Span::new(5, 0, 8).unwrap(),
            },
        ),
        (
            b"T-1\\I:v",
            R::ExcludedLiteral {
                part: 0,
                source_span: Span::new(5, 0, 7).unwrap(),
            },
        ),
        (
            b"T-1\\IX:v;",
            R::ExcludedLiteral {
                part: 0,
                source_span: Span::new(5, 1, 9).unwrap(),
            },
        ),
        (
            b"T-1\\IDX",
            R::ExcludedLiteral {
                part: 0,
                source_span: Span::new(6, 1, 7).unwrap(),
            },
        ),
        (
            b"T-1\\I D:v;",
            R::ExcludedLiteral {
                part: 0,
                source_span: Span::new(5, 1, 10).unwrap(),
            },
        ),
        (
            b"T-1\\D\xffI:v;",
            R::ExcludedLiteral {
                part: 0,
                source_span: Span::new(4, 1, 10).unwrap(),
            },
        ),
        (
            b"T-1\\I-1:v;",
            R::ExcludedLiteral {
                part: 0,
                source_span: Span::new(5, 0, 10).unwrap(),
            },
        ),
        (
            b"T-1\\:v;",
            R::ExcludedLiteral {
                part: 0,
                source_span: Span::new(4, 0, 7).unwrap(),
            },
        ),
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_family_constraint(&pattern),
            Ok(Some(expected))
        );
        assert_eq!(doc.source_bytes(), source);
    }
    for source in [
        b"T-1\\I".as_slice(),
        b"T-1\\",
        b"T-1\\ID",
        b"T-1\\ID:a",
        b"T-1\\ID:v;",
        b"T--1\\ID-2:v;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        assert_eq!(
            item.diagnostic_family_constraint(&pattern),
            Ok(Some(R::NoContradiction))
        );
        if !source.ends_with(b";") {
            assert!(item.raw_code_name().is_none());
            assert_eq!(doc.literal_name_candidates(b"T-1\\ID").unwrap().count(), 0);
        }
    }
    let source = b"COMMENT:v; \tt-1\\i\rX:v;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    assert_eq!(
        doc.raw_items()
            .nth(1)
            .unwrap()
            .diagnostic_family_constraint(&pattern),
        Ok(Some(R::ExcludedLiteral {
            part: 0,
            source_span: Span::new(18, 1, source.len()).unwrap()
        }))
    );
}

/// Interpretations: INT-037, INT-040, INT-042
#[test]
fn high_bytes_stop_alignment_but_do_not_erase_earlier_contradictions() {
    let parts = parts();
    let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
    for high in 0x80..=0xff {
        for tail in [
            vec![b'I', high, b'D'],
            vec![b'I', high, b'2'],
            vec![b'I', high, b'X'],
            vec![high, b'D'],
            vec![b'I', b'D', high],
        ] {
            let source = [b"T-1\\".as_slice(), &tail, b":v;"].concat();
            let doc = TmatsDocument::copy_source(&source).unwrap();
            assert_eq!(
                doc.raw_items()
                    .next()
                    .unwrap()
                    .diagnostic_family_constraint(&pattern),
                Ok(Some(R::NoContradiction))
            );
        }
        let source = [b"T-1\\D".as_slice(), &[high], b"I:v;"].concat();
        let doc = TmatsDocument::copy_source(&source).unwrap();
        assert!(matches!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_family_constraint(&pattern),
            Ok(Some(R::ExcludedLiteral { part: 0, .. }))
        ));
        let first = [&[high][..], b"T-1\\ID:v;"].concat();
        let first = TmatsDocument::copy_source(&first).unwrap();
        assert_eq!(
            first
                .raw_items()
                .next()
                .unwrap()
                .diagnostic_family_constraint(&pattern),
            Ok(Some(R::NoContradiction))
        );
        // Uncertain header can hide a path: do not align the visible first '\'.
        let source = [b"T-1".as_slice(), &[high], b"\\WRONG:v;"].concat();
        let doc = TmatsDocument::copy_source(&source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_family_constraint(&pattern),
            Ok(Some(R::NoContradiction))
        );
    }
    for source in [b"R-\xff\\ID:v;".as_slice(), b"r-1\\I"] {
        let other = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(
            other
                .raw_items()
                .next()
                .unwrap()
                .diagnostic_family_constraint(&pattern),
            Ok(Some(R::ExcludedGroup))
        );
    }
    // API-only A/B metadata: damage inside A's INDEX may hide another path.
    let parts = [
        NamePartPattern::new(b"A", 1).unwrap(),
        NamePartPattern::new(b"B", 1).unwrap(),
    ];
    let p = NamePattern::new(Group::D, true, &parts).unwrap();
    let doc = TmatsDocument::copy_source(b"D-1\\A-\xff\\WRONG-1:v;").unwrap();
    assert_eq!(
        doc.raw_items()
            .next()
            .unwrap()
            .diagnostic_family_constraint(&p),
        Ok(Some(R::NoContradiction))
    );
    let doc = TmatsDocument::copy_source(b"D-1\\Z-\xff\\B-1:v;").unwrap();
    assert!(matches!(
        doc.raw_items()
            .next()
            .unwrap()
            .diagnostic_family_constraint(&p),
        Ok(Some(R::ExcludedLiteral { part: 0, .. }))
    ));
}

/// Interpretations: INT-035, INT-040, INT-042
#[test]
fn path_count_is_a_readable_lower_bound_and_values_never_supply_name_paths() {
    let one = parts();
    let one = NamePattern::new(Group::T, true, &one).unwrap();
    for source in [
        b"T-1\\ID\\X:v;".as_slice(),
        b"T-1\\I\xff\\X:v;",
        b"\xffT-1\\ID\\X",
        b"T-1\\ID\\X",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_family_constraint(&one),
            Ok(Some(R::ExcludedPathCount {
                observed: 2,
                declared: 1
            }))
        );
    }
    // Table 9-7 p.9-117, nested literal MNF/N (arity not evaluated here).
    let dp = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    let dp = NamePattern::new(Group::D, true, &dp).unwrap();
    for (source, expected) in [
        (
            b"D-1\\MNF:v;".as_slice(),
            R::ExcludedPathCount {
                observed: 1,
                declared: 2,
            },
        ),
        (
            b"D-1\\MNF:v",
            R::ExcludedPathCount {
                observed: 1,
                declared: 2,
            },
        ),
        (b"D-1\\MNF", R::NoContradiction),
        (b"D-1\\M\xffNF:v;", R::NoContradiction),
        (b"D-1\\MNF\\N-1-1:v;", R::NoContradiction),
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_family_constraint(&dp),
            Ok(Some(expected))
        );
    }
    for (source, shape) in [
        (b"D-1\\MNF\\N-1-1:v;".as_slice(), AsciiNameShape::WrongShape),
        (b"D-1\\MNF\\N-1-1:v", AsciiNameShape::NoFramedName),
    ] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let item = document.raw_items().next().unwrap();
        assert_eq!(
            item.diagnostic_family_constraint(&dp),
            Ok(Some(R::NoContradiction))
        );
        assert_eq!(item.probe_ascii_name_shape(&dp).unwrap().shape(), shape);
        assert!(item.match_name(&dp).unwrap().is_none());
    }
    let nested = TmatsDocument::copy_source(b"D--1\\MNF-2\\M-1-1:v;").unwrap();
    assert_eq!(
        nested
            .raw_items()
            .next()
            .unwrap()
            .diagnostic_family_constraint(&dp),
        Ok(Some(R::ExcludedLiteral {
            part: 1,
            source_span: Span::new(11, 1, 19).unwrap()
        }))
    );
    // Literal digits are not canonical index identities (Table 9-2 p.9-10).
    let gp = [NamePartPattern::new(b"106", 0).unwrap()];
    let gp = NamePattern::new(Group::G, false, &gp).unwrap();
    for (source, expected) in [
        (b"G\\106:24;".as_slice(), R::NoContradiction),
        (
            b"G\\0106:24;",
            R::ExcludedLiteral {
                part: 0,
                source_span: Span::new(2, 1, 11).unwrap(),
            },
        ),
    ] {
        let g = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(
            g.raw_items()
                .next()
                .unwrap()
                .diagnostic_family_constraint(&gp),
            Ok(Some(expected))
        );
    }
    let doc = TmatsDocument::copy_source(b"T-1\\ID:value\\X\\Y;BROKEN; \r\n\0\x1a").unwrap();
    let mut items = doc.raw_items();
    assert_eq!(
        items.next().unwrap().diagnostic_family_constraint(&one),
        Ok(Some(R::NoContradiction))
    );
    for item in items {
        assert_eq!(item.diagnostic_family_constraint(&one), Ok(None));
    }
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xfe\xff",
        b"\xff\xfe",
        b"\0\0\xfe\xff",
    ] {
        let source = [marker, b";T-1\\I"].concat();
        let doc = TmatsDocument::copy_source(&source).unwrap();
        for item in doc.raw_items() {
            assert!(matches!(
                item.diagnostic_family_constraint(&one),
                Err(ProjectionError::UnsupportedLeadingMarker(_))
            ));
        }
    }
}

/// Interpretations: INT-036, INT-042
#[test]
fn independent_project_then_prefix_oracle_for_complete_and_eof_names() {
    let p = parts();
    let p = NamePattern::new(Group::T, true, &p).unwrap();
    const ALPHABET: &[u8] = b"IiDdX\xff\r ";
    for len in 0..=4 {
        for mut code in 0..ALPHABET.len().pow(len) {
            let mut word = vec![0; len as usize];
            for b in &mut word {
                *b = ALPHABET[code % ALPHABET.len()];
                code /= ALPHABET.len();
            }
            for complete in [false, true] {
                let mut name = b"T-1\\".to_vec();
                name.extend_from_slice(&word);
                // Independent literal projection/class map; trim WHOLE name only.
                let mut projected = name
                    .iter()
                    .copied()
                    .filter(|&b| b != b'\r')
                    .map(|b| match b {
                        b'i' => b'I',
                        b'd' => b'D',
                        other => other,
                    })
                    .collect::<Vec<_>>();
                while projected.last() == Some(&b' ') {
                    projected.pop();
                }
                let observed = &projected[4..];
                let before_high = observed.split(|&b| b == 0xff).next().unwrap();
                let contradicts = !b"ID".starts_with(before_high)
                    || (complete && !observed.contains(&0xff) && observed != b"ID");
                let mut source = name;
                if complete {
                    source.extend_from_slice(b":v;");
                }
                let doc = TmatsDocument::copy_source(&source).unwrap();
                let actual = doc
                    .raw_items()
                    .next()
                    .unwrap()
                    .diagnostic_family_constraint(&p)
                    .unwrap()
                    .unwrap();
                assert_eq!(
                    matches!(actual, R::ExcludedLiteral { .. }),
                    contradicts,
                    "{source:?}"
                );
                if !contradicts {
                    assert_eq!(actual, R::NoContradiction);
                }
                assert_eq!(doc.source_bytes(), source);
            }
        }
    }
}

#[test]
fn managed_owner_queries_are_fresh_without_charge_or_semantic_upgrade() {
    let source = b"T-1\\I\xffD:a;";
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let owner = doc.admit_diagnostic_name(0, &mut budget).unwrap().unwrap();
    let before = budget.charged();
    let ip = parts();
    let ip = NamePattern::new(Group::T, true, &ip).unwrap();
    let ap = [NamePartPattern::new(b"AN1", 0).unwrap()];
    let ap = NamePattern::new(Group::T, true, &ap).unwrap();
    assert_eq!(
        owner.raw_item().diagnostic_family_constraint(&ip),
        Ok(Some(R::NoContradiction))
    );
    assert!(matches!(
        owner.raw_item().diagnostic_family_constraint(&ap),
        Ok(Some(R::ExcludedLiteral { part: 0, .. }))
    ));
    let q = TmatsDocument::copy_source(b"T-2\\ID:v;").unwrap();
    let key = q
        .raw_items()
        .next()
        .unwrap()
        .match_name(&ip)
        .unwrap()
        .unwrap();
    assert!(matches!(
        owner.raw_item().diagnostic_parent_prefix(
            &ip,
            &[P::Occurrence],
            &[key.occurrence().unwrap()]
        ),
        Ok(Some(PR::ExcludedParent { parent: 0, .. }))
    ));
    assert!(owner.raw_item().match_name(&ip).is_err());
    assert!(
        doc.code_name_projection(owner.raw_item().region().code_name_span().unwrap())
            .is_err()
    );
    assert!(
        doc.literal_name_candidates(b"T-1\\ID")
            .unwrap()
            .next()
            .unwrap()
            .match_status()
            .is_err()
    );
    assert_eq!(budget.charged(), before);
    assert_eq!(doc.source_bytes(), source);
    let mut replay = Vec::new();
    doc.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
    let hp = [NamePartPattern::new(b"ID", usize::MAX).unwrap()];
    let hp = NamePattern::new(Group::T, true, &hp).unwrap();
    assert_eq!(
        owner.raw_item().diagnostic_family_constraint(&hp),
        Ok(Some(R::NoContradiction))
    );
}

/// Interpretations: INT-036, INT-042
#[test]
fn all_omitted_controls_keep_literal_byte_locations_and_case_on_both_sides() {
    let p = [NamePartPattern::new(b"id", 0).unwrap()];
    let p = NamePattern::new(Group::T, true, &p).unwrap();
    const CONTROLS:&[u8]=b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";
    for &c in CONTROLS {
        for (last, expected) in [
            (b'D', R::NoContradiction),
            (
                b'X',
                R::ExcludedLiteral {
                    part: 0,
                    source_span: Span::new(6, 1, 10).unwrap(),
                },
            ),
        ] {
            let source = [b't', b'-', b'1', b'\\', b'I', c, last, b':', b'v', b';'];
            let doc = TmatsDocument::copy_source(&source).unwrap();
            assert_eq!(
                doc.raw_items()
                    .next()
                    .unwrap()
                    .diagnostic_family_constraint(&p),
                Ok(Some(expected))
            );
            assert_eq!(doc.source_bytes(), source);
        }
    }
}
