use super::*;
use crate::setup_layout::{ExactSetupLayout, LayoutPremise, LayoutRequest};
use crate::traversal_ingress::TraversalIngress;
use irig106_core::{BLOCK_BYTES, BlockPool, PacketBuf, WholePacketReader, WholePolicy};
use std::{
    io::Cursor,
    time::{Duration, Instant},
};

// Synthetic headers/CSDWs: same hash-verified sources and byte orientation as
// phase_trust/guide_examples.rs; no alternate reader or semantic time decoder.
pub(super) fn header(b: &mut [u8]) {
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
}
pub(super) fn frame(
    channel: u16,
    seq: u8,
    kind: u8,
    body: &[u8],
    data_bad: bool,
    secondary_bad: bool,
) -> Vec<u8> {
    let h = if secondary_bad { 36 } else { 24 };
    let len = (h + body.len() + 1 + 3) & !3;
    let mut b = vec![0; len];
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&channel.to_le_bytes());
    b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    b[8..12].copy_from_slice(&(body.len() as u32).to_le_bytes());
    b[12] = match kind {
        0x11 => 6,
        0x12 => 8,
        _ => 9,
    };
    b[13] = seq;
    b[14] = 1 | if secondary_bad { 0x80 } else { 0 };
    b[15] = kind;
    if secondary_bad {
        b[34] = 1;
    }
    b[h..h + body.len()].copy_from_slice(body);
    b[len - 1] = b[h..len - 1].iter().fold(0u8, |s, &v| s.wrapping_add(v)) ^ u8::from(data_bad);
    header(&mut b);
    b
}
pub(super) fn setup(ch: u16, seq: u8, srcc: u8, text: &[u8]) -> Vec<u8> {
    let mut data = vec![14, srcc, 0, 0];
    data.extend(text);
    frame(ch, seq, 1, &data, false, false)
}
pub(super) fn time(ch: u16, seq: u8) -> Vec<u8> {
    frame(
        ch,
        seq,
        0x11,
        &[0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0],
        false,
        false,
    )
}
pub(super) struct Stream {
    pub(super) reader: WholePacketReader<Cursor<Vec<u8>>>,
    pub(super) buf: PacketBuf,
    pub(super) pool: BlockPool,
    pub(super) ingress: TraversalIngress,
}
impl Stream {
    pub(super) fn new(bytes: Vec<u8>, verify: bool) -> Self {
        let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
        let reader = WholePacketReader::stream(
            Cursor::new(bytes),
            WholePolicy::new()
                .with_stream_opt_in(true)
                .with_data_checksum_verification(verify),
            pool.clone(),
        )
        .unwrap();
        let buf = PacketBuf::new(pool.clone()).unwrap();
        Self {
            reader,
            buf,
            pool,
            ingress: TraversalIngress::new(Some(3), Some(9)),
        }
    }
    pub(super) fn packet<R>(&mut self, f: impl FnOnce(&CoreSetupObservation<'_>) -> R) -> R {
        self.buf.clear();
        let result = self
            .reader
            .next_packet_into(&mut self.buf, Instant::now() + Duration::from_secs(10));
        match self
            .ingress
            .observe(&self.reader, &self.buf, &result)
            .unwrap()
        {
            Observation::Packet(raw) => f(&raw),
            _ => panic!("expected actual packet"),
        }
    }
}
pub(super) fn in_context<R>(
    edition: ExactSetupLayout,
    f: impl FnOnce(&SetupLayoutContext<'_>) -> R,
) -> R {
    let p = [LayoutPremise::caller(
        LayoutRequest::Supported(edition),
        Some(9),
        "test premise",
    )];
    let c = SetupLayoutContext::explicit(&p);
    f(&c)
}
fn bank<'c, const N: usize>(
    specs: [Spec; N],
    c: &'c SetupLayoutContext<'c>,
    b: &mut ManagedBudget,
) -> Bank<'c> {
    Bank::admit(
        &specs,
        c,
        SessionStart {
            label: Some("caller asserted session start"),
        },
        b,
    )
    .unwrap()
}
fn spec(ch: u16, kind: Kind) -> Spec {
    Spec { channel: ch, kind }
}
// Enumerate actual fixed controls, including scratch/return slots and padding.
// This inventory does not call the production admission/managed_bytes helpers.
fn layout_extent(fields: &[(usize, usize)], alignment: usize) -> usize {
    for (i, (start, len)) in fields.iter().enumerate() {
        for (other, other_len) in &fields[..i] {
            assert!(
                *len == 0
                    || *other_len == 0
                    || start + len <= *other
                    || other + other_len <= *start
            );
        }
    }
    let end = fields.iter().map(|(s, n)| s + n).max().unwrap_or(0);
    end.div_ceil(alignment) * alignment
}
fn control_inventory(bank: &Bank<'_>) -> usize {
    use std::mem::{align_of, offset_of};
    let state = layout_extent(
        &[
            (offset_of!(State, kind), size_of::<Kind>()),
            (offset_of!(State, mask), size_of::<u32>()),
            (offset_of!(State, len), size_of::<usize>()),
            (
                offset_of!(State, witnesses),
                32 * size_of::<Option<Witness>>(),
            ),
            (offset_of!(State, first), size_of::<Option<First>>()),
            (
                offset_of!(State, first_time),
                size_of::<Option<SetupPacketOrigin>>(),
            ),
            (offset_of!(State, seal), size_of::<Option<Boundary>>()),
            (offset_of!(State, terminal), size_of::<Option<Terminal>>()),
            (offset_of!(State, recent), size_of::<Option<Recent>>()),
            (
                offset_of!(State, late_source),
                size_of::<Option<WitnessSource>>(),
            ),
        ],
        align_of::<State>(),
    );
    assert_eq!(state, size_of::<State>());
    let candidate = layout_extent(
        &[
            (offset_of!(Candidate, mapped), size_of::<HostCandidate>()),
            (offset_of!(Candidate, phase), state),
        ],
        align_of::<Candidate>(),
    );
    assert_eq!(candidate, size_of::<Candidate>());
    let inline = layout_extent(
        &[
            (offset_of!(Bank<'_>, owners), size_of::<Vec<Candidate>>()),
            (
                offset_of!(Bank<'_>, scratch),
                size_of::<Vec<Option<Plan>>>(),
            ),
            (
                offset_of!(Bank<'_>, events),
                size_of::<Vec<Option<SetupStreamEvent>>>(),
            ),
            (
                offset_of!(Bank<'_>, context),
                size_of::<&SetupLayoutContext<'_>>(),
            ),
            (offset_of!(Bank<'_>, start), size_of::<SessionStart<'_>>()),
            (offset_of!(Bank<'_>, next_ordinal), size_of::<u64>()),
            (offset_of!(Bank<'_>, last_end), size_of::<u64>()),
            (
                offset_of!(Bank<'_>, terminal),
                size_of::<Option<Terminal>>(),
            ),
            (offset_of!(Bank<'_>, order), size_of::<Vec<Option<usize>>>()),
            (offset_of!(Bank<'_>, text_owners), size_of::<usize>()),
            (
                offset_of!(Bank<'_>, recipient),
                size_of::<recipient::Context>(),
            ),
            (
                offset_of!(Bank<'_>, recipient_scratch),
                size_of::<Option<recipient::Change>>(),
            ),
        ],
        align_of::<Bank<'_>>(),
    );
    assert_eq!(inline, size_of::<Bank<'_>>());
    inline
        + bank.owners.capacity() * candidate
        + bank.scratch.capacity() * size_of::<Option<Plan>>()
        + bank.events.capacity() * size_of::<Option<SetupStreamEvent>>()
        + bank.order.capacity() * size_of::<Option<usize>>()
}
fn inventory(bank: &Bank<'_>) -> usize {
    control_inventory(bank)
        + bank
            .owners
            .iter()
            .map(|c| {
                c.mapped.sequence.pair_capacity() * size_of::<ProvenancedSetupFragment>()
                    + c.mapped.receipts.capacity() * size_of::<Entry<HostPayload>>()
                    + c.mapped
                        .sequence
                        .pairs()
                        .iter()
                        .map(|p| {
                            p.fragment().storage_inventory().text_capacity()
                                + p.provenance().fragment_capacity()
                                    * size_of::<crate::SetupProvenanceFragment>()
                                + p.provenance().piece_capacity()
                                    * size_of::<crate::SetupProvenancePiece>()
                        })
                        .sum::<usize>()
            })
            .sum::<usize>()
}

fn snapshot(bank: &Bank<'_>, b: &ManagedBudget) -> String {
    let mut s = format!("{:?}:{:?}", bank.recipient, bank.recipient_scratch);
    s.push_str(&format!(
        "{}:{}:{}:{}:{:?}:{:?}:{:?}",
        b.charged(),
        b.limit(),
        bank.next_ordinal,
        bank.last_end,
        bank.terminal,
        bank.events,
        bank.order
    ));
    for c in &bank.owners {
        use std::fmt::Write;
        write!(
            s,
            "{:?}|{:?}|{:?}:{:?}:{:?}:{:?}|{:?}",
            c.phase,
            (
                c.mapped.state.channel(),
                c.mapped.state.first(),
                c.mapped.state.last(),
                c.mapped.state.first_stop(),
                c.mapped.state.first_unavailable(),
                c.mapped.state.unavailable_join()
            ),
            c.mapped.sequence.pairs.as_ptr(),
            c.mapped.sequence.pairs.len(),
            c.mapped.sequence.pairs.capacity(),
            c.mapped.receipts.as_ptr(),
            c.mapped.receipts
        )
        .unwrap();
        for p in c.mapped.sequence.pairs() {
            write!(s, "{:?}:{:?}", p.fragment(), p.provenance()).unwrap();
        }
    }
    assert!(bank.scratch.iter().all(Option::is_none));
    s
}
fn append(
    s: &mut Stream,
    bank: &mut Bank<'_>,
    index: usize,
    b: &mut ManagedBudget,
) -> SetupStreamEvent {
    s.packet(|raw| bank.append(index, raw, b, &mut Work::default()).unwrap())
}
fn observe(s: &mut Stream, bank: &mut Bank<'_>, b: &mut ManagedBudget) -> Work {
    s.packet(|raw| {
        let mut w = Work::default();
        bank.observe(raw, b, &mut w).unwrap();
        w
    })
}

/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn first_proof_is_actual_ready_receipt_and_later_bits_never_repair_it() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for first in [0, 1] {
            let mut bytes = setup(7, 255, first, b"A:");
            bytes.extend(setup(7, 0, 1 - first, b"b;"));
            bytes.extend(time(8, 0));
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 24);
            let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
            assert_eq!(
                append(&mut s, &mut c, 0, &mut b).kind(),
                SetupStreamEventKind::Started
            );
            if first == 0 {
                assert_ne!(
                    c.state(0).unwrap().blocking_roles() & Role::FirstSrccZero.bit(),
                    0
                );
            }
            let original = c.state(0).unwrap().first.unwrap();
            assert_eq!(original.link.owner, 0);
            assert_eq!(original.link.ordinal, 0);
            assert_eq!(
                original
                    .link
                    .receipt
                    .event
                    .observation()
                    .origin
                    .packet_offset,
                Some(0)
            );
            assert_eq!(
                append(&mut s, &mut c, 0, &mut b).kind(),
                SetupStreamEventKind::Joined
            );
            assert_eq!(c.state(0).unwrap().first, Some(original));
            assert!(c.state(0).unwrap().has(Role::FirstSrccDisagreement));
            assert_eq!(
                c.state(0).unwrap().first_srcc(),
                Some(RawField::Present(first != 0))
            );
            observe(&mut s, &mut c, &mut b);
            assert_eq!(c.state(0).unwrap().boundary().is_some(), first == 1);
            assert_eq!(b.charged(), inventory(&c));
            assert_eq!(c.managed_bytes(), Some(b.charged()));
            assert_eq!(
                c.sequence(0)
                    .unwrap()
                    .text_source()
                    .located_bytes()
                    .map(|(_, b)| *b)
                    .collect::<Vec<_>>(),
                b"A:b;"
            );
        }
    });
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn initial_start_prefix_and_first_marker_are_independent_guards() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for case in 0..4 {
            let mut bytes = setup(7, 0, 0, b"A:b;");
            if case == 1 {
                bytes.extend(frame(8, 0, 2, &[0; 4], false, false));
            }
            let bad = case == 2;
            bytes.extend(frame(
                8,
                1,
                0x11,
                &[0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0],
                bad,
                false,
            ));
            bytes.extend(time(8, 2));
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 24);
            let mut c = Bank::admit(
                &[spec(7, Kind::Initial)],
                ctx,
                SessionStart {
                    label: if case == 3 {
                        None
                    } else {
                        Some("asserted start")
                    },
                },
                &mut b,
            )
            .unwrap();
            append(&mut s, &mut c, 0, &mut b);
            if case == 1 {
                observe(&mut s, &mut c, &mut b);
                assert!(c.state(0).unwrap().has(Role::InitialOrderingViolation));
            }
            observe(&mut s, &mut c, &mut b);
            let first = c.state(0).unwrap().first_time.unwrap();
            observe(&mut s, &mut c, &mut b);
            assert_eq!(c.state(0).unwrap().first_time, Some(first));
            assert_eq!(c.state(0).unwrap().boundary().is_some(), case == 0);
            if bad {
                assert!(
                    c.state(0)
                        .unwrap()
                        .has(Role::InitialFirstCandidateUntrusted)
                );
                assert!(c.state(0).unwrap().has(Role::MarkerDataFailed));
            }
            if case == 3 {
                assert!(c.state(0).unwrap().has(Role::InitialStartUnavailable));
            }
            if case != 0 {
                assert_ne!(c.state(0).unwrap().blocking_roles(), 0);
            }
        }
    });
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn actual_data_and_secondary_readings_keep_the_signed_srcc_distinctions() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for case in 0..4 {
            let mut bytes = frame(7, 0, 1, b"\x0e\x01\0\0A:b;", case == 0, case == 2);
            if case == 3 {
                bytes[14] = 0;
                let len = bytes.len();
                bytes[len - 1] = 0;
                header(&mut bytes);
            }
            bytes.extend(time(8, 0));
            let mut s = Stream::new(bytes, case != 1);
            let mut b = ManagedBudget::new(1 << 24);
            let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
            append(&mut s, &mut c, 0, &mut b);
            let first = c.state(0).unwrap().first.unwrap();
            assert_eq!(first.supports_srcc, case >= 2);
            if case == 0 {
                assert!(c.state(0).unwrap().has(Role::FirstSrccDataFailed));
                assert_ne!(
                    c.state(0).unwrap().blocking_roles() & Role::FirstSrccDataFailed.bit(),
                    0
                );
            }
            if case == 1 {
                assert!(c.state(0).unwrap().has(Role::FirstSrccDataNotChecked));
            }
            assert_eq!(
                first.readings.checksum,
                match case {
                    0 => SetupChecksum::Failed,
                    1 => SetupChecksum::NotChecked,
                    2 => SetupChecksum::Verified,
                    _ => SetupChecksum::NotApplicable,
                }
            );
            // In case 1 verification is disabled for the marker too: no upgrade.
            observe(&mut s, &mut c, &mut b);
            assert_eq!(c.state(0).unwrap().boundary().is_some(), case >= 2);
        }
    });
}
#[test]
fn all_target_zero_headroom_publication_is_atomic_at_the_last_target() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = setup(7, 0, 1, b"A:b;");
        bytes.extend(setup(8, 0, 1, b"B:c;"));
        bytes.extend(time(9, 0));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update), spec(8, Kind::Update)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        append(&mut s, &mut c, 1, &mut b);
        b.try_set_limit(b.charged()).unwrap();
        s.packet(|raw| {
            let before = snapshot(&c, &b);
            let error = c.observe_routed(raw, None, &mut b, &mut Work::default(), |index, _| {
                if index == 1 {
                    Err(PhaseError::Inconsistent)
                } else {
                    Ok(())
                }
            });
            assert!(matches!(error, Err(PhaseError::Inconsistent)));
            assert_eq!(before, snapshot(&c, &b));
            let mut w = Work::default();
            c.observe(raw, &mut b, &mut w).unwrap();
            assert_eq!(w.captures, 1);
            assert_eq!(w.targets, 2);
            assert_eq!(w.roles, 24);
            assert_eq!(w.publications, 2);
            let expected =
                raw.source().info().offset + u64::from(raw.source().info().header.packet_length());
            for i in 0..2 {
                let state = c.state(i).unwrap();
                let boundary = state.boundary().unwrap();
                assert_eq!(boundary.packet_end, expected);
                assert_eq!(
                    boundary.origin.packet_offset,
                    Some(raw.source().info().offset)
                );
                assert_eq!(boundary.label(), "time-boundary seal (owner policy)");
                assert!(state.has(Role::UpdateSealBoundary));
                let witness = state
                    .witnesses()
                    .position(|w| w.mask & Role::UpdateSealBoundary.bit() != 0)
                    .unwrap();
                let retained = c.witness_packet_info(i, witness).unwrap();
                let original = raw.source().info();
                assert_eq!(retained.offset, original.offset);
                assert_eq!(retained.header, original.header);
                assert_eq!(retained.ranges, original.ranges);
                assert_eq!(retained.secondary_integrity, original.secondary_integrity);
                assert_eq!(retained.recovered_bytes, original.recovered_bytes);
                assert_eq!(retained.admission, original.admission);
            }
        });
        assert_eq!(c.managed_bytes(), Some(b.charged()));
        assert_eq!(inventory(&c), b.charged());
        s.buf.clear();
        assert_eq!(s.buf.credits().pinned_capacity_bytes, 0);
        assert_eq!(s.pool.stats().unwrap().general_bytes, 0);
        assert_eq!(s.pool.stats().unwrap().coalesced_bytes, 0);
        let expected = c.state(0).unwrap().boundary();
        drop(s);
        assert_eq!(c.state(0).unwrap().boundary(), expected);
        assert!(c.state(0).unwrap().witnesses().any(
            |w| matches!(&w.source,WitnessSource::Packet(p) if p.info().header.data_type()==0x11)
        ));
    });
}
#[test]
fn text_refusal_cannot_publish_first_proof_and_explicit_retry_is_exact() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut s = Stream::new(setup(7, 0, 1, b"A:b;"), true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        let before = snapshot(&c, &b);
        let limit = b.limit();
        b.try_set_limit(b.charged()).unwrap();
        s.packet(|raw| {
            let tight = snapshot(&c, &b);
            assert!(matches!(
                c.append(0, raw, &mut b, &mut Work::default()),
                Err(PhaseError::Admission(AdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    ..
                }))
            ));
            assert_eq!(tight, snapshot(&c, &b));
            assert!(c.state(0).unwrap().first.is_none());
            b.try_set_limit(limit).unwrap();
            assert_eq!(before, snapshot(&c, &b));
            c.append(0, raw, &mut b, &mut Work::default()).unwrap();
        });
        assert!(c.state(0).unwrap().first.unwrap().supports_srcc);
        assert_eq!(b.charged(), inventory(&c));
        let charged = b.charged();
        drop(c);
        assert_eq!(b.charged(), charged);
        b.try_release(charged).unwrap();
        assert_eq!(b.charged(), 0);
    });
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn missing_and_legacy_binding_keep_unavailable_distinct_from_false() {
    for edition in [
        None,
        Some(ExactSetupLayout::V05),
        Some(ExactSetupLayout::V07),
    ] {
        let p = edition.map(|e| LayoutPremise::caller(LayoutRequest::Supported(e), None, "test"));
        let premises = p.as_slice();
        let ctx = SetupLayoutContext::explicit(premises);
        let mut bytes = setup(7, 0, 1, b"A:b;");
        bytes.extend(time(8, 0));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], &ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        observe(&mut s, &mut c, &mut b);
        let state = c.state(0).unwrap();
        match edition {
            None => {
                assert!(state.has(Role::LayoutBindingUnavailable));
                assert_eq!(state.first_srcc(), None);
            }
            Some(ExactSetupLayout::V05) => {
                assert!(state.has(Role::FirstSrccUndefined));
                assert!(state.has(Role::MarkerUnsupportedProfile));
                assert_eq!(state.first_srcc(), Some(RawField::NotDefinedByLayout));
            }
            _ => {
                assert_eq!(state.first_srcc(), Some(RawField::Present(true)));
                assert!(state.has(Role::MarkerUnsupportedRevision));
            }
        }
        assert!(state.boundary().is_none());
        assert_eq!(b.charged(), inventory(&c));
    }
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn every_guard_role_is_independent_and_capture_is_chronological() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = setup(7, 0, 1, b"A:b;");
        // Recognized but unsupported revision, then separate shape/check failures.
        let mut revision = time(8, 0);
        revision[12] = 3;
        header(&mut revision);
        bytes.extend(revision);
        bytes.extend(frame(8, 1, 0x11, &[0; 3], false, false));
        bytes.extend(frame(8, 2, 0x11, &[0; 9], false, false));
        bytes.extend(frame(
            8,
            3,
            0x12,
            &[0xf1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            false,
            false,
        ));
        bytes.extend(frame(
            8,
            4,
            0x11,
            &[0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0],
            false,
            true,
        ));
        bytes.extend(frame(
            8,
            5,
            0x11,
            &[0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0],
            true,
            false,
        ));
        bytes.extend(time(0, 0));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        for _ in 0..7 {
            observe(&mut s, &mut c, &mut b);
        }
        let state = c.state(0).unwrap();
        for role in [
            Role::FirstTimeCandidate,
            Role::MarkerUnsupportedRevision,
            Role::MarkerShortCsdw,
            Role::MarkerUnsupportedShape,
            Role::MarkerUnsupportedSelector,
            Role::MarkerSecondaryFailed,
            Role::MarkerDataFailed,
            Role::MarkerChannelUseFinding,
            Role::UpdateSealBoundary,
        ] {
            assert!(state.has(role), "{role:?}");
        }
        let mut seen = 0;
        let mut last = None;
        for w in state.witnesses() {
            assert_ne!(w.mask, 0);
            assert_eq!(seen & w.mask, 0);
            seen |= w.mask;
            let ordinal = w.origin.unwrap().packet_ordinal.unwrap();
            assert!(last.is_none_or(|a| a < ordinal));
            last = Some(ordinal);
        }
        assert_eq!(seen, state.mask);
        assert!(state.witness_count() <= 32);
        assert_ne!(state.blocking_roles(), 0);
    });
}
#[test]
fn no_text_work_stays_bounded_and_buffers_do_not_grow_over_sustained_floods() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let n = 16_384usize;
        let mut bytes = Vec::new();
        for i in 0..n {
            bytes.extend(frame(
                if i % 2 == 0 { 7 } else { 9 },
                i as u8,
                if i % 3 == 0 { 1 } else { 2 },
                b"\x0e\0\0\0",
                false,
                false,
            ));
        }
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial), spec(8, Kind::Update)], ctx, &mut b);
        b.try_set_limit(b.charged()).unwrap();
        let charged = b.charged();
        for _ in 0..n {
            let w = observe(&mut s, &mut c, &mut b);
            assert!(w.total() <= 2 * 32 + 64, "{w:?}");
            assert_eq!(b.charged(), charged);
            for owner in &c.owners {
                assert_eq!(owner.mapped.receipts.capacity(), 0);
                assert_eq!(owner.mapped.sequence.pairs.capacity(), 0);
            }
        }
        assert_eq!(b.charged(), inventory(&c));
        assert_eq!(
            s.buf.credits().pinned_capacity_bytes,
            if s.buf.info().is_some() {
                BLOCK_BYTES
            } else {
                0
            }
        );
    });
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn after_seal_nonsetup_and_setup_typed_events_stay_prepaid_and_cannot_rejoin() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = setup(7, 255, 1, b"A:b;");
        bytes.extend(time(8, 0));
        for i in 0..8192 {
            bytes.extend(frame(
                if i % 2 == 0 { 7 } else { 9 },
                i as u8,
                if i % 3 == 0 { 1 } else { 2 },
                b"\x0e\x01\0\0",
                false,
                false,
            ));
        }
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        observe(&mut s, &mut c, &mut b);
        let phase_mask = c.state(0).unwrap().mask;
        let ptr = c.owners[0].mapped.receipts.as_ptr();
        let cap = c.owners[0].mapped.receipts.capacity();
        b.try_set_limit(b.charged()).unwrap();
        let charged = b.charged();
        for _ in 0..8192 {
            let w = observe(&mut s, &mut c, &mut b);
            assert!(w.total() <= 96, "{w:?}");
            assert_eq!(c.state(0).unwrap().mask, phase_mask);
            assert_eq!(c.owners[0].mapped.receipts.as_ptr(), ptr);
            assert_eq!(c.owners[0].mapped.receipts.capacity(), cap);
            assert_eq!(b.charged(), charged);
        }
        assert_eq!(c.sequence(0).unwrap().text_len(), 4);
        assert!(!c.state(0).unwrap().has(Role::FirstContinuousFollower));
    });
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn actual_tail_error_refusal_and_fused_events_never_invent_clean_eof() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for partial in [true, false] {
            let mut bytes = setup(7, 0, 1, b"A:b;");
            if partial {
                bytes.extend([0x25, 0xeb, 1]);
            }
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 24);
            let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
            append(&mut s, &mut c, 0, &mut b);
            s.buf.clear();
            let result = s
                .reader
                .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
            let actual = s.ingress.observe(&s.reader, &s.buf, &result).unwrap();
            b.try_set_limit(b.charged()).unwrap();
            c.terminal(&actual, &mut b, &mut Work::default()).unwrap();
            assert_eq!(
                c.state(0).unwrap().has(Role::SourceInventoryUnavailable),
                partial
            );
            assert_eq!(c.state(0).unwrap().boundary(), None);
            let before = snapshot(&c, &b);
            let result = s
                .reader
                .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
            let fused = s.ingress.observe(&s.reader, &s.buf, &result).unwrap();
            c.terminal(&fused, &mut b, &mut Work::default()).unwrap();
            assert_eq!(before, snapshot(&c, &b));
        }
    });
}
#[test]
fn same_channel_distinct_candidates_keep_one_copy_and_capture_the_old_stop() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = setup(7, 0, 0, b"A:b;");
        bytes.extend(setup(7, 2, 1, b"B:c;"));
        bytes.extend(time(8, 0));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial), spec(7, Kind::Update)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        append(&mut s, &mut c, 1, &mut b);
        assert_eq!(c.owners[0].mapped.receipts.len(), 1);
        assert_eq!(c.owners[1].mapped.receipts.len(), 1);
        assert!(c.owners[0].mapped.state.first_stop().is_some());
        assert_eq!(c.order, [Some(0), Some(1)]);
        observe(&mut s, &mut c, &mut b);
        assert!(c.state(0).unwrap().has(Role::InitialSealBoundary));
        assert!(c.state(1).unwrap().has(Role::UpdateSealBoundary));
        assert_eq!(b.charged(), inventory(&c));
    });
}
#[test]
fn exact_control_payment_and_32_slot_mask_bound_are_independent_of_payload_length() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let amount = size_of::<Bank<'_>>()
            + 2 * (size_of::<Candidate>()
                + size_of::<Option<Plan>>()
                + size_of::<Option<SetupStreamEvent>>()
                + size_of::<Option<usize>>());
        let mut b = ManagedBudget::new(amount - 1);
        assert!(
            Bank::admit(
                &[spec(7, Kind::Initial), spec(8, Kind::Update)],
                ctx,
                SessionStart { label: None },
                &mut b
            )
            .is_err()
        );
        assert_eq!(b.charged(), 0);
        b.try_set_limit(amount).unwrap();
        let c = bank([spec(7, Kind::Initial), spec(8, Kind::Update)], ctx, &mut b);
        assert_eq!(b.charged(), amount);
        assert_eq!(inventory(&c), amount);
        eprintln!(
            "phase layout: pointer={} PacketInfo={} Witness={} Option<Witness>={} State={} Bank2={}",
            usize::BITS,
            size_of::<irig106_core::PacketInfo>(),
            size_of::<Witness>(),
            size_of::<Option<Witness>>(),
            size_of::<State>(),
            amount
        );
        // Storage-only corruption seam: not a source/continuity proof. R2d/R5
        // must provide the producer-derived role-31 input before it can publish.
        let mut state = State::empty(Kind::Update);
        let terminal = Terminal::Clean { position: 0 };
        let mut w = Work::default();
        for bit in 0..32 {
            let mut p = Plan::new(&state);
            p.new_roles = 1u32 << bit;
            state.validate(&p).unwrap();
            state.publish(p, Some(WitnessSource::Ingress(terminal)), None, &mut w);
        }
        assert_eq!(state.mask, u32::MAX);
        assert_eq!(state.witness_count(), 32);
        assert_eq!(state.witnesses.iter().flatten().count(), 32);
    });
}

