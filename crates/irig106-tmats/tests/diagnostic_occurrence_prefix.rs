//! Slice 4a: a proved prefix can exclude a scope, never establish full relevance.
use irig106_tmats::{
    AsciiNameShape as Shape, DiagnosticLiteralEnd as End, DiagnosticOccurrenceError as Error,
    DiagnosticOccurrenceRelation as Relation, Group, ManagedBudget, NamePartPattern, NamePattern,
    ProjectionError, Span, TmatsDocument,
};
// T-x\ID: 106-24R1 Ch9 Table 9-3 p.9-18, T-x\AN1's presence condition.
fn id_parts() -> [NamePartPattern<'static>; 1] {
    [NamePartPattern::new(b"ID", 0).unwrap()]
}

/// Interpretations: INT-035, INT-038, INT-040, INT-042
#[test]
fn clean_header_excludes_other_occurrences_before_any_suffix_analysis() {
    let parts = id_parts();
    let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
    let queries = TmatsDocument::copy_source(b"T-1\\ID:a;T-2\\ID:a;").unwrap();
    let keys = queries
        .raw_items()
        .map(|i| i.match_name(&pattern).unwrap().unwrap())
        .collect::<Vec<_>>();
    let one = keys[0].occurrence().unwrap();
    let two = keys[1].occurrence().unwrap();
    for (source, end) in [
        (b"T-1\\I".as_slice(), End::EofSuffix),
        (b"T-1\\", End::EofSuffix),
        (b"T-1\\ID:a", End::Complete),
        (b"T-1\\I\xffD:a;", End::Complete),
        (b"T-1\\ID\xff:a;", End::Complete),
        (b"T-1\\\xff:a;", End::Complete),
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        let prefix = item
            .diagnostic_occurrence_prefix(&pattern)
            .unwrap()
            .unwrap();
        assert_eq!(prefix.raw_span(), item.region().raw_span());
        assert_eq!(prefix.name_end(), end);
        assert_eq!(
            prefix.occurrence_span(),
            Some(Span::new(2, 1, source.len()).unwrap())
        );
        assert_eq!(prefix.occurrence().unwrap().raw_bytes(), b"1");
        assert_eq!(prefix.compare(two), Relation::ExcludedOccurrence);
        assert_eq!(prefix.compare(one), Relation::NoContradiction); // NOT compatible/unknown/present.
        if !source.ends_with(b";") {
            assert!(item.region().code_name_span().is_none());
            assert!(item.raw_code_name().is_none());
            assert_eq!(doc.literal_name_candidates(b"T-1\\ID").unwrap().count(), 0);
        }
        assert_eq!(doc.source_bytes(), source);
        let mut replay = Vec::new();
        doc.write_to(&mut replay).unwrap();
        assert_eq!(replay, source);
    }
    // Wrong index arity cannot erase the separately closed occurrence prefix.
    // 106-24R1 Table 9-7 p.9-117, exact WP literal family.
    let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wp = NamePattern::new(Group::D, true, &parts).unwrap();
    let doc = TmatsDocument::copy_source(b"D-1\\WP-1-1-2:v;").unwrap();
    let item = doc.raw_items().next().unwrap();
    assert_eq!(
        item.probe_ascii_name_shape(&wp).unwrap().shape(),
        Shape::WrongShape
    );
    let prefix = item.diagnostic_occurrence_prefix(&wp).unwrap().unwrap();
    assert_eq!(prefix.compare(two), Relation::ExcludedOccurrence);
    assert_eq!(prefix.compare(one), Relation::NoContradiction);
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn high_or_unclosed_header_never_becomes_a_canonical_fact() {
    let parts = id_parts();
    let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"T-10\\ID:a;").unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let ten = key.occurrence().unwrap();
    for source in [
        b"T-1".as_slice(),
        b"T-1\r\n ",
        b"T-1\xff\\ID:a;",
        b"T-\xff1\\ID:a;",
        b"T\xff-1\\ID:a;",
        b"\xffT-1\\ID:a;",
        b"T--1\\ID:a;",
        b"T-1-2\\ID:a;",
        b"TT-1\\ID:a;",
        b"T-1:a\\ID;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        let prefix = item
            .diagnostic_occurrence_prefix(&pattern)
            .unwrap()
            .unwrap();
        assert!(prefix.occurrence_span().is_none(), "{source:?}");
        assert!(prefix.occurrence().is_none());
        assert_eq!(prefix.compare(ten), Relation::NoContradiction);
        assert_eq!(doc.source_bytes(), source);
    }
    for (source, raw) in [
        (b"T-\\ID:a;".as_slice(), b"".as_slice()),
        (b"T-x\\ID:a;", b"x"),
        (b"T-+1\\ID:a;", b"+1"),
        (b"T- 1\\ID:a;", b" 1"),
        (b"T-1 \\ID:a;", b"1 "),
        (b"T-\t\\ID:a;", b"\t"),
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let prefix = doc
            .raw_items()
            .next()
            .unwrap()
            .diagnostic_occurrence_prefix(&pattern)
            .unwrap()
            .unwrap();
        assert_eq!(
            prefix.occurrence_span(),
            Some(Span::new(2, raw.len(), source.len()).unwrap())
        );
        assert!(prefix.occurrence().is_none());
        assert_eq!(prefix.compare(ten), Relation::NoContradiction);
    }
}

