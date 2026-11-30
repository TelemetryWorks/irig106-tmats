//! Per-item positive/negative/unfinished evidence, never document absence.
use irig106_tmats::{
    AsciiIndexPosition as P, DiagnosticFamilyConstraint as F, DiagnosticPresenceError as E,
    DiagnosticPresenceEvidence as R, Group, ManagedBudget, NamePartPattern, NamePattern,
    ProjectionError, Span, TmatsDocument,
};
fn id() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Table 9-3 p.9-18 AN1 condition.
    [NamePartPattern::new(b"ID", 0).unwrap()]
}
fn wp() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Table 9-7 p.9-117.
    [NamePartPattern::new(b"WP", 4).unwrap()]
}

/// Interpretations: INT-035, INT-036, INT-038, INT-039, INT-042
#[test]
fn exact_presence_ignores_values_and_keeps_all_canonical_duplicates() {
    let p = id();
    let p = NamePattern::new(Group::T, true, &p).unwrap();
    let query = TmatsDocument::copy_source(b"T-1\\ID:query-only;").unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&p)
        .unwrap()
        .unwrap();
    let source = b";T-1\\ID:;t-01\\i\rd:\xff;T-1\\ID:bad;T-1\\ID:;T-2\\ID:other;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let expected = [
        R::NoDiagnosticName,
        R::Exact,
        R::Exact,
        R::Exact,
        R::Exact,
        R::ExcludedIndex {
            position: P::Occurrence,
            source_span: Span::new(41, 1, source.len()).unwrap(),
        },
    ];
    for (item, expected) in doc.raw_items().zip(expected) {
        assert_eq!(item.diagnostic_presence_evidence(&p, &key), Ok(expected));
    }
    assert_eq!(doc.source_bytes(), source);
    let mut replay = Vec::new();
    doc.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
    // Query values/document supply no actual candidates in the scanned document.
    let other = TmatsDocument::copy_source(b"R-1\\ID:x;").unwrap();
    assert!(matches!(
        other
            .raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&p, &key),
        Ok(R::ExcludedFamily(F::ExcludedGroup))
    ));
}

/// Interpretations: INT-038, INT-040, INT-042
#[test]
fn aligned_bad_parent_never_shifts_governed_index_and_known_mismatch_wins() {
    let p = wp();
    let p = NamePattern::new(Group::D, true, &p).unwrap();
    let queries = TmatsDocument::copy_source(
        b"D-1\\WP-1-1-1-2:v;D-1\\WP-1-1-2-2:v;D-1\\WP-1-1-1-3:v;D-2\\WP-1-1-1-2:v;",
    )
    .unwrap();
    let keys = queries
        .raw_items()
        .map(|i| i.match_name(&p).unwrap().unwrap())
        .collect::<Vec<_>>();
    let source = b"D-1\\WP-1-1-x-2:v;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let item = doc.raw_items().next().unwrap();
    for key in &keys[..2] {
        assert_eq!(
            item.diagnostic_presence_evidence(&p, key),
            Ok(R::CompatibleIndexDamage)
        );
    }
    assert_eq!(
        item.diagnostic_presence_evidence(&p, &keys[2]),
        Ok(R::ExcludedIndex {
            position: P::PartIndex { part: 0, index: 3 },
            source_span: Span::new(13, 1, 17).unwrap()
        })
    );
    assert_eq!(
        item.diagnostic_presence_evidence(&p, &keys[3]),
        Ok(R::ExcludedIndex {
            position: P::Occurrence,
            source_span: Span::new(2, 1, 17).unwrap()
        })
    );
    for source in [b"D-1\\WP-1-1-x-2-9:v;".as_slice(), b"D-1\\WP-1-1-x:v;"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        assert_eq!(
            item.diagnostic_presence_evidence(&p, &keys[0]),
            Ok(R::AnalysisRequired)
        );
        assert!(matches!(
            item.diagnostic_presence_evidence(&p, &keys[3]),
            Ok(R::ExcludedIndex {
                position: P::Occurrence,
                ..
            })
        ));
    }
}