#[test]
fn resolved_receipt_and_packet_evidence_remain_original_after_release() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = setup(7, 0, 0, b"A:b;");
        bytes.extend(time(8, 0));
        bytes.extend([0x25, 0xeb, 1]);
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        // First zero is represented by its actual text receipt, not another copy.
        assert_eq!(c.witness_packet_info(0, 0).unwrap().offset, 0);
        let original = c.witness_packet_info(0, 0).unwrap() as *const _;
        let entry = match &c.owners[0].mapped.receipts[0].payload.0 {
            CorePayload::Packet(e) => e.info() as *const _,
            _ => panic!(),
        };
        assert_eq!(original, entry);
        let w = observe(&mut s, &mut c, &mut b);
        assert!(w.total() < 256, "{w:?}");
        let actual_event = c.events().next().unwrap();
        assert_eq!(actual_event.observation().fields.data_type, Some(0x11));
        assert_eq!(actual_event.observation().fields.channel, Some(8));
        let packet_witness = c
            .state(0)
            .unwrap()
            .witnesses()
            .position(|w| w.mask & Role::InitialSealBoundary.bit() != 0)
            .unwrap();
        assert_eq!(
            c.witness_packet_info(0, packet_witness)
                .unwrap()
                .header
                .data_type(),
            0x11
        );
        let witness = &c.state(0).unwrap().witnesses[packet_witness]
            .as_ref()
            .unwrap();
        assert_eq!(witness.framing(), Some(FramingTrust::WithinSoft));
        assert!(matches!(
            witness.marker(),
            Some(Ok(MarkerReadings {
                eligibility: Eligibility::Recognized(_),
                ..
            }))
        ));
        s.buf.clear();
        let result = s
            .reader
            .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
        let actual = s.ingress.observe(&s.reader, &s.buf, &result).unwrap();
        c.terminal(&actual, &mut b, &mut Work::default()).unwrap();
        assert_eq!(c.state(0).unwrap().terminal, c.terminal);
        drop(s);
        assert_eq!(
            c.witness_packet_info(0, packet_witness)
                .unwrap()
                .header
                .data_type(),
            0x11
        );
        assert_eq!(b.charged(), inventory(&c));
        let error = PhaseError::Input(InputError::ContextMismatch);
        assert!(error.to_string().contains("ContextMismatch"));
    });
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn raw_recovery_and_terminal_witnesses_keep_the_actual_ingress_cause() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = vec![0xa5; 100];
        bytes.extend(setup(7, 0, 1, b"A:b;"));
        bytes.extend([0xa5; 40]);
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        assert!(c.state(0).unwrap().has(Role::RecoveryBeforePacket));
        assert!(c.state(0).unwrap().has(Role::SourceInventoryUnavailable));
        assert_eq!(c.witness_packet_info(0, 0).unwrap().recovered_bytes, 100);
        assert_eq!(c.witness_packet_info(0, 0).unwrap().offset, 100);
        // A separate unstarted bank pins an actual terminal/error witness.
        let mut empty = Stream::new(vec![0xa5; 40], true);
        let mut other = bank([spec(7, Kind::Initial)], ctx, &mut b);
        let result = empty
            .reader
            .next_packet_into(&mut empty.buf, Instant::now() + Duration::from_secs(10));
        let actual = empty
            .ingress
            .observe(&empty.reader, &empty.buf, &result)
            .unwrap();
        other
            .terminal(&actual, &mut b, &mut Work::default())
            .unwrap();
        let witness = other.state(0).unwrap().witnesses().next().unwrap();
        assert!(matches!(witness.ingress(), Some(Terminal::Error(_))));
        assert!(other.witness_packet_info(0, 0).is_none());
    });
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn first_setup_stream_permission_never_establishes_srcc_proof() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        // Deliberately non-conforming placement, exactly guide example 10.
        let mut bytes = setup(7, 0, 1, b"A:b;");
        let old = bytes.len();
        bytes[old - 1] = 0;
        bytes.resize(524_292, 0);
        bytes[4..8].copy_from_slice(&524_292u32.to_le_bytes());
        let last = bytes.len() - 1;
        bytes[last] = bytes[24..last].iter().fold(0u8, |s, &b| s.wrapping_add(b));
        header(&mut bytes);
        bytes.extend(time(8, 0));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        let first = c.state(0).unwrap().first.unwrap();
        assert_eq!(first.readings.checksum, SetupChecksum::Verified);
        assert_eq!(
            c.state(0).unwrap().first_srcc(),
            Some(RawField::Present(true))
        );
        assert!(!first.supports_srcc);
        assert!(c.state(0).unwrap().has(Role::FirstSrccFramingWithheld));
        assert_ne!(
            c.state(0).unwrap().blocking_roles() & Role::FirstSrccFramingWithheld.bit(),
            0
        );
        observe(&mut s, &mut c, &mut b);
        assert!(c.state(0).unwrap().boundary().is_none());
    });
}
#[test]
fn assembled_retention_can_exceed_pool_and_survives_reader_drop() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let text = vec![b'X'; BLOCK_BYTES];
        let mut bytes = Vec::new();
        for i in 0..6 {
            bytes.extend(setup(7, i, 0, &text));
        }
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 27);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        for i in 0..6 {
            assert_eq!(
                s.packet(|raw| {
                    let m = raw.source().packet_facts().data_length() as usize - 4;
                    let d = raw.source().data_spans().count();
                    let mut work = Work::default();
                    let event = c.append(0, raw, &mut b, &mut work).unwrap();
                    assert!(
                        work.total() <= 32 + 128 * (m + d + ctx.premises().len() + 1),
                        "{work:?}"
                    );
                    event
                })
                .kind(),
                if i == 0 {
                    SetupStreamEventKind::Started
                } else {
                    SetupStreamEventKind::Joined
                }
            );
            s.buf.clear();
            assert_eq!(s.buf.credits().pinned_capacity_bytes, 0);
            assert_eq!(s.pool.stats().unwrap().general_bytes, 0);
            assert_eq!(b.charged(), inventory(&c));
        }
        assert!(b.charged() > s.pool.stats().unwrap().budget_bytes);
        drop(s);
        assert_eq!(c.sequence(0).unwrap().text_len(), 6 * BLOCK_BYTES);
        assert!(
            c.sequence(0)
                .unwrap()
                .text_source()
                .located_bytes()
                .all(|(_, v)| *v == b'X')
        );
    });
}

