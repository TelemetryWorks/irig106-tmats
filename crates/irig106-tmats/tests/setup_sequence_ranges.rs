use irig106_tmats::{
    Format1Data, ManagedBudget, OwnedSetupSequence, ProvenancedSetupFragment, SetupJoinFields,
    SetupPacketObservation, SetupPacketOrigin, SetupSourcePiece, Span,
};

fn sequence(budget: &mut ManagedBudget) -> OwnedSetupSequence {
    let mut sequence = OwnedSetupSequence::admit_empty(budget).unwrap();
    // Independent packet fixtures; source pieces include empty blocks and a
    // fragment with no bytes/coordinates. Caller order is NOT packet order.
    for (ordinal, packet, start, cuts) in [
        (9, b"headab\xff!".as_slice(), Some(4), vec![0, 1, 1, 3]),
        (2, b"head", None, vec![]),
        (9, b"headcd!", Some(4), vec![0, 2]),
        (1, b"head\0e!", Some(4), vec![0, 1, 2]),
    ] {
        let len = if start.is_some() { packet.len() - 5 } else { 0 };
        let body = if start.is_some() {
            &packet[4..4 + len]
        } else {
            b""
        };
        let mut data = vec![0x0e, 0, 0, 0];
        data.extend_from_slice(body);
        let spans = [data.as_slice()];
        let observation = SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: None,
                input: Some(5),
                packet_ordinal: Some(ordinal),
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
            text_span: start.map(|s| Span::new(s, len, packet.len()).unwrap()),
        };
        let pieces = cuts
            .windows(2)
            .enumerate()
            .map(|(i, w)| SetupSourcePiece {
                packet_span: Span::new(4 + w[0], w[1] - w[0], packet.len()).unwrap(),
                block: if i == 1 { None } else { Some(70 + i as u64) },
            })
            .collect::<Vec<_>>();
        let mut owner = Some(
            ProvenancedSetupFragment::admit(
                &Format1Data::new(&spans).unwrap(),
                observation,
                &pieces,
                budget,
            )
            .unwrap(),
        );
        sequence.try_adopt(&mut owner, budget).unwrap();
    }
    sequence
}

#[test]
fn every_range_maps_global_bytes_to_literal_packet_piece_oracles_without_copying() {
    let mut budget = ManagedBudget::new(32768);
    let sequence = sequence(&mut budget);
    let before = budget.charged();
    let raw = b"ab\xffcd\0e";
    // (sequence fragment, piece, packet offset, block, packet ordinal), per byte.
    let oracle = [
        (0, 0, 4, Some(70), 9),
        (0, 2, 5, Some(72), 9),
        (0, 2, 6, Some(72), 9),
        (2, 0, 4, Some(70), 9),
        (2, 0, 5, Some(70), 9),
        (3, 0, 4, Some(70), 1),
        (3, 1, 5, None, 1),
    ];
    let packets: &[&[u8]] = &[b"headab\xff!", b"head", b"headcd!", b"head\0e!"];
    assert_eq!(sequence.text_len(), 7);
    for start in 0..=7 {
        for end in start..=7 {
            let request = Span::new(start, end - start, 7).unwrap();
            let mut mapped = sequence.map_range(request).unwrap();
            let mut actual = Vec::new();
            let mut reconstructed = Vec::new();
            let mut cursor = start;
            for location in mapped.by_ref() {
                assert!(!location.assembled.is_empty());
                assert_eq!(location.assembled.start(), cursor);
                let f = location.fragment_ordinal;
                assert_eq!(
                    *location.observation,
                    sequence.pairs()[f].provenance().fragments()[0].observation()
                );
                for within in 0..location.assembled.len() {
                    actual.push((
                        f,
                        location.piece_ordinal,
                        location.packet_span.start() + within,
                        location.block,
                        location.observation.origin.packet_ordinal.unwrap(),
                    ));
                }
                reconstructed.extend_from_slice(location.packet_span.get(packets[f]).unwrap());
                cursor += location.assembled.len();
            }
            assert_eq!(cursor, end);
            assert_eq!(actual, oracle[start..end]);
            assert_eq!(reconstructed, raw[start..end]);
            assert_eq!(mapped.next(), None);
            assert_eq!(mapped.next(), None);
        }
    }
    assert_eq!(budget.charged(), before);
    assert_eq!(
        sequence.text_spans().flatten().copied().collect::<Vec<_>>(),
        raw
    );
}

#[test]
fn range_bounds_are_rechecked_and_debug_never_prints_payload() {
    let mut budget = ManagedBudget::new(32768);
    let sequence = sequence(&mut budget);
    for request in [
        Span::new(8, 0, 8).unwrap(),
        Span::new(6, 2, 8).unwrap(),
        Span::new(usize::MAX, 0, usize::MAX).unwrap(),
    ] {
        let error = sequence.map_range(request).err().unwrap();
        assert_eq!(error.requested, request);
        assert_eq!(error.text_len, 7);
    }
    let mapped = sequence.map_range(Span::new(1, 5, 7).unwrap()).unwrap();
    assert_eq!(format!("{mapped:?}"), "SetupSequenceMappedRanges { .. }");
    let empty = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    let mut locations = empty.map_range(Span::new(0, 0, 0).unwrap()).unwrap();
    assert_eq!(locations.next(), None);
    assert_eq!(locations.next(), None);
    assert!(empty.map_range(Span::new(0, 1, 1).unwrap()).is_err());
}
