//! Aligned diagnostic slots only; parent roles/managed retention/field use are separate.
use irig106_tmats::{
    AsciiIndexPosition as P, AsciiIndexRead as R, AsciiIndexValue as V, AsciiNameShape as S,
    DiagnosticParentCompatibility as C, Group, NamePartPattern, NamePattern, ProjectionError, Span,
    TmatsDocument, diagnostic_parent_compatibility,
};
fn wp_parts() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Table 9-7 p.9-117.
    [NamePartPattern::new(b"WP", 4).unwrap()]
}
fn tk_parts() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Table 9-4 p.9-48.
    [NamePartPattern::new(b"TK1", 1).unwrap()]
}

/// Interpretations: INT-038, INT-040
#[test]
fn signed_bad_parent_keeps_every_slot_and_never_shifts_the_governed_index() {
    let source = b"D-1\\WP-1-1-x-2:v;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let read = {
        let parts = wp_parts();
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let item = doc.raw_items().next().unwrap();
        item.aligned_ascii_indices(&pattern).unwrap()
    };
    let R::Aligned(slots) = read else {
        panic!("not aligned")
    };
    let slots = slots.collect::<Result<Vec<_>, _>>().unwrap(); // Test-owned, not managed retention.
    let expected = [
        (P::Occurrence, 2, b"1".as_slice()),
        (P::PartIndex { part: 0, index: 0 }, 7, b"1"),
        (P::PartIndex { part: 0, index: 1 }, 9, b"1"),
        (P::PartIndex { part: 0, index: 2 }, 11, b"x"),
        (P::PartIndex { part: 0, index: 3 }, 13, b"2"),
    ];
    assert_eq!(slots.len(), 5);
    for (slot, (position, start, raw)) in slots.iter().zip(expected) {
        assert_eq!(slot.position(), position);
        assert_eq!(slot.raw_span(), Span::new(start, raw.len(), 17).unwrap());
        assert_eq!(slot.raw_bytes(), raw);
        assert_eq!(
            slot.raw_bytes().as_ptr(),
            doc.source_bytes()[start..].as_ptr()
        );
    }
    assert!(matches!(slots[3].value(), V::Unusable));
    assert!(slots[3].token().is_none());
    assert_eq!(
        slots[4]
            .token()
            .unwrap()
            .canonical_digits()
            .collect::<Vec<_>>(),
        b"2"
    );
    // Caller-supplied reviewed parent selection, not a production scope adaptor.
    let facts = [
        slots[0].token(),
        slots[1].token(),
        slots[2].token(),
        slots[3].token(),
    ];
    for m in [slots[0].token().unwrap(), slots[4].token().unwrap()] {
        assert_eq!(
            diagnostic_parent_compatibility(
                &facts,
                &[
                    slots[0].token().unwrap(),
                    slots[1].token().unwrap(),
                    slots[2].token().unwrap(),
                    m
                ]
            ),
            Ok(C::Compatible)
        );
    }
    assert_eq!(doc.source_bytes(), source);
}