/// Interpretations: INT-035, INT-037, INT-040, INT-042
#[test]
fn separator_free_witnesses_confirm_blockers_without_creating_fields_or_keys() {
    let p = id();
    let p = NamePattern::new(Group::T, true, &p).unwrap();
    let queries = TmatsDocument::copy_source(b"T-1\\ID:v;T-2\\ID:v;").unwrap();
    let keys = queries
        .raw_items()
        .map(|i| i.match_name(&p).unwrap().unwrap())
        .collect::<Vec<_>>();
    for source in [
        b"T-1\\I\xffD:a;".as_slice(),
        b"T-1\\I\xff:a;",
        b"T-1\\ID\xff:a;",
        b"T-1\\ID:a",
        b"T-1\\I",
        b"T-1\\",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        assert_eq!(
            item.diagnostic_presence_evidence(&p, &keys[0]),
            Ok(R::CompatibleNameCompletion),
            "{source:?}"
        );
        assert!(matches!(
            item.diagnostic_presence_evidence(&p, &keys[1]),
            Ok(R::ExcludedIndex {
                position: P::Occurrence,
                ..
            })
        ));
        assert!(!matches!(item.match_name(&p), Ok(Some(_))));
        if !source.ends_with(b";") {
            assert!(item.raw_code_name().is_none());
            assert_eq!(doc.literal_name_candidates(b"T-1\\ID").unwrap().count(), 0);
        }
        assert_eq!(doc.source_bytes(), source);
    }
    for source in [
        b"T-1\xffD:a;".as_slice(),
        b"T-1\\I\xff2:a;",
        b"T-\xff\\ID:a;",
        b"T-x\\I\xffD:a;",
        b"T-1",
        b"T-1\\I\xffD-2:a;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_presence_evidence(&p, &keys[0]),
            Ok(R::AnalysisRequired),
            "{source:?}"
        );
    }
    let doc = TmatsDocument::copy_source(b"T-1\\D\xffI:a;").unwrap();
    assert!(matches!(
        doc.raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&p, &keys[0]),
        Ok(R::ExcludedFamily(F::ExcludedLiteral { .. }))
    ));
}

#[test]
fn request_errors_precede_no_name_and_markers_still_refuse_first() {
    let p = id();
    let p = NamePattern::new(Group::T, true, &p).unwrap();
    let query = TmatsDocument::copy_source(b"T-1\\ID:v;").unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&p)
        .unwrap()
        .unwrap();
    let other = id();
    let other = NamePattern::new(Group::R, true, &other).unwrap();
    for source in [
        b"BROKEN;".as_slice(),
        b";",
        b" \r\n\x00\x1a",
        b"R-2\\ID:v;",
        b"T-1\\ID:v;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        assert_eq!(
            item.diagnostic_presence_evidence(&other, &key),
            Err(E::KeyPatternMismatch)
        );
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
                item.diagnostic_presence_evidence(&other, &key),
                Err(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))
            ));
        }
    }
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn nested_completion_is_an_existential_witness_not_a_unique_split() {
    // 106-24R1 Table 9-7 p.9-117: zero-index MNF literal and N-y-n-m.
    let p = [
        NamePartPattern::new(b"mnf", 0).unwrap(),
        NamePartPattern::new(b"n", 3).unwrap(),
    ];
    let p = NamePattern::new(Group::D, true, &p).unwrap();
    let queries = TmatsDocument::copy_source(
        b"D-01\\MNF\\N-002-3-0004:v;D-2\\MNF\\N-2-3-4:v;D-1\\MNF\\N-2-3-5:v;D-1\\MNF\\N-2-3-45:v;",
    )
    .unwrap();
    let keys = queries
        .raw_items()
        .map(|i| i.match_name(&p).unwrap().unwrap())
        .collect::<Vec<_>>();
    for source in [
        b"d-1\\MNF\\n\xff-2-03-4:v;".as_slice(),
        b"D-001\\M\xffNF\\N-2-3-4:v;",
        b"D-1\\MNF\\N-2-3-4",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        assert_eq!(
            item.diagnostic_presence_evidence(&p, &keys[0]),
            Ok(R::CompatibleNameCompletion),
            "{source:?}"
        );
        assert!(matches!(
            item.diagnostic_presence_evidence(&p, &keys[1]),
            Ok(R::ExcludedIndex {
                position: P::Occurrence,
                ..
            })
        ));
        assert!(!matches!(item.match_name(&p), Ok(Some(_))));
        assert_eq!(doc.source_bytes(), source);
    }
    // Later facts beyond a damaged literal cannot be used as exclusions merely
    // because this particular separator-free witness fails for the query.
    let doc = TmatsDocument::copy_source(b"D-1\\M\xffNF\\N-2-3-4:v;").unwrap();
    assert_eq!(
        doc.raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&p, &keys[2]),
        Ok(R::AnalysisRequired)
    );
    // An actual path separator closes the preceding high-byte literal even
    // when the last component of the NAME is open at EOF.
    let closed_literal = TmatsDocument::copy_source(b"D-1\\M\xffN\\N-2-3-4").unwrap();
    assert_eq!(
        closed_literal
            .raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&p, &keys[0]),
        Ok(R::AnalysisRequired)
    );
    let doc = TmatsDocument::copy_source(b"D-1\\MNF\\N-2-3-4").unwrap();
    assert_eq!(
        doc.raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&p, &keys[3]),
        Ok(R::AnalysisRequired)
    ); // EOF 4 could grow to 45.
    for source in [
        b"D-1-9\\MNF\\N\xff-2-3-4:v;".as_slice(),
        b"D-1\\MNF-1\\N\xff-2-3-4:v;",
        b"D-1\\MNF\\N\xff-2-3-4-9:v;",
        b"D-1\\MNF\\N-2-3-\xff:v;",
        b"D-1\\MNF\\N\xff-2-3-x:v;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_presence_evidence(&p, &keys[0]),
            Ok(R::AnalysisRequired),
            "{source:?}"
        );
    }
    let doc = TmatsDocument::copy_source(b"D-1\\MNF\\N-2-3-4:\xff;").unwrap();
    assert_eq!(
        doc.raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&p, &keys[0]),
        Ok(R::Exact)
    );
}

