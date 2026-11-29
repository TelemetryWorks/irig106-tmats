use irig106_tmats::{
    ManagedBudget, SetupJoinFields, SetupPacketObservation, SetupPacketOrigin, SetupProvenance,
    SetupProvenanceAdmissionError, SetupProvenanceFragment, SetupProvenanceInput,
    SetupProvenancePiece, SetupSourcePiece, Span,
};
use std::mem::size_of;

fn observation(ordinal: u64, start: usize, len: usize) -> SetupPacketObservation {
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(17),
            input: Some(23),
            packet_ordinal: Some(ordinal),
            packet_offset: Some(1000 + 100 * ordinal),
        },
        fields: SetupJoinFields {
            channel: Some(0),
            data_type: Some(1),
            sequence: Some(ordinal as u8),
            format: Some(false),
            rccver: Some(0x0e),
        },
        raw_csdw: Some([0x0e, 0, 0, 0]),
        text_span: Span::new(start, len, 80),
    }
}
fn piece(start: usize, len: usize, block: u64) -> SetupSourcePiece {
    SetupSourcePiece {
        packet_span: Span::new(start, len, 80).unwrap(),
        block: Some(block),
    }
}

#[test]
fn literal_seam_request_splits_at_both_block_and_fragment_boundaries() {
    let pieces = [
        piece(40, 2, 10),
        piece(42, 4, 11),
        piece(28, 1, 20),
        piece(29, 10, 21),
        piece(40, 5, 30),
    ];
    let observations = [
        observation(1, 40, 6),
        observation(2, 28, 11),
        observation(3, 40, 5),
    ];
    let input = [
        SetupProvenanceInput {
            observation: observations[0],
            text_len: 6,
            pieces: &pieces[0..2],
        },
        SetupProvenanceInput {
            observation: observations[1],
            text_len: 11,
            pieces: &pieces[2..4],
        },
        SetupProvenanceInput {
            observation: observations[2],
            text_len: 5,
            pieces: &pieces[4..5],
        },
    ];
    let mut budget = ManagedBudget::new(16384);
    let map = SetupProvenance::admit(&input, &mut budget).unwrap();
    let request = Span::new(5, 4, 22).unwrap();
    let ranges = map.map_range(request).unwrap().collect::<Vec<_>>();
    // G\PN:a | b;R-1\ID:r; | CR LF NUL SUB SP. [5,9) is a | b | ;R.
    let expected = [
        (0, 1, 5, 1, 45, 11),
        (1, 0, 6, 1, 28, 20),
        (1, 1, 7, 2, 29, 21),
    ];
    assert_eq!(ranges.len(), 3);
    for (mapped, (fragment, local_piece, start, len, packet, block)) in ranges.iter().zip(expected)
    {
        assert_eq!(mapped.fragment_ordinal, fragment);
        assert_eq!(mapped.piece_ordinal, local_piece);
        assert_eq!(mapped.assembled, Span::new(start, len, 22).unwrap());
        assert_eq!(mapped.packet_span, Span::new(packet, len, 80).unwrap());
        assert_eq!(mapped.block, Some(block));
        assert_eq!(*mapped.observation, observations[fragment]);
    }
    assert_eq!(map.text_len(), 22);
    assert_eq!(map.fragments().len(), 3);
    assert_eq!(map.pieces().len(), 5);
    let expected_charge = size_of::<SetupProvenance>()
        + map.fragment_capacity() * size_of::<SetupProvenanceFragment>()
        + map.piece_capacity() * size_of::<SetupProvenancePiece>();
    assert_eq!(map.managed_bytes(), Some(expected_charge));
    assert_eq!(budget.charged(), expected_charge);
    assert_eq!(map.fragments()[1].observation(), observations[1]);
    assert_eq!(
        map.fragments()[1].text_span(),
        Span::new(6, 11, 22).unwrap()
    );
}