#[test]
fn actual_text_ready_last_target_refusal_rolls_back_every_control_and_payload() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut s = Stream::new(setup(7, 0, 1, b"A:b;"), true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial), spec(7, Kind::Update)], ctx, &mut b);
        s.packet(|raw| {
            let before = snapshot(&c, &b);
            assert!(
                c.append_checked(0, raw, &mut b, &mut Work::default(), |index, _| {
                    if index == 1 {
                        Err(PhaseError::Inconsistent)
                    } else {
                        Ok(())
                    }
                })
                .is_err()
            );
            assert_eq!(before, snapshot(&c, &b));
            assert!(c.state(0).unwrap().first.is_none());
            c.append(0, raw, &mut b, &mut Work::default()).unwrap();
            assert!(c.state(0).unwrap().first.is_some());
            let committed = snapshot(&c, &b);
            assert!(matches!(
                c.append(0, raw, &mut b, &mut Work::default()),
                Err(PhaseError::SourceOrder)
            ));
            assert_eq!(committed, snapshot(&c, &b));
        });
    });
}
#[test]
fn source_context_and_target_substitution_refuse_even_with_equal_bytes() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut a = Stream::new(setup(7, 0, 1, b"A:b;"), true);
        let mut b = Stream::new(setup(7, 0, 1, b"A:b;"), true);
        let premises = [LayoutPremise::caller(
            LayoutRequest::Supported(ExactSetupLayout::V24R1),
            Some(9),
            "test premise",
        )];
        let foreign = SetupLayoutContext::explicit(&premises);
        a.packet(|raw| {
            b.packet(|other| {
                assert_eq!(raw.observation(), other.observation());
                let packet = Packet::read(raw, ctx).unwrap();
                assert!(packet.validate(other.source(), ctx).is_err());
                assert!(packet.validate(raw.source(), &foreign).is_err());
                let state = State::empty(Kind::Update);
                let substitute = State::empty(Kind::Update);
                let plan = Plan::packet(&state, &packet, true, &mut Work::default()).unwrap();
                assert!(substitute.validate(&plan).is_err());
                state.validate(&plan).unwrap();
            })
        });
    });
}
#[test]
fn constant_phase_work_and_total_linear_real_slot_moves_hold_as_text_grows() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        crate::setup_sequence::SLOT_MOVES.with(|m| m.set([0; 3]));
        let n = 1024usize;
        let mut bytes = Vec::new();
        for i in 0..n {
            bytes.extend(setup(7, i as u8, 0, b"A:b;"));
            bytes.extend(frame(9, i as u8, 2, &[0; 4], false, false));
        }
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        let mut baseline = None;
        for i in 0..n {
            s.packet(|raw| {
                let mut w = Work::default();
                c.append(0, raw, &mut b, &mut w).unwrap();
                assert!(w.total() < 256, "{w:?}");
                if i > 0 {
                    assert_eq!(*baseline.get_or_insert(w.total()), w.total());
                }
            });
            let w = observe(&mut s, &mut c, &mut b);
            // Nine original phase/recipient visits plus TWO literal 12-row
            // profile lookups, now counted inside read and receiver validation.
            assert_eq!(w.total(), 9 + 2 * 12);
            let counts = crate::setup_sequence::SLOT_MOVES.with(|m| m.get());
            assert!(counts[SlotStore::MappedPair as usize] < 2 * (i + 1));
            assert!(counts[SlotStore::MappedReceipt as usize] < 2 * (i + 1));
            assert_eq!(c.sequence(0).unwrap().text_len(), 4 * (i + 1));
        }
        assert_eq!(b.charged(), inventory(&c));
    });
}