/// Interpretations: INT-038, INT-040, INT-042
#[test]
fn independent_all_slot_damage_and_scope_matrix_keeps_positions_and_canonical_identity() {
    let p = wp();
    let p = NamePattern::new(Group::D, true, &p).unwrap();
    let base = [
        b"00".as_slice(),
        b"1\r\n0",
        b"18446744073709551616",
        b"3",
        b"004",
    ];
    let matching = [b"0".as_slice(), b"10", b"18446744073709551616", b"3", b"4"];
    let different = [b"1".as_slice(), b"1", b"18446744073709551617", b"4", b"5"];
    fn name(tokens: [&[u8]; 5]) -> Vec<u8> {
        let mut source = b"D-".to_vec();
        source.extend_from_slice(tokens[0]);
        source.extend_from_slice(b"\\WP");
        for t in &tokens[1..] {
            source.push(b'-');
            source.extend_from_slice(t);
        }
        source.extend_from_slice(b":v;");
        source
    }
    let positions = [
        P::Occurrence,
        P::PartIndex { part: 0, index: 0 },
        P::PartIndex { part: 0, index: 1 },
        P::PartIndex { part: 0, index: 2 },
        P::PartIndex { part: 0, index: 3 },
    ];
    for unknown in 0..32 {
        let tokens = std::array::from_fn(|i| {
            if unknown & (1 << i) != 0 {
                b"x".as_slice()
            } else {
                base[i]
            }
        });
        let source = name(tokens);
        let doc = TmatsDocument::copy_source(&source).unwrap();
        let item = doc.raw_items().next().unwrap();
        let mut offset = 2;
        let mut spans = Vec::new();
        for (i, t) in tokens.iter().enumerate() {
            if i == 1 {
                offset += 3;
            }
            spans.push(Span::new(offset, t.len(), source.len()).unwrap());
            offset += t.len() + 1;
        }
        for mask in 0..32 {
            let requested = std::array::from_fn(|i| {
                if mask & (1 << i) != 0 {
                    different[i]
                } else {
                    matching[i]
                }
            });
            let q = name(requested);
            let q = TmatsDocument::copy_source(&q).unwrap();
            let key = q
                .raw_items()
                .next()
                .unwrap()
                .match_name(&p)
                .unwrap()
                .unwrap();
            let first = (0..5).find(|i| mask & (1 << i) != 0 && unknown & (1 << i) == 0);
            let expected = match first {
                Some(i) => R::ExcludedIndex {
                    position: positions[i],
                    source_span: spans[i],
                },
                None if unknown != 0 => R::CompatibleIndexDamage,
                None => R::Exact,
            };
            assert_eq!(
                item.diagnostic_presence_evidence(&p, &key),
                Ok(expected),
                "unknown={unknown} mask={mask}"
            );
        }
        assert_eq!(doc.source_bytes(), source);
    }
}

