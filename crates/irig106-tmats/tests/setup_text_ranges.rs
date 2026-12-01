//! Raw bytes only: no framing, record usability, output-adapter policy or decoding.
use irig106_tmats::{
    Format1Data, ManagedBudget, OwnedSetupSequence, ProvenancedSetupFragment, SetupJoinFields,
    SetupPacketObservation, SetupPacketOrigin, SetupSourcePiece, Span,
};

fn sequence(parts: &[&[u8]], budget: &mut ManagedBudget) -> OwnedSetupSequence {
    let mut sequence = OwnedSetupSequence::admit_empty(budget).unwrap();
    for (ordinal, body) in parts.iter().enumerate() {
        let mut packet = vec![0x0e, 0, 0, 0];
        packet.extend_from_slice(body);
        let spans = [packet.as_slice()];
        let text_span = Span::new(4, body.len(), packet.len()).unwrap();
        let observation = SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: None,
                input: None,
                packet_ordinal: Some(u64::try_from(ordinal).unwrap()),
                packet_offset: None,
            },
            fields: SetupJoinFields {
                channel: None,
                data_type: Some(1),
                sequence: None,
                format: None,
                rccver: None,
            },
            raw_csdw: Some([0x0e, 0, 0, 0]),
            text_span: Some(text_span),
        };
        let pieces = [SetupSourcePiece {
            packet_span: text_span,
            block: None,
        }];
        let mut pair = Some(
            ProvenancedSetupFragment::admit(
                &Format1Data::new(&spans).unwrap(),
                observation,
                &pieces,
                budget,
            )
            .unwrap(),
        );
        sequence.try_adopt(&mut pair, budget).unwrap();
    }
    sequence
}

#[test]
fn every_range_of_every_partition_borrows_the_original_owned_bytes() {
    // 10 bytes, so 512 possible internal partitions. BOM, delimiter, control,
    // high bytes and the cut-looking suffix must be accessed literally.
    let raw = b"\xef\xbb\xbfX:a;\0\xff!";
    assert_eq!(raw.len(), 10);
    for mask in 0u16..512 {
        let mut parts: Vec<&[u8]> = vec![b""];
        let mut start = 0;
        for cut in 1..10 {
            if mask & (1 << (cut - 1)) != 0 {
                parts.push(&raw[start..cut]);
                parts.push(b"");
                start = cut;
            }
        }
        parts.push(&raw[start..]);
        parts.push(b"");
        let mut budget = ManagedBudget::new(1 << 20);
        let sequence = sequence(&parts, &mut budget);
        let before = budget.charged();
        let inventory = sequence.managed_bytes();
        // Independent per-byte identity oracle from immutable owner buffers,
        // before the range API is called. No intersection/rebasing algorithm.
        let addresses = sequence
            .pairs()
            .iter()
            .flat_map(|pair| {
                pair.fragment()
                    .text_bytes()
                    .iter()
                    .map(|byte| byte as *const u8)
            })
            .collect::<Vec<_>>();
        for start in 0..=10 {
            for end in start..=10 {
                let request = Span::new(start, end - start, 10).unwrap();
                let mut ranges = sequence.text_range(request).unwrap();
                let mut bytes = Vec::new();
                let mut pointers = Vec::new();
                for piece in ranges.by_ref() {
                    assert!(!piece.is_empty());
                    bytes.extend_from_slice(piece);
                    pointers.extend(piece.iter().map(|byte| byte as *const u8));
                    // Every chunk stays within a single ORIGINAL text buffer.
                    assert!(sequence.pairs().iter().any(|pair| {
                        pair.fragment()
                            .text_bytes()
                            .windows(piece.len())
                            .any(|window| std::ptr::eq(window, piece))
                    }));
                }
                assert_eq!(bytes, raw[start..end], "mask {mask}, {start}..{end}");
                assert_eq!(pointers, addresses[start..end]);
                assert_eq!(ranges.next(), None);
                assert_eq!(ranges.next(), None);
            }
        }
        assert_eq!(budget.charged(), before);
        assert_eq!(sequence.managed_bytes(), inventory);
    }
}