/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn repeated_one_empty_first_and_interleaving_never_restart_the_first_proof() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = setup(7, 254, 1, b"");
        bytes.extend(frame(8, 0, 2, &[0; 4], false, false));
        bytes.extend(setup(7, 255, 1, b"A:"));
        bytes.extend(setup(7, 0, 1, b"b;"));
        bytes.extend(time(9, 0));
        bytes.extend(setup(7, 1, 1, b"C:d;"));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        let first = c.state(0).unwrap().first;
        assert_eq!(first.unwrap().link.receipt.after, 0);
        observe(&mut s, &mut c, &mut b);
        for _ in 0..2 {
            assert_eq!(
                append(&mut s, &mut c, 0, &mut b).kind(),
                SetupStreamEventKind::Joined
            );
            assert_eq!(c.state(0).unwrap().first, first);
        }
        assert!(!c.state(0).unwrap().has(Role::FirstSrccDisagreement));
        observe(&mut s, &mut c, &mut b);
        assert!(c.state(0).unwrap().boundary().is_some());
        let len = c.sequence(0).unwrap().text_len();
        s.packet(|raw| {
            let before = snapshot(&c, &b);
            assert!(matches!(
                c.append(0, raw, &mut b, &mut Work::default()),
                Err(PhaseError::Sealed)
            ));
            assert_eq!(before, snapshot(&c, &b));
            c.observe(raw, &mut b, &mut Work::default()).unwrap();
        });
        assert_eq!(c.sequence(0).unwrap().text_len(), len);
        assert_eq!(c.sequence(0).unwrap().pairs().len(), 3);
        assert!(!c.state(0).unwrap().has(Role::FirstContinuousFollower));
    });
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn conflicting_premises_retain_their_own_role_and_literal_bytes() {
    let premises = [
        LayoutPremise::caller(
            LayoutRequest::Supported(ExactSetupLayout::V24R1),
            None,
            "premise one",
        ),
        LayoutPremise::caller(
            LayoutRequest::Supported(ExactSetupLayout::V07),
            None,
            "premise two",
        ),
    ];
    let ctx = SetupLayoutContext::explicit(&premises);
    let mut s = Stream::new(setup(7, 0, 1, b"A:b;"), true);
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = bank([spec(7, Kind::Initial)], &ctx, &mut b);
    append(&mut s, &mut c, 0, &mut b);
    assert!(c.state(0).unwrap().has(Role::BindingConflict));
    assert!(c.state(0).unwrap().has(Role::LayoutBindingUnavailable));
    assert_eq!(c.state(0).unwrap().first_srcc(), None);
    assert_eq!(
        c.sequence(0)
            .unwrap()
            .text_source()
            .located_bytes()
            .map(|(_, v)| *v)
            .collect::<Vec<_>>(),
        b"A:b;"
    );
    assert!(c.state(0).unwrap().boundary().is_none());
}
#[test]
fn a_real_positioned_refusal_changes_neither_phase_nor_the_source_cursor() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let bytes = setup(7, 0, 1, &[b'X'; 128]);
        let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
        let mut buf = PacketBuf::new(pool.clone()).unwrap();
        let mut reader = WholePacketReader::stream(
            Cursor::new(bytes),
            WholePolicy::new().with_hard_limit(64),
            pool,
        )
        .unwrap();
        let mut ingress = TraversalIngress::new(Some(3), Some(9));
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial)], ctx, &mut b);
        let result = reader.next_packet_into(&mut buf, Instant::now() + Duration::from_secs(10));
        let actual = ingress.observe(&reader, &buf, &result).unwrap();
        assert!(matches!(actual, Observation::Refused { .. }));
        let before = snapshot(&c, &b);
        c.terminal(&actual, &mut b, &mut Work::default()).unwrap();
        assert_eq!(before, snapshot(&c, &b));
        assert!(c.terminal.is_none());
        assert!(!c.state(0).unwrap().has(Role::SourceInventoryUnavailable));
    });
}

/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn a_time_candidate_before_the_first_receipt_cannot_be_replaced_by_a_later_one() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = time(8, 0);
        bytes.extend(setup(7, 0, 0, b"A:b;"));
        bytes.extend(time(8, 1));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial)], ctx, &mut b);
        observe(&mut s, &mut c, &mut b);
        let original = c.state(0).unwrap().first_time;
        assert!(c.state(0).unwrap().boundary().is_none());
        append(&mut s, &mut c, 0, &mut b);
        observe(&mut s, &mut c, &mut b);
        assert_eq!(c.state(0).unwrap().first_time, original);
        assert!(c.state(0).unwrap().boundary().is_none());
    });
}

/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn failed_setup_data_is_not_an_initial_prefix_veto_and_clock_none_stays_separate() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = frame(7, 0, 1, b"\x0e\0\0\0A:b;", true, false);
        bytes.extend(frame(
            0,
            0,
            0x11,
            &[0x1f, 0, 0, 0, 0, 0, 0, 0, 1, 0],
            false,
            false,
        ));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        assert!(c.state(0).unwrap().has(Role::FirstSrccDataFailed));
        observe(&mut s, &mut c, &mut b);
        let state = c.state(0).unwrap();
        assert!(state.boundary().is_some());
        assert!(state.has(Role::MarkerChannelUseFinding));
        assert_eq!(state.blocking_roles(), 0);
        assert_eq!(c.sequence(0).unwrap().text_len(), 4);
    });
}

/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn real_seek_checked_exact_eof_and_next_header_both_support_phase_seals_with_labels() {
    use irig106_core::{Authorization, SourceStamp, StableSource, UnconfirmedReason};
    use std::io::{Read, Seek, SeekFrom};
    struct Stable(Cursor<Vec<u8>>);
    impl Read for Stable {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            self.0.read(b)
        }
    }
    impl Seek for Stable {
        fn seek(&mut self, p: SeekFrom) -> std::io::Result<u64> {
            self.0.seek(p)
        }
    }
    impl StableSource for Stable {
        fn source_stamp(&mut self) -> std::io::Result<SourceStamp> {
            Ok(SourceStamp::new(self.0.get_ref().len() as u64, 1, 0))
        }
    }
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for next_header in [false, true] {
            // Same intentionally oversize time stress shape as guide examples 2/3.
            let mut marker = time(8, 0);
            let old = marker.len();
            marker[old - 1] = 0;
            marker.resize(524_292, 0);
            marker[4..8].copy_from_slice(&524_292u32.to_le_bytes());
            let last = marker.len() - 1;
            marker[last] = marker[24..last].iter().fold(0u8, |s, &b| s.wrapping_add(b));
            header(&mut marker);
            let mut bytes = setup(7, 0, 1, b"A:b;");
            let marker_offset = bytes.len() as u64;
            bytes.extend(marker);
            if next_header {
                bytes.extend(time(9, 0));
            }
            let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
            let mut buf = PacketBuf::new(pool.clone()).unwrap();
            let mut reader = WholePacketReader::seek_checked(
                Stable(Cursor::new(bytes)),
                WholePolicy::new(),
                pool,
            )
            .unwrap();
            let mut ingress = TraversalIngress::new(Some(3), Some(9));
            let mut budget = ManagedBudget::new(1 << 24);
            let mut c = bank([spec(7, Kind::Update)], ctx, &mut budget);
            for ordinal in 0..2 {
                buf.clear();
                let result =
                    reader.next_packet_into(&mut buf, Instant::now() + Duration::from_secs(10));
                let Observation::Packet(raw) = ingress.observe(&reader, &buf, &result).unwrap()
                else {
                    panic!("real complete packet")
                };
                if ordinal == 0 {
                    c.append(0, &raw, &mut budget, &mut Work::default())
                        .unwrap();
                } else {
                    let expected = raw.source().info().admission.authorization;
                    if next_header {
                        assert!(
                            matches!(expected,Authorization::NextHeader{offset,..} if offset==marker_offset+524_292)
                        );
                    } else {
                        assert_eq!(
                            expected,
                            Authorization::Unconfirmed(UnconfirmedReason::ExactEof)
                        );
                    }
                    c.observe(&raw, &mut budget, &mut Work::default()).unwrap();
                    let sum = &c.receipt_summary(0, 0).unwrap().data;
                    assert_eq!(
                        sum.loss(super::super::summary::LossClass::UnconfirmedSize)
                            .count(),
                        Some(u64::from(!next_header))
                    );
                    assert_eq!(
                        sum.ordinary(super::super::summary::OrdinaryClass::OtherChannel)
                            .count(),
                        Some(1)
                    );

                    let boundary = c.state(0).unwrap().boundary().unwrap();
                    assert_eq!(boundary.packet_end, marker_offset + 524_292);
                    let index = c
                        .state(0)
                        .unwrap()
                        .witnesses()
                        .position(|w| w.mask & Role::UpdateSealBoundary.bit() != 0)
                        .unwrap();
                    assert_eq!(
                        c.witness_packet_info(0, index)
                            .unwrap()
                            .admission
                            .authorization,
                        expected
                    );
                }
            }
        }
    });
}

#[test]
fn a_foreign_equal_source_cannot_supply_the_first_proof_for_an_actual_ready() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut a = Stream::new(setup(7, 0, 1, b"A:b;"), true);
        let mut b = Stream::new(setup(7, 0, 1, b"A:b;"), true);
        let mut budget = ManagedBudget::new(1 << 24);
        let mut bank = bank([spec(7, Kind::Update)], ctx, &mut budget);
        a.packet(|raw| {
            b.packet(|foreign| {
                let before = snapshot(&bank, &budget);
                let binding = BoundSetupFields::bind(raw, raw.source(), Some(ctx)).unwrap();
                let obs = BoundJoinOperands::project(&binding, raw.source(), ctx)
                    .unwrap()
                    .observation();
                let packet = Packet::read(foreign, ctx).unwrap();
                let candidate = &mut bank.owners[0];
                let phase = &candidate.phase;
                let scope = SetupJoinScope {
                    same_reviewed_binding: Some(true),
                    same_candidate_phase: Some(true),
                };
                let result = candidate.mapped.append_core_staged(
                    raw.source(),
                    obs,
                    scope,
                    &mut budget,
                    inputs::TemporaryInputs::build,
                    inputs::default_buffers,
                    |mapped, ready, _| {
                        let mut plan =
                            Plan::packet(phase, &packet, true, &mut Work::default()).unwrap();
                        assert!(
                            plan.text(0, mapped, ready, &packet, &mut Work::default())
                                .is_err()
                        );
                        Err(AdmissionError::InconsistentBuild)
                    },
                );
                assert!(result.is_err());
                assert_eq!(before, snapshot(&bank, &budget));
            })
        });
    });
}
#[test]
fn a_later_actual_joined_ready_cannot_be_adopted_as_a_first_fragment() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = setup(7, 0, 0, b"A:");
        bytes.extend(setup(7, 1, 1, b"b;"));
        let mut s = Stream::new(bytes, true);
        let mut budget = ManagedBudget::new(1 << 24);
        let mut bank = bank(
            [spec(7, Kind::Update), spec(8, Kind::Update)],
            ctx,
            &mut budget,
        );
        append(&mut s, &mut bank, 0, &mut budget);
        s.packet(|raw| {
            let before = snapshot(&bank, &budget);
            let binding = BoundSetupFields::bind(raw, raw.source(), Some(ctx)).unwrap();
            let obs = BoundJoinOperands::project(&binding, raw.source(), ctx)
                .unwrap()
                .observation();
            let packet = Packet::read(raw, ctx).unwrap();
            let (original, other) = bank.owners.split_at_mut(1);
            let candidate = &mut original[0];
            let phase = &other[0].phase;
            let scope = SetupJoinScope {
                same_reviewed_binding: Some(true),
                same_candidate_phase: Some(true),
            };
            let result = candidate.mapped.append_core_staged(
                raw.source(),
                obs,
                scope,
                &mut budget,
                inputs::TemporaryInputs::build,
                inputs::default_buffers,
                |mapped, ready, _| {
                    assert_eq!(ready.receipt.event.kind(), SetupStreamEventKind::Joined);
                    let mut plan =
                        Plan::packet(phase, &packet, true, &mut Work::default()).unwrap();
                    assert!(
                        plan.text(1, mapped, ready, &packet, &mut Work::default())
                            .is_err()
                    );
                    Err(AdmissionError::InconsistentBuild)
                },
            );
            assert!(result.is_err());
            assert_eq!(before, snapshot(&bank, &budget));
        });
    });
}

