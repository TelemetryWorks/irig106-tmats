use irig106_tmats::{
    DefinitionCardinality as C, Group, LiteralNameQueryError as E, ManagedBudget, NamePartPattern,
    NamePattern, ProjectionError, ScalarDuplicateRefusal, TmatsDocument,
};

/// Requirements: L3-READ-032
/// Interpretations: INT-035, INT-036, INT-039
#[test]
fn ordered_comments_keep_every_original_value_span_and_ordinal() {
    // Standalone COMMENT, 106-24R1 Ch9 §9.4.2 p.9-3; INT-039 collection policy.
    let source = b";COMMENT:a;G\\COM:g;comment:;COMMENT:\0\xff;COMMENT:a:b;COMMENT;COMMENT";
    let mut budget = ManagedBudget::default();
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let before = budget.charged();
    let mut view = doc.standalone_comments().unwrap();
    assert_eq!(view.cardinality(), C::OrderedCollection);
    assert_eq!(
        format!("{view:?}"),
        "StandaloneComments { cardinality: OrderedCollection, .. }"
    );
    // Independent literal locations and original bytes; no decode/concatenation.
    for (ordinal, start, len, value) in [
        (1, 1, 10, &b"a"[..]),
        (3, 19, 9, &b""[..]),
        (4, 28, 11, &b"\0\xff"[..]),
        (5, 39, 12, &b"a:b"[..]),
    ] {
        let entry = view.next().unwrap();
        assert_eq!(entry.physical_ordinal(), ordinal);
        assert_eq!(entry.recognition_status(), Ok(()));
        let item = entry.raw_item();
        assert_eq!(
            (
                item.region().raw_span().start(),
                item.region().raw_span().len()
            ),
            (start, len)
        );
        assert_eq!(item.raw_value(), Some(value));
        assert_eq!(
            item.raw_bytes().as_ptr(),
            doc.source_bytes()[start..].as_ptr()
        );
        assert_eq!(
            format!("{entry:?}"),
            format!(
                "StandaloneCommentEntry {{ physical_ordinal: {ordinal}, raw_span: Span {{ start: {start}, len: {len} }}, recognized: true, .. }}"
            )
        );
    }
    assert!(view.next().is_none());
    assert!(view.next().is_none());
    assert_eq!(doc.raw_items().count(), 8);
    assert_eq!(budget.charged(), before);
    let mut replay = Vec::new();
    doc.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

/// Requirements: L3-READ-032
/// Interpretations: INT-039
#[test]
fn group_com_and_unreviewed_cardinality_never_become_the_comment_collection() {
    // Group COMMENTS G\COM, 106-24R1 Table 9-2 p.9-13, is not standalone COMMENT.
    let source = b"G\\COM:a;G\\COM:a;COMMENT:one;COMMENT:two;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let parts = [NamePartPattern::new(b"COM", 0).unwrap()];
    let p = NamePattern::new(Group::G, false, &parts).unwrap();
    let mut budget = ManagedBudget::default();
    let group = doc.admit_name_candidates(p, &mut budget).unwrap();
    assert_eq!(
        group.scalar_duplicates(C::Unreviewed).unwrap_err(),
        ScalarDuplicateRefusal::UnreviewedCardinality
    );
    assert_eq!(group.entries().len(), 2); // raw multiplicity remains visible
    assert_eq!(
        group
            .scalar_duplicates(C::SingleEntry)
            .unwrap()
            .next()
            .unwrap()
            .members()
            .map(|m| m.physical_ordinal())
            .collect::<Vec<_>>(),
        [0, 1]
    );
    let comments = doc.standalone_comments().unwrap().collect::<Vec<_>>();
    assert_eq!(
        comments
            .iter()
            .map(|e| e.physical_ordinal())
            .collect::<Vec<_>>(),
        [2, 3]
    );
    for entry in comments {
        assert_eq!(entry.recognition_status(), Ok(()));
        assert!(entry.raw_item().match_name(&p).unwrap().is_none());
    }
    assert_eq!(
        doc.literal_name_candidates(b"G\\COM")
            .unwrap()
            .map(|e| e.raw_item().raw_value().unwrap())
            .collect::<Vec<_>>(),
        [&b"a"[..], &b"a"[..]]
    );
    assert_eq!(doc.source_bytes(), source);
}

/// Requirements: L3-READ-032
/// Interpretations: INT-039
#[test]
fn all_six_orders_preserve_equal_and_empty_comments_without_deduplication() {
    let chunks = [&b"COMMENT:a;"[..], &b"COMMENT:a;"[..], &b"comment:;"[..]];
    let values = [&b"a"[..], &b"a"[..], &b""[..]];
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
        let doc = TmatsDocument::copy_source(&source).unwrap();
        let entries = doc.standalone_comments().unwrap().collect::<Vec<_>>();
        assert_eq!(
            entries
                .iter()
                .map(|e| e.physical_ordinal())
                .collect::<Vec<_>>(),
            [0, 1, 2]
        );
        assert_eq!(
            entries
                .iter()
                .map(|e| e.raw_item().raw_value().unwrap())
                .collect::<Vec<_>>(),
            order.map(|i| values[i])
        );
        assert!(entries.iter().all(|e| e.recognition_status() == Ok(())));
        assert_eq!(doc.standalone_comments().unwrap().count(), 3); // independent scan
    }
}