/// Interpretations: INT-036, INT-038, INT-040
#[test]
fn empty_controls_and_name_edge_layout_have_literal_source_spans() {
    let parts = tk_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let source = b" \tR-0\r\n1\\TK1-\t003\r :v;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let R::Aligned(mut slots) = doc
        .raw_items()
        .next()
        .unwrap()
        .aligned_ascii_indices(&pattern)
        .unwrap()
    else {
        panic!("unaligned")
    };
    assert_eq!(slots.raw_name_span(), Span::new(0, 19, 22).unwrap());
    assert_eq!(slots.raw_name_bytes(), &source[..19]);
    for (start, len, raw, canonical) in [
        (4, 4, b"0\r\n1".as_slice(), b"1".as_slice()),
        (13, 4, b"\t003", b"3"),
    ] {
        let slot = slots.next().unwrap().unwrap();
        assert_eq!(slot.raw_span(), Span::new(start, len, 22).unwrap());
        assert_eq!(slot.raw_bytes(), raw);
        let token = slot.token().unwrap();
        assert_eq!(token.canonical_digits().collect::<Vec<_>>(), canonical);
        assert_eq!(token.raw_span(), slot.raw_span());
        assert_eq!(
            token.noncanonical_finding().unwrap().span(),
            slot.raw_span()
        );
    }
    assert!(slots.next().is_none());
    assert!(slots.next().is_none());
    let doc = TmatsDocument::copy_source(b"R-\\TK1-:v;").unwrap();
    let R::Aligned(slots) = doc
        .raw_items()
        .next()
        .unwrap()
        .aligned_ascii_indices(&pattern)
        .unwrap()
    else {
        panic!("unaligned")
    };
    let slots = slots.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(slots.len(), 2);
    assert_eq!(slots[0].raw_span(), Span::new(2, 0, 10).unwrap());
    assert_eq!(slots[1].raw_span(), Span::new(7, 0, 10).unwrap());
    assert!(slots.iter().all(|slot| matches!(slot.value(), V::Unusable)));
    let doc = TmatsDocument::copy_source(b"R-1 \\TK1-2:v;").unwrap();
    let R::Aligned(slots) = doc
        .raw_items()
        .next()
        .unwrap()
        .aligned_ascii_indices(&pattern)
        .unwrap()
    else {
        panic!("unaligned")
    };
    let slots = slots.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(slots[0].raw_bytes(), b"1 ");
    assert!(slots[0].token().is_none());
    assert_eq!(
        slots[1]
            .token()
            .unwrap()
            .canonical_digits()
            .collect::<Vec<_>>(),
        b"2"
    );
}

/// Interpretations: INT-038, INT-040
#[test]
fn nested_parts_literal_digits_large_values_and_duplicates_are_preserved() {
    let parts = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let doc = TmatsDocument::copy_source(b"D-01\\MNF\\N-002-3-0004:v;").unwrap();
    let R::Aligned(slots) = doc
        .raw_items()
        .next()
        .unwrap()
        .aligned_ascii_indices(&pattern)
        .unwrap()
    else {
        panic!("unaligned")
    };
    let slots = slots.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(slots.len(), 4);
    for (slot, (position, start, len)) in slots.iter().zip([
        (P::Occurrence, 2, 2),
        (P::PartIndex { part: 1, index: 0 }, 11, 3),
        (P::PartIndex { part: 1, index: 1 }, 15, 1),
        (P::PartIndex { part: 1, index: 2 }, 17, 4),
    ]) {
        assert_eq!(slot.position(), position);
        assert_eq!(slot.raw_span(), Span::new(start, len, 24).unwrap());
    }
    let parts = [NamePartPattern::new(b"106", 0).unwrap()];
    let pattern = NamePattern::new(Group::G, false, &parts).unwrap();
    let doc = TmatsDocument::copy_source(b"G\\106:24;").unwrap();
    let R::Aligned(mut slots) = doc
        .raw_items()
        .next()
        .unwrap()
        .aligned_ascii_indices(&pattern)
        .unwrap()
    else {
        panic!("unaligned")
    };
    assert!(slots.next().is_none());
    assert!(slots.next().is_none());
    let parts = tk_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let source = b"R-0018446744073709551616\\TK1-0:v;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let R::Aligned(mut slots) = doc
        .raw_items()
        .next()
        .unwrap()
        .aligned_ascii_indices(&pattern)
        .unwrap()
    else {
        panic!("unaligned")
    };
    let slot = slots.next().unwrap().unwrap();
    assert!(slot.token().is_some());
    assert_eq!(slot.token().unwrap().checked_u64(), None);
    assert_eq!(
        slot.token().unwrap().canonical_digits().collect::<Vec<_>>(),
        b"18446744073709551616"
    );
    let parts = wp_parts();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let source = b"D-1\\WP-1-1-x-2:v;D-1\\WP-1-1-x-2:v;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    for (ordinal, item) in doc.raw_items().enumerate() {
        let R::Aligned(slots) = item.aligned_ascii_indices(&pattern).unwrap() else {
            panic!("unaligned")
        };
        let slots = slots.collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(slots.len(), 5);
        assert_eq!(
            slots[0].raw_span(),
            Span::new(ordinal * 17 + 2, 1, 34).unwrap()
        );
        assert_eq!(
            slots[4].raw_span(),
            Span::new(ordinal * 17 + 13, 1, 34).unwrap()
        );
    }
}

