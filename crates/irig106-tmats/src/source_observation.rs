//! R1a: original header and raw setup prefix, with no layout/phase interpretation.
use crate::{
    CorePacketSource, Format1DataError, SetupJoinFields, SetupPacketObservation, SetupPacketOrigin,
    Span,
};
use std::fmt;

/// Opaque caller provenance labels only, never header/source/phase authority.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SourceLabels {
    pub(crate) recording: Option<u64>,
    pub(crate) input: Option<u64>,
    pub(crate) packet_ordinal: Option<u64>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProjectionError {
    Data(Format1DataError),
    InconsistentSource,
}
/// Actual current source borrow plus freshly derived raw scalar observations.
/// No public constructor, supplied header, layout selection, owned packet or
/// persistent core credit. Dropping this temporary does not change any ledger.
pub(crate) struct CoreSetupObservation<'p> {
    source: CorePacketSource<'p>,
    observation: SetupPacketObservation,
}
impl<'p> CoreSetupObservation<'p> {
    pub(crate) fn project(
        source: CorePacketSource<'p>,
        labels: SourceLabels,
    ) -> Result<Self, ProjectionError> {
        let f = source.packet_facts();
        let (raw_csdw, text_span) = if f.data_type() == 0x01 {
            // Header type 0x01: 106-24R1 Table 11-4 pp.11-6--7.
            // Original Format-1 DATA: Ch11 11.2.7.2 / Fig.11-34 p.11-50;
            // historical prefix words in the reviewed per-edition table.
            // No FRMT/SRCC/CH10VER/RCCVER shifts without a bound layout.
            let range = &source.info().ranges.data;
            let start =
                usize::try_from(range.start).map_err(|_| ProjectionError::InconsistentSource)?;
            let end =
                usize::try_from(range.end).map_err(|_| ProjectionError::InconsistentSource)?;
            let packet_len = usize::try_from(f.packet_length())
                .map_err(|_| ProjectionError::InconsistentSource)?;
            let expected = usize::try_from(f.data_length())
                .map_err(|_| ProjectionError::InconsistentSource)?;
            let len = end
                .checked_sub(start)
                .ok_or(ProjectionError::InconsistentSource)?;
            if len != expected {
                return Err(ProjectionError::InconsistentSource);
            }
            let data_span =
                Span::new(start, len, packet_len).ok_or(ProjectionError::InconsistentSource)?;
            let (prefix, text) = read_setup_spans(source.data_spans(), data_span, packet_len)?;
            (Some(prefix), Some(text))
        } else {
            (None, None)
        };
        Ok(Self {
            source,
            observation: SetupPacketObservation {
                origin: SetupPacketOrigin {
                    recording: labels.recording,
                    input: labels.input,
                    packet_ordinal: labels.packet_ordinal,
                    packet_offset: Some(f.byte_offset()),
                },
                fields: SetupJoinFields {
                    channel: Some(f.channel_id()),
                    data_type: Some(f.data_type()),
                    sequence: Some(f.sequence()),
                    // R1b must bind an actually reviewed layout first. Neither
                    // core EditionPolicy nor header-version selects that layout.
                    format: None,
                    rccver: None,
                },
                raw_csdw,
                text_span,
            },
        })
    }
    pub(crate) fn observation(&self) -> SetupPacketObservation {
        self.observation
    }
    pub(crate) fn source(&self) -> CorePacketSource<'p> {
        self.source
    }
    pub(crate) fn validate_receiver(
        &self,
        receiver: CorePacketSource<'_>,
    ) -> Result<(), ProjectionError> {
        if !std::ptr::eq(self.source.info(), receiver.info()) {
            return Err(ProjectionError::InconsistentSource);
        }
        // Labels are caller provenance, not a second source-identity test.
        let o = self.observation.origin;
        let fresh = CoreSetupObservation::project(
            receiver,
            SourceLabels {
                recording: o.recording,
                input: o.input,
                packet_ordinal: o.packet_ordinal,
            },
        )?;
        if fresh.observation != self.observation {
            return Err(ProjectionError::InconsistentSource);
        }
        Ok(())
    }
}
impl fmt::Debug for CoreSetupObservation<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CoreSetupObservation")
            .field("observation", &self.observation)
            .finish_non_exhaustive()
    }
}
fn add_lengths(total: usize, next: usize) -> Result<usize, ProjectionError> {
    total
        .checked_add(next)
        .ok_or(ProjectionError::Data(Format1DataError::LengthOverflow))
}
// Pure extraction seam, not a proof constructor: only project supplies actual
// source spans. Arbitrary unit-test partitions establish byte/offset mechanics.
fn read_setup_spans<'a>(
    spans: impl Iterator<Item = &'a [u8]>,
    data: Span,
    packet_len: usize,
) -> Result<([u8; 4], Span), ProjectionError> {
    if Span::new(data.start(), data.len(), packet_len) != Some(data) {
        return Err(ProjectionError::InconsistentSource);
    }
    let mut total = 0;
    let mut copied = 0;
    let mut prefix = [0; 4];
    for span in spans {
        crate::work_counter::input(1);
        total = add_lengths(total, span.len())?;
        let n = (4 - copied).min(span.len());
        prefix[copied..copied + n].copy_from_slice(&span[..n]);
        copied += n;
    }
    if total != data.len() {
        return Err(ProjectionError::InconsistentSource);
    }
    if total < 4 {
        return Err(ProjectionError::Data(Format1DataError::ShortData {
            len: total,
        }));
    }
    let start = data
        .start()
        .checked_add(4)
        .ok_or(ProjectionError::InconsistentSource)?;
    let text =
        Span::new(start, total - 4, packet_len).ok_or(ProjectionError::InconsistentSource)?;
    Ok((prefix, text))
}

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
    fn zero_and_distinct_header_fields_and_host_labels_are_not_constants() {
        for (channel, sequence) in [(0u16, 0u8), (8, 1), (u16::MAX, u8::MAX)] {
            let mut bytes = frame(17, 1, b"", false);
            bytes[2..4].copy_from_slice(&channel.to_le_bytes());
            bytes[13] = sequence;
            let sum = bytes[..22].chunks_exact(2).fold(0u16, |s, w| {
                s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
            });
            bytes[22..24].copy_from_slice(&sum.to_le_bytes());
            let (mut r, mut buf, _) = reader(bytes, EditionPolicy::Irig106_24R1);
            r.next_packet_into(&mut buf, deadline()).unwrap();
            let p = CorePacketSource::new(&buf).unwrap();
            let labels = SourceLabels {
                recording: Some(u64::MAX),
                input: Some(7),
                packet_ordinal: Some(0),
            };
            let projected = CoreSetupObservation::project(p, labels).unwrap();
            let o = projected.observation();
            assert_eq!(
                (o.fields.channel, o.fields.sequence),
                (Some(channel), Some(sequence))
            );
            assert_eq!(
                (o.origin.recording, o.origin.input, o.origin.packet_ordinal),
                (Some(u64::MAX), Some(7), Some(0))
            );
            assert_eq!(o.origin.packet_offset, Some(0));
            assert_eq!((o.fields.format, o.fields.rccver), (None, None));
            projected.validate_receiver(p).unwrap();
        }
    }

    #[test]
    fn checksum_mismatch_and_not_checked_remain_available_without_quarantine() {
        for verify in [true, false] {
            let mut bytes = frame(1, 9, b"\x0e\x03\0\0X:y;", false);
            bytes.resize(36, 0);
            bytes[4..8].copy_from_slice(&36u32.to_le_bytes());
            bytes[14] = 1; // One-byte packet data checksum, as in core_source fixtures.
            bytes[35] = bytes[24..35].iter().fold(0u8, |s, &b| s.wrapping_add(b)) ^ 1;
            let sum = bytes[..22].chunks_exact(2).fold(0u16, |s, w| {
                s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
            });
            bytes[22..24].copy_from_slice(&sum.to_le_bytes());
            let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
            let mut buf = PacketBuf::new(pool.clone()).unwrap();
            let policy = WholePolicy::new().with_data_checksum_verification(verify);
            let mut r = WholePacketReader::stream(Cursor::new(bytes), policy, pool).unwrap();
            r.next_packet_into(&mut buf, deadline()).unwrap();
            let source = CorePacketSource::new(&buf).unwrap();
            if verify {
                assert!(matches!(
                    source.info().ranges.data_checksum,
                    irig106_core::DataChecksumState::Mismatch { width: 1, .. }
                ));
            } else {
                assert!(matches!(
                    source.info().ranges.data_checksum,
                    irig106_core::DataChecksumState::NotChecked
                ));
            }
            let p = CoreSetupObservation::project(source, labels()).unwrap();
            assert!(std::ptr::eq(p.source().info(), source.info()));
            assert_eq!(
                p.source().info().ranges.data_checksum,
                source.info().ranges.data_checksum
            );
            assert_eq!(p.observation().text_span, Span::new(28, 4, 36)); // No filler/checksum in text.
            p.validate_receiver(source).unwrap();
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
                    assert_eq!((o.origin.recording, o.origin.input), (None, None));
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
        for fault in 0..8 {
            let mut projected = CoreSetupObservation::project(source, labels()).unwrap();
            match fault {
                0 => projected.observation.fields.channel = None,
                1 => projected.observation.fields.sequence = Some(0),
                2 => projected.observation.fields.format = Some(false),
                3 => projected.observation.origin.packet_offset = None,
                4 => projected.observation.raw_csdw = Some([0; 4]),
                5 => projected.observation.fields.data_type = None,
                6 => projected.observation.fields.rccver = Some(0),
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
        assert_eq!(
            format!("{:?}", pool.stats().unwrap()),
            format!("{before:?}")
        );
        assert_eq!(ledger.charged(), 7);
        projection.validate_receiver(source).unwrap();
    }
}