/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn an_update_has_no_marker_history_before_its_actual_first_text_admission() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = frame(8, 0, 0x11, &[0x11, 0, 0, 0, 0, 0, 0, 0, 1, 0], true, false);
        bytes.extend(setup(7, 0, 1, b"A:b;"));
        bytes.extend(time(8, 1));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        let before = b.charged();
        let w = observe(&mut s, &mut c, &mut b);
        assert_eq!(w.captures, 0);
        assert_eq!(c.state(0).unwrap().witness_count(), 0);
        assert_eq!(c.state(0).unwrap().first_time, None);
        assert_eq!(b.charged(), before);
        append(&mut s, &mut c, 0, &mut b);
        observe(&mut s, &mut c, &mut b);
        let state = c.state(0).unwrap();
        assert!(state.boundary().is_some());
        assert!(!state.has(Role::MarkerDataFailed));
        assert_eq!(state.blocking_roles(), 0);
        assert_eq!(state.first_time.unwrap().packet_ordinal, Some(2));
    });
}
/// Interpretations: INT-045, INT-051, INT-052
#[test]
fn recovered_first_update_text_keeps_its_own_source_loss_witness() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = vec![0xa5; 100];
        bytes.extend(setup(7, 0, 1, b"A:b;"));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        assert!(c.state(0).unwrap().has(Role::RecoveryBeforePacket));
        assert!(c.state(0).unwrap().has(Role::SourceInventoryUnavailable));
        let sum = &c.receipt_summary(0, 0).unwrap().data;
        assert_eq!(
            sum.loss(super::super::summary::LossClass::SkippedBeforePacket)
                .count(),
            Some(1)
        );
        assert_eq!(sum.recovered_bytes(), Some(100));
        assert_eq!(c.witness_packet_info(0, 0).unwrap().offset, 100);
        assert_eq!(c.witness_packet_info(0, 0).unwrap().recovered_bytes, 100);
    });
}

#[test]
fn actual_target_and_premise_visits_follow_the_configured_linear_bound() {
    for count in [1, 8, 128] {
        let premises = (0..count)
            .map(|_| {
                LayoutPremise::caller(
                    LayoutRequest::Supported(ExactSetupLayout::V24R1),
                    None,
                    "same explicit premise",
                )
            })
            .collect::<Vec<_>>();
        let ctx = SetupLayoutContext::explicit(&premises);
        let mut bytes = setup(7, 0, 1, b"A:b;");
        bytes.extend(time(9, 0));
        let mut s = Stream::new(bytes, true);
        let mut budget = ManagedBudget::new(1 << 24);
        let mut bank = bank(
            [
                spec(7, Kind::Update),
                spec(8, Kind::Initial),
                spec(10, Kind::Initial),
                spec(11, Kind::Initial),
            ],
            &ctx,
            &mut budget,
        );
        s.packet(|raw| {
            let mut work = Work::default();
            bank.append(0, raw, &mut budget, &mut work).unwrap();
            assert!(work.inputs > count);
            assert!(
                work.total() <= 32 * 4 + 128 * (4 + 2 + count + 1),
                "{work:?}"
            );
        });
        let work = observe(&mut s, &mut bank, &mut budget);
        assert_eq!(work.targets, 4);
        assert_eq!(work.validations, 4);
        assert_eq!(work.publications, 4);
        assert!(
            work.total() <= 32 * 4 + 128 * (10 + 2 + count + 1),
            "{work:?}"
        );
        assert_eq!(budget.charged(), inventory(&bank));
    }
}

#[test]
fn every_prepaid_control_backing_is_reserved_before_a_panicking_factory() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let specs = [spec(7, Kind::Initial), spec(8, Kind::Update)];
        let parts = [
            size_of::<Bank<'_>>(),
            2 * size_of::<Candidate>(),
            2 * size_of::<Option<Plan>>(),
            2 * size_of::<Option<SetupStreamEvent>>(),
            2 * size_of::<Option<usize>>(),
        ];
        let full: usize = parts.iter().sum();
        for omitted in parts {
            let mut b = ManagedBudget::new(full - omitted);
            let result = Bank::admit_with(
                &specs,
                ctx,
                SessionStart {
                    label: Some("asserted start"),
                },
                &mut b,
                |_| panic!("control factory called before full peak reservation"),
            );
            assert!(matches!(
                result,
                Err(PhaseError::Admission(AdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    ..
                }))
            ));
            assert_eq!(b.charged(), 0);
        }
        assert_eq!(control_charge(usize::MAX, 0, 0, 0), None);
        assert_eq!(control_charge(0, usize::MAX, 0, 0), None);
        assert_eq!(control_charge(0, 0, usize::MAX, 0), None);
        assert_eq!(control_charge(0, 0, 0, usize::MAX), None);
    });
}
#[test]
fn prepaid_control_factory_shape_and_actual_spare_capacity_are_reconciled() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let specs = [spec(7, Kind::Initial), spec(8, Kind::Update)];
        let mut b = ManagedBudget::new(1 << 24);
        let prior = bank([spec(9, Kind::Initial)], ctx, &mut b);
        let before = b.charged();
        let planned = size_of::<Bank<'_>>()
            + 2 * (size_of::<Candidate>()
                + size_of::<Option<Plan>>()
                + size_of::<Option<SetupStreamEvent>>()
                + size_of::<Option<usize>>());
        b.try_set_limit(before + planned).unwrap();
        let before_snapshot = snapshot(&prior, &b);
        for part in 0..8 {
            let result = Bank::admit_with(
                &specs,
                ctx,
                SessionStart {
                    label: Some("start"),
                },
                &mut b,
                |n| {
                    let mut c = Controls::build(n)?;
                    match part {
                        0 => c.owners = slots(Some(n - 1))?,
                        1 => c.scratch = slots(Some(n - 1))?,
                        2 => c.events = slots(Some(n - 1))?,
                        3 => c.order = slots(Some(n - 1))?,
                        4 => c.owners.push(Candidate::empty(specs[0])),
                        5 => c.scratch.push(None),
                        6 => c.events.push(None),
                        _ => c.order.push(None),
                    }
                    Ok(c)
                },
            );
            assert!(matches!(result, Err(PhaseError::Inconsistent)));
            assert_eq!(before_snapshot, snapshot(&prior, &b));
        }
        let result = Bank::admit_with(
            &specs,
            ctx,
            SessionStart {
                label: Some("start"),
            },
            &mut b,
            |n| {
                let mut c = Controls::build(n)?;
                c.owners = slots(Some(n + 1))?;
                Ok(c)
            },
        );
        assert!(matches!(
            result,
            Err(PhaseError::Admission(AdmissionError::BudgetExhausted {
                phase: AdmissionPhase::ActualCapacity,
                ..
            }))
        ));
        assert_eq!(before_snapshot, snapshot(&prior, &b));
        b.try_set_limit(1 << 24).unwrap();
        let added = Bank::admit_with(
            &specs,
            ctx,
            SessionStart {
                label: Some("start"),
            },
            &mut b,
            |n| {
                let mut c = Controls::build(n)?;
                c.owners = slots(Some(n + 1))?;
                Ok(c)
            },
        )
        .unwrap();
        assert!(control_inventory(&added) > planned);
        assert_eq!(b.charged() - before, inventory(&added));
        assert_eq!(added.managed_bytes(), Some(inventory(&added)));
    });
}

/// Interpretations: INT-045
#[test]
fn stream_authorized_initial_prefix_withholds_an_otherwise_trusted_first_seal() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for setup_prefix in [true, false] {
            // Guide example 10's deliberately non-conforming channel-7 setup
            // placement exercises core's ordinary soft limit. The non-setup
            // variant also has an independent initial ordering violation.
            let mut oversized = if setup_prefix {
                setup(7, 0, 1, b"A:b;")
            } else {
                frame(8, 0, 2, &[0; 4], false, false)
            };
            let old = oversized.len();
            oversized[old - 1] = 0;
            oversized.resize(524_292, 0);
            oversized[4..8].copy_from_slice(&524_292u32.to_le_bytes());
            let last = oversized.len() - 1;
            oversized[last] = oversized[24..last]
                .iter()
                .fold(0u8, |s, &v| s.wrapping_add(v));
            header(&mut oversized);
            let mut bytes = if setup_prefix {
                Vec::new()
            } else {
                setup(7, 0, 1, b"A:b;")
            };
            bytes.extend(oversized);
            bytes.extend(time(9, 0));
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 24);
            let mut c = bank([spec(7, Kind::Initial)], ctx, &mut b);
            append(&mut s, &mut c, 0, &mut b);
            if !setup_prefix {
                observe(&mut s, &mut c, &mut b);
            }
            let mask = c.state(0).unwrap().mask;
            assert_ne!(mask & Role::FramingStreamOptIn.bit(), 0);
            assert_eq!(
                c.state(0).unwrap().has(Role::InitialOrderingViolation),
                !setup_prefix
            );
            s.packet(|raw| {
                let packet = Packet::read(raw, ctx).unwrap();
                assert!(packet.marker_supported());
                c.observe(raw, &mut b, &mut Work::default()).unwrap();
            });
            let state = c.state(0).unwrap();
            assert!(state.has(Role::FirstTimeCandidate));
            assert!(!state.has(Role::InitialFirstCandidateUntrusted));
            assert!(state.has(Role::FramingStreamOptIn));
            assert!(!state.has(Role::InitialSealBoundary));
            assert!(state.boundary().is_none());
            assert_eq!(state.mask & mask, mask);
            assert_eq!(b.charged(), inventory(&c));
        }
    });
}

/// Interpretations: INT-045
#[test]
fn unavailable_prefix_binding_blocks_a_trusted_marker_reducer_preview() {
    let missing = SetupLayoutContext::explicit(&[]);
    in_context(ExactSetupLayout::V24R1, |supported| {
        let mut bytes = setup(7, 0, 1, b"A:b;");
        bytes.extend(time(8, 0));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial)], &missing, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        let state = c.state(0).unwrap();
        assert!(state.has(Role::LayoutBindingUnavailable));
        assert!(!state.has(Role::BindingConflict));
        assert!(state.first.is_some());
        let before = snapshot(&c, &b);
        s.packet(|raw| {
            // Local reducer defence, not a bank context-change operation:
            // both readings come from real packets/contexts. The bank has no
            // context mutator, and this preview is never committed/published.
            let marker = Packet::read(raw, supported).unwrap();
            assert!(marker.marker_supported());
            let p = Plan::packet(state, &marker, true, &mut Work::default()).unwrap();
            state.validate(&p).unwrap();
            assert_eq!(p.first_time, Some(raw.observation().origin));
            assert_eq!(p.new_roles & Role::InitialFirstCandidateUntrusted.bit(), 0);
            assert_eq!(p.new_roles & Role::InitialSealBoundary.bit(), 0);
            assert!(p.seal.is_none());
        });
        assert_eq!(before, snapshot(&c, &b));
        assert!(c.state(0).unwrap().has(Role::LayoutBindingUnavailable));
    });
}

