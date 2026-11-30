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