/// Interpretations: INT-036, INT-037, INT-038, INT-042
#[test]
fn raw_header_coordinates_controls_canonical_identity_and_case_are_preserved() {
    let source = b"COMMENT:v; \tt-0\r\n01\\I\xffD:a;";
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let before = budget.charged();
    let prefix = {
        let parts = id_parts();
        let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
        let item = doc.raw_items().nth(1).unwrap();
        item.diagnostic_occurrence_prefix(&pattern)
            .unwrap()
            .unwrap()
    };
    assert_eq!(prefix.raw_span(), Span::new(10, 16, source.len()).unwrap());
    assert_eq!(prefix.name_span(), Span::new(10, 13, source.len()).unwrap());
    assert_eq!(
        prefix.occurrence_span(),
        Some(Span::new(14, 5, source.len()).unwrap())
    );
    let token = prefix.occurrence().unwrap();
    assert_eq!(token.raw_bytes(), b"0\r\n01");
    assert_eq!(
        token.raw_bytes().as_ptr(),
        doc.source_bytes()[14..].as_ptr()
    );
    assert_eq!(token.canonical_digits().collect::<Vec<_>>(), b"1");
    assert_eq!(
        token.noncanonical_finding().unwrap().span(),
        prefix.occurrence_span().unwrap()
    );
    assert_eq!(budget.charged(), before);
    assert_eq!(doc.source_bytes(), source);
    let parts = id_parts();
    let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
    for (spelling, query, equal) in [
        (b"00".as_slice(), b"0".as_slice(), true),
        (b"0018446744073709551616", b"18446744073709551616", true),
        (b"18446744073709551616", b"0", false),
        (b"18446744073709551617", b"1", false),
        (b"18446744073709551616", b"18446744073709551617", false),
    ] {
        let mut s = b"T-".to_vec();
        s.extend_from_slice(spelling);
        s.extend_from_slice(b"\\I\xffD:a;");
        let mut q = b"t-".to_vec();
        q.extend_from_slice(query);
        q.extend_from_slice(b"\\id:v;");
        let doc = TmatsDocument::copy_source(&s).unwrap();
        let other = TmatsDocument::copy_source(&q).unwrap();
        let key = other
            .raw_items()
            .next()
            .unwrap()
            .match_name(&pattern)
            .unwrap()
            .unwrap();
        let prefix = doc
            .raw_items()
            .next()
            .unwrap()
            .diagnostic_occurrence_prefix(&pattern)
            .unwrap()
            .unwrap();
        assert_eq!(
            prefix.compare(key.occurrence().unwrap()),
            if equal {
                Relation::NoContradiction
            } else {
                Relation::ExcludedOccurrence
            }
        );
    }
}

