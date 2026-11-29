//! INT-038 per-name information collection, not cross-item collision grouping.
//! Cited shapes: 106-24R1 Ch9 Table 9-4 p.9-48 and Table 9-7 p.9-117.

use irig106_tmats::{Group, NamePartPattern, NamePattern, Span, TmatsDocument};

/// Requirements: L3-READ-027
/// Interpretations: INT-038
#[test]
fn noncanonical_index_is_visible_for_every_duplicate_occurrence() {
    let source = b"D-01\\MN-001-02:a;D-01\\MN-001-02:a;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = [NamePartPattern::new(b"MN", 2).unwrap()];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let mut spans = Vec::new();
    for item in document.raw_items() {
        let name = item.match_name(&pattern).unwrap().unwrap();
        let first: Vec<_> = name
            .noncanonical_findings()
            .map(|finding| finding.span())
            .collect();
        assert_eq!(
            first,
            name.noncanonical_findings()
                .map(|finding| finding.span())
                .collect::<Vec<_>>()
        );
        assert_eq!(name.noncanonical_findings().take(1).count(), 1);
        spans.extend(first);
    }
    let expected: Vec<_> = [(2, 2), (8, 3), (12, 2), (19, 2), (25, 3), (29, 2)]
        .into_iter()
        .map(|(start, len)| Span::new(start, len, 34).unwrap())
        .collect();
    assert_eq!(spans, expected);
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, source);
}

/// Requirements: L3-READ-027
/// Interpretations: INT-036, INT-038
#[test]
fn matched_index_spelling_notices_keep_character_information_separate() {
    let source = b"R-0\r\n1\\TK1-001:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let item = document.raw_items().next().unwrap();
    let name = item.match_name(&pattern).unwrap().unwrap();
    let spans: Vec<_> = name
        .noncanonical_findings()
        .map(|finding| finding.span())
        .collect();
    assert_eq!(
        spans,
        [Span::new(2, 4, 17).unwrap(), Span::new(11, 3, 17).unwrap()]
    );
    let character: Vec<_> = document.character_findings().collect();
    assert_eq!(character.len(), 1);
    assert_eq!(character[0].span(), Span::new(3, 2, 17).unwrap());
    assert_eq!(name.occurrence().unwrap().raw_bytes(), b"0\r\n1");
    assert_eq!(name.occurrence().unwrap().checked_u64(), Some(1));
    assert_eq!(item.raw_code_name(), Some(&b"R-0\r\n1\\TK1-001"[..]));
    let mut output = Vec::new();
    document.write_to(&mut output).unwrap();
    assert_eq!(output, source);
}

/// Requirements: L3-READ-027
/// Interpretations: INT-038
#[test]
fn canonical_zero_controls_and_literal_digits_do_not_produce_index_notices() {
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for raw in [
        &b"R-0\\TK1-0:v;"[..],
        b"R-1\r\n0\\TK1-1:v;",
        b"R-0\r\n\\TK1-0:v;",
    ] {
        let document = TmatsDocument::copy_source(raw).unwrap();
        let name = document
            .raw_items()
            .next()
            .unwrap()
            .match_name(&pattern)
            .unwrap()
            .unwrap();
        assert_eq!(name.noncanonical_findings().count(), 0);
        assert_eq!(document.source_bytes(), raw);
    }
    // Synthetic explicit metadata: literal 001 is not an index or a standard-code claim.
    let parts = [NamePartPattern::new(b"001", 0).unwrap()];
    let pattern = NamePattern::new(Group::G, false, &parts).unwrap();
    let document = TmatsDocument::copy_source(b"G\\001:v;").unwrap();
    let name = document
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    assert_eq!(name.noncanonical_findings().count(), 0);
}

/// Requirements: L3-READ-027
/// Interpretations: INT-038
#[test]
fn all_segments_are_collected_and_numeric_overflow_never_hides_notices() {
    let parts = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let document = TmatsDocument::copy_source(b"D-1\\MNF\\N-02-3-004:v;").unwrap();
    let name = document
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let spans: Vec<_> = name
        .noncanonical_findings()
        .map(|finding| finding.span())
        .collect();
    assert_eq!(
        spans,
        [Span::new(10, 2, 21).unwrap(), Span::new(15, 3, 21).unwrap()]
    );
    // Synthetic metadata checks indices on multiple parts, without assigning semantics.
    let parts = [
        NamePartPattern::new(b"A", 1).unwrap(),
        NamePartPattern::new(b"B", 1).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let document = TmatsDocument::copy_source(b"D-03\\A-02\\B-01:v;").unwrap();
    let name = document
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    let spans: Vec<_> = name
        .noncanonical_findings()
        .map(|finding| finding.span())
        .collect();
    assert_eq!(
        spans,
        [
            Span::new(2, 2, 17).unwrap(),
            Span::new(7, 2, 17).unwrap(),
            Span::new(12, 2, 17).unwrap()
        ]
    );
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let document = TmatsDocument::copy_source(b"R-0018446744073709551616\\TK1-00:v;").unwrap();
    let name = document
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
        .unwrap();
    assert!(name.occurrence().unwrap().checked_u64().is_none());
    let spans: Vec<_> = name
        .noncanonical_findings()
        .map(|finding| finding.span())
        .collect();
    assert_eq!(
        spans,
        [Span::new(2, 22, 34).unwrap(), Span::new(29, 2, 34).unwrap()]
    );
}