#[test]
fn every_range_reconstructs_original_bytes_from_independent_packet_fixtures() {
    let body = b"G\\PN:ab;R-1\\ID:r;\r\n\0\x1a ";
    assert_eq!(body.len(), 22);
    let mut packets = [[0xaa; 80], [0xbb; 80], [0xcc; 80]];
    packets[0][40..46].copy_from_slice(b"G\\PN:a");
    packets[1][28..39].copy_from_slice(b"b;R-1\\ID:r;");
    packets[2][40..45].copy_from_slice(b"\r\n\0\x1a ");
    let sources = [
        piece(40, 2, 10),
        piece(42, 4, 11),
        piece(28, 1, 20),
        piece(29, 10, 21),
        piece(40, 5, 30),
    ];
    let input = [
        SetupProvenanceInput {
            observation: observation(1, 40, 6),
            text_len: 6,
            pieces: &sources[..2],
        },
        SetupProvenanceInput {
            observation: observation(2, 28, 11),
            text_len: 11,
            pieces: &sources[2..4],
        },
        SetupProvenanceInput {
            observation: observation(3, 40, 5),
            text_len: 5,
            pieces: &sources[4..],
        },
    ];
    let mut budget = ManagedBudget::new(16384);
    let map = SetupProvenance::admit(&input, &mut budget).unwrap();
    let charge = budget.charged();
    for start in 0..=22 {
        for end in start..=22 {
            let request = Span::new(start, end - start, 22).unwrap();
            let mut reconstructed = Vec::new();
            let mut assembled = Vec::new();
            let mut ranges = map.map_range(request).unwrap();
            for range in ranges.by_ref() {
                reconstructed.extend_from_slice(
                    range
                        .packet_span
                        .get(&packets[range.fragment_ordinal])
                        .unwrap(),
                );
                assembled.push(range.assembled);
            }
            assert_eq!(reconstructed, body[start..end]);
            assert_eq!(
                assembled.iter().map(|s| s.len()).sum::<usize>(),
                end - start
            );
            assert!(ranges.next().is_none());
            assert!(ranges.next().is_none());
        }
    }
    assert_eq!(budget.charged(), charge);
    // This descriptor is valid for a DIFFERENT, longer source, not for this body.
    for invalid in [
        Span::new(22, 1, 23).unwrap(),
        Span::new(23, 0, 23).unwrap(),
        Span::new(usize::MAX, 0, usize::MAX).unwrap(),
    ] {
        let error = map.map_range(invalid).unwrap_err();
        assert_eq!(error.requested, invalid);
        assert_eq!(error.text_len, 22);
    }
}

#[test]
fn empty_fragments_and_zero_length_pieces_keep_metadata_without_fabricating_bytes() {
    let zero = [piece(40, 0, 1), piece(40, 0, 2)];
    let bytes = [piece(28, 2, 3)];
    let empty = observation(1, 40, 0);
    let mut unknown_empty = observation(3, 0, 0);
    unknown_empty.text_span = None;
    unknown_empty.origin.packet_offset = None;
    let input = [
        SetupProvenanceInput {
            observation: empty,
            text_len: 0,
            pieces: &zero,
        },
        SetupProvenanceInput {
            observation: observation(2, 28, 2),
            text_len: 2,
            pieces: &bytes,
        },
        SetupProvenanceInput {
            observation: unknown_empty,
            text_len: 0,
            pieces: &[],
        },
    ];
    let mut budget = ManagedBudget::new(16384);
    let map = SetupProvenance::admit(&input, &mut budget).unwrap();
    assert_eq!(map.fragments().len(), 3);
    assert_eq!(map.pieces().len(), 3);
    assert_eq!(map.fragments()[0].observation(), empty);
    assert_eq!(map.fragments()[2].observation(), unknown_empty);
    assert_eq!(map.fragments()[2].text_span(), Span::new(2, 0, 2).unwrap());
    let ranges = map
        .map_range(Span::new(0, 2, 2).unwrap())
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(ranges.len(), 1);
    assert_eq!(ranges[0].fragment_ordinal, 1);
    assert_eq!(ranges[0].assembled, Span::new(0, 2, 2).unwrap());
    assert!(
        map.map_range(Span::new(2, 0, 2).unwrap())
            .unwrap()
            .next()
            .is_none()
    );
    assert_eq!(map.pieces()[0].source(), zero[0]);
    assert_eq!(map.pieces()[1].source(), zero[1]);
}

#[test]
fn admission_refuses_atomically_then_explicit_retry_and_release_work() {
    let sources = [piece(40, 4, 1)];
    let input = [SetupProvenanceInput {
        observation: observation(1, 40, 4),
        text_len: 4,
        pieces: &sources,
    }];
    let planned = size_of::<SetupProvenance>()
        + size_of::<SetupProvenanceFragment>()
        + size_of::<SetupProvenancePiece>();
    let mut budget = ManagedBudget::new(7 + planned - 1);
    budget.try_add(7).unwrap();
    assert!(matches!(
        SetupProvenance::admit(&input, &mut budget),
        Err(SetupProvenanceAdmissionError::BudgetExhausted { .. })
    ));
    assert_eq!(budget.charged(), 7);
    assert_eq!(input[0].observation, observation(1, 40, 4));
    assert_eq!(sources, [piece(40, 4, 1)]);
    budget.try_set_limit(7 + planned).unwrap();
    let map = SetupProvenance::admit(&input, &mut budget).unwrap();
    assert_eq!(budget.charged(), 7 + planned);
    assert_eq!(map.managed_bytes(), Some(planned));
    assert_eq!(
        format!("{map:?}"),
        format!(
            "SetupProvenance {{ fragment_count: 1, piece_count: 1, text_len: 4, managed_bytes: Some({planned}), .. }}"
        )
    );
    drop(map);
    assert_eq!(budget.charged(), 7 + planned);
    budget.try_release(planned).unwrap();
    assert_eq!(budget.charged(), 7);
}