#[test]
fn actual_sequence_bounds_empty_ranges_and_debug_are_explicit() {
    let mut budget = ManagedBudget::new(16384);
    let sequence = sequence(&[b"ab", b"", b"cd"], &mut budget);
    let before = budget.charged();
    for request in [
        Span::new(5, 0, 5).unwrap(),
        Span::new(3, 2, 5).unwrap(),
        Span::new(usize::MAX, 0, usize::MAX).unwrap(),
    ] {
        let error = sequence.text_range(request).err().unwrap();
        assert_eq!(error.requested, request);
        assert_eq!(error.text_len, 4);
    }
    for start in 0..=4 {
        let mut ranges = sequence
            .text_range(Span::new(start, 0, 4).unwrap())
            .unwrap();
        assert_eq!(ranges.next(), None);
        assert_eq!(ranges.next(), None);
    }
    let ranges = sequence.text_range(Span::new(1, 2, 4).unwrap()).unwrap();
    assert_eq!(format!("{ranges:?}"), "SetupTextRanges { .. }");
    assert_eq!(ranges.collect::<Vec<_>>(), [b"b".as_slice(), b"c"]);
    assert_eq!(budget.charged(), before);
    let empty = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    assert_eq!(
        empty
            .text_range(Span::new(0, 0, 0).unwrap())
            .unwrap()
            .next(),
        None
    );
    assert!(empty.text_range(Span::new(0, 1, 1).unwrap()).is_err());
}

#[test]
fn source_cursor_and_ranges_keep_offsets_addresses_and_every_partition() {
    let raw = b"\xef\xbb\xbfX:a;\0\xff!";
    // None, all, alternating and inverse alternating empty separators.
    for empties in [0u16, 0x1ff, 0x155, 0x0aa] {
        for mask in 0u16..512 {
            let mut parts: Vec<&[u8]> = vec![b""];
            let mut start = 0;
            for cut in 1..raw.len() {
                if mask & (1 << (cut - 1)) != 0 {
                    parts.push(&raw[start..cut]);
                    if empties & (1 << (cut - 1)) != 0 {
                        parts.push(b"");
                    }
                    start = cut;
                }
            }
            parts.extend_from_slice(&[&raw[start..], b""]);
            let mut budget = ManagedBudget::new(1 << 20);
            let sequence = sequence(&parts, &mut budget);
            let before = (budget.charged(), sequence.managed_bytes());
            let addresses: Vec<*const u8> = sequence
                .pairs()
                .iter()
                .flat_map(|p| p.fragment().text_bytes().iter().map(|b| b as *const u8))
                .collect();
            let source = sequence.text_source();
            assert!(std::ptr::eq(source.sequence(), &sequence));
            assert_eq!(source.text_len(), raw.len());
            // A temporary source control need not outlive its borrowed cursor.
            let mut bytes = sequence.text_source().located_bytes();
            for (offset, expected) in raw.iter().enumerate() {
                let (actual_offset, actual) = bytes.next().unwrap();
                assert_eq!(actual_offset, offset, "mask={mask}, empties={empties:#x}");
                assert_eq!(actual, expected);
                assert_eq!(actual as *const u8, addresses[offset]);
            }
            assert_eq!(bytes.next(), None);
            assert_eq!(bytes.next(), None);
            for start in 0..=raw.len() {
                for end in start..=raw.len() {
                    let request = Span::new(start, end - start, raw.len()).unwrap();
                    let mut ranges = source.text_range(request).unwrap();
                    let mut offset = start;
                    for piece in ranges.by_ref() {
                        assert!(!piece.is_empty());
                        for byte in piece {
                            assert_eq!(*byte, raw[offset]);
                            assert_eq!(byte as *const u8, addresses[offset]);
                            offset += 1;
                        }
                    }
                    assert_eq!(offset, end);
                    assert_eq!(ranges.next(), None);
                    assert_eq!(ranges.next(), None);
                }
            }
            assert_eq!((budget.charged(), sequence.managed_bytes()), before);
        }
    }
}

