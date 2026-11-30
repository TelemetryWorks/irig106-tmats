//! One supplied document/full key; no governing-record or field qualification.
use irig106_tmats::{
    DiagnosticPresenceError as E, DiagnosticPresenceEvidence as V, DiagnosticPresenceStatus as S,
    Group, ManagedBudget, NamePartPattern, NamePattern, ProjectionError, TmatsDocument,
};
fn id() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Table 9-3 p.9-18, AN1 condition.
    [NamePartPattern::new(b"ID", 0).unwrap()]
}

/// Interpretations: INT-035, INT-038, INT-039, INT-042
#[test]
fn complete_scan_exact_presence_wins_and_every_duplicate_and_diagnostic_survives() {
    let p = id();
    let p = NamePattern::new(Group::T, true, &p).unwrap();
    let q = TmatsDocument::copy_source(b"T-1\\ID:query-only;").unwrap();
    let key = q
        .raw_items()
        .next()
        .unwrap()
        .match_name(&p)
        .unwrap()
        .unwrap();
    let source=b";T-1\\I\xffD:v;T-1\xffD:v;BROKEN;T-1\\ID:;t-01\\id:\xff;T-1\\ID:bad;T-2\\ID:v; \r\n\0\x1a";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let query = doc.diagnostic_presence(p, &key).unwrap();
    let summary = query.summary().unwrap();
    assert_eq!(summary.status(), S::Present);
    assert_eq!(summary.scanned_regions(), 9);
    assert_eq!(summary.exact_matches(), 3);
    assert_eq!(summary.compatible_damage(), 1);
    assert_eq!(summary.analysis_required(), 2);
    assert_eq!(summary.excluded_regions(), 1);
    assert_eq!(summary.layout_regions(), 2);
    assert_eq!(summary.diagnostic_known_is_specified(), Some(true));
    assert_eq!(summary.diagnostic_known_is_not_specified(), Some(false));
    let expected = [
        V::NoDiagnosticName,
        V::CompatibleNameCompletion,
        V::AnalysisRequired,
        V::NoDiagnosticName,
        V::Exact,
        V::Exact,
        V::Exact,
    ];
    let items = query.items().collect::<Vec<_>>();
    assert_eq!(items.len(), 9);
    for (ordinal, item) in items.iter().enumerate() {
        assert_eq!(item.physical_ordinal(), ordinal);
        if ordinal < 7 {
            assert_eq!(item.evidence(), Ok(expected[ordinal]));
        }
        assert_eq!(
            item.raw_item().raw_bytes().as_ptr(),
            doc.source_bytes()[item.raw_item().region().raw_span().start()..].as_ptr()
        );
    }
    assert_eq!(query.summary().unwrap(), summary);
    assert_eq!(doc.source_bytes(), source);
    let mut replay = Vec::new();
    doc.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
    assert!(doc.non_ascii_findings().count() > 0);
    assert!(doc.framing_findings().count() > 0);
}

/// Interpretations: INT-037, INT-040, INT-042
#[test]
fn zero_exact_distinguishes_confirmed_blockers_unfinished_analysis_and_proven_absence() {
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
    for (source, status, compatible, analysis) in [
        (b"T-1\\I\xffD:v;".as_slice(), S::CannotEvaluate, 1, 0),
        (b"T-1\\I\xffD:v;T-1\xffD:v;", S::CannotEvaluate, 1, 1),
        (b"COMMENT:x;T-1\\I", S::CannotEvaluate, 1, 0),
        (b"T-1\\ID:a", S::CannotEvaluate, 1, 0),
        (b"T-1\xffD:v;", S::AnalysisRequired, 0, 1),
        (b"T-1\\I\xff2:v;", S::AnalysisRequired, 0, 1),
        (b"BROKEN;", S::AnalysisRequired, 0, 1),
        (b"T-1\\ID;", S::AnalysisRequired, 0, 1),
        (b"R-1\\ID:v;T-2\\I\xffD:v;", S::Absent, 0, 0),
        (b"COMMENT:x;T-2\\I", S::Absent, 0, 0),
        (b"T-1\\D\xffI:v;", S::Absent, 0, 0),
        (b"", S::Absent, 0, 0),
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let summary = doc.diagnostic_presence(p, &key).unwrap().summary().unwrap();
        assert_eq!(summary.status(), status, "{source:?}");
        assert_eq!(summary.exact_matches(), 0);
        assert_eq!(summary.compatible_damage(), compatible);
        assert_eq!(summary.analysis_required(), analysis);
        assert_eq!(
            summary.diagnostic_known_is_specified(),
            if status == S::Absent {
                Some(false)
            } else {
                None
            }
        );
        assert_eq!(
            summary.diagnostic_known_is_not_specified(),
            if status == S::Absent {
                Some(true)
            } else {
                None
            }
        );
        assert_eq!(doc.source_bytes(), source);
    }
}