#[test]
fn owned_history_keeps_middle_and_duplicate_metadata_and_never_fills_unknowns() {
    let mut budget = ManagedBudget::new(16384);
    let map;
    let mut middle = observation(2, 28, 2);
    middle.fields.channel = None;
    middle.origin.recording = None;
    middle.origin.input = Some(0);
    middle.origin.packet_offset = None;
    middle.raw_csdw = None;
    let original_middle = middle;
    {
        let mut pieces = [piece(40, 2, 1), piece(28, 2, 2)];
        let mut input = [
            SetupProvenanceInput {
                observation: observation(1, 40, 2),
                text_len: 2,
                pieces: &pieces[..1],
            },
            SetupProvenanceInput {
                observation: middle,
                text_len: 2,
                pieces: &pieces[1..],
            },
            SetupProvenanceInput {
                observation: observation(1, 40, 2),
                text_len: 2,
                pieces: &pieces[..1],
            },
        ];
        map = SetupProvenance::admit(&input, &mut budget).unwrap();
        input[1].observation.origin.input = Some(999);
        assert_eq!(input[1].observation.origin.input, Some(999));
        pieces[1].block = Some(999);
        assert_eq!(pieces[1].block, Some(999));
    }
    middle.origin.input = Some(999);
    assert_eq!(map.fragments().len(), 3);
    assert_eq!(map.fragments()[1].observation(), original_middle);
    assert_eq!(
        map.fragments()[0].observation(),
        map.fragments()[2].observation()
    );
    let ranges = map
        .map_range(Span::new(0, 6, 6).unwrap())
        .unwrap()
        .collect::<Vec<_>>();
    assert_eq!(
        ranges
            .iter()
            .map(|r| r.fragment_ordinal)
            .collect::<Vec<_>>(),
        [0, 1, 2]
    );
    assert_eq!(*ranges[1].observation, original_middle);
    assert_eq!(ranges[1].block, Some(2));
    assert_eq!(map.fragment_pieces(1).unwrap()[0].source(), piece(28, 2, 2));
    assert!(map.fragment_pieces(3).is_none());
    assert_eq!(middle.origin.input, Some(999));
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<SetupProvenance>();
}

#[test]
fn unavailable_or_inconsistent_source_geometry_refuses_without_charging() {
    let mut budget = ManagedBudget::new(0);
    let good = [piece(40, 4, 1)];
    let mut row = SetupProvenanceInput {
        observation: observation(1, 40, 4),
        text_len: 4,
        pieces: &good,
    };
    row.observation.text_span = None;
    assert!(matches!(
        SetupProvenance::admit(&[row], &mut budget),
        Err(SetupProvenanceAdmissionError::UnavailableTextSpan { fragment: 0 })
    ));
    row.observation.text_span = Span::new(40, 3, 80);
    assert!(matches!(
        SetupProvenance::admit(&[row], &mut budget),
        Err(SetupProvenanceAdmissionError::TextLengthMismatch {
            fragment: 0,
            text_len: 4,
            span_len: 3
        })
    ));
    let valid = SetupProvenanceInput {
        observation: observation(1, 40, 4),
        text_len: 4,
        pieces: &good,
    };
    for start in [36, 39, 41, 44] {
        let incorrect = [piece(start, 4, 1)];
        let row = SetupProvenanceInput {
            pieces: &incorrect,
            ..valid
        };
        assert!(
            matches!(SetupProvenance::admit(&[row], &mut budget), Err(SetupProvenanceAdmissionError::SourceGap { fragment: 0, piece: 0, expected_start: 40, actual_start }) if actual_start == start)
        );
    }
    for pieces in [&[piece(40, 3, 1)][..], &[piece(40, 5, 1)][..], &[][..]] {
        let row = SetupProvenanceInput { pieces, ..valid };
        assert!(matches!(
            SetupProvenance::admit(&[row], &mut budget),
            Err(SetupProvenanceAdmissionError::PieceLengthMismatch {
                fragment: 0,
                text_len: 4,
                ..
            })
        ));
    }
    let gap = [piece(40, 1, 1), piece(42, 3, 2)];
    let row = SetupProvenanceInput {
        pieces: &gap,
        ..valid
    };
    assert!(matches!(
        SetupProvenance::admit(&[row], &mut budget),
        Err(SetupProvenanceAdmissionError::SourceGap {
            fragment: 0,
            piece: 1,
            expected_start: 41,
            actual_start: 42
        })
    ));
    assert_eq!(budget.charged(), 0);
    assert_eq!(good, [piece(40, 4, 1)]);
}