/// Interpretations: INT-035, INT-037, INT-040, INT-042
#[test]
fn only_fresh_exact_shape_exposes_an_iterator() {
    let parts = wp_parts();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    for (source, shape) in [
        (b"D-1\\WP-1-1-2:v;".as_slice(), S::WrongShape),
        (b"D-1\\ID:v;", S::LiteralMismatch),
        (
            b"D-1\\WP-1-1-1-\xff:v;",
            S::NeedsDamageAnalysis {
                first_high_byte: Span::new(13, 1, 17).unwrap(),
            },
        ),
        (b"D-1\\WP-1-1-x-2:v", S::NoFramedName),
        (b"BROKEN;", S::NoFramedName),
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let item = doc.raw_items().next().unwrap();
        let R::Unaligned(probe) = item.aligned_ascii_indices(&pattern).unwrap() else {
            panic!("unproved slots exposed")
        };
        assert_eq!(probe.shape(), shape);
        assert_eq!(doc.source_bytes(), source);
    }
    let doc = TmatsDocument::copy_source(b"\xef\xbb\xbfD-1\\WP-1-1-1-2:v;").unwrap();
    assert!(matches!(
        doc.raw_items()
            .next()
            .unwrap()
            .aligned_ascii_indices(&pattern),
        Err(ProjectionError::UnsupportedLeadingMarker(_))
    ));
}

#[test]
fn iterator_and_slot_debug_are_metadata_only_and_exhaustion_is_fused() {
    let doc = TmatsDocument::copy_source(b"D-1\\WP-1-1-x-2:v;").unwrap();
    let parts = wp_parts();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let R::Aligned(mut slots) = doc
        .raw_items()
        .next()
        .unwrap()
        .aligned_ascii_indices(&pattern)
        .unwrap()
    else {
        panic!("unaligned")
    };
    fn fused<T: std::iter::FusedIterator>(_: &T) {}
    fused(&slots);
    assert_eq!(
        format!("{slots:?}"),
        "AsciiIndexSlots { raw_name_span: Span { start: 0, len: 14 }, cursor: 0, part: None, next_index: 0, finished: false, .. }"
    );
    let slot = slots.next().unwrap().unwrap();
    assert_eq!(
        format!("{slot:?}"),
        "AsciiIndexSlot { position: Occurrence, raw_span: Span { start: 2, len: 1 }, readable: true }"
    );
    assert_eq!(slots.count(), 4);
    let R::Aligned(mut slots) = doc
        .raw_items()
        .next()
        .unwrap()
        .aligned_ascii_indices(&pattern)
        .unwrap()
    else {
        panic!("unaligned")
    };
    while slots.next().is_some() {}
    assert!(slots.next().is_none());
    assert!(slots.next().is_none());
}

