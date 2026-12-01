//! Private E1 capture; enclosing core-receipt publication remains separate.

use crate::{CorePacketSource, SetupPacketObservation, budget::BudgetReservation};
use irig106_core::PacketInfo;
use irig106_types::PacketFacts;
use std::fmt;

/// Unadmitted inline value, moved into the enclosing charged owner before publish.
/// Pinned core 0.3.0 contains no nested heap, core owner or source lifetime here.
pub(crate) struct OwnedCoreEvidence {
    info: PacketInfo,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CoreEvidenceBuildError {
    InconsistentBuild,
}
struct BuiltCoreEvidence<'p> {
    source: &'p PacketInfo,
    info: PacketInfo,
}
/// Unadmitted evidence whose actual source remains borrowed until final handoff.
pub(crate) struct BoundCoreEvidence<'p> {
    source: &'p PacketInfo,
    evidence: OwnedCoreEvidence,
}
/// Strict scalar header association only, not DATA/profile/record validation.
/// Run before routing/preview; this requires no capture or ledger operation.
pub(crate) fn validate_header_observation(
    source: CorePacketSource<'_>,
    observation: SetupPacketObservation,
) -> Result<(), CoreEvidenceBuildError> {
    let facts = source.packet_facts();
    if observation.fields.channel != Some(facts.channel_id())
        || observation.fields.data_type != Some(facts.data_type())
        || observation.fields.sequence != Some(facts.sequence())
        || observation.origin.packet_offset != Some(facts.byte_offset())
    {
        return Err(CoreEvidenceBuildError::InconsistentBuild);
    }
    Ok(())
}
impl BoundCoreEvidence<'_> {
    /// Recheck the enclosing receiver and header association before its commit.
    /// CSDW, text spans, pieces and interpreted fields remain separate checks.
    pub(crate) fn validate_receiver(
        &self,
        receiver: CorePacketSource<'_>,
        observation: SetupPacketObservation,
    ) -> Result<(), CoreEvidenceBuildError> {
        if !std::ptr::eq(self.source, receiver.info())
            || !info_matches(&self.evidence.info, receiver.info())
        {
            return Err(CoreEvidenceBuildError::InconsistentBuild);
        }
        validate_header_observation(receiver, observation)
    }
    /// Infallible final move. The enclosing owner must commit before publishing.
    pub(crate) fn into_owned(self) -> OwnedCoreEvidence {
        self.evidence
    }
    /// Infallible scalar copy into an already validated, prepaid batch slot.
    /// The aggregate caller validates every receiver and commits once BEFORE
    /// publishing any copy. The original source borrow stays live throughout.
    /// Re-audit the pinned all-scalar PacketInfo before changing the core pin.
    pub(crate) fn copy_for_prepaid_slot_after_commit(&self) -> OwnedCoreEvidence {
        crate::work_counter::input(1);
        OwnedCoreEvidence {
            info: self.evidence.info.clone(),
        }
    }
}
/// The caller must reserve the full enclosing owner/peak and commit before
/// publication. This real reservation borrow is not proof of a sufficient amount.
/// No independent inline charge, standalone publication or source retention.
pub(crate) fn capture(
    source: CorePacketSource<'_>,
    reserved: &BudgetReservation<'_>,
) -> Result<OwnedCoreEvidence, CoreEvidenceBuildError> {
    capture_bound(source, reserved).map(BoundCoreEvidence::into_owned)
}
pub(crate) fn capture_bound<'p>(
    source: CorePacketSource<'p>,
    reserved: &BudgetReservation<'_>,
) -> Result<BoundCoreEvidence<'p>, CoreEvidenceBuildError> {
    capture_bound_with(source, reserved, |info| BuiltCoreEvidence {
        source: info,
        info: info.clone(),
    })
}
#[cfg(test)]
fn capture_with<'p>(
    source: CorePacketSource<'p>,
    reserved: &BudgetReservation<'_>,
    build: impl FnOnce(&'p PacketInfo) -> BuiltCoreEvidence<'p>,
) -> Result<OwnedCoreEvidence, CoreEvidenceBuildError> {
    capture_bound_with(source, reserved, build).map(BoundCoreEvidence::into_owned)
}
fn capture_bound_with<'p>(
    source: CorePacketSource<'p>,
    _reserved: &BudgetReservation<'_>,
    build: impl FnOnce(&'p PacketInfo) -> BuiltCoreEvidence<'p>,
) -> Result<BoundCoreEvidence<'p>, CoreEvidenceBuildError> {
    let expected = source.info();
    let built = build(expected);
    // Full field comparison for the exact audited pin; never Debug equality or
    // a partial reconstructed PacketInfo. Re-audit when changing the core pin.
    if !std::ptr::eq(built.source, expected) || !info_matches(&built.info, expected) {
        return Err(CoreEvidenceBuildError::InconsistentBuild);
    }
    Ok(BoundCoreEvidence {
        source: built.source,
        evidence: OwnedCoreEvidence { info: built.info },
    })
}
fn info_matches(actual: &PacketInfo, expected: &PacketInfo) -> bool {
    actual.offset == expected.offset
        && actual.header == expected.header
        && actual.ranges == expected.ranges
        && actual.secondary_integrity == expected.secondary_integrity
        && actual.recovered_bytes == expected.recovered_bytes
        && actual.admission == expected.admission
}
impl OwnedCoreEvidence {
    pub(crate) fn info(&self) -> &PacketInfo {
        &self.info
    }
    pub(crate) fn packet_facts(&self) -> PacketFacts {
        self.info.packet_facts()
    }
}
impl fmt::Debug for OwnedCoreEvidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnedCoreEvidence")
            .field("offset", &self.info.offset)
            .field("packet_length", &self.info.header.packet_length())
            .field("data_length", &self.info.header.data_length())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BudgetExhausted, CorePacketSource, ManagedBudget};
    use irig106_core::{
        Authorization, BLOCK_BYTES, BlockPool, DataChecksumState, Header, PacketBuf, SourceStamp,
        StableSource, UnconfirmedReason, WholeEvent, WholePacketReader, WholePolicy,
    };
    use std::{
        io::{self, Cursor, Read, Seek, SeekFrom},
        mem::size_of,
        time::{Duration, Instant},
    };

    fn deadline() -> Instant {
        Instant::now() + Duration::from_secs(5)
    }
    fn primary(b: &mut [u8]) {
        let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
            s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
        });
        b[22..24].copy_from_slice(&sum.to_le_bytes());
    }
    // Test inputs per the existing core-source fixture/header sources; not a reader.
    fn frame(secondary: Option<u16>, width: usize, corrupt: bool) -> Vec<u8> {
        let h = if secondary.is_some() { 36 } else { 24 };
        let len = (h + 8 + width + 3) & !3;
        let mut b = vec![0xa5; len];
        b[..24].fill(0);
        b[..2].copy_from_slice(&[0x25, 0xeb]);
        b[2..4].copy_from_slice(&7u16.to_le_bytes());
        b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
        b[8..12].copy_from_slice(&8u32.to_le_bytes());
        b[12] = 0xfe;
        b[13] = 255;
        b[14] = if secondary.is_some() { 0x80 } else { 0 }
            | match width {
                0 => 0,
                1 => 1,
                2 => 2,
                _ => 3,
            };
        b[15] = 0x7d; // Preserve raw codes; capture does not route or infer an edition.
        b[16..22].copy_from_slice(&[1, 2, 3, 4, 5, 6]);
        if let Some(stored) = secondary {
            b[24..34].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 0x34, 0x12]);
            b[34..36].copy_from_slice(&stored.to_le_bytes());
        }
        b[h..h + 8].copy_from_slice(b"\x0e\0\0\0A:b;");
        if width != 0 {
            let sum = b[h..len - width]
                .iter()
                .enumerate()
                .fold(0u64, |s, (i, &x)| s + (u64::from(x) << (8 * (i % width))));
            b[len - width..].copy_from_slice(&(sum as u32).to_le_bytes()[..width]);
            b[len - width] ^= u8::from(corrupt);
        }
        primary(&mut b);
        b
    }
    fn reader(
        bytes: Vec<u8>,
        verify: bool,
    ) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf, BlockPool) {
        let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
        let buf = PacketBuf::new(pool.clone()).unwrap();
        let policy = WholePolicy::new()
            .with_stream_opt_in(true)
            .with_data_checksum_verification(verify);
        (
            WholePacketReader::stream(Cursor::new(bytes), policy, pool.clone()).unwrap(),
            buf,
            pool,
        )
    }
    #[derive(Debug)]
    struct Enclosing {
        evidence: OwnedCoreEvidence,
        controls: [u64; 4],
    }
    #[derive(Debug)]
    enum TestError {
        Budget(BudgetExhausted),
        Capture(CoreEvidenceBuildError),
    }
    fn admit(
        budget: &mut ManagedBudget,
        build: impl FnOnce(
            &crate::budget::BudgetReservation<'_>,
        ) -> Result<OwnedCoreEvidence, CoreEvidenceBuildError>,
    ) -> Result<Enclosing, TestError> {
        let reserved = budget
            .reserve(size_of::<Enclosing>())
            .map_err(TestError::Budget)?;
        let evidence = build(&reserved).map_err(TestError::Capture)?;
        reserved
            .commit(size_of::<Enclosing>())
            .map_err(TestError::Budget)?;
        Ok(Enclosing {
            evidence,
            controls: [1, 2, 3, 4],
        })
    }
    fn assert_info(actual: &irig106_core::PacketInfo, expected: &irig106_core::PacketInfo) {
        assert_eq!(actual.offset, expected.offset);
        assert_eq!(actual.header.as_bytes(), expected.header.as_bytes());
        assert_eq!(actual.ranges, expected.ranges);
        assert_eq!(actual.secondary_integrity, expected.secondary_integrity);
        assert_eq!(actual.recovered_bytes, expected.recovered_bytes);
        assert_eq!(actual.admission, expected.admission);
        assert_eq!(actual.packet_facts(), expected.packet_facts());
    }
    #[test]
    fn complete_capture_preserves_raw_fields_and_every_integrity_reading() {
        for secondary in [None, Some(106), Some(0x2644), Some(107)] {
            for width in [0, 1, 2, 4] {
                for verify in [false, true] {
                    for corrupt in [false, true] {
                        let bytes = frame(secondary, width, corrupt);
                        let (mut r, mut buf, _) = reader(bytes.repeat(2), verify);
                        let mut b = ManagedBudget::new(1 << 20);
                        for ordinal in 0..2 {
                            assert!(matches!(
                                r.next_packet_into(&mut buf, deadline()).unwrap(),
                                Some(WholeEvent::Packet)
                            ));
                            let source = CorePacketSource::new(&buf).unwrap();
                            let expected = source.info().clone();
                            {
                                let owned =
                                    admit(&mut b, |reserved| capture(source, reserved)).unwrap();
                                assert_info(owned.evidence.info(), &expected);
                                assert_eq!(owned.evidence.packet_facts(), source.packet_facts());
                                assert_eq!(expected.offset, ordinal * bytes.len() as u64);
                                assert_eq!(owned.controls, [1, 2, 3, 4]);
                                assert_eq!(owned.evidence.info().header.data_type(), 0x7d);
                                assert_eq!(owned.evidence.info().header.data_type_version(), 0xfe);
                                if let Some(stored) = secondary {
                                    let s = owned.evidence.info().secondary_integrity.unwrap();
                                    assert_eq!(
                                        (s.stored, s.byte_sum, s.word_sum, s.reserved),
                                        (stored, 106, 0x2644, 0x1234)
                                    );
                                    assert_eq!(s.byte_valid(), stored == 106);
                                    assert_eq!(s.word_valid(), stored == 0x2644);
                                }
                                match (
                                    width,
                                    verify,
                                    corrupt,
                                    owned.evidence.info().ranges.data_checksum,
                                ) {
                                    (0, _, _, DataChecksumState::Absent)
                                    | (_, false, _, DataChecksumState::NotChecked)
                                    | (_, true, false, DataChecksumState::Verified { .. })
                                    | (_, true, true, DataChecksumState::Mismatch { .. }) => (),
                                    other => panic!("changed checksum state: {other:?}"),
                                }
                                assert_eq!(b.charged(), size_of::<Enclosing>());
                                buf.clear();
                                assert_info(owned.evidence.info(), &expected);
                            }
                            assert_eq!(b.charged(), size_of::<Enclosing>());
                            b.try_release(size_of::<Enclosing>()).unwrap();
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn enclosing_charge_precedes_capture_and_each_source_or_field_mismatch_rolls_back() {
        let bytes = frame(Some(106), 1, false);
        let (mut r, mut buf, _) = reader(bytes.clone(), true);
        let (mut foreign_r, mut foreign_buf, _) = reader(bytes.clone(), true);
        r.next_packet_into(&mut buf, deadline()).unwrap();
        foreign_r
            .next_packet_into(&mut foreign_buf, deadline())
            .unwrap();
        let source = CorePacketSource::new(&buf).unwrap();
        let foreign = CorePacketSource::new(&foreign_buf).unwrap();
        assert_info(source.info(), foreign.info());
        let mut b = ManagedBudget::new(7 + size_of::<Enclosing>() - 1);
        b.try_add(7).unwrap();
        let error = admit(&mut b, |_| panic!("capture before full enclosing charge")).unwrap_err();
        assert!(matches!(error,TestError::Budget(e) if e.requested()==size_of::<Enclosing>()));
        assert_eq!(b.charged(), 7);
        b.try_set_limit(1 << 20).unwrap();
        {
            let prior = admit(&mut b, |reserved| capture(source, reserved)).unwrap();
            let before = b.charged();
            let mut alternate = bytes;
            alternate[13] = 7;
            primary(&mut alternate);
            let header = Header::parse(&alternate).unwrap();
            for kind in 0..17 {
                let error = admit(&mut b, |reserved| {
                    capture_with(source, reserved, |actual| {
                        let mut info = if kind == 16 {
                            foreign.info().clone()
                        } else {
                            actual.clone()
                        };
                        match kind {
                            0 => info.offset += 1,
                            1 => info.header = header,
                            2 => info.ranges.data.end += 1,
                            3 => info.ranges.filler.start += 1,
                            4 => info.ranges.checksum.end += 1,
                            5 => info.ranges.data_checksum = DataChecksumState::Absent,
                            6 => info.secondary_integrity.as_mut().unwrap().stored ^= 1,
                            7 => info.recovered_bytes += 1,
                            8 => info.admission.edition = irig106_core::EditionPolicy::Unknown(42),
                            9 => {
                                info.admission.authorization =
                                    Authorization::Unconfirmed(UnconfirmedReason::ExactEof)
                            }
                            10 => info.admission.soft_limit += 1,
                            11 => info.admission.over_soft = !info.admission.over_soft,
                            12 => {
                                info.admission.legacy_setup_any_channel =
                                    !info.admission.legacy_setup_any_channel
                            }
                            13 => info.secondary_integrity.as_mut().unwrap().byte_sum ^= 1,
                            14 => info.secondary_integrity.as_mut().unwrap().word_sum ^= 1,
                            15 => info.secondary_integrity.as_mut().unwrap().reserved ^= 1,
                            _ => (),
                        }
                        BuiltCoreEvidence {
                            source: if kind == 16 { foreign.info() } else { actual },
                            info,
                        }
                    })
                })
                .unwrap_err();
                assert!(
                    matches!(
                        error,
                        TestError::Capture(CoreEvidenceBuildError::InconsistentBuild)
                    ),
                    "kind={kind}"
                );
                assert_eq!(b.charged(), before);
                assert_info(prior.evidence.info(), source.info());
            }
        }
        b.try_release(size_of::<Enclosing>()).unwrap();
        assert_eq!(b.charged(), 7);
        let retry = admit(&mut b, |reserved| capture(source, reserved)).unwrap();
        assert_info(retry.evidence.info(), source.info());
    }
    fn observation(source: CorePacketSource<'_>) -> crate::SetupPacketObservation {
        let f = source.packet_facts();
        crate::SetupPacketObservation {
            origin: crate::SetupPacketOrigin {
                recording: None,
                input: Some(19),
                packet_ordinal: None,
                packet_offset: Some(f.byte_offset()),
            },
            fields: crate::SetupJoinFields {
                channel: Some(f.channel_id()),
                data_type: Some(f.data_type()),
                sequence: Some(f.sequence()),
                format: None,
                rccver: None,
            },
            raw_csdw: None,
            text_span: None,
        }
    }
    #[test]
    fn receiver_header_agreement_requires_each_some_at_zero_and_nonzero_offsets() {
        let (mut r, mut buf, _) = reader(frame(Some(107), 1, true).repeat(2), true);
        for ordinal in 0..2 {
            r.next_packet_into(&mut buf, deadline()).unwrap();
            let source = CorePacketSource::new(&buf).unwrap();
            let correct = observation(source);
            assert_eq!(correct.origin.packet_offset, Some(ordinal * 48));
            assert_eq!(correct.fields.sequence, Some(255));
            assert_eq!(correct.fields.data_type, Some(0x7d));
            let mut b = ManagedBudget::new(1 << 20);
            let reserved = b.reserve(size_of::<Enclosing>()).unwrap();
            let bound = capture_bound(source, &reserved).unwrap();
            assert_eq!(validate_header_observation(source, correct), Ok(()));
            assert_eq!(bound.validate_receiver(source, correct), Ok(()));
            // Absent host keys and unknown interpreted fields are not repaired.
            assert_eq!(correct.origin.recording, None);
            assert_eq!(correct.origin.packet_ordinal, None);
            assert_eq!((correct.fields.format, correct.fields.rccver), (None, None));
            let mut supplied = correct;
            supplied.origin.recording = Some(99);
            supplied.origin.input = None;
            supplied.origin.packet_ordinal = Some(41);
            supplied.fields.format = Some(false);
            supplied.fields.rccver = Some(14);
            // This is header association only; supplied profile/origin context
            // is neither verified nor rewritten by owning core evidence.
            assert_eq!(validate_header_observation(source, supplied), Ok(()));
            assert_eq!(bound.validate_receiver(source, supplied), Ok(()));
            for field in 0..4 {
                for missing in [false, true] {
                    let mut bad = correct;
                    match field {
                        0 => bad.fields.channel = if missing { None } else { Some(8) },
                        1 => bad.fields.data_type = if missing { None } else { Some(0x7e) },
                        2 => bad.fields.sequence = if missing { None } else { Some(0) },
                        _ => {
                            bad.origin.packet_offset = if missing {
                                None
                            } else {
                                Some(1 + ordinal * 48)
                            }
                        }
                    }
                    let unchanged = bad;
                    assert_eq!(
                        validate_header_observation(source, bad),
                        Err(CoreEvidenceBuildError::InconsistentBuild),
                        "field={field} missing={missing}"
                    );
                    assert_eq!(
                        bound.validate_receiver(source, bad),
                        Err(CoreEvidenceBuildError::InconsistentBuild),
                        "bound field={field} missing={missing}"
                    );
                    assert_eq!(bad, unchanged);
                }
            }
            for field in 0..4 {
                if field == 3 && ordinal == 0 {
                    continue;
                }
                let mut bad = correct;
                match field {
                    0 => bad.fields.channel = Some(0),
                    1 => bad.fields.data_type = Some(0),
                    2 => bad.fields.sequence = Some(0),
                    _ => bad.origin.packet_offset = Some(0),
                }
                assert_eq!(
                    validate_header_observation(source, bad),
                    Err(CoreEvidenceBuildError::InconsistentBuild)
                );
                assert_eq!(
                    bound.validate_receiver(source, bad),
                    Err(CoreEvidenceBuildError::InconsistentBuild)
                );
            }
        }
        // Zero is an observed raw value, never a substitute for None.
        let mut bytes = frame(None, 0, false);
        bytes[2..4].fill(0);
        bytes[13] = 0;
        bytes[15] = 0;
        primary(&mut bytes);
        let (mut zero_reader, mut zero_buf, _) = reader(bytes, true);
        zero_reader
            .next_packet_into(&mut zero_buf, deadline())
            .unwrap();
        let source = CorePacketSource::new(&zero_buf).unwrap();
        let correct = observation(source);
        assert_eq!(
            (
                correct.fields.channel,
                correct.fields.data_type,
                correct.fields.sequence,
                correct.origin.packet_offset
            ),
            (Some(0), Some(0), Some(0), Some(0))
        );
        let mut b = ManagedBudget::new(1 << 20);
        let reserved = b.reserve(size_of::<Enclosing>()).unwrap();
        let bound = capture_bound(source, &reserved).unwrap();
        assert_eq!(validate_header_observation(source, correct), Ok(()));
        assert_eq!(bound.validate_receiver(source, correct), Ok(()));
        for field in 0..4 {
            let mut bad = correct;
            match field {
                0 => bad.fields.channel = None,
                1 => bad.fields.data_type = None,
                2 => bad.fields.sequence = None,
                _ => bad.origin.packet_offset = None,
            }
            assert_eq!(
                validate_header_observation(source, bad),
                Err(CoreEvidenceBuildError::InconsistentBuild)
            );
            assert_eq!(
                bound.validate_receiver(source, bad),
                Err(CoreEvidenceBuildError::InconsistentBuild)
            );
        }
    }
    fn admit_bound(
        budget: &mut ManagedBudget,
        receiver: CorePacketSource<'_>,
        actual: CorePacketSource<'_>,
        observation: crate::SetupPacketObservation,
        corrupt: bool,
    ) -> Result<Enclosing, TestError> {
        validate_header_observation(receiver, observation).map_err(TestError::Capture)?;
        let reserved = budget
            .reserve(size_of::<Enclosing>())
            .map_err(TestError::Budget)?;
        let mut bound = capture_bound(actual, &reserved).map_err(TestError::Capture)?;
        if corrupt {
            bound.evidence.info.recovered_bytes += 1;
        }
        bound
            .validate_receiver(receiver, observation)
            .map_err(TestError::Capture)?;
        reserved
            .commit(size_of::<Enclosing>())
            .map_err(TestError::Budget)?;
        Ok(Enclosing {
            evidence: bound.into_owned(),
            controls: [1, 2, 3, 4],
        })
    }
    #[test]
    fn bound_capture_revalidates_foreign_receiver_and_metadata_before_enclosing_publish() {
        let mut b = ManagedBudget::new(1 << 20);
        b.try_add(7).unwrap();
        let owned = {
            let bytes = frame(Some(107), 1, true);
            let (mut r, mut buf, _) = reader(bytes.clone(), true);
            let (mut foreign_r, mut foreign_buf, _) = reader(bytes, true);
            r.next_packet_into(&mut buf, deadline()).unwrap();
            foreign_r
                .next_packet_into(&mut foreign_buf, deadline())
                .unwrap();
            let source = CorePacketSource::new(&buf).unwrap();
            let foreign = CorePacketSource::new(&foreign_buf).unwrap();
            assert_info(source.info(), foreign.info());
            let correct = observation(source);
            let prior = admit(&mut b, |reserved| capture(source, reserved)).unwrap();
            let before = b.charged();
            for (actual, corrupt) in [(foreign, false), (source, true)] {
                assert!(matches!(
                    admit_bound(&mut b, source, actual, correct, corrupt),
                    Err(TestError::Capture(
                        CoreEvidenceBuildError::InconsistentBuild
                    ))
                ));
                assert_eq!(b.charged(), before);
                assert_info(prior.evidence.info(), source.info());
            }
            let mut missing = correct;
            missing.fields.channel = None;
            b.try_set_limit(before).unwrap();
            assert!(matches!(
                admit_bound(&mut b, source, source, missing, false),
                Err(TestError::Capture(
                    CoreEvidenceBuildError::InconsistentBuild
                ))
            ));
            assert!(matches!(
                admit_bound(&mut b, source, source, correct, false),
                Err(TestError::Budget(_))
            ));
            assert_eq!(b.charged(), before);
            b.try_set_limit(1 << 20).unwrap();
            let owned = admit_bound(&mut b, source, source, correct, false).unwrap();
            buf.clear();
            foreign_buf.clear();
            assert_eq!(buf.credits().pinned_capacity_bytes, 0);
            assert_eq!(foreign_buf.credits().pinned_capacity_bytes, 0);
            owned
        };
        assert_eq!(owned.evidence.info().offset, 0);
        assert_eq!(
            owned.evidence.info().secondary_integrity.unwrap().stored,
            107
        );
        assert_eq!(b.charged(), 7 + 2 * size_of::<Enclosing>());
        assert_eq!(owned.controls, [1, 2, 3, 4]);
    }
    struct Stable(Cursor<Vec<u8>>);
    impl Read for Stable {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.0.read(b)
        }
    }
    impl Seek for Stable {
        fn seek(&mut self, p: SeekFrom) -> io::Result<u64> {
            self.0.seek(p)
        }
    }
    impl StableSource for Stable {
        fn source_stamp(&mut self) -> io::Result<SourceStamp> {
            Ok(SourceStamp::new(self.0.get_ref().len() as u64, 1, 0))
        }
    }
    #[test]
    fn actual_admission_authorization_recovery_and_offsets_survive_capture() {
        let mut large = frame(None, 0, false);
        large.resize(BLOCK_BYTES + 4, 0xa5);
        large[4..8].copy_from_slice(&((BLOCK_BYTES + 4) as u32).to_le_bytes());
        primary(&mut large);
        let (mut stream, mut buf, _) = reader(large.clone(), true);
        stream.next_packet_into(&mut buf, deadline()).unwrap();
        let mut b = ManagedBudget::new(1 << 20);
        let owned = admit(&mut b, |reserved| {
            capture(CorePacketSource::new(&buf).unwrap(), reserved)
        })
        .unwrap();
        assert_eq!(
            owned.evidence.info().admission.authorization,
            Authorization::StreamOptIn
        );
        // Preserve non-default host admission policy as evidence, not a TMATS
        // interpretation or a reason to reject/cure the retained metadata.
        let mut legacy = frame(None, 0, false);
        legacy[15] = 1;
        primary(&mut legacy);
        let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
        let mut legacy_buf = PacketBuf::new(pool.clone()).unwrap();
        let policy = WholePolicy::new()
            .with_edition(irig106_core::EditionPolicy::Unknown(42))
            .with_legacy_setup_any_channel(true);
        let mut legacy_reader =
            WholePacketReader::stream(Cursor::new(legacy), policy, pool).unwrap();
        legacy_reader
            .next_packet_into(&mut legacy_buf, deadline())
            .unwrap();
        let legacy_source = CorePacketSource::new(&legacy_buf).unwrap();
        let legacy_owned = admit(&mut b, |reserved| capture(legacy_source, reserved)).unwrap();
        assert_info(legacy_owned.evidence.info(), legacy_source.info());
        assert_eq!(
            legacy_owned.evidence.info().admission.edition,
            irig106_core::EditionPolicy::Unknown(42)
        );
        assert!(
            legacy_owned
                .evidence
                .info()
                .admission
                .legacy_setup_any_channel
        );
        assert_eq!(
            legacy_owned.evidence.info().admission.authorization,
            Authorization::WithinSoft
        );
        for final_frame in [false, true] {
            let mut input = vec![0x55; 100];
            input.extend(&large);
            if !final_frame {
                input.extend(frame(None, 0, false));
            }
            let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
            let mut buf = PacketBuf::new(pool.clone()).unwrap();
            let mut r = WholePacketReader::seek_checked(
                Stable(Cursor::new(input)),
                WholePolicy::new(),
                pool,
            )
            .unwrap();
            r.next_packet_into(&mut buf, deadline()).unwrap();
            let expected = buf.info().unwrap().clone();
            let owned = admit(&mut b, |reserved| {
                capture(CorePacketSource::new(&buf).unwrap(), reserved)
            })
            .unwrap();
            assert_info(owned.evidence.info(), &expected);
            assert_eq!((expected.offset, expected.recovered_bytes), (100, 100));
            if final_frame {
                assert_eq!(
                    owned.evidence.info().admission.authorization,
                    Authorization::Unconfirmed(UnconfirmedReason::ExactEof)
                );
            } else {
                assert!(
                    matches!(owned.evidence.info().admission.authorization,Authorization::NextHeader{offset,..} if offset==100+large.len() as u64)
                );
            }
        }
    }
    struct Group {
        items: [Option<OwnedCoreEvidence>; 8],
    }
    fn retained_group(b: &mut ManagedBudget) -> Group {
        let reserved = b.reserve(size_of::<Group>()).unwrap();
        let (mut r, mut buf, pool) = reader(frame(Some(107), 1, true).repeat(8), true);
        let mut group = Group {
            items: std::array::from_fn(|_| None),
        };
        for slot in &mut group.items {
            r.next_packet_into(&mut buf, deadline()).unwrap();
            *slot = Some(capture(CorePacketSource::new(&buf).unwrap(), &reserved).unwrap());
            buf.clear();
            assert_eq!(buf.credits().pinned_capacity_bytes, 0);
            assert_eq!(pool.stats().unwrap().general_bytes, 0);
            assert_eq!(pool.stats().unwrap().coalesced_bytes, 0);
        }
        drop(buf);
        drop(r);
        drop(pool);
        reserved.commit(size_of::<Group>()).unwrap();
        group
    }
    #[test]
    fn fixed_enclosing_group_survives_all_core_owners_and_has_bounded_debug() {
        fn assert_owned<T: Send + Sync + 'static>() {}
        assert_owned::<OwnedCoreEvidence>();
        assert_eq!(
            size_of::<OwnedCoreEvidence>(),
            size_of::<irig106_core::PacketInfo>()
        );
        let mut b = ManagedBudget::new(1 << 20);
        {
            let group = retained_group(&mut b);
            assert_eq!(b.charged(), size_of::<Group>());
            for (i, slot) in group.items.iter().enumerate() {
                let evidence = slot.as_ref().unwrap();
                assert_eq!(evidence.info().offset, (i * 48) as u64);
                assert_eq!(
                    format!("{evidence:?}"),
                    format!(
                        "OwnedCoreEvidence {{ offset: {}, packet_length: 48, data_length: 8, .. }}",
                        i * 48
                    )
                );
                assert!(format!("{evidence:#?}").len() < 160);
                assert_eq!(evidence.info().secondary_integrity.unwrap().stored, 107);
                assert!(matches!(
                    evidence.info().ranges.data_checksum,
                    DataChecksumState::Mismatch { .. }
                ));
            }
        }
        assert_eq!(b.charged(), size_of::<Group>());
        b.try_release(size_of::<Group>()).unwrap();
        assert_eq!(b.charged(), 0);
    }
}