/// Interpretations: INT-035, INT-042
#[test]
fn no_name_is_harmless_only_for_the_independent_layout_set() {
    const LAYOUT:&[u8]=b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x20\x7f";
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
    for byte in 0..=255u8 {
        if byte == b':' || byte == b';' {
            continue;
        }
        let source = [byte, b';'];
        let doc = TmatsDocument::copy_source(&source).unwrap();
        let summary = doc.diagnostic_presence(p, &key).unwrap().summary().unwrap();
        assert_eq!(
            summary.status(),
            if LAYOUT.contains(&byte) {
                S::Absent
            } else {
                S::AnalysisRequired
            },
            "byte={byte}"
        );
        assert_eq!(
            summary.layout_regions(),
            usize::from(LAYOUT.contains(&byte))
        );
        assert_eq!(summary.scanned_regions(), 1);
    }
    for source in [b";;;;".as_slice(), b" \r\n;\0\x1a\x7f", b"\0\x1a\x7f "] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let summary = doc.diagnostic_presence(p, &key).unwrap().summary().unwrap();
        assert_eq!(summary.status(), S::Absent);
        assert_eq!(summary.scanned_regions(), summary.layout_regions());
    }
}

#[test]
fn factory_validates_empty_and_no_name_requests_and_markers_first() {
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
    let op = id();
    let op = NamePattern::new(Group::R, true, &op).unwrap();
    for source in [b"".as_slice(), b"BROKEN;", b";", b"T-1\\ID:v;"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert!(matches!(
            doc.diagnostic_presence(op, &key),
            Err(E::KeyPatternMismatch)
        ));
    }
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xfe\xff",
        b"\xff\xfe",
        b"\0\0\xfe\xff",
        b"\xff\xfe\0\0",
    ] {
        let doc = TmatsDocument::copy_source(marker).unwrap();
        assert!(matches!(
            doc.diagnostic_presence(op, &key),
            Err(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))
        ));
    }
}

/// Interpretations: INT-035, INT-039, INT-042
#[test]
fn independent_category_subsets_and_orders_pin_reduction_and_complete_counts() {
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
    let fixtures = [
        b"T-1\\ID:;".as_slice(),
        b"T-1\\I\xffD:v;",
        b"T-1\xffD:v;",
        b"T-2\\ID:v;",
        b";",
    ];
    for mask in 0..32u32 {
        for order in [[0, 1, 2, 3, 4], [4, 3, 2, 1, 0], [1, 2, 3, 4, 0]] {
            let mut source = Vec::new();
            for i in order {
                if mask & (1 << i) != 0 {
                    source.extend_from_slice(fixtures[i]);
                }
            }
            let doc = TmatsDocument::copy_source(&source).unwrap();
            let summary = doc.diagnostic_presence(p, &key).unwrap().summary().unwrap();
            let expected = if mask & 1 != 0 {
                S::Present
            } else if mask & 2 != 0 {
                S::CannotEvaluate
            } else if mask & 4 != 0 {
                S::AnalysisRequired
            } else {
                S::Absent
            };
            assert_eq!(summary.status(), expected, "mask={mask} order={order:?}");
            assert_eq!(summary.scanned_regions(), mask.count_ones() as usize);
            assert_eq!(summary.exact_matches(), usize::from(mask & 1 != 0));
            assert_eq!(summary.compatible_damage(), usize::from(mask & 2 != 0));
            assert_eq!(summary.analysis_required(), usize::from(mask & 4 != 0));
            assert_eq!(summary.excluded_regions(), usize::from(mask & 8 != 0));
            assert_eq!(summary.layout_regions(), usize::from(mask & 16 != 0));
            assert_eq!(
                summary.diagnostic_known_is_not_specified(),
                summary.diagnostic_known_is_specified().map(|b| !b)
            );
            assert_eq!(doc.source_bytes(), source);
        }
    }
}

