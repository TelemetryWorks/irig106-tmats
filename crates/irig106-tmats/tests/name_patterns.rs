//! Explicit metadata, not an implicit registry or grammar for unknown names.
//! 106-24R1 Ch9 Tables 9-2 p.9-10, 9-4 p.9-48, 9-7 pp.9-115/117.

use std::hash::{Hash, Hasher};

use irig106_tmats::{Group, NameMatch, NamePartPattern, NamePattern, Span, TmatsDocument};

fn matched<'a>(
    document: &'a TmatsDocument,
    group: Group,
    occurrence: bool,
    parts: &[(&[u8], usize)],
) -> Option<NameMatch<'a>> {
    let parts: Vec<_> = parts
        .iter()
        .map(|&(literal, count)| NamePartPattern::new(literal, count).unwrap())
        .collect();
    let pattern = NamePattern::new(group, occurrence, &parts).unwrap();
    document
        .raw_items()
        .next()
        .unwrap()
        .match_name(&pattern)
        .unwrap()
}

#[derive(Default)]
struct HashInput(Vec<u8>);
impl Hasher for HashInput {
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
    fn finish(&self) -> u64 {
        0
    }
}

/// Requirements: L3-READ-021
#[test]
fn literal_digits_are_not_indices_and_occurrence_is_not_defaulted() {
    let document = TmatsDocument::copy_source(b"G\\106:24;").unwrap();
    let name = matched(&document, Group::G, false, &[(b"106", 0)]).unwrap();
    assert_eq!(name.group(), Group::G);
    assert!(name.occurrence().is_none());
    assert_eq!(name.segments()[0].literal().raw_bytes(), b"106");
    assert!(name.segments()[0].indices().is_empty());
    let document = TmatsDocument::copy_source(b"R-1\\TK1-3:42;").unwrap();
    let name = matched(&document, Group::R, true, &[(b"TK1", 1)]).unwrap();
    assert_eq!(
        name.occurrence().unwrap().raw_span(),
        Span::new(2, 1, 13).unwrap()
    );
    assert_eq!(name.segments()[0].literal().raw_bytes(), b"TK1");
    assert_eq!(
        name.segments()[0].indices()[0].raw_span(),
        Span::new(8, 1, 13).unwrap()
    );
    let layout = TmatsDocument::copy_source(b" \tr-1\\tK1-3 \r\n:v;").unwrap();
    assert!(matched(&layout, Group::R, true, &[(b"TK1", 1)]).is_some());
    for raw in [
        &b"R\\TK1-3:42;"[..],
        b"R-1\\TK1:42;",
        b"R-1\\TK1-3-4:42;",
        b"R-1\\TK1-3\\X:42;",
        b"R-1\\TK-3:42;",
    ] {
        let document = TmatsDocument::copy_source(raw).unwrap();
        assert!(matched(&document, Group::R, true, &[(b"TK1", 1)]).is_none());
    }
}

/// Requirements: L3-READ-022
#[test]
fn nested_indices_keep_positions_order_arity_and_segment_attachment() {
    let document = TmatsDocument::copy_source(b"D-1\\MN-1-2:a;").unwrap();
    let name = matched(&document, Group::D, true, &[(b"MN", 2)]).unwrap();
    assert_eq!(name.segments().len(), 1);
    assert_eq!(name.segments()[0].indices().len(), 2);
    for (token, start) in name.segments()[0].indices().iter().zip([7, 9]) {
        assert_eq!(token.raw_span(), Span::new(start, 1, 13).unwrap());
    }
    let nested = TmatsDocument::copy_source(b"D-1\\MNF\\N-2-3-4:a;").unwrap();
    let name = matched(&nested, Group::D, true, &[(b"MNF", 0), (b"N", 3)]).unwrap();
    assert_eq!(name.segments().len(), 2);
    assert!(name.segments()[0].indices().is_empty());
    assert_eq!(name.segments()[0].literal().raw_bytes(), b"MNF");
    assert_eq!(name.segments()[1].literal().raw_bytes(), b"N");
    assert_eq!(name.segments()[1].indices().len(), 3);
    for (token, start) in name.segments()[1].indices().iter().zip([10, 12, 14]) {
        assert_eq!(token.raw_span(), Span::new(start, 1, 18).unwrap());
    }
    let mut output = Vec::new();
    nested.write_to(&mut output).unwrap();
    assert_eq!(output, b"D-1\\MNF\\N-2-3-4:a;");
}