/// Interpretations: INT-036, INT-038, INT-040
#[test]
fn independent_raw_slot_and_canonical_oracle_with_edge_layout() {
    // Literal control set, independent of production projection/name helpers.
    const CONTROLS: &[u8] = b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";
    let tokens: &[&[u8]] = &[
        b"", b"0", b"01", b"x", b"+1", b"1\r\n0", b" \t1", b"\r", b"1 ", b"\t003\r",
    ];
    let parts = tk_parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for header in tokens {
        for tail in tokens {
            let mut source = b" \tR-".to_vec();
            source.extend_from_slice(header);
            source.extend_from_slice(b"\\TK1-");
            let tail_start = source.len();
            source.extend_from_slice(tail);
            source.extend_from_slice(b"\r :v;");
            let raw_end = source.len() - 3;
            let window_end = source[..raw_end]
                .iter()
                .rposition(|b| *b != b' ' && !CONTROLS.contains(b))
                .unwrap()
                + 1;
            let expected = [(4, header.len()), (tail_start, window_end - tail_start)];
            let doc = TmatsDocument::copy_source(&source).unwrap();
            let R::Aligned(slots) = doc
                .raw_items()
                .next()
                .unwrap()
                .aligned_ascii_indices(&pattern)
                .unwrap()
            else {
                panic!("unaligned")
            };
            let slots = slots.collect::<Result<Vec<_>, _>>().unwrap();
            assert_eq!(slots.len(), 2);
            for (slot, (start, len)) in slots.iter().zip(expected) {
                let raw = &source[start..start + len];
                assert_eq!(
                    slot.raw_span(),
                    Span::new(start, len, source.len()).unwrap()
                );
                assert_eq!(slot.raw_bytes(), raw);
                assert_eq!(
                    slot.raw_bytes().as_ptr(),
                    doc.source_bytes()[start..].as_ptr()
                );
                let digits: Vec<_> = raw
                    .iter()
                    .copied()
                    .filter(|b| !CONTROLS.contains(b))
                    .collect();
                if !digits.is_empty() && digits.iter().all(|b| b"0123456789".contains(b)) {
                    let first = digits
                        .iter()
                        .position(|b| *b != b'0')
                        .unwrap_or(digits.len() - 1);
                    let token = slot.token().expect("readable slot lost");
                    assert_eq!(
                        token.canonical_digits().collect::<Vec<_>>(),
                        &digits[first..]
                    );
                    assert_eq!(token.has_leading_zeroes(), first > 0);
                } else {
                    assert!(matches!(slot.value(), V::Unusable));
                }
            }
            assert_eq!(doc.source_bytes(), source);
        }
    }
}

/// Interpretations: INT-036, INT-038, INT-040
#[test]
fn control_only_slots_stay_in_place_and_each_part_restarts_its_index_position() {
    // API-only structural metadata, not an activated Chapter 9 definition.
    let parts = [
        NamePartPattern::new(b"A", 2).unwrap(),
        NamePartPattern::new(b"B", 1).unwrap(),
    ];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let source = b"D-0\\A-\r-+2\\B-03:v;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let R::Aligned(slots) = doc
        .raw_items()
        .next()
        .unwrap()
        .aligned_ascii_indices(&pattern)
        .unwrap()
    else {
        panic!("unaligned")
    };
    let slots = slots.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(slots.len(), 4);
    for (slot, (position, start, raw)) in slots.iter().zip([
        (P::Occurrence, 2, b"0".as_slice()),
        (P::PartIndex { part: 0, index: 0 }, 6, b"\r"),
        (P::PartIndex { part: 0, index: 1 }, 8, b"+2"),
        (P::PartIndex { part: 1, index: 0 }, 13, b"03"),
    ]) {
        assert_eq!(slot.position(), position);
        assert_eq!(
            slot.raw_span(),
            Span::new(start, raw.len(), source.len()).unwrap()
        );
        assert_eq!(slot.raw_bytes(), raw);
    }
    assert_eq!(
        slots[0]
            .token()
            .unwrap()
            .canonical_digits()
            .collect::<Vec<_>>(),
        b"0"
    );
    assert!(slots[1].token().is_none());
    assert!(slots[2].token().is_none());
    assert_eq!(
        slots[3]
            .token()
            .unwrap()
            .canonical_digits()
            .collect::<Vec<_>>(),
        b"3"
    );
}
