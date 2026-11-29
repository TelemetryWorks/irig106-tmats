//! Ordered owned item metadata: ADR-0002/0003; INT-035 literal physical framing.

use irig106_tmats::{Group, NamePartPattern, NamePattern, Span, TmatsDocument};

/// Requirements: L3-READ-003
/// Interpretations: INT-035, INT-038
#[test]
fn ordered_items_retain_duplicates_even_when_full_keys_compare_equal() {
    // D-x MN-y-n: 106-24R1 Ch9 Table 9-7 MEASUREMENT NAME, p. 9-115.
    let source = b"D-01\\MN-001-02:a;d-1\\mn-1-2:b;BROKEN;Z-1\\X:\xff;cut";
    let mut caller = source.to_vec();
    let document = TmatsDocument::copy_source(&caller).unwrap();
    caller.fill(b'?');
    drop(caller);
    let document = Box::new(document); // Moving the owner cannot invalidate spans.
    let items: Vec<_> = document.raw_items().collect();
    let expected: &[&[u8]] = &[
        b"D-01\\MN-001-02:a;",
        b"d-1\\mn-1-2:b;",
        b"BROKEN;",
        b"Z-1\\X:\xff;",
        b"cut",
    ];
    assert_eq!(items.len(), 5);
    let mut offset = 0;
    for (item, &raw) in items.iter().zip(expected) {
        assert_eq!(item.raw_bytes(), raw);
        assert_eq!(
            item.region().raw_span(),
            Span::new(offset, raw.len(), source.len()).unwrap()
        );
        assert_eq!(
            item.raw_bytes().as_ptr(),
            document.source_bytes()[offset..].as_ptr()
        );
        offset += raw.len();
    }
    assert_eq!(offset, source.len());
    let parts = [NamePartPattern::new(b"MN", 2).unwrap()];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let first = items[0].match_name(&pattern).unwrap().unwrap();
    let second = items[1].match_name(&pattern).unwrap().unwrap();
    assert_eq!(first, second);
    assert_eq!(items[0].raw_value(), Some(&b"a"[..]));
    assert_eq!(items[1].raw_value(), Some(&b"b"[..]));
    assert!(items[2].raw_code_name().is_none());
    assert_eq!(items[3].raw_value(), Some(&b"\xff"[..]));
    assert!(items[4].raw_value().is_none());
    assert_eq!(document.raw_items().count(), 5);
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

/// Requirements: L3-READ-003
/// Interpretations: INT-035
#[test]
fn stored_spans_keep_absent_empty_and_suffix_components_distinct() {
    let source = b";X:;:v;BROKEN;Z:\xff;\r\n\0";
    let document = TmatsDocument::copy_source(source).unwrap();
    let items: Vec<_> = document.raw_items().collect();
    // (raw start/len, optional name start/len, optional value start/len).
    let expected = [
        ((0, 1), None, None),
        ((1, 3), Some((1, 1)), Some((3, 0))),
        ((4, 3), Some((4, 0)), Some((5, 1))),
        ((7, 7), None, None),
        ((14, 4), Some((14, 1)), Some((16, 1))),
        ((18, 3), None, None),
    ];
    assert_eq!(items.len(), expected.len());
    for (item, (raw, name, value)) in items.iter().zip(expected) {
        let span = |(start, len)| Span::new(start, len, 21).unwrap();
        assert_eq!(item.region().raw_span(), span(raw));
        assert_eq!(item.region().code_name_span(), name.map(span));
        assert_eq!(item.region().value_span(), value.map(span));
        assert_eq!(
            item.raw_code_name(),
            name.map(|bounds| span(bounds).get(source).unwrap())
        );
        assert_eq!(
            item.raw_value(),
            value.map(|bounds| span(bounds).get(source).unwrap())
        );
    }
    assert!(
        TmatsDocument::copy_source(b"")
            .unwrap()
            .raw_items()
            .next()
            .is_none()
    );
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, source);
}

/// Requirements: L3-READ-003
/// Interpretations: INT-035
#[test]
fn retained_item_enumeration_partitions_generated_source() {
    let alphabet = [0, 255, b'\r', b':', b';', b'A'];
    for len in 0..=4 {
        for mut word in 0..6_usize.pow(len) {
            let mut source = Vec::new();
            for _ in 0..len {
                source.push(alphabet[word % 6]);
                word /= 6;
            }
            let document = TmatsDocument::copy_source(&source).unwrap();
            let expected: Vec<_> = source.split_inclusive(|&byte| byte == b';').collect();
            let mut items = document.raw_items();
            let mut reconstructed = Vec::new();
            for raw in expected {
                let item = items.next().unwrap();
                assert_eq!(item.raw_bytes(), raw);
                assert_eq!(
                    item.region().raw_span().get(document.source_bytes()),
                    Some(raw)
                );
                reconstructed.extend_from_slice(item.raw_bytes());
            }
            assert!(items.next().is_none());
            assert!(items.next().is_none());
            assert_eq!(reconstructed, source);
        }
    }
}