/// Interpretations: INT-035, INT-037, INT-038, INT-042
#[test]
fn all_high_bytes_and_eof_mode_preserve_only_safe_literal_completion_witnesses() {
    let p = id();
    let p = NamePattern::new(Group::T, true, &p).unwrap();
    let q = TmatsDocument::copy_source(b"T-1\\ID:v;").unwrap();
    let key = q
        .raw_items()
        .next()
        .unwrap()
        .match_name(&p)
        .unwrap()
        .unwrap();
    for high in 0x80..=0xff {
        for tail in [
            vec![b'I', high, b'D'],
            vec![high, b'I', b'D'],
            vec![b'I', b'D', high],
            vec![b'I', high],
        ] {
            let source = [b"T-1\\".as_slice(), &tail, b":v;"].concat();
            let doc = TmatsDocument::copy_source(&source).unwrap();
            let item = doc.raw_items().next().unwrap();
            assert_eq!(
                item.diagnostic_presence_evidence(&p, &key),
                Ok(R::CompatibleNameCompletion)
            );
            assert!(item.match_name(&p).is_err());
        }
        let source = [b"T-1".as_slice(), &[high], b"D:v;"].concat();
        let doc = TmatsDocument::copy_source(&source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_presence_evidence(&p, &key),
            Ok(R::AnalysisRequired)
        );
    }
    let doc = TmatsDocument::copy_source(b"T-1\\I:v").unwrap();
    assert!(matches!(
        doc.raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&p, &key),
        Ok(R::ExcludedFamily(F::ExcludedLiteral { .. }))
    )); // Colon closes I; unread EOF cannot add D.
    // Table 9-4 p.9-48. The actual '-' closes '*T'; EOF cannot append K1
    // before that delimiter, so a failed fixed-split witness stays unfinished.
    let indexed = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let indexed = NamePattern::new(Group::R, true, &indexed).unwrap();
    let rq = TmatsDocument::copy_source(b"R-1\\TK1-1:v;").unwrap();
    let rkey = rq
        .raw_items()
        .next()
        .unwrap()
        .match_name(&indexed)
        .unwrap()
        .unwrap();
    let raw = TmatsDocument::copy_source(b"R-1\\\xffT-1").unwrap();
    assert_eq!(
        raw.raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&indexed, &rkey),
        Ok(R::AnalysisRequired)
    );
    for byte in 0..=255 {
        let source = [b"T-1\\ID:".as_slice(), &[byte], b";"].concat();
        let doc = TmatsDocument::copy_source(&source).unwrap();
        assert_eq!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_presence_evidence(&p, &key),
            Ok(R::Exact)
        );
        assert_eq!(doc.source_bytes(), source);
    }
}

#[test]
fn existing_managed_owner_and_query_storage_do_not_change_during_assessment() {
    let source = b"T-1\\I\xffD:v;";
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let owner = doc.admit_diagnostic_name(0, &mut budget).unwrap().unwrap();
    let before = budget.charged();
    let pointer = owner.raw_item().raw_bytes().as_ptr();
    let p = id();
    let p = NamePattern::new(Group::T, true, &p).unwrap();
    let q = TmatsDocument::admit_source(b"T-1\\ID:v;", &mut budget).unwrap();
    let key = q
        .raw_items()
        .next()
        .unwrap()
        .admit_name_match(&p, &mut budget)
        .unwrap()
        .unwrap();
    let charged = budget.charged();
    for _ in 0..3 {
        assert_eq!(
            owner.raw_item().diagnostic_presence_evidence(&p, &key),
            Ok(R::CompatibleNameCompletion)
        );
        assert_eq!(budget.charged(), charged);
        assert_eq!(owner.raw_item().raw_bytes().as_ptr(), pointer);
    }
    assert!(charged > before);
    assert_eq!(doc.source_bytes(), source);
    assert_eq!(
        format!("{:?}", R::CompatibleNameCompletion),
        "CompatibleNameCompletion"
    );
    // No occurrence is inferred/defaulted for the unindexed group G pattern.
    let gp = [NamePartPattern::new(b"106", 0).unwrap()];
    let gp = NamePattern::new(Group::G, false, &gp).unwrap();
    let gq = TmatsDocument::copy_source(b"G\\106:24;").unwrap();
    let gkey = gq
        .raw_items()
        .next()
        .unwrap()
        .match_name(&gp)
        .unwrap()
        .unwrap();
    let g = TmatsDocument::copy_source(b"G\\10\xff6:24;").unwrap();
    assert_eq!(
        g.raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&gp, &gkey),
        Ok(R::CompatibleNameCompletion)
    );
    let g = TmatsDocument::copy_source(b"G-0\\10\xff6:24;").unwrap();
    assert_eq!(
        g.raw_items()
            .next()
            .unwrap()
            .diagnostic_presence_evidence(&gp, &gkey),
        Ok(R::AnalysisRequired)
    );
}