/// Interpretations: INT-038, INT-040, INT-042
#[test]
fn canonical_full_keys_wrong_arity_and_other_documents_never_invent_presence() {
    // 106-24R1 Table 9-7 p.9-117.
    let p = [NamePartPattern::new(b"WP", 4).unwrap()];
    let p = NamePattern::new(Group::D, true, &p).unwrap();
    let q = TmatsDocument::copy_source(
        b"D-1\\WP-1-1-1-2:v;D-1\\WP-1-1-2-2:v;D-1\\WP-1-1-1-3:v;D-2\\WP-1-1-1-2:v;",
    )
    .unwrap();
    let keys = q
        .raw_items()
        .map(|i| i.match_name(&p).unwrap().unwrap())
        .collect::<Vec<_>>();
    let doc = TmatsDocument::copy_source(b"D-01\\WP-01-1-x-02:v;").unwrap();
    for key in &keys[..2] {
        assert_eq!(
            doc.diagnostic_presence(p, key)
                .unwrap()
                .summary()
                .unwrap()
                .status(),
            S::CannotEvaluate
        );
    }
    for key in &keys[2..] {
        assert_eq!(
            doc.diagnostic_presence(p, key)
                .unwrap()
                .summary()
                .unwrap()
                .status(),
            S::Absent
        );
    }
    let doc = TmatsDocument::copy_source(b"D-1\\WP-1-1-x-2-9:v;").unwrap();
    assert_eq!(
        doc.diagnostic_presence(p, &keys[0])
            .unwrap()
            .summary()
            .unwrap()
            .status(),
        S::AnalysisRequired
    );
    assert_eq!(
        doc.diagnostic_presence(p, &keys[3])
            .unwrap()
            .summary()
            .unwrap()
            .status(),
        S::Absent
    );
    // Query document is not imported; no default makes empty text specified.
    let empty = TmatsDocument::copy_source(b"").unwrap();
    assert_eq!(
        empty
            .diagnostic_presence(p, &keys[0])
            .unwrap()
            .summary()
            .unwrap()
            .status(),
        S::Absent
    );
}

#[test]
fn borrowed_exhaustive_items_are_fused_independent_and_metadata_debug_only() {
    let p = id();
    let p = NamePattern::new(Group::T, true, &p).unwrap();
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(b";T-1\\ID:;", &mut budget).unwrap();
    let q = TmatsDocument::admit_source(b"T-1\\ID:v;", &mut budget).unwrap();
    let key = q
        .raw_items()
        .next()
        .unwrap()
        .admit_name_match(&p, &mut budget)
        .unwrap()
        .unwrap();
    let before = budget.charged();
    let query = doc.diagnostic_presence(p, &key).unwrap();
    assert_eq!(format!("{query:?}"), "DiagnosticPresenceQuery { .. }");
    let mut items = {
        let temporary = doc.diagnostic_presence(p, &key).unwrap();
        temporary.items()
    };
    fn fused<T: std::iter::FusedIterator>(_: &T) {}
    fused(&items);
    assert_eq!(format!("{items:?}"), "DiagnosticPresenceItems { .. }");
    let layout = items.next().unwrap();
    assert_eq!(
        format!("{layout:?}"),
        "DiagnosticPresenceItem { physical_ordinal: 0, raw_span: Span { start: 0, len: 1 }, evidence: Ok(NoDiagnosticName) }"
    );
    assert_eq!(query.summary().unwrap().scanned_regions(), 2); // does not consume items
    let exact = items.next().unwrap();
    assert_eq!(exact.physical_ordinal(), 1);
    assert_eq!(exact.evidence(), Ok(V::Exact));
    assert_eq!(
        exact.raw_item().raw_bytes().as_ptr(),
        doc.source_bytes()[1..].as_ptr()
    );
    assert!(items.next().is_none());
    assert!(items.next().is_none());
    assert_eq!(query.items().count(), 2);
    assert_eq!(budget.charged(), before);
    assert_eq!(
        query.summary().unwrap().diagnostic_known_is_not_specified(),
        Some(false)
    );
}