/// Interpretations: INT-045
#[test]
fn a_terminal_before_first_update_text_keeps_the_role_mask_empty() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for bytes in [Vec::new(), vec![0xa5; 40]] {
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 24);
            let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
            let charged = b.charged();
            b.try_set_limit(charged).unwrap();
            let result = s
                .reader
                .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
            let actual = s.ingress.observe(&s.reader, &s.buf, &result).unwrap();
            assert!(matches!(actual, Observation::Terminal { .. }));
            c.terminal(&actual, &mut b, &mut Work::default()).unwrap();
            let state = c.state(0).unwrap();
            assert!(state.terminal.is_some());
            assert_eq!(state.mask, 0);
            assert_eq!(state.witness_count(), 0);
            assert!(state.first.is_none());
            assert!(state.boundary().is_none());
            assert_eq!(b.charged(), charged);
            assert_eq!(b.charged(), inventory(&c));
        }
    });
}

pub(super) fn unknown() -> SetupPacketObservation {
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(3),
            input: Some(9),
            packet_ordinal: None,
            packet_offset: None,
        },
        fields: crate::SetupJoinFields {
            channel: None,
            data_type: None,
            sequence: None,
            format: None,
            rccver: None,
        },
        raw_csdw: None,
        text_span: None,
    }
}
#[test]
fn one_real_context_dispatches_summary_relative_to_designated_receipt_not_each_candidate() {
    use super::super::summary::{LossClass as L, OrdinaryClass as O};
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = frame(8, 0, 2, &[0; 4], false, false);
        bytes.extend(setup(7, 10, 1, b"A:b;"));
        bytes.extend(frame(8, 1, 2, &[0; 4], false, false));
        bytes.extend(setup(8, 20, 1, b""));
        bytes.extend(frame(7, 11, 2, &[0; 4], false, false));
        bytes.extend(setup(8, 21, 1, b"C:d;"));
        bytes.extend(frame(8, 22, 2, &[0; 4], false, false));
        bytes.extend(frame(8, 23, 2, &[0; 4], false, false));
        let mut s = Stream::new(bytes, true);
        let mut budget = ManagedBudget::new(1 << 24);
        let mut c = bank(
            [spec(7, Kind::Update), spec(8, Kind::Update)],
            ctx,
            &mut budget,
        );
        c.observe_unavailable_unknown(unknown(), &mut budget, &mut Work::default())
            .unwrap();
        observe(&mut s, &mut c, &mut budget);
        assert_eq!(
            c.pending_summary()
                .unwrap()
                .ordinary(O::UnknownChannel)
                .count(),
            Some(1)
        );
        assert_eq!(
            c.pending_summary().unwrap().ordinary(O::PreStart).count(),
            Some(1)
        );
        assert!(c.owners.iter().all(|c| c.phase.mask == 0));
        append(&mut s, &mut c, 0, &mut budget);
        assert!(c.pending_summary().is_none());
        let first = *c.receipt_summary(0, 0).unwrap();
        assert!(first.pretext.is_some());
        assert_eq!(first.data.loss(L::UnreadableChannel).count(), Some(1));
        assert!(first.data.sideband_unavailable());
        observe(&mut s, &mut c, &mut budget);
        assert_eq!(
            c.receipt_summary(0, 0)
                .unwrap()
                .data
                .ordinary(O::OtherChannel)
                .count(),
            Some(1)
        );
        assert_eq!(
            append(&mut s, &mut c, 1, &mut budget).kind(),
            SetupStreamEventKind::Started
        );
        assert!(c.receipt_summary(0, 0).unwrap().interval_closed());
        assert!(c.receipt_summary(1, 0).unwrap().pretext.is_none());
        assert_eq!(c.sequence(1).unwrap().text_len(), 0);
        let closed = *c.receipt_summary(0, 0).unwrap();
        observe(&mut s, &mut c, &mut budget);
        // N2: ch7 is same-channel for owner0, but OTHER for the designated ch8 receipt.
        assert_eq!(
            c.receipt_summary(1, 0)
                .unwrap()
                .data
                .ordinary(O::OtherChannel)
                .count(),
            Some(1)
        );
        assert_eq!(*c.receipt_summary(0, 0).unwrap(), closed);
        c.observe_unavailable_unknown(unknown(), &mut budget, &mut Work::default())
            .unwrap();
        assert_eq!(
            c.receipt_summary(1, 0)
                .unwrap()
                .data
                .ordinary(O::UnknownChannel)
                .count(),
            Some(1)
        );
        assert_eq!(
            c.receipt_summary(0, 0)
                .unwrap()
                .data
                .ordinary(O::UnknownChannel)
                .count(),
            Some(1)
        ); // inherited only
        assert_eq!(
            append(&mut s, &mut c, 1, &mut budget).kind(),
            SetupStreamEventKind::Joined
        );
        assert!(c.receipt_summary(1, 0).unwrap().interval_closed());
        assert!(!c.receipt_summary(1, 1).unwrap().interval_closed());
        observe(&mut s, &mut c, &mut budget); // full stop witness, not an ordinary duplicate
        observe(&mut s, &mut c, &mut budget); // repeat, same-channel PostStop
        let last = c.receipt_summary(1, 1).unwrap();
        assert_eq!(last.data.ordinary(O::OtherChannel).count(), Some(0));
        assert_eq!(last.data.ordinary(O::PostStop).count(), Some(1));
        assert_eq!(
            last.label(),
            "receipt summary; not complete per-packet provenance"
        );
        assert!(format!("{last:?}").contains(last.label()));
        assert_eq!(budget.charged(), inventory(&c));
    });
}
#[test]
fn first_ready_inherits_p_only_after_commit_and_refused_handoff_keeps_every_destination_exact() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = setup(7, 0, 1, b"A:b;");
        bytes.extend(setup(8, 0, 1, b""));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Initial), spec(8, Kind::Update)], ctx, &mut b);
        c.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
            .unwrap();
        assert_eq!(
            c.state(0)
                .unwrap()
                .witnesses()
                .next()
                .unwrap()
                .unavailable(),
            Some(unknown())
        );
        assert!(c.witness_packet_info(0, 0).is_none());
        for index in 0..2 {
            s.packet(|raw| {
                let before = snapshot(&c, &b);
                assert!(
                    c.append_checked(index, raw, &mut b, &mut Work::default(), |i, _| {
                        if i == 1 {
                            Err(PhaseError::Inconsistent)
                        } else {
                            Ok(())
                        }
                    })
                    .is_err()
                );
                assert_eq!(snapshot(&c, &b), before);
                assert!(c.recipient_scratch.is_none());
                c.append(index, raw, &mut b, &mut Work::default()).unwrap();
                assert_eq!(
                    c.next_ordinal,
                    raw.observation().origin.packet_ordinal.unwrap() + 1
                );
            });
        }
        assert!(c.receipt_summary(0, 0).unwrap().pretext.is_some());
        assert!(c.receipt_summary(1, 0).unwrap().pretext.is_none());
        assert!(c.receipt_summary(0, 0).unwrap().interval_closed());
        assert_eq!(b.charged(), inventory(&c));
    });
}
/// Interpretations: INT-011, INT-045, INT-046
#[test]
fn actual_ready_follower_updates_old_sealed_owner_after_cross_channel_handoff_atomically() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut bytes = setup(7, 10, 1, b"A:b;");
        bytes.extend(time(9, 0));
        bytes.extend(setup(8, 0, 1, b"Q:r;"));
        bytes.extend(setup(7, 11, 0, b"C:d;"));
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank(
            [
                spec(7, Kind::Update),
                spec(8, Kind::Update),
                spec(7, Kind::Update),
            ],
            ctx,
            &mut b,
        );
        append(&mut s, &mut c, 0, &mut b);
        observe(&mut s, &mut c, &mut b);
        assert!(c.state(0).unwrap().boundary().is_some());
        assert!(!c.receipt_summary(0, 0).unwrap().interval_closed());
        append(&mut s, &mut c, 1, &mut b);
        let closed = *c.receipt_summary(0, 0).unwrap();
        c.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
            .unwrap();
        assert!(c.state(0).unwrap().recent.unwrap().resolution.is_none());
        s.packet(|raw| {
            let before = snapshot(&c, &b);
            assert!(
                c.append_checked(2, raw, &mut b, &mut Work::default(), |i, _| {
                    if i == 2 {
                        Err(PhaseError::Inconsistent)
                    } else {
                        Ok(())
                    }
                })
                .is_err()
            );
            assert_eq!(snapshot(&c, &b), before);
            c.append(2, raw, &mut b, &mut Work::default()).unwrap();
            let old = c.state(0).unwrap();
            assert!(old.has(Role::FirstContinuousFollower));
            assert!(matches!(
                old.recent.unwrap().resolution,
                Some(Resolution::Packet {
                    text: Some(ReceiptLink { owner: 2, .. }),
                    ..
                })
            ));
            let witness = old
                .witnesses()
                .position(|w| w.mask & Role::FirstContinuousFollower.bit() != 0)
                .unwrap();
            assert_eq!(
                c.witness_packet_info(0, witness).unwrap().offset,
                raw.source().info().offset
            );
        });
        assert_eq!(*c.receipt_summary(0, 0).unwrap(), closed);
        assert_eq!(
            c.sequence(0).unwrap().text_len(),
            4,
            "no backward text rejoin"
        );
        assert_eq!(c.sequence(2).unwrap().text_len(), 4);
        assert_eq!(b.charged(), inventory(&c));
        s.buf.clear();
        assert_eq!(s.buf.credits().pinned_capacity_bytes, 0);
        let retained_offset = c.continuity_packet_info(0).unwrap().offset;
        drop(s);
        assert_eq!(c.continuity_packet_info(0).unwrap().offset, retained_offset);
        assert!(c.state(0).unwrap().late_source.is_some());
    });
}
/// Interpretations: INT-011, INT-045, INT-046
#[test]
fn first_readable_same_channel_resolves_negatively_and_never_searches_for_a_better_follower() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for changed in [false, true] {
            let mut bytes = setup(7, 10, 1, b"A:b;");
            bytes.extend(time(9, 0));
            bytes.extend(if changed {
                // FRMT bit 9: 106-24R1 11.2.7.2 / Fig.11-34 p.11-50.
                frame(
                    7,
                    11,
                    1,
                    &[14, 2, 0, 0, b'B', b':', b'c', b';'],
                    false,
                    false,
                )
            } else {
                frame(7, 90, 2, &[0; 4], false, false)
            });
            bytes.extend(setup(7, 11, 1, b"C:d;"));
            let mut s = Stream::new(bytes, true);
            let mut b = ManagedBudget::new(1 << 24);
            let mut c = bank([spec(7, Kind::Update), spec(7, Kind::Update)], ctx, &mut b);
            append(&mut s, &mut c, 0, &mut b);
            observe(&mut s, &mut c, &mut b);
            observe(&mut s, &mut c, &mut b);
            let resolution = c.state(0).unwrap().recent.unwrap().resolution;
            assert!(matches!(
                resolution,
                Some(Resolution::Packet { text: None, .. })
            ));
            assert!(!c.state(0).unwrap().has(Role::FirstContinuousFollower));
            assert!(matches!(
                &c.state(0).unwrap().late_source,
                Some(WitnessSource::Packet(_))
            ));
            append(&mut s, &mut c, 1, &mut b);
            assert_eq!(c.state(0).unwrap().recent.unwrap().resolution, resolution);
            assert!(!c.state(0).unwrap().has(Role::FirstContinuousFollower));
            assert_eq!(b.charged(), inventory(&c));
        }
    });
}
#[test]
fn terminal_before_text_reports_p_without_a_receipt_and_after_seal_closes_only_the_relation() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for with_text in [false, true] {
            let mut s = Stream::new(
                if with_text {
                    [setup(7, 0, 1, b"A:b;"), time(9, 0)].concat()
                } else {
                    Vec::new()
                },
                true,
            );
            let mut b = ManagedBudget::new(1 << 24);
            let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
            c.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
                .unwrap();
            if with_text {
                append(&mut s, &mut c, 0, &mut b);
                observe(&mut s, &mut c, &mut b);
            }
            s.buf.clear();
            let actual = s
                .reader
                .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(5));
            let observed = s.ingress.observe(&s.reader, &s.buf, &actual).unwrap();
            c.terminal(&observed, &mut b, &mut Work::default()).unwrap();
            if with_text {
                assert!(matches!(
                    c.state(0).unwrap().recent.unwrap().resolution,
                    Some(Resolution::Terminal(Terminal::Clean { .. }))
                ));
                assert!(!c.receipt_summary(0, 0).unwrap().interval_closed());
            } else {
                assert!(c.receipt_summary(0, 0).is_none());
                assert_eq!(c.state(0).unwrap().mask, 0);
                assert!(c.pending_summary().unwrap().sideband_unavailable());
            }
            let before = snapshot(&c, &b);
            let none = Ok(None);
            let fused = s.ingress.observe(&s.reader, &s.buf, &none).unwrap();
            c.terminal(&fused, &mut b, &mut Work::default()).unwrap();
            assert_eq!(snapshot(&c, &b), before);
            assert_eq!(b.charged(), inventory(&c));
        }
    });
}