/// Requirements: L3-READ-023
/// Interpretations: INT-036, INT-038
#[test]
fn matched_keys_use_canonical_strings_without_losing_originals() {
    let document = TmatsDocument::copy_source(b"D-01\\MN-001-02:a;d-1\\mn-1-2:b;").unwrap();
    let parts = [NamePartPattern::new(b"MN", 2).unwrap()];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let items: Vec<_> = document.raw_items().collect();
    let a = items[0].match_name(&pattern).unwrap().unwrap();
    let b = items[1].match_name(&pattern).unwrap().unwrap();
    assert_eq!(a, b);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].raw_value(), Some(&b"a"[..]));
    assert_eq!(items[1].raw_value(), Some(&b"b"[..]));
    assert_eq!(a.occurrence().unwrap().raw_bytes(), b"01");
    assert_eq!(a.segments()[0].indices()[0].raw_bytes(), b"001");
    let mut ah = HashInput::default();
    let mut bh = HashInput::default();
    a.hash(&mut ah);
    b.hash(&mut bh);
    assert_eq!(ah.0, bh.0);
    for raw in [
        &b"D-1\\MN-2-1:a;"[..],
        b"D-1\\MN-1-23:a;",
        b"D-1\\MN-12-3:a;",
    ] {
        let other = TmatsDocument::copy_source(raw).unwrap();
        let other = matched(&other, Group::D, true, &[(b"MN", 2)]).unwrap();
        assert_ne!(a, other);
        let mut hash = HashInput::default();
        other.hash(&mut hash);
        assert_ne!(ah.0, hash.0); // Recorded input, not a collision-free digest promise.
    }
    let controlled = TmatsDocument::copy_source(b"R-1\r\n0\\TK1-1:v;").unwrap();
    let name = matched(&controlled, Group::R, true, &[(b"TK1", 1)]).unwrap();
    let token = name.occurrence().unwrap();
    assert_eq!(token.raw_span(), Span::new(2, 4, 15).unwrap());
    assert_eq!(
        token.located_digits().collect::<Vec<_>>(),
        [(2, b'1'), (5, b'0')]
    );
    assert_eq!(
        controlled.character_findings().next().unwrap().span(),
        Span::new(3, 2, 15).unwrap()
    );
    for index in [
        "1234567890123456789012345678901234567890",
        "18446744073709551616",
        "0",
    ] {
        let raw = format!("D-{index}\\MN-1-2:a;");
        let doc = TmatsDocument::copy_source(raw.as_bytes()).unwrap();
        let name = matched(&doc, Group::D, true, &[(b"MN", 2)]).unwrap();
        assert_eq!(
            name.occurrence()
                .unwrap()
                .canonical_digits()
                .collect::<Vec<_>>(),
            index.as_bytes()
        );
    }
}

/// Requirements: L3-READ-022, L3-READ-023
/// Interpretations: INT-038
#[test]
fn structural_key_boundaries_and_large_identities_never_flatten() {
    let docs: Vec<_> = [
        &b"D-1\\MN-1-23:v;"[..],
        b"D-1\\MN-12-3:v;",
        b"D-1\\MN-123:v;",
        b"D-18446744073709551616\\MN-1-23:v;",
        b"D-1234567890123456789012345678901234567890\\MN-1-23:v;",
    ]
    .iter()
    .map(|raw| TmatsDocument::copy_source(raw).unwrap())
    .collect();
    let keys: Vec<_> = docs
        .iter()
        .enumerate()
        .map(|(i, doc)| {
            matched(doc, Group::D, true, &[(b"MN", if i == 2 { 1 } else { 2 })]).unwrap()
        })
        .collect();
    for (i, left) in keys.iter().enumerate() {
        for (j, right) in keys.iter().enumerate() {
            assert_eq!(left == right, i == j);
            let mut a = HashInput::default();
            let mut b = HashInput::default();
            left.hash(&mut a);
            right.hash(&mut b);
            assert_eq!(a.0 == b.0, i == j);
        }
    }
    // Literal path boundaries are independent of a flattened sequence of letters.
    let a = TmatsDocument::copy_source(b"D-1\\M\\NN-1:v;").unwrap();
    let b = TmatsDocument::copy_source(b"D-1\\MN\\N-1:v;").unwrap();
    let a = matched(&a, Group::D, true, &[(b"M", 0), (b"NN", 1)]).unwrap();
    let b = matched(&b, Group::D, true, &[(b"MN", 0), (b"N", 1)]).unwrap();
    assert_ne!(a, b); // Synthetic metadata, no claim that either is a defined D code.
    let mut ah = HashInput::default();
    let mut bh = HashInput::default();
    a.hash(&mut ah);
    b.hash(&mut bh);
    assert_ne!(ah.0, bh.0);
}

#[test]
fn malformed_names_never_expose_a_prefix_match_or_repair() {
    for raw in [
        &b"R- 1\\TK1-3:v;"[..],
        b"R-1 \\TK1-3:v;",
        b"R-+1\\TK1-3:v;",
        b"R-1.0\\TK1-3:v;",
        b"R-1\\TK1-:v;",
        b"R-1\\\\TK1-3:v;",
        b"R-1\\TK1-3X:v;",
        b"R-1\\TK1-3",
        b"COMMENT:v;",
        b"R-1/TK1-3:v;",
        b"R-1XTK1-3:v;",
        b"T-1\\TK1-3:v;",
    ] {
        let document = TmatsDocument::copy_source(raw).unwrap();
        assert!(matched(&document, Group::R, true, &[(b"TK1", 1)]).is_none());
        assert_eq!(document.source_bytes(), raw);
    }
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for raw in [&b"R-1\\TK1-3\xff:v;"[..], b"\xef\xbb\xbfX:v;R-1\\TK1-3:v;"] {
        let document = TmatsDocument::copy_source(raw).unwrap();
        let item = document.raw_items().last().unwrap();
        assert!(item.match_name(&pattern).is_err());
    }
    assert!(NamePartPattern::new(b"", 0).is_none());
    assert!(NamePartPattern::new(b"A-B", 0).is_none());
    assert!(NamePattern::new(Group::R, true, &[]).is_none());
    let huge = [NamePartPattern::new(b"TK1", usize::MAX).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &huge).unwrap();
    let document = TmatsDocument::copy_source(b"R-1\\TK1-3:v;").unwrap();
    assert!(
        document
            .raw_items()
            .next()
            .unwrap()
            .match_name(&pattern)
            .unwrap()
            .is_none()
    );
}