/// Interpretations: INT-035, INT-037, INT-040, INT-042
#[test]
fn group_contradictions_precede_remaining_unknowns_but_no_name_is_not_absence() {
    let parts = id_parts();
    let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"T-1\\ID:a;").unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let one = key.occurrence().unwrap();
    for source in [
        b"R-\xff\\ID:a;".as_slice(),
        b"r-2\\I",
        b"D-1\\WP-1-1-x-2:v;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let prefix = doc
            .raw_items()
            .next()
            .unwrap()
            .diagnostic_occurrence_prefix(&pattern)
            .unwrap()
            .unwrap();
        assert_eq!(prefix.compare(one), Relation::ExcludedGroup);
    }
    for source in [b"BROKEN;".as_slice(), b";", b" \r\n\x00\x1a"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert!(
            doc.raw_items()
                .next()
                .unwrap()
                .diagnostic_occurrence_prefix(&pattern)
                .unwrap()
                .is_none()
        );
    }
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xfe\xff",
        b"\xff\xfe",
        b"\x00\x00\xfe\xff",
        b"\xff\xfe\x00\x00",
    ] {
        let mut source = marker.to_vec();
        source.extend_from_slice(b";T-1\\I");
        let doc = TmatsDocument::copy_source(&source).unwrap();
        for item in doc.raw_items() {
            assert!(matches!(
                item.diagnostic_occurrence_prefix(&pattern),
                Err(Error::Projection(
                    ProjectionError::UnsupportedLeadingMarker(_)
                ))
            ));
            let parts = [NamePartPattern::new(b"PN", 0).unwrap()];
            let no_occ = NamePattern::new(Group::G, false, &parts).unwrap();
            assert!(matches!(
                item.diagnostic_occurrence_prefix(&no_occ),
                Err(Error::Projection(
                    ProjectionError::UnsupportedLeadingMarker(_)
                ))
            ));
        }
    }
    let no_occ_parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let no_occ = NamePattern::new(Group::G, false, &no_occ_parts).unwrap();
    assert!(matches!(
        query
            .raw_items()
            .next()
            .unwrap()
            .diagnostic_occurrence_prefix(&no_occ),
        Err(Error::PatternWithoutOccurrence)
    ));
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn every_high_byte_distinguishes_header_uncertainty_from_suffix_damage() {
    let parts = id_parts();
    let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
    let query = TmatsDocument::copy_source(b"T-2\\ID:v;").unwrap();
    let key = query
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let two = key.occurrence().unwrap();
    for high in 0x80..=0xff {
        for (source, proved) in [
            (
                vec![b'T', b'-', b'1', high, b'\\', b'I', b'D', b':', b'v', b';'],
                false,
            ),
            (
                vec![high, b'T', b'-', b'1', b'\\', b'I', b'D', b':', b'v', b';'],
                false,
            ),
            (
                vec![b'T', b'-', b'1', b'\\', b'I', high, b'D', b':', b'v', b';'],
                true,
            ),
        ] {
            let doc = TmatsDocument::copy_source(&source).unwrap();
            let item = doc.raw_items().next().unwrap();
            let prefix = item
                .diagnostic_occurrence_prefix(&pattern)
                .unwrap()
                .unwrap();
            assert_eq!(prefix.occurrence().is_some(), proved, "{source:?}");
            assert_eq!(
                prefix.compare(two),
                if proved {
                    Relation::ExcludedOccurrence
                } else {
                    Relation::NoContradiction
                }
            );
            // Semantic projection still refuses: prefix proof doesn't cure damage.
            assert!(
                doc.code_name_projection(item.region().code_name_span().unwrap())
                    .is_err()
            );
            assert_eq!(doc.source_bytes(), source);
        }
    }
    const CONTROLS:&[u8]=b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";
    for &c in CONTROLS {
        let source = [
            b' ', c, b't', c, b'-', c, b'0', c, b'1', c, b'\\', b'I', 0xff, b'D', b':', b'v', b';',
        ];
        let doc = TmatsDocument::copy_source(&source).unwrap();
        let prefix = doc
            .raw_items()
            .next()
            .unwrap()
            .diagnostic_occurrence_prefix(&pattern)
            .unwrap()
            .unwrap();
        assert_eq!(prefix.occurrence_span(), Some(Span::new(5, 5, 17).unwrap()));
        let token = prefix.occurrence().unwrap();
        assert_eq!(token.raw_bytes(), &source[5..10]);
        assert_eq!(token.raw_bytes().as_ptr(), doc.source_bytes()[5..].as_ptr());
        assert_eq!(token.canonical_digits().collect::<Vec<_>>(), b"1");
        assert_eq!(prefix.compare(two), Relation::ExcludedOccurrence);
    }
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn independent_single_byte_header_oracle_and_group_literals() {
    let parts = id_parts();
    let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
    for byte in 0..=255u8 {
        // Actual framing bytes are independently checked by the literal tests.
        if byte == b':' || byte == b';' {
            continue;
        }
        let source = [b'T', b'-', byte, b'\\', b'I', b'D', b':', b'v', b';'];
        let doc = TmatsDocument::copy_source(&source).unwrap();
        let prefix = doc
            .raw_items()
            .next()
            .unwrap()
            .diagnostic_occurrence_prefix(&pattern)
            .unwrap()
            .unwrap();
        let digits = b"0123456789";
        assert_eq!(
            prefix.occurrence().is_some(),
            digits.contains(&byte),
            "byte {byte}"
        );
        let expected = if byte >= 128 || byte == b'-' {
            None
        } else if byte == b'\\' {
            Some((2, 0))
        } else {
            Some((2, 1))
        };
        assert_eq!(
            prefix.occurrence_span(),
            expected.map(|(s, n)| Span::new(s, n, 9).unwrap()),
            "byte {byte}"
        );
    }
    // Table 9-1 p.9-5 group letters. API-only header metadata for this table
    // cross-check; not attribute definitions or invented H/V/X grammar.
    for (group, letter) in [
        (Group::G, b'G'),
        (Group::T, b'T'),
        (Group::R, b'R'),
        (Group::M, b'M'),
        (Group::P, b'P'),
        (Group::D, b'D'),
        (Group::B, b'B'),
        (Group::S, b'S'),
        (Group::Q, b'Q'),
        (Group::C, b'C'),
        (Group::H, b'H'),
        (Group::V, b'V'),
        (Group::X, b'X'),
    ] {
        let pattern = NamePattern::new(group, true, &parts).unwrap();
        for head in [letter, letter + 32] {
            let source = [head, b'-', b'1', b'\\', b'I', 0xff, b':', b'v', b';'];
            let doc = TmatsDocument::copy_source(&source).unwrap();
            let prefix = doc
                .raw_items()
                .next()
                .unwrap()
                .diagnostic_occurrence_prefix(&pattern)
                .unwrap()
                .unwrap();
            assert_eq!(prefix.group_matches(), Some(true));
            assert_eq!(prefix.occurrence().unwrap().raw_bytes(), b"1");
        }
    }
}

#[test]
fn debug_is_exact_metadata_and_prefix_matching_never_qualifies_a_literal_family() {
    let doc = TmatsDocument::copy_source(b"T-1\\I\xffD:a;").unwrap();
    let parts = id_parts();
    let pattern = NamePattern::new(Group::T, true, &parts).unwrap();
    let prefix = doc
        .raw_items()
        .next()
        .unwrap()
        .diagnostic_occurrence_prefix(&pattern)
        .unwrap()
        .unwrap();
    assert_eq!(
        format!("{prefix:?}"),
        "DiagnosticOccurrencePrefix { raw_span: Span { start: 0, len: 10 }, name_span: Span { start: 0, len: 7 }, name_end: Complete, group_matches: Some(true), occurrence_span: Some(Span { start: 2, len: 1 }), readable: true }"
    );
    let other = TmatsDocument::copy_source(b"T-1\\AN1:v;").unwrap();
    let item = other.raw_items().next().unwrap();
    assert_eq!(
        item.probe_ascii_name_shape(&pattern).unwrap().shape(),
        Shape::LiteralMismatch
    );
    let p = item
        .diagnostic_occurrence_prefix(&pattern)
        .unwrap()
        .unwrap();
    assert_eq!(
        p.compare(prefix.occurrence().unwrap()),
        Relation::NoContradiction
    );
    assert!(item.match_name(&pattern).unwrap().is_none()); // prefix is not family relevance
}