/// Interpretations: INT-011, INT-045, INT-046
#[test]
fn actual_legacy_unavailable_and_sticky_barrier_relations_resolve_without_role_31() {
    for legacy in [false, true] {
        in_context(
            if legacy {
                ExactSetupLayout::V07
            } else {
                ExactSetupLayout::V24R1
            },
            |ctx| {
                let mut bytes = setup(7, 10, 1, b"A:b;");
                if !legacy {
                    bytes.extend(frame(7, 3, 2, &[0; 4], false, false));
                }
                let mut marker = time(9, 0);
                if legacy {
                    marker[12] = 3;
                    header(&mut marker);
                }
                bytes.extend(marker);
                bytes.extend(setup(7, 11, 1, b"C:d;"));
                let mut s = Stream::new(bytes, true);
                let mut b = ManagedBudget::new(1 << 24);
                let mut c = bank([spec(7, Kind::Update), spec(7, Kind::Update)], ctx, &mut b);
                append(&mut s, &mut c, 0, &mut b);
                if !legacy {
                    observe(&mut s, &mut c, &mut b);
                }
                observe(&mut s, &mut c, &mut b);
                assert!(c.state(0).unwrap().boundary().is_some());
                append(&mut s, &mut c, 1, &mut b);
                let old = c.state(0).unwrap();
                assert!(!old.has(Role::FirstContinuousFollower));
                let Some(Resolution::Packet {
                    event,
                    text: Some(_),
                }) = old.recent.unwrap().resolution
                else {
                    panic!("actual first follower resolution");
                };
                assert_eq!(
                    event.kind(),
                    if legacy {
                        SetupStreamEventKind::Unavailable
                    } else {
                        SetupStreamEventKind::NotJoinable
                    }
                );
                assert_eq!(
                    c.continuity_packet_info(0).unwrap().offset,
                    event.observation().origin.packet_offset.unwrap()
                );
                assert_eq!(b.charged(), inventory(&c));
            },
        );
    }
}
#[test]
fn context_receiver_generation_and_explicit_unavailable_shape_are_checked_before_publication() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut s = Stream::new(
            [
                setup(7, 0, 1, b"A:b;"),
                frame(8, 0, 2, &[0; 4], false, false),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        append(&mut s, &mut c, 0, &mut b);
        s.packet(|raw| {
            let mut p = Plan::new(&c.owners[0].phase);
            p.join = Some(c.owners[0].mapped.prepare_no_text(c.owners[0].mapped.state.preview_intervening(raw.observation())).unwrap());
            let stale = c.recipient.observe(&c.owners,&[Some(p)],raw.observation(),Some(raw.source())).unwrap();
            assert!(stale.validate(&recipient::Context::new()).is_err());
            c.observe(raw,&mut b,&mut Work::default()).unwrap();
            assert!(stale.validate(&c.recipient).is_err(),"interleaved summary change invalidates the generation even with the same destination");
        });
        let before = snapshot(&c, &b);
        let mut forged = unknown();
        forged.fields.channel = Some(7);
        assert!(
            c.observe_unavailable_unknown(forged, &mut b, &mut Work::default())
                .is_err()
        );
        assert_eq!(snapshot(&c, &b), before);
        assert_eq!(b.charged(), inventory(&c));
    });
}
#[test]
fn context_local_pretext_and_no_text_summary_work_stay_prepaid_at_zero_headroom() {
    use super::super::summary::OrdinaryClass as O;
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let n = 4096usize;
        let mut bytes = setup(7, 0, 0, b"A:b;");
        for i in 0..n {
            bytes.extend(frame(8, i as u8, 2, &[0; 4], false, false));
        }
        let mut s = Stream::new(bytes, true);
        let mut b = ManagedBudget::new(1 << 24);
        let mut c = bank([spec(7, Kind::Update)], ctx, &mut b);
        let before = b.charged();
        b.try_set_limit(before).unwrap();
        for _ in 0..n {
            c.observe_unavailable_unknown(unknown(), &mut b, &mut Work::default())
                .unwrap();
        }
        assert_eq!(b.charged(), before);
        b.try_set_limit(1 << 24).unwrap();
        append(&mut s, &mut c, 0, &mut b);
        b.try_set_limit(b.charged()).unwrap();
        let paid = b.charged();
        let storage = (
            c.owners[0].mapped.receipts.as_ptr(),
            c.owners[0].mapped.receipts.capacity(),
            c.owners[0].mapped.sequence.pair_capacity(),
        );
        for _ in 0..n {
            let w = observe(&mut s, &mut c, &mut b);
            assert!(w.total() < 128);
            assert_eq!(b.charged(), paid);
            assert_eq!(
                (
                    c.owners[0].mapped.receipts.as_ptr(),
                    c.owners[0].mapped.receipts.capacity(),
                    c.owners[0].mapped.sequence.pair_capacity()
                ),
                storage
            );
        }
        let sum = c.receipt_summary(0, 0).unwrap();
        assert_eq!(sum.data.ordinary(O::UnknownChannel).count(), Some(n as u64));
        assert_eq!(sum.data.ordinary(O::OtherChannel).count(), Some(n as u64));
        assert!(!sum.interval_closed());
        assert_eq!(b.charged(), inventory(&c));
    });
}

#[test]
fn identical_labels_and_shared_layout_do_not_merge_independent_producer_recipients() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let mut a = Stream::new(setup(7, 0, 1, b"A:b;"), true);
        let mut b = Stream::new(setup(7, 0, 1, b"A:b;"), true);
        let mut budget = ManagedBudget::new(1 << 24);
        let mut first = bank([spec(7, Kind::Update)], ctx, &mut budget);
        let mut second = bank([spec(7, Kind::Update)], ctx, &mut budget);
        first
            .observe_unavailable_unknown(unknown(), &mut budget, &mut Work::default())
            .unwrap();
        let second_before = second.recipient;
        append(&mut a, &mut first, 0, &mut budget);
        assert_eq!(second.recipient, second_before);
        assert!(first.receipt_summary(0, 0).unwrap().pretext.is_some());
        append(&mut b, &mut second, 0, &mut budget);
        assert!(second.receipt_summary(0, 0).unwrap().pretext.is_none());
        assert!(!first.receipt_summary(0, 0).unwrap().interval_closed());
        assert_eq!(budget.charged(), inventory(&first) + inventory(&second));
    });
}

