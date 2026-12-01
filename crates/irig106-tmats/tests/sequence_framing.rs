//! Raw assembled framing only; no record completeness or semantic lookup.
use irig106_tmats::{
    Format1Data, FramedRegion, ManagedBudget, OwnedSetupSequence, ProvenancedSetupFragment,
    SetupJoinFields, SetupPacketObservation, SetupPacketOrigin, SetupSourcePiece, Span,
    TmatsDocument,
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

fn span(value: Option<Span>) -> Option<(usize, usize)> {
    value.map(|s| (s.start(), s.len()))
}
fn description(r: FramedRegion) -> [(usize, usize); 5] {
    [
        Some(r.raw_span()),
        r.code_name_span(),
        r.value_span(),
        r.colon_span(),
        r.semicolon_span(),
    ]
    .map(|s| span(s).unwrap_or((usize::MAX, 0)))
}
fn partitions(raw: &[u8], mask: usize, empties: bool) -> Vec<&[u8]> {
    let mut parts: Vec<&[u8]> = vec![b""];
    let mut start = 0;
    for end in 1..raw.len() {
        if mask & (1 << (end - 1)) != 0 {
            parts.push(&raw[start..end]);
            if empties {
                parts.push(b"");
            }
            start = end;
        }
    }
    parts.extend_from_slice(&[&raw[start..], b""]);
    parts
}

/// Interpretations: INT-035
#[test]
fn literal_frames_cross_every_seam_without_losing_empty_or_raw_only_regions() {
    let raw = b"A:b:c;;BROKEN;Z:";
    assert_eq!(raw.len(), 16);
    let absent = (usize::MAX, 0);
    let expected = [
        [(0, 6), (0, 1), (2, 3), (1, 1), (5, 1)],
        [(6, 1), absent, absent, absent, (6, 1)],
        [(7, 7), absent, absent, absent, (13, 1)],
        [(14, 2), absent, absent, absent, absent],
    ];
    for mask in 0..(1 << 15) {
        for empties in [false, true] {
            let mut budget = ManagedBudget::new(1 << 20);
            let sequence = sequence(&partitions(raw, mask, empties), &mut budget);
            let before = (budget.charged(), sequence.managed_bytes());
            let source = sequence.text_source();
            let mut frames = source.framed_regions();
            for wanted in expected {
                let r = frames.next().unwrap().unwrap();
                assert_eq!(description(r), wanted, "mask={mask}, empties={empties}");
                let mut offset = r.raw_span().start();
                for piece in source.text_range(r.raw_span()).unwrap() {
                    for byte in piece {
                        assert_eq!(*byte, raw[offset]);
                        offset += 1;
                    }
                }
                assert_eq!(offset, wanted[0].0 + wanted[0].1);
            }
            assert_eq!(frames.next(), None);
            assert_eq!(frames.next(), None);
            assert_eq!((budget.charged(), sequence.managed_bytes()), before);
        }
    }
}

/// Interpretations: INT-035
#[test]
fn generated_punctuation_uses_an_independent_split_oracle_and_preserves_contiguous_api() {
    for len in 0..=5 {
        for code in 0..4usize.pow(len) {
            let raw: Vec<u8> = (0..len)
                .map(|i| [b'a', b':', b';', 0xff][(code / 4usize.pow(i)) % 4])
                .collect();
            // Separately split at literal terminators, then look only for the
            // first colon within a terminated body. No production cursor/helper.
            let mut expected = Vec::new();
            let mut start = 0;
            for (i, byte) in raw.iter().enumerate() {
                if *byte != b';' {
                    continue;
                }
                let colon = raw[start..i].iter().position(|b| *b == b':');
                let absent = (usize::MAX, 0);
                expected.push([
                    (start, i + 1 - start),
                    colon.map_or(absent, |c| (start, c)),
                    colon.map_or(absent, |c| (start + c + 1, i - start - c - 1)),
                    colon.map_or(absent, |c| (start + c, 1)),
                    (i, 1),
                ]);
                start = i + 1;
            }
            if start < raw.len() {
                expected.push([
                    (start, raw.len() - start),
                    (usize::MAX, 0),
                    (usize::MAX, 0),
                    (usize::MAX, 0),
                    (usize::MAX, 0),
                ]);
            }
            let document = TmatsDocument::copy_source(&raw).unwrap();
            assert_eq!(
                document
                    .framed_regions()
                    .map(description)
                    .collect::<Vec<_>>(),
                expected
            );
            for empties in [false, true] {
                let mut budget = ManagedBudget::new(1 << 20);
                let mask = (1usize << raw.len().saturating_sub(1)) - 1;
                let sequence = sequence(&partitions(&raw, mask, empties), &mut budget);
                assert_eq!(
                    sequence
                        .text_source()
                        .framed_regions()
                        .map(|r| description(r.unwrap()))
                        .collect::<Vec<_>>(),
                    expected
                );
            }
        }
    }
}

/// Interpretations: INT-037
#[test]
fn prefix_guard_reads_original_assembled_zero_across_all_marker_splits() {
    for (raw, wanted) in [
        (b"\xef\xbb\xbfX:;".as_slice(), Some(3)),
        (b"\xfe\xffX:;", Some(2)),
        (b"\xff\xfe\0\0", Some(2)),
        (b"\0\0\xfe\xff", Some(4)),
        (b"\xef\xbb", None),
        (b"\xfe", None),
        (b"\0\0\xfe", None),
        (b" \xef\xbb\xbf", None),
        (b"\r\xff\xfe", None),
        (b"X:;\xef\xbb\xbf", None),
        (b"", None),
    ] {
        for mask in 0..(1usize << raw.len().saturating_sub(1)) {
            for empties in [false, true] {
                let mut budget = ManagedBudget::new(1 << 20);
                let sequence = sequence(&partitions(raw, mask, empties), &mut budget);
                let source = sequence.text_source();
                let before = (budget.charged(), sequence.managed_bytes());
                assert_eq!(
                    source
                        .check_leading_encoding_marker()
                        .err()
                        .map(|m| span(Some(m.span())).unwrap()),
                    wanted.map(|n| (0, n))
                );
                let doc = TmatsDocument::copy_source(raw).unwrap();
                assert_eq!(
                    source.check_leading_encoding_marker(),
                    doc.check_leading_encoding_marker()
                );
                // Framing remains RAW even with an unsupported marker.
                assert_eq!(
                    source
                        .framed_regions()
                        .map(|r| r.unwrap())
                        .collect::<Vec<_>>(),
                    doc.framed_regions().collect::<Vec<_>>()
                );
                assert_eq!(
                    source.located_bytes().map(|(_, b)| *b).collect::<Vec<_>>(),
                    raw
                );
                assert_eq!((budget.charged(), sequence.managed_bytes()), before);
            }
        }
    }
}

#[test]
fn framing_debug_is_bounded_replayable_and_keeps_a_sequence_borrow() {
    use std::fmt::{self, Write};
    struct Sink(usize);
    impl Write for Sink {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            self.0 += s.len();
            if self.0 > 256 {
                Err(fmt::Error)
            } else {
                Ok(())
            }
        }
    }
    let mut budget = ManagedBudget::new(8 << 20);
    let payload = vec![0xff; 1 << 20];
    let sequence = sequence(&[b"A:;", b"", &payload], &mut budget);
    let before = (budget.charged(), sequence.managed_bytes());
    let mut frames = sequence.text_source().framed_regions();
    assert_eq!(
        format!("{frames:?}"),
        "SetupFramedRegions { source_len: 1048579, cursor: 0, .. }"
    );
    assert_eq!(
        span(frames.next().unwrap().unwrap().raw_span().into()),
        Some((0, 3))
    );
    assert_eq!(
        format!("{frames:?}"),
        "SetupFramedRegions { source_len: 1048579, cursor: 3, .. }"
    );
    write!(&mut Sink(0), "{frames:?}{frames:#?}").unwrap();
    assert_eq!(
        span(Some(frames.next().unwrap().unwrap().raw_span())),
        Some((3, 1 << 20))
    );
    assert_eq!(frames.next(), None);
    assert_eq!(frames.next(), None);
    assert_eq!((budget.charged(), sequence.managed_bytes()), before);
}