/// Interpretations: INT-036, INT-037, INT-039
#[test]
fn unprojectable_foreign_names_remain_located_entries_and_scan_continues() {
    let source = b"T-1\\T\xffK1-3:v;COMMENT:a;G\\P\xffN:v;comment:;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let mut view = doc.standalone_comments().unwrap();
    for (ordinal, start, len, error_offset) in [
        (0, 0, 13, Some(5)),
        (1, 13, 10, None),
        (2, 23, 8, Some(26)),
        (3, 31, 9, None),
    ] {
        let entry = view.next().unwrap();
        assert_eq!(entry.physical_ordinal(), ordinal);
        assert_eq!(
            (
                entry.raw_item().region().raw_span().start(),
                entry.raw_item().region().raw_span().len()
            ),
            (start, len)
        );
        match (entry.recognition_status(), error_offset) {
            (Err(ProjectionError::NonAsciiByte(s)), Some(offset)) => {
                assert_eq!((s.start(), s.len()), (offset, 1))
            }
            (Ok(()), None) => {}
            other => panic!("unexpected recognition evidence {other:?}"),
        }
    }
    assert!(view.next().is_none());
    assert!(view.next().is_none());
    assert_eq!(doc.source_bytes(), source);
}

/// Interpretations: INT-035, INT-039
#[test]
fn whole_names_only_and_eof_never_fabricates_a_comment() {
    for source in [
        &b"G\\COM:g;R-1\\COM:r;G\\COMMENT:x;COM:x;COMMENTS:x;COMMENT-1:x;COMMENT\\X:x;X\\COMMENT:x;X:COMMENT;COMMENT; COMMENT "[..],
        b"X:v;COMMENT",b" COMMENT ",b"COMMENT:v",b"COMMENT;",b":COMMENT;",b"",b" \r\n\0\x1a",
    ] {
        let doc=TmatsDocument::copy_source(source).unwrap();
        assert!(doc.standalone_comments().unwrap().next().is_none());
        assert_eq!(doc.source_bytes(),source);
    }
}

/// Interpretations: INT-037
#[test]
fn document_markers_refuse_before_any_empty_or_named_result() {
    for (signature, len) in [
        (&b"\xef\xbb\xbf"[..], 3),
        (&b"\xfe\xff"[..], 2),
        (&b"\xff\xfe"[..], 2),
        (&b"\0\0\xfe\xff"[..], 4),
        (&b"\xff\xfe\0\0"[..], 2),
    ] {
        for suffix in [&b""[..], &b"COMMENT:v;"[..]] {
            let mut source = signature.to_vec();
            source.extend_from_slice(suffix);
            let doc = TmatsDocument::copy_source(&source).unwrap();
            match doc.standalone_comments().unwrap_err() {
                E::DocumentEncodingMarker(marker) => {
                    assert_eq!((marker.span().start(), marker.span().len()), (0, len))
                }
                error => panic!("unexpected guard error {error:?}"),
            }
            assert_eq!(doc.source_bytes(), source);
        }
    }
}

/// Interpretations: INT-036, INT-039
#[test]
fn projected_name_keeps_raw_controls_findings_and_independent_fused_views() {
    use irig106_tmats::CharacterFindingKind::{
        InternalNameOmissionInformation as O, NulFieldInformation as N,
    };
    let source = b" \tCO\r\nMMENT\0 : a \0b;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let expected = [(O, vec![(4, 2)]), (N, vec![(11, 1)]), (N, vec![(17, 1)])];
    let notices = || {
        doc.character_findings()
            .map(|f| {
                (
                    f.kind(),
                    f.locations()
                        .map(|s| (s.start(), s.len()))
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(notices(), expected);
    let first = {
        let mut temporary = doc.standalone_comments().unwrap();
        temporary.next().unwrap()
    };
    assert_eq!(
        first.raw_item().raw_code_name(),
        Some(&b" \tCO\r\nMMENT\0 "[..])
    );
    assert_eq!(first.raw_item().raw_value(), Some(&b" a \0b"[..]));
    assert_eq!(first.recognition_status(), Ok(()));
    let mut second = doc.standalone_comments().unwrap();
    fn fused<T: std::iter::FusedIterator>(_: &T) {}
    fused(&second);
    let before = format!("{second:?}");
    assert_eq!(
        before,
        "StandaloneComments { cardinality: OrderedCollection, .. }"
    );
    assert_eq!(second.next().unwrap().raw_item().raw_bytes(), source);
    assert!(second.next().is_none());
    assert!(second.next().is_none());
    assert_eq!(notices(), expected);
    let mut replay = Vec::new();
    doc.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

#[test]
fn large_raw_value_cannot_expand_metadata_debug() {
    let mut source = b"COMMENT:".to_vec();
    source.extend(std::iter::repeat_n(0xff, 1 << 20));
    source.push(b';');
    let doc = TmatsDocument::copy_source(&source).unwrap();
    let mut view = doc.standalone_comments().unwrap();
    assert!(format!("{view:?}").len() < 256);
    let entry = view.next().unwrap();
    assert!(format!("{entry:?}").len() < 256);
    assert!(format!("{entry:#?}").len() < 512);
    assert_eq!(entry.raw_item().raw_value().unwrap().len(), 1 << 20);
    assert_eq!(entry.recognition_status(), Ok(()));
    assert!(view.next().is_none());
    assert_eq!(doc.source_bytes(), source);
}