#[derive(Clone, Copy)]
pub(super) struct TraceFact {
    pub(super) origin: SetupPacketOrigin,
    pub(super) recovered: u64,
}
// The model's OFFLINE range function supplies the intervals. Expected class/
// loss origins below are literal rules over those intervals, not Summary::record
// or the producer's current-destination reducer. All checking is after the call.
pub(super) trait IntervalView {
    fn oracle_receipt(&self, id: usize, ordinal: usize) -> Option<&Entry<HostPayload>>;
    fn oracle_pending(&self) -> Option<&super::super::summary::Summary>;
}
impl IntervalView for Bank<'_> {
    fn oracle_receipt(&self, id: usize, ordinal: usize) -> Option<&Entry<HostPayload>> {
        self.owners.get(id)?.mapped.receipts.get(ordinal)
    }
    fn oracle_pending(&self) -> Option<&super::super::summary::Summary> {
        self.pending_summary()
    }
}
pub(super) fn check_real_intervals(
    bank: &impl IntervalView,
    accepted: &[(usize, crate::recipient_design_tests::Input)],
    facts: &[Option<TraceFact>],
    audit: &recipient::audit::Guard,
) {
    use super::super::summary::{LossClass as L, OrdinaryClass as O};
    use crate::recipient_design_tests::offline_intervals;
    let intervals = offline_intervals(accepted);
    let dispatches = audit.entries();
    assert_eq!(
        dispatches.len(),
        intervals.iter().map(|r| r.events.len()).sum::<usize>()
    );
    let first_owner = intervals[0].receipt.map(|r| usize::from(r.2));
    let mut actual = vec![Vec::new(); intervals.len()];
    for dispatch in dispatches {
        assert_eq!(dispatch.origin, facts[dispatch.id].unwrap().origin);
        let owner = dispatch
            .destination
            .map(|link| {
                assert_eq!(link.ordinal, 0);
                assert_eq!(
                    bank.oracle_receipt(link.owner, 0).unwrap().receipt,
                    link.receipt
                );
                link.owner
            })
            .or(first_owner);
        let interval = intervals
            .iter()
            .position(|r| r.receipt.map(|r| usize::from(r.2)) == owner)
            .unwrap();
        actual[interval].push(dispatch.id);
    }
    for (i, interval) in intervals.iter().enumerate() {
        assert_eq!(
            actual[i],
            interval.events.iter().map(|e| e.id).collect::<Vec<_>>(),
            "per-receipt committed-origin sets must tile exactly once"
        );
        let summary = if let Some((id, _, owner)) = interval.receipt {
            assert!(bank.oracle_pending().is_none());
            let receipt = &bank.oracle_receipt(usize::from(owner), 0).unwrap().summary;
            let inherited = interval
                .events
                .iter()
                .filter(|e| e.id < id)
                .map(|e| facts[e.id].unwrap().origin)
                .collect::<Vec<_>>();
            assert_eq!(inherited.len(), interval.inherited);
            assert_eq!(
                receipt.pretext,
                inherited
                    .first()
                    .zip(inherited.last())
                    .map(|(a, b)| (*a, *b))
            );
            assert_eq!(receipt.interval_closed(), interval.closed_by.is_some());
            assert_eq!(
                receipt
                    .closed_by_for_test()
                    .map(|l| l.receipt.event.observation().origin),
                interval.closed_by.map(|id| facts[id].unwrap().origin)
            );
            if let Some(link) = receipt.closed_by_for_test() {
                let expected = intervals
                    .iter()
                    .find_map(|r| r.receipt.filter(|r| Some(r.0) == interval.closed_by))
                    .unwrap();
                assert_eq!((link.owner, link.ordinal), (usize::from(expected.2), 0));
                assert_eq!(
                    link.receipt,
                    bank.oracle_receipt(link.owner, 0).unwrap().receipt
                );
            }
            &receipt.data
        } else {
            bank.oracle_pending().unwrap()
        };
        let mut classes: [Vec<usize>; 5] = std::array::from_fn(|_| Vec::new());
        let mut same_channel_stop_seen = false;
        for e in &interval.events {
            let before_text = interval.receipt.is_none_or(|r| e.id < r.0);
            let class = if e.channel.is_none() {
                Some(O::UnknownChannel)
            } else if before_text {
                Some(O::PreStart)
            } else if interval.receipt.is_some_and(|r| e.id == r.0) {
                None
            } else if e.channel != interval.receipt.map(|r| r.1) {
                Some(O::OtherChannel)
            } else if same_channel_stop_seen {
                Some(O::PostStop)
            } else {
                same_channel_stop_seen = true;
                None
            };
            if let Some(c) = class {
                classes[c as usize].push(e.id);
            }
            assert_eq!(
                e.loss,
                e.channel.is_none() || facts[e.id].unwrap().recovered != 0
            );
        }
        for class in [
            O::OtherChannel,
            O::UnknownChannel,
            O::PreStart,
            O::PostStop,
            O::OtherUnchanged,
        ] {
            let ids = &classes[class as usize];
            let counter = summary.ordinary(class);
            assert_eq!(counter.count(), Some(ids.len() as u64), "{class:?}");
            assert_eq!(
                counter.first(),
                ids.first().map(|id| facts[*id].unwrap().origin)
            );
            assert_eq!(
                counter.last(),
                ids.last().map(|id| facts[*id].unwrap().origin)
            );
        }
        for class in [
            L::UnreadableChannel,
            L::UnreadableSequence,
            L::SkippedBeforePacket,
            L::UnconfirmedSize,
        ] {
            let ids = interval
                .events
                .iter()
                .filter(|e| match class {
                    L::UnreadableChannel | L::UnreadableSequence => e.channel.is_none(),
                    L::SkippedBeforePacket => facts[e.id].unwrap().recovered != 0,
                    L::UnconfirmedSize => false, // All generated physical frames are WithinSoft.
                })
                .map(|e| e.id)
                .collect::<Vec<_>>();
            let counter = summary.loss(class);
            assert_eq!(counter.count(), Some(ids.len() as u64), "{class:?}");
            assert_eq!(
                counter.first(),
                ids.first().map(|id| facts[*id].unwrap().origin)
            );
            assert_eq!(
                counter.last(),
                ids.last().map(|id| facts[*id].unwrap().origin)
            );
        }
        assert_eq!(
            summary.recovered_bytes(),
            Some(
                interval
                    .events
                    .iter()
                    .map(|e| facts[e.id].unwrap().recovered)
                    .sum()
            )
        );
        assert_eq!(
            summary.sideband_unavailable(),
            interval.events.iter().any(|e| e.channel.is_none())
        );
    }
}
#[test]
fn real_reader_short_traces_differentially_match_the_shared_offline_recipient_oracle() {
    use crate::recipient_design_tests::Input as I;
    // ordinary ch7/ch8, unknown, text ch7/ch8, trusted time, terminal,
    // refused-then-retried text ch7, pause. Each text gets a fresh admitted owner;
    // earlier directed tests cover Joined/empty receipts in the SAME owner too.
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for len in 0..=4u32 {
            for encoded in 0..9usize.pow(len) {
                let mut n = encoded;
                let mut actions = Vec::new();
                for _ in 0..len {
                    let a = n % 9;
                    n /= 9;
                    actions.push(a);
                    if a == 6 {
                        break;
                    }
                }
                let physical = actions.iter().any(|a| matches!(a, 0 | 1 | 3 | 4 | 5 | 7));
                let junk = if physical && encoded % 2 != 0 { 7 } else { 0 };
                let mut bytes = vec![0xaa; junk];
                let mut specs = Vec::new();
                let mut owners = vec![None; actions.len()];
                let mut facts = vec![None; actions.len()];
                let mut sequence = [0u8; 10];
                let mut ordinal = 0u64;
                for (id, &a) in actions.iter().enumerate() {
                    let ch = match a {
                        0 | 3 | 7 => 7,
                        1 | 4 => 8,
                        5 => 9,
                        _ => continue,
                    };
                    let seq = sequence[ch];
                    sequence[ch] = seq.wrapping_add(1);
                    facts[id] = Some(TraceFact {
                        origin: SetupPacketOrigin {
                            recording: Some(3),
                            input: Some(9),
                            packet_ordinal: Some(ordinal),
                            packet_offset: Some(bytes.len() as u64),
                        },
                        recovered: if ordinal == 0 { junk as u64 } else { 0 },
                    });
                    ordinal += 1;
                    bytes.extend(match a {
                        3 | 4 | 7 => {
                            owners[id] = Some(specs.len());
                            specs.push(spec(ch as u16, Kind::Update));
                            setup(ch as u16, seq, 1, if id % 2 == 0 { b"" } else { b"A:b;" })
                        }
                        5 => time(ch as u16, seq),
                        _ => frame(ch as u16, seq, 2, &[0; 4], false, false),
                    });
                }
                let mut stream = Stream::new(bytes, true);
                let mut budget = ManagedBudget::new(1 << 24);
                let mut bank = Bank::admit(
                    &specs,
                    ctx,
                    SessionStart {
                        label: Some("explicit test start"),
                    },
                    &mut budget,
                )
                .unwrap();
                let audit = recipient::audit::Guard::start(actions.len());
                let mut accepted = Vec::new();
                check_real_intervals(&bank, &accepted, &facts, &audit);
                for (id, &a) in actions.iter().enumerate() {
                    match a {
                        2 => {
                            let obs = unknown();
                            facts[id] = Some(TraceFact {
                                origin: obs.origin,
                                recovered: 0,
                            });
                            audit.event(id, obs.origin);
                            bank.observe_unavailable_unknown(
                                obs,
                                &mut budget,
                                &mut Work::default(),
                            )
                            .unwrap();
                            accepted.push((
                                id,
                                I::Packet {
                                    channel: None,
                                    text_owner: None,
                                    loss: true,
                                },
                            ));
                        }
                        6 => {
                            stream.buf.clear();
                            let result = stream.reader.next_packet_into(
                                &mut stream.buf,
                                Instant::now() + Duration::from_secs(5),
                            );
                            let actual = stream
                                .ingress
                                .observe(&stream.reader, &stream.buf, &result)
                                .unwrap();
                            assert!(matches!(actual, Observation::Terminal { .. }));
                            bank.terminal(&actual, &mut budget, &mut Work::default())
                                .unwrap();
                            accepted.push((id, I::Terminal));
                        }
                        // Pause is deliberately no reader/reducer call; repeat
                        // the offline partition check without adding a packet.
                        8 => accepted.push((id, I::Pause)),
                        _ => stream.packet(|raw| {
                            let fact = facts[id].unwrap();
                            assert_eq!(raw.observation().origin, fact.origin);
                            let expected_channel = match a {
                                0 | 3 | 7 => 7,
                                1 | 4 => 8,
                                5 => 9,
                                _ => unreachable!(),
                            };
                            assert_eq!(raw.observation().fields.channel, Some(expected_channel));
                            assert_eq!(raw.source().info().recovered_bytes, fact.recovered);
                            assert!(matches!(
                                raw.source().info().admission.authorization,
                                irig106_core::Authorization::WithinSoft
                            ));
                            audit.event(id, raw.observation().origin);
                            if let Some(owner) = owners[id] {
                                if a == 7 {
                                    let limit = budget.limit();
                                    budget.try_set_limit(budget.charged()).unwrap();
                                    let before = snapshot(&bank, &budget);
                                    let dispatches = audit.entries().len();
                                    assert!(matches!(
                                        bank.append(owner, raw, &mut budget, &mut Work::default()),
                                        Err(PhaseError::Admission(
                                            AdmissionError::BudgetExhausted {
                                                phase: AdmissionPhase::Preflight,
                                                ..
                                            }
                                        ))
                                    ));
                                    assert_eq!(snapshot(&bank, &budget), before);
                                    assert_eq!(audit.entries().len(), dispatches);
                                    budget.try_set_limit(limit).unwrap();
                                }
                                assert_eq!(
                                    bank.append(owner, raw, &mut budget, &mut Work::default())
                                        .unwrap()
                                        .kind(),
                                    SetupStreamEventKind::Started
                                );
                            } else {
                                if a == 5 {
                                    assert!(Packet::read(raw, ctx).unwrap().marker_supported());
                                }
                                bank.observe(raw, &mut budget, &mut Work::default())
                                    .unwrap();
                            }
                            accepted.push((
                                id,
                                I::Packet {
                                    channel: Some(expected_channel),
                                    text_owner: owners[id].map(|i| i as u8),
                                    loss: fact.recovered != 0,
                                },
                            ));
                        }),
                    }
                    check_real_intervals(&bank, &accepted, &facts, &audit);
                    assert_eq!(budget.charged(), inventory(&bank));
                }
            }
        }
    });
}

/// Interpretations: INT-011, INT-045, INT-046
#[test]
fn same_wire_operands_under_an_unproved_binding_cannot_install_a_continuous_follower() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        let premises = [LayoutPremise::caller(
            LayoutRequest::Supported(ExactSetupLayout::V24R1),
            Some(9),
            "test premise",
        )];
        let foreign = SetupLayoutContext::explicit(&premises);
        let mut stream = Stream::new(
            [
                setup(7, 10, 1, b"A:b;"),
                time(9, 0),
                setup(7, 11, 1, b"C:d;"),
            ]
            .concat(),
            true,
        );
        let mut budget = ManagedBudget::new(1 << 24);
        let mut c = bank(
            [spec(7, Kind::Update), spec(7, Kind::Update)],
            ctx,
            &mut budget,
        );
        append(&mut stream, &mut c, 0, &mut budget);
        observe(&mut stream, &mut c, &mut budget);
        let recent = c.state(0).unwrap().recent.unwrap();
        assert!(recent.binding_known);
        assert!(recent.resolution.is_none());
        // CFG(TEST) receiver substitution, not a supported context-change API.
        // Real bytes/reader/source/operands are untouched. A future wrong host
        // binding must fail closed even when literal +1/FRMT/RCCVER all match.
        let original = c.context;
        c.context = &foreign;
        stream.packet(|raw| {
            let packet = Packet::read(raw, &foreign).unwrap();
            let forced = recent.join.preview_fragment(
                packet.observation,
                SetupJoinScope {
                    same_reviewed_binding: Some(true),
                    same_candidate_phase: Some(true),
                },
            );
            assert_eq!(forced.event().kind(), SetupStreamEventKind::Joined);
            c.append(1, raw, &mut budget, &mut Work::default()).unwrap();
            let old = c.state(0).unwrap();
            let Some(Resolution::Packet {
                event,
                text: Some(link),
            }) = old.recent.unwrap().resolution
            else {
                panic!("retained actual first-packet resolution");
            };
            assert_eq!(event.kind(), SetupStreamEventKind::Unavailable);
            assert_eq!(link.owner, 1);
            assert_eq!(
                c.continuity_packet_info(0).unwrap().offset,
                raw.source().info().offset
            );
            assert!(!old.has(Role::FirstContinuousFollower));
        });
        c.context = original;
        assert_eq!(budget.charged(), inventory(&c));
    });
}
/// Interpretations: INT-011, INT-045, INT-046
#[test]
fn unknown_after_seal_keeps_relation_uncertainty_and_withheld_sequence_cannot_prove_continuity() {
    in_context(ExactSetupLayout::V24R1, |ctx| {
        for withhold_sequence in [false, true] {
            let mut stream = Stream::new(
                [
                    setup(7, 10, 1, b"A:b;"),
                    time(9, 0),
                    setup(7, 11, 1, b"C:d;"),
                ]
                .concat(),
                true,
            );
            let mut budget = ManagedBudget::new(1 << 24);
            let mut c = bank(
                [spec(7, Kind::Update), spec(7, Kind::Update)],
                ctx,
                &mut budget,
            );
            append(&mut stream, &mut c, 0, &mut budget);
            observe(&mut stream, &mut c, &mut budget);
            assert!(
                c.state(0)
                    .unwrap()
                    .recent
                    .unwrap()
                    .join
                    .first_unavailable()
                    .is_none()
            );
            c.observe_unavailable_unknown(unknown(), &mut budget, &mut Work::default())
                .unwrap();
            let recent = c.state(0).unwrap().recent.unwrap();
            assert!(recent.resolution.is_none());
            assert_eq!(
                recent.join.first_unavailable().unwrap().observation(),
                unknown()
            );
            assert!(
                !recent.join.unavailable_join(),
                "unknown channel is not a known same-channel barrier"
            );
            if withhold_sequence {
                stream.packet(|raw| {
                    let before = snapshot(&c,&budget);
                    let mut packet = Packet::read(raw,ctx).unwrap();
                    assert_eq!(packet.observation.fields.sequence,Some(11));
                    // A complete core header always has sequence. This is a
                    // private scalar-loss reducer preview ONLY, not a producer
                    // input or fabricated E3b receipt; final validation refuses it.
                    packet.observation.fields.sequence = None;
                    let mut plan = Plan::packet(&c.owners[0].phase,&packet,true,&mut Work::default()).unwrap();
                    plan.follow(0,&c.owners[0].mapped,&packet,None,&mut Work::default()).unwrap();
                    assert!(matches!(plan.recent.unwrap().resolution,Some(Resolution::Packet {event,..}) if event.kind()==SetupStreamEventKind::Unavailable));
                    assert_eq!(plan.new_roles & Role::FirstContinuousFollower.bit(),0);
                    assert!(packet.validate(raw.source(),ctx).is_err());
                    assert_eq!(snapshot(&c,&budget),before);
                });
            } else {
                append(&mut stream, &mut c, 1, &mut budget);
                assert!(
                    c.state(0).unwrap().has(Role::FirstContinuousFollower),
                    "damaged-A exact +1 resolves the uncertainty"
                );
            }
            assert_eq!(budget.charged(), inventory(&c));
        }
    });
}
