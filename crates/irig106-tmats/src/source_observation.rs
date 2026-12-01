#[cfg(test)]
mod tests {
    use super::*;
    use irig106_core::{
        BLOCK_BYTES, BlockPool, EditionPolicy, PacketBuf, WholeEvent, WholePacketReader,
        WholePolicy,
    };
    use std::{
        io::Cursor,
        time::{Duration, Instant},
    };
    fn deadline() -> Instant {
        Instant::now() + Duration::from_secs(5)
    }
    // Original Chapter-11 fixture geometry, as in core_source/public candidate tests.
    fn frame(kind: u8, version: u8, data: &[u8], secondary: bool) -> Vec<u8> {
        let h = if secondary { 36 } else { 24 };
        let len = (h + data.len() + 3) & !3;
        let mut b = vec![0xa5; len];
        b[..24].fill(0);
        b[..2].copy_from_slice(&[0x25, 0xeb]);
        b[2..4].copy_from_slice(&7u16.to_le_bytes());
        b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
        b[8..12].copy_from_slice(&(data.len() as u32).to_le_bytes());
        b[12] = version;
        b[13] = 255;
        b[14] = if secondary { 0x80 } else { 0 };
        b[15] = kind;
        if secondary {
            b[24..36].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 0x34, 0x12, 107, 0]);
        }
        b[h..h + data.len()].copy_from_slice(data);
        let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
            s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
        });
        b[22..24].copy_from_slice(&sum.to_le_bytes());
        b
    }
    fn reader(
        bytes: Vec<u8>,
        policy: EditionPolicy,
    ) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf, BlockPool) {
        let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
        let buf = PacketBuf::new(pool.clone()).unwrap();
        let r = WholePacketReader::stream(
            Cursor::new(bytes),
            WholePolicy::new()
                .with_edition(policy)
                .with_stream_opt_in(true),
            pool.clone(),
        )
        .unwrap();
        (r, buf, pool)
    }
    fn labels() -> SourceLabels {
        SourceLabels {
            recording: Some(0),
            input: None,
            packet_ordinal: Some(10000),
        }
    }
    #[test]
    fn actual_header_raw_prefix_and_labels_never_select_a_layout() {
        for prefix in [
            [0; 4],
            [0xff; 4],
            [14, 3, 0, 0],
            [0, 2, 0, 0],
            [0x80, 0, 0xff, 0x7f],
        ] {
            for version in [1, 3, 9, 10, 255] {
                for secondary in [false, true] {
                    let data = [prefix.as_slice(), b"X:y;"].concat();
                    let packet = frame(1, version, &data, secondary);
                    let bytes = [packet.clone(), packet].concat();
                    let (mut r, mut buf, pool) = reader(bytes, EditionPolicy::Unknown(42));
                    for n in 0..2 {
                        assert!(matches!(
                            r.next_packet_into(&mut buf, deadline()).unwrap(),
                            Some(WholeEvent::Packet)
                        ));
                        let source = CorePacketSource::new(&buf).unwrap();
                        let projected = CoreSetupObservation::project(source, labels()).unwrap();
                        let o = projected.observation();
                        let h = if secondary { 36 } else { 24 };
                        assert_eq!(o.origin.recording, Some(0));
                        assert_eq!(o.origin.input, None);
                        assert_eq!(o.origin.packet_ordinal, Some(10000)); // Not sequence 255.
                        assert_eq!(o.origin.packet_offset, Some((n * (h + 8)) as u64));
                        assert_eq!(
                            (o.fields.channel, o.fields.data_type, o.fields.sequence),
                            (Some(7), Some(1), Some(255))
                        );
                        assert_eq!((o.fields.format, o.fields.rccver), (None, None));
                        assert_eq!(o.raw_csdw, Some(prefix));
                        assert_eq!(o.text_span, Span::new(h + 4, 4, h + 8));
                        assert!(std::ptr::eq(projected.source().info(), source.info()));
                        assert_eq!(
                            projected.source().packet_facts().data_type_version(),
                            version
                        );
                        assert_eq!(projected.source().info().admission, source.info().admission);
                        assert_eq!(
                            projected.source().info().secondary_integrity,
                            source.info().secondary_integrity
                        );
                        if secondary {
                            let integrity = source.info().secondary_integrity.unwrap();
                            assert!(!integrity.byte_valid());
                            assert!(!integrity.word_valid());
                        }
                        projected.validate_receiver(source).unwrap();
                        let debug = format!("{projected:?}");
                        assert!(debug.len() < 1000);
                        assert!(!debug.contains("X:y;"));
                        buf.clear();
                        assert_eq!(buf.credits().pinned_capacity_bytes, 0);
                    }
                    drop(buf);
                    drop(r);
                    assert_eq!(pool.stats().unwrap().general_bytes, 0);
                }
            }
        }
    }
    #[test]
    fn empty_short_and_non_setup_data_have_exact_distinct_outcomes() {
        for kind in [0, 1, 2, 17, 255] {
            for len in 0..=4 {
                let data = &[0xff, 0x03, 0x0e, 0x80][..len];
                let (mut r, mut buf, _) =
                    reader(frame(kind, 9, data, false), EditionPolicy::Irig106_24R1);
                r.next_packet_into(&mut buf, deadline()).unwrap();
                let p = CorePacketSource::new(&buf).unwrap();
                let result = CoreSetupObservation::project(
                    p,
                    SourceLabels {
                        recording: None,
                        input: None,
                        packet_ordinal: None,
                    },
                );
                if kind == 1 && len < 4 {
                    assert!(
                        matches!(result,Err(ProjectionError::Data(crate::Format1DataError::ShortData{len:n})) if n==len)
                    );
                } else {
                    let v = result.unwrap();
                    let o = v.observation();
                    assert_eq!(o.fields.data_type, Some(kind));
                    assert_eq!((o.fields.format, o.fields.rccver), (None, None));
                    assert_eq!(o.origin.packet_ordinal, None);
                    assert_eq!(o.origin.packet_offset, Some(0));
                    assert_eq!(
                        o.raw_csdw,
                        if kind == 1 {
                            Some([0xff, 0x03, 0x0e, 0x80])
                        } else {
                            None
                        }
                    );
                    assert_eq!(
                        o.text_span,
                        if kind == 1 {
                            Span::new(28, 0, 28)
                        } else {
                            None
                        }
                    );
                    v.validate_receiver(p).unwrap();
                }
            }
        }
    }
    #[test]
    fn raw_prefix_reader_crosses_all_seams_without_decoding_or_coalescing() {
        let raw = [0xff, 3, 0, 0x80, b'X', b':', 0xff, b';'];
        for cuts in 0usize..128 {
            for empties in [0, 127, 0x55, 0x2a] {
                let mut parts: Vec<&[u8]> = vec![&[]];
                let mut start = 0;
                for cut in 1..raw.len() {
                    if cuts & (1 << (cut - 1)) != 0 {
                        parts.push(&raw[start..cut]);
                        start = cut;
                        if empties & (1 << (cut - 1)) != 0 {
                            parts.push(&[]);
                        }
                    }
                }
                parts.push(&raw[start..]);
                parts.push(&[]);
                let (prefix, text) =
                    read_setup_spans(parts.iter().copied(), Span::new(24, 8, 32).unwrap(), 32)
                        .unwrap();
                assert_eq!(prefix, [0xff, 3, 0, 0x80]);
                assert_eq!(text, Span::new(28, 4, 32).unwrap());
            }
        }
        assert!(matches!(
            read_setup_spans(
                [raw.as_slice()].into_iter(),
                Span::new(24, 7, 32).unwrap(),
                32
            ),
            Err(ProjectionError::InconsistentSource)
        ));
        assert!(matches!(
            read_setup_spans(
                [raw.as_slice()].into_iter(),
                Span::new(24, 8, 32).unwrap(),
                31
            ),
            Err(ProjectionError::InconsistentSource)
        ));
        assert!(matches!(
            add_lengths(usize::MAX, 1),
            Err(ProjectionError::Data(
                crate::Format1DataError::LengthOverflow
            ))
        ));
    }
    #[test]
    fn equal_content_foreign_receiver_and_corrupted_observations_refuse() {
        let bytes = frame(1, 9, b"\x0e\x03\0\0X:y;", false);
        let (mut a, mut ab, _) = reader(bytes.clone(), EditionPolicy::Irig106_24R1);
        let (mut b, mut bb, _) = reader(bytes, EditionPolicy::Irig106_24R1);
        a.next_packet_into(&mut ab, deadline()).unwrap();
        b.next_packet_into(&mut bb, deadline()).unwrap();
        let source = CorePacketSource::new(&ab).unwrap();
        let foreign = CorePacketSource::new(&bb).unwrap();
        let projected = CoreSetupObservation::project(source, labels()).unwrap();
        assert_eq!(
            projected.observation(),
            CoreSetupObservation::project(foreign, labels())
                .unwrap()
                .observation()
        );
        assert!(matches!(
            projected.validate_receiver(foreign),
            Err(ProjectionError::InconsistentSource)
        ));
        for fault in 0..6 {
            let mut projected = CoreSetupObservation::project(source, labels()).unwrap();
            match fault {
                0 => projected.observation.fields.channel = None,
                1 => projected.observation.fields.sequence = Some(0),
                2 => projected.observation.fields.format = Some(false),
                3 => projected.observation.origin.packet_offset = None,
                4 => projected.observation.raw_csdw = Some([0; 4]),
                _ => projected.observation.text_span = Span::new(28, 3, 32),
            }
            assert!(matches!(
                projected.validate_receiver(source),
                Err(ProjectionError::InconsistentSource)
            ));
        }
        assert_eq!(source.info().offset, 0);
        assert_eq!(source.packet_facts().sequence(), 255);
    }
    #[test]
    fn two_span_source_projection_borrows_original_packet_and_touches_no_ledger() {
        let mut data = vec![0xff; BLOCK_BYTES + 21];
        data[..4].copy_from_slice(&[0x80, 0xff, 1, 0]);
        let (mut r, mut buf, pool) = reader(frame(1, 255, &data, true), EditionPolicy::Unknown(42));
        r.next_packet_into(&mut buf, deadline()).unwrap();
        let source = CorePacketSource::new(&buf).unwrap();
        assert_eq!(source.data_spans().count(), 2);
        let before = pool.stats().unwrap();
        let mut ledger = crate::ManagedBudget::new(7);
        ledger.try_add(7).unwrap();
        let projection = CoreSetupObservation::project(source, labels()).unwrap();
        assert_eq!(
            projection.observation().text_span,
            Span::new(
                40,
                data.len() - 4,
                source.packet_facts().packet_length() as usize
            )
        );
        assert_eq!(projection.observation().raw_csdw, Some([0x80, 0xff, 1, 0]));
        assert_eq!(projection.source().info().ranges, source.info().ranges);
        assert_eq!(pool.stats().unwrap(), before);
        assert_eq!(ledger.charged(), 7);
        projection.validate_receiver(source).unwrap();
    }
}