#[test]
fn source_identity_bounds_and_equal_consecutive_buffers_stay_distinct() {
    let mut budget = ManagedBudget::new(1 << 20);
    let first = sequence(&[], &mut budget);
    let second = sequence(&[b"", b""], &mut budget);
    let a = first.text_source();
    let b = second.text_source();
    assert!(std::ptr::eq(a.sequence(), &first));
    assert!(std::ptr::eq(b.sequence(), &second));
    assert!(!std::ptr::eq(a.sequence(), b.sequence()));
    for source in [a, b] {
        assert_eq!(source.text_len(), 0);
        let mut bytes = source.located_bytes();
        assert_eq!(bytes.next(), None);
        assert_eq!(bytes.next(), None);
        assert_eq!(
            source
                .text_range(Span::new(0, 0, 0).unwrap())
                .unwrap()
                .next(),
            None
        );
        let bad = Span::new(0, 1, 1).unwrap();
        let err = source.text_range(bad).err().unwrap();
        assert_eq!((err.requested, err.text_len), (bad, 0));
    }
    let repeated = sequence(&[b"ab", b"ab", b"", b"ab"], &mut budget);
    let source = repeated.text_source();
    let bytes: Vec<_> = source.located_bytes().collect();
    assert_eq!(
        bytes.iter().map(|(n, b)| (*n, **b)).collect::<Vec<_>>(),
        [
            (0, b'a'),
            (1, b'b'),
            (2, b'a'),
            (3, b'b'),
            (4, b'a'),
            (5, b'b')
        ]
    );
    assert!(!std::ptr::eq(bytes[0].1, bytes[2].1));
    assert!(!std::ptr::eq(bytes[2].1, bytes[4].1));
    for (byte_offset, pair) in [(0, 0), (2, 1), (4, 3)] {
        assert!(std::ptr::eq(
            bytes[byte_offset].1,
            &repeated.pairs()[pair].fragment().text_bytes()[0]
        ));
    }
    for bad in [
        Span::new(7, 0, 7).unwrap(),
        Span::new(5, 2, 7).unwrap(),
        Span::new(usize::MAX, 0, usize::MAX).unwrap(),
    ] {
        let err = source.text_range(bad).err().unwrap();
        assert_eq!((err.requested, err.text_len), (bad, 6));
    }
}

#[test]
fn source_and_cursor_debug_are_fixed_size_and_do_not_consume_bytes() {
    use std::fmt::{self, Write};
    struct Sink(usize);
    impl Write for Sink {
        fn write_str(&mut self, value: &str) -> fmt::Result {
            self.0 = self.0.checked_add(value.len()).ok_or(fmt::Error)?;
            if self.0 > 256 {
                return Err(fmt::Error);
            }
            Ok(())
        }
    }
    let mut budget = ManagedBudget::new(8 << 20);
    let payload = vec![0xff; 1 << 20];
    let sequence = sequence(&[b"", &payload, b""], &mut budget);
    let before = (budget.charged(), sequence.managed_bytes());
    let source = sequence.text_source();
    let mut bytes = source.located_bytes();
    assert_eq!(
        format!("{source:?}"),
        "SetupTextSource { text_len: 1048576, .. }"
    );
    assert_eq!(format!("{bytes:?}"), "SetupTextBytes { offset: 0, .. }");
    assert_eq!(bytes.next().map(|(i, b)| (i, *b)), Some((0, 0xff)));
    assert_eq!(format!("{bytes:?}"), "SetupTextBytes { offset: 1, .. }");
    write!(&mut Sink(0), "{source:?}{source:#?}{bytes:?}{bytes:#?}").unwrap();
    assert_eq!(bytes.next().map(|(i, b)| (i, *b)), Some((1, 0xff)));
    assert_eq!(source.located_bytes().count(), payload.len());
    assert_eq!((budget.charged(), sequence.managed_bytes()), before);
}
