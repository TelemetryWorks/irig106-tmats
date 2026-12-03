use super::*;
use crate::{CorePacketSource, SetupJoinFields, SetupPacketOrigin};
use irig106_core::{
    BLOCK_BYTES, BlockPool, DataChecksumState, PacketBuf, WholeEvent, WholePacketReader,
    WholePolicy,
};
use std::{
    io::Cursor,
    mem::{align_of, size_of},
    time::{Duration, Instant},
};

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}
fn scope() -> SetupJoinScope {
    SetupJoinScope {
        same_reviewed_binding: Some(true),
        same_candidate_phase: Some(true),
    }
}
pub(super) fn frame(seq: u8, kind: u8, text: &[u8], secondary: bool) -> Vec<u8> {
    let h = if secondary { 36 } else { 24 };
    let data = 4 + text.len();
    let len = (h + data + 1 + 3) & !3;
    let mut b = vec![0xa5; len];
    b[..24].fill(0);
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&7u16.to_le_bytes());
    b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    b[8..12].copy_from_slice(&(data as u32).to_le_bytes());
    b[12] = 9;
    b[13] = seq;
    b[14] = if secondary { 0x81 } else { 1 };
    b[15] = kind;
    if secondary {
        b[24..36].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 0x34, 0x12, 107, 0]);
    }
    b[h..h + 4].copy_from_slice(&[14, 0, 0, 0]);
    b[h + 4..h + data].copy_from_slice(text);
    b[len - 1] = b[h..len - 1].iter().fold(0u8, |s, &x| s.wrapping_add(x)) ^ 1;
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
    b
}
pub(super) fn reader(bytes: Vec<u8>) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf, BlockPool) {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let buf = PacketBuf::new(pool.clone()).unwrap();
    (
        WholePacketReader::stream(
            Cursor::new(bytes),
            WholePolicy::new().with_stream_opt_in(true),
            pool.clone(),
        )
        .unwrap(),
        buf,
        pool,
    )
}
pub(super) fn observation(source: CorePacketSource<'_>) -> SetupPacketObservation {
    let f = source.packet_facts();
    let setup = f.data_type() == 1;
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: None,
            input: Some(7),
            packet_ordinal: Some(u64::from(f.sequence())),
            packet_offset: Some(f.byte_offset()),
        },
        fields: SetupJoinFields {
            channel: Some(f.channel_id()),
            data_type: Some(f.data_type()),
            sequence: Some(f.sequence()),
            format: setup.then_some(false),
            rccver: setup.then_some(14),
        },
        raw_csdw: setup.then_some([14, 0, 0, 0]),
        text_span: if setup {
            Span::new(
                source.info().ranges.data.start as usize + 4,
                f.data_length() as usize - 4,
                f.packet_length() as usize,
            )
        } else {
            None
        },
    }
}
fn pieces(source: CorePacketSource<'_>, data: &Format1Data<'_>) -> ([SetupSourcePiece; 2], usize) {
    let mut result = [SetupSourcePiece {
        packet_span: Span::new(0, 0, 0).unwrap(),
        block: None,
    }; 2];
    let mut start = source.info().ranges.data.start as usize + 4;
    let mut count = 0;
    for text in data.text_spans() {
        assert!(
            count < 2,
            "fixture-only two-piece array, not a production cap"
        );
        result[count] = SetupSourcePiece {
            packet_span: Span::new(
                start,
                text.len(),
                source.packet_facts().packet_length() as usize,
            )
            .unwrap(),
            block: None,
        };
        start += text.len();
        count += 1;
    }
    (result, count)
}
fn append_current(
    c: &mut CoreMappedCandidate,
    buf: &PacketBuf,
    b: &mut ManagedBudget,
    s: SetupJoinScope,
) -> SetupStreamEvent {
    let source = CorePacketSource::new(buf).unwrap();
    // Existing caller input owners are charged BEFORE this private operation.
    let list = source.admit_data_spans(b).unwrap();
    let charge = list.metadata_bytes() + size_of::<[SetupSourcePiece; 2]>();
    b.try_add(size_of::<[SetupSourcePiece; 2]>()).unwrap();
    let data = list.format1_data().unwrap();
    let (p, n) = pieces(source, &data);
    let event = c
        .append_packet(source, observation(source), s, &data, &p[..n], b)
        .unwrap();
    drop(list);
    b.try_release(charge).unwrap();
    event
}
fn inventory<E: Mode>(c: &MappedCandidate<E>) -> usize {
    size_of::<MappedCandidate<E>>()
        + c.sequence.pair_capacity() * size_of::<ProvenancedSetupFragment>()
        + c.receipts.capacity() * size_of::<Entry<E>>()
        + c.sequence
            .pairs()
            .iter()
            .map(|p| {
                p.fragment().storage_inventory().text_capacity()
                    + p.provenance().fragment_capacity()
                        * size_of::<crate::SetupProvenanceFragment>()
                    + p.provenance().piece_capacity() * size_of::<crate::SetupProvenancePiece>()
            })
            .sum::<usize>()
}
#[test]
fn supplied_layout_and_concrete_core_inline_are_independently_charged() {
    #[allow(dead_code)]
    struct LegacyWitness {
        receipt: Receipt,
        pair_count: usize,
        changed: [bool; 3],
    }
    #[allow(dead_code)]
    struct LegacyCandidate {
        state: JoinState,
        sequence: OwnedSetupSequence,
        receipts: Vec<Receipt>,
        witnesses: [Option<LegacyWitness>; 3],
    }
    assert_eq!(size_of::<Entry<()>>(), size_of::<Receipt>());
    assert_eq!(align_of::<Entry<()>>(), align_of::<Receipt>());
    assert_eq!(size_of::<MappedCandidate>(), size_of::<LegacyCandidate>());
    assert_eq!(align_of::<MappedCandidate>(), align_of::<LegacyCandidate>());
    assert!(size_of::<CoreMappedCandidate>() > size_of::<MappedCandidate>());
    let mut b = ManagedBudget::new(size_of::<MappedCandidate>());
    assert!(CoreMappedCandidate::admit_core(7, &mut b).is_err());
    assert_eq!(b.charged(), 0);
    b.try_set_limit(1 << 20).unwrap();
    let c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    assert_eq!(b.charged(), inventory(&c));
    assert_eq!(c.managed_bytes(), Some(inventory(&c)));
    println!(
        "core receipt pointer_bits={} supplied_inline={} core_inline={}",
        usize::BITS,
        size_of::<MappedCandidate>(),
        size_of::<CoreMappedCandidate>()
    );
}
#[test]
fn real_core_entries_keep_payload_order_owned_buffers_and_all_three_witnesses() {
    let text = vec![b'X'; BLOCK_BYTES + 17];
    let bytes = [
        frame(10, 1, &text, true),
        frame(11, 1, b"A:b;", false),
        frame(12, 1, b"B:c;", true),
        frame(13, 17, b"ignored", false),
    ]
    .concat();
    let (mut r, mut buf, pool) = reader(bytes);
    let mut b = ManagedBudget::new(64 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    assert!(matches!(
        r.next_packet_into(&mut buf, deadline()).unwrap(),
        Some(WholeEvent::Packet)
    ));
    assert_eq!(
        append_current(&mut c, &buf, &mut b, scope()).kind(),
        SetupStreamEventKind::Started
    );
    let ptr = c.sequence.pairs()[0].fragment().text_bytes().as_ptr();
    let map = c.sequence.pairs()[0].provenance().pieces().as_ptr();
    let mut unknown = observation(CorePacketSource::new(&buf).unwrap());
    unknown.fields.channel = None;
    unknown.fields.sequence = None;
    unknown.origin.packet_offset = None;
    unknown.raw_csdw = None;
    unknown.text_span = None;
    assert_eq!(
        c.observe_without_packet_info(unknown, &mut b)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Unavailable
    );
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    assert_eq!(
        append_current(&mut c, &buf, &mut b, scope()).kind(),
        SetupStreamEventKind::Joined
    );
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let mut uncertain = scope();
    uncertain.same_reviewed_binding = None;
    assert_eq!(
        append_current(&mut c, &buf, &mut b, uncertain).kind(),
        SetupStreamEventKind::Unavailable
    );
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    assert_eq!(
        c.observe_packet(source, observation(source), &mut b)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Interrupted
    );
    assert_eq!(
        c.witnesses
            .iter()
            .flatten()
            .map(|w| w.changed)
            .collect::<Vec<_>>(),
        [
            [false, true, false],
            [false, false, true],
            [true, false, false]
        ]
    );
    let entries: Vec<_> = c.entries().collect();
    assert_eq!(entries.len(), 5);
    assert!(matches!(entries[1].payload, CorePayload::NoPacketInfo));
    for (entry, seq) in [entries[0], entries[2], entries[3], entries[4]]
        .into_iter()
        .zip([10, 11, 12, 13])
    {
        let CorePayload::Packet(evidence) = &entry.payload else {
            panic!("missing packet info")
        };
        assert_eq!(evidence.packet_facts().sequence(), seq);
        assert_eq!(
            entry.event.observation().origin.packet_offset.unwrap(),
            evidence.info().offset
        );
        assert!(matches!(
            evidence.info().ranges.data_checksum,
            DataChecksumState::Mismatch { .. }
        ));
    }
    assert_eq!(c.sequence.pairs()[0].fragment().text_bytes(), text);
    assert_eq!(c.sequence.pairs()[0].fragment().text_bytes().as_ptr(), ptr);
    assert_eq!(c.sequence.pairs()[0].provenance().pieces().as_ptr(), map);
    assert_eq!(
        c.sequence.pairs()[0].provenance().pieces()[0]
            .source()
            .packet_span
            .start(),
        40
    );
    assert_eq!(c.managed_bytes(), Some(inventory(&c)));
    assert_eq!(b.charged(), inventory(&c));
    buf.clear();
    assert_eq!(pool.stats().unwrap().general_bytes, 0);
    drop(buf);
    drop(r);
    drop(pool);
    assert_eq!(c.entries().count(), 5);
    let charge = c.managed_bytes().unwrap();
    drop(c);
    assert_eq!(b.charged(), charge);
    b.try_release(charge).unwrap();
}
#[test]
fn full_budget_no_text_returns_every_event_with_stable_concrete_core_storage() {
    let bytes = [
        frame(10, 1, b"A:b;", false),
        frame(11, 17, b"ignored", true),
    ]
    .concat();
    let (mut r, mut buf, _) = reader(bytes);
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    append_current(&mut c, &buf, &mut b, scope());
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    b.try_set_limit(b.charged()).unwrap();
    let charge = b.charged();
    let buffers = (
        c.sequence.pairs.as_ptr(),
        c.sequence.pairs.capacity(),
        c.receipts.as_ptr(),
        c.receipts.capacity(),
    );
    let first = c.observe_packet(source, obs, &mut b).unwrap();
    assert_eq!(first.kind(), SetupStreamEventKind::Interrupted);
    for _ in 0..4096 {
        assert_eq!(c.observe_packet(source, obs, &mut b).unwrap(), first);
    }
    assert_eq!(c.witnesses.iter().flatten().count(), 1);
    assert_eq!(b.charged(), charge);
    assert_eq!(
        (
            c.sequence.pairs.as_ptr(),
            c.sequence.pairs.capacity(),
            c.receipts.as_ptr(),
            c.receipts.capacity()
        ),
        buffers
    );
    let mut bad = obs;
    bad.fields.channel = Some(8);
    assert!(c.observe_packet(source, bad, &mut b).is_err()); // Even a would-be OtherChannel must preflight.
    assert_eq!(b.charged(), charge);
    assert_eq!(c.entries().count(), 2);
}

#[derive(PartialEq, Eq)]
struct InfoSnapshot {
    offset: u64,
    header: [u8; 24],
    ranges: irig106_core::PacketRanges,
    secondary: Option<irig106_core::SecondaryIntegrity>,
    recovered: u64,
    admission: irig106_core::AdmissionEvidence,
}
fn info_snapshot(info: &irig106_core::PacketInfo) -> InfoSnapshot {
    InfoSnapshot {
        offset: info.offset,
        header: *info.header.as_bytes(),
        ranges: info.ranges.clone(),
        secondary: info.secondary_integrity,
        recovered: info.recovered_bytes,
        admission: info.admission,
    }
}
#[derive(PartialEq, Eq)]
struct PairSnapshot {
    text: Vec<u8>,
    text_ptr: usize,
    text_cap: usize,
    fragments: Vec<crate::SetupProvenanceFragment>,
    fragment_ptr: usize,
    fragment_cap: usize,
    pieces: Vec<crate::SetupProvenancePiece>,
    piece_ptr: usize,
    piece_cap: usize,
}
#[derive(PartialEq, Eq)]
struct Snapshot {
    charge: usize,
    state: JoinState,
    text_len: usize,
    pair_buffer: (usize, usize),
    entry_buffer: (usize, usize),
    pairs: Vec<PairSnapshot>,
    entries: Vec<(Receipt, Option<InfoSnapshot>)>,
    witnesses: Vec<(usize, [bool; 3])>,
}
fn snapshot(c: &CoreMappedCandidate, b: &ManagedBudget) -> Snapshot {
    Snapshot {
        charge: b.charged(),
        state: c.state,
        text_len: c.sequence.text_len(),
        pair_buffer: (
            c.sequence.pairs.as_ptr() as usize,
            c.sequence.pairs.capacity(),
        ),
        entry_buffer: (c.receipts.as_ptr() as usize, c.receipts.capacity()),
        pairs: c
            .sequence
            .pairs()
            .iter()
            .map(|p| PairSnapshot {
                text: p.fragment().text_bytes().to_vec(),
                text_ptr: p.fragment().text_bytes().as_ptr() as usize,
                text_cap: p.fragment().storage_inventory().text_capacity(),
                fragments: p.provenance().fragments().to_vec(),
                fragment_ptr: p.provenance().fragments().as_ptr() as usize,
                fragment_cap: p.provenance().fragment_capacity(),
                pieces: p.provenance().pieces().to_vec(),
                piece_ptr: p.provenance().pieces().as_ptr() as usize,
                piece_cap: p.provenance().piece_capacity(),
            })
            .collect(),
        entries: c
            .entries()
            .map(|e| {
                (
                    e.receipt,
                    match &e.payload {
                        CorePayload::Packet(p) => Some(info_snapshot(p.info())),
                        CorePayload::NoPacketInfo => None,
                    },
                )
            })
            .collect(),
        witnesses: c
            .witnesses
            .iter()
            .flatten()
            .map(|w| (w.pair_count, w.changed))
            .collect(),
    }
}
#[test]
fn every_core_peak_component_refuses_before_capture_or_heap_builder() {
    let (mut r, mut buf, _) = reader(frame(10, 1, b"A:b;", true));
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let list = source.admit_data_spans(&mut b).unwrap();
    b.try_add(size_of::<[SetupSourcePiece; 2]>()).unwrap();
    let data = list.format1_data().unwrap();
    let (p, n) = pieces(source, &data);
    let input = [SetupProvenanceInput {
        observation: obs,
        text_len: data.text_len(),
        pieces: &p[..n],
    }];
    let prepared = PreparedSetupFragment::new(&data, &input).unwrap();
    let heap = prepared.planned_heap_bytes().unwrap();
    let op = Transition {
        preview: c.state.preview_fragment(obs, scope()),
        scope: Some(scope()),
        source: Some(Source {
            data: &data,
            pieces: &p[..n],
        }),
        heap: Some(heap),
        packet: Some(source),
    };
    let total = heap + size_of::<ProvenancedSetupFragment>() + size_of::<Entry<CorePayload>>();
    let before = snapshot(&c, &b);
    for omitted in [
        data.text_len(),
        heap - data.text_len(),
        size_of::<ProvenancedSetupFragment>(),
        size_of::<Entry<CorePayload>>(),
        size_of::<CorePayload>(),
    ] {
        b.try_set_limit(b.charged() + total - omitted).unwrap();
        let error = c
            .transact(
                op,
                &mut b,
                |_| panic!("capture before complete concrete peak"),
                |_| panic!("heap before complete concrete peak"),
            )
            .unwrap_err();
        assert!(
            matches!(error,AdmissionError::BudgetExhausted{phase:AdmissionPhase::Preflight,requested:Some(n),..} if n==total)
        );
        assert!(snapshot(&c, &b) == before);
    }
    assert!(bytes::<Entry<CorePayload>>(usize::MAX).is_none());
    assert!(plan::<CorePayload>(0, 0, 0, 0, 0, Some(0), Some(usize::MAX)).is_none());
    assert!(plan::<CorePayload>(usize::MAX, usize::MAX, 0, 0, 0, Some(0), Some(0)).is_none());
}
#[test]
fn core_actual_peak_refusal_retry_and_last_prepaid_slots_preserve_payloads() {
    let (mut r, mut buf, _) = reader(
        [
            frame(10, 1, b"A:b;", false),
            frame(11, 1, b"C:d;", true),
            frame(12, 1, b"E:f;", false),
        ]
        .concat(),
    );
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    append_current(&mut c, &buf, &mut b, scope());
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    let list = source.admit_data_spans(&mut b).unwrap();
    let input_charge = list.metadata_bytes() + size_of::<[SetupSourcePiece; 2]>();
    b.try_add(size_of::<[SetupSourcePiece; 2]>()).unwrap();
    let data = list.format1_data().unwrap();
    let (p, n) = pieces(source, &data);
    let input = [SetupProvenanceInput {
        observation: obs,
        text_len: data.text_len(),
        pieces: &p[..n],
    }];
    let heap = PreparedSetupFragment::new(&data, &input)
        .unwrap()
        .planned_heap_bytes();
    let op = Transition {
        preview: c.state.preview_fragment(obs, scope()),
        scope: Some(scope()),
        source: Some(Source {
            data: &data,
            pieces: &p[..n],
        }),
        heap,
        packet: Some(source),
    };
    let planned = plan::<CorePayload>(1, 1, 1, 1, 4, Some(4), heap).unwrap();
    let before = snapshot(&c, &b);
    let actual = std::cell::Cell::new(0);
    let build = |plan: Plan| {
        let pair = PreparedSetupFragment::new(&data, &input)
            .unwrap()
            .build(&data)
            .unwrap();
        let output = Built {
            source: Some(&data),
            pair: Some(pair),
            pairs: slots(plan.pair_slots.map(|n| n + 1))?,
            receipts: slots(plan.receipt_slots.map(|n| n + 1))?,
        };
        actual.set(
            output.pair.as_ref().unwrap().heap_bytes().unwrap()
                + output.pairs.capacity() * size_of::<ProvenancedSetupFragment>()
                + output.receipts.capacity() * size_of::<Entry<CorePayload>>(),
        );
        Ok(output)
    };
    b.try_set_limit(b.charged() + planned.planned).unwrap();
    assert!(
        matches!(c.finish(op,&mut b,build),Err(AdmissionError::BudgetExhausted{phase:AdmissionPhase::ActualCapacity,requested:Some(n),..}) if n==actual.get())
    );
    assert!(snapshot(&c, &b) == before);
    assert_eq!(b.limit(), before.charge + actual.get() - planned.retired); // Final size fits, peak does not.
    b.try_set_limit(before.charge + actual.get()).unwrap();
    c.finish(op, &mut b, build).unwrap();
    assert_eq!(b.charged(), before.charge + actual.get() - planned.retired);
    assert_eq!(b.charged(), inventory(&c) + input_charge);
    assert_eq!(
        c.sequence.pairs[0].fragment().text_bytes().as_ptr() as usize,
        before.pairs[0].text_ptr
    );
    drop(list);
    b.try_release(input_charge).unwrap();
    b.try_set_limit(1 << 20).unwrap();
    let buffers = (
        c.sequence.pairs.as_ptr(),
        c.sequence.pairs.capacity(),
        c.receipts.as_ptr(),
        c.receipts.capacity(),
    );
    assert_eq!((c.sequence.pairs.capacity(), c.receipts.capacity()), (3, 3));
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    append_current(&mut c, &buf, &mut b, scope());
    assert_eq!(
        (
            c.sequence.pairs.as_ptr(),
            c.sequence.pairs.capacity(),
            c.receipts.as_ptr(),
            c.receipts.capacity()
        ),
        buffers
    );
    assert_eq!(
        c.entries()
            .map(|e| match &e.payload {
                CorePayload::Packet(p) => p.packet_facts().sequence(),
                CorePayload::NoPacketInfo => 0,
            })
            .collect::<Vec<_>>(),
        [10, 11, 12]
    );
    assert_eq!(b.charged(), inventory(&c));
}
#[test]
fn substituted_payloads_capture_failure_and_late_allocation_failure_are_atomic() {
    let bytes = [frame(10, 1, b"A:b;", false), frame(11, 1, b"C:d;", true)].concat();
    let (mut r, mut buf, _) = reader(bytes.clone());
    let (mut foreign_reader, mut foreign_buf, _) = reader(bytes);
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    append_current(&mut c, &buf, &mut b, scope());
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    foreign_reader
        .next_packet_into(&mut foreign_buf, deadline())
        .unwrap();
    foreign_reader
        .next_packet_into(&mut foreign_buf, deadline())
        .unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let foreign = CorePacketSource::new(&foreign_buf).unwrap();
    assert!(info_snapshot(source.info()) == info_snapshot(foreign.info()));
    let obs = observation(source);
    let list = source.admit_data_spans(&mut b).unwrap();
    b.try_add(size_of::<[SetupSourcePiece; 2]>()).unwrap();
    let data = list.format1_data().unwrap();
    let (p, n) = pieces(source, &data);
    let input = [SetupProvenanceInput {
        observation: obs,
        text_len: data.text_len(),
        pieces: &p[..n],
    }];
    let op = Transition {
        preview: c.state.preview_fragment(obs, scope()),
        scope: Some(scope()),
        source: Some(Source {
            data: &data,
            pieces: &p[..n],
        }),
        heap: PreparedSetupFragment::new(&data, &input)
            .unwrap()
            .planned_heap_bytes(),
        packet: Some(source),
    };
    let before = snapshot(&c, &b);
    for kind in 0..5 {
        let foreign_view = list.format1_data().unwrap();
        let result = c.transact(
            op,
            &mut b,
            |reserved| match kind {
                0 => <CorePayload as Mode>::capture(Some(foreign), reserved),
                1 => Ok(payload::PendingCore::NoPacketInfo),
                2 => Err(AdmissionError::InconsistentBuild),
                _ => <CorePayload as Mode>::capture(Some(source), reserved),
            },
            |plan| {
                let pair = PreparedSetupFragment::new(&data, &input)
                    .unwrap()
                    .build(&data)
                    .unwrap();
                if kind == 3 {
                    let _pair_slots: Vec<ProvenancedSetupFragment> = slots(plan.pair_slots)?;
                    let error = Vec::<Entry<CorePayload>>::new()
                        .try_reserve_exact(usize::MAX)
                        .unwrap_err();
                    return Err(AdmissionError::Allocation(error));
                }
                built_for(
                    plan,
                    Some(pair),
                    Some(if kind == 4 { &foreign_view } else { &data }),
                )
            },
        );
        assert!(result.is_err(), "kind={kind}");
        assert!(snapshot(&c, &b) == before);
    }
    let mut unknown = obs;
    unknown.fields.channel = None;
    unknown.origin.packet_offset = None;
    let no_source = Transition {
        preview: c.state.preview_intervening(unknown),
        scope: None,
        source: None,
        heap: Some(0),
        packet: None,
    };
    assert!(
        c.transact(
            no_source,
            &mut b,
            |reserved| <CorePayload as Mode>::capture(Some(source), reserved),
            |_| panic!("no-text heap")
        )
        .is_err()
    );
    assert!(snapshot(&c, &b) == before);
    let missing_packet = Transition { packet: None, ..op };
    assert!(
        c.transact(
            missing_packet,
            &mut b,
            |_| panic!("source-less text capture"),
            |_| panic!("source-less text heap")
        )
        .is_err()
    );
    assert!(snapshot(&c, &b) == before);
}
#[test]
fn core_data_association_refuses_foreign_bytes_spans_prefix_bounds_and_labels() {
    let (mut r, mut buf, _) = reader(frame(10, 1, b"A:b;", true));
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let list = source.admit_data_spans(&mut b).unwrap();
    b.try_add(size_of::<[SetupSourcePiece; 2]>()).unwrap();
    let data = list.format1_data().unwrap();
    let (p, n) = pieces(source, &data);
    let before = snapshot(&c, &b);
    let foreign_bytes = b"\x0e\0\0\0A:b;";
    let foreign_spans: &[&[u8]] = &[foreign_bytes];
    let foreign = Format1Data::new(foreign_spans).unwrap();
    for kind in 0..8 {
        let mut bad_obs = obs;
        let mut bad_p = p;
        if kind == 1 {
            bad_obs.raw_csdw = None;
        }
        if kind == 2 {
            bad_obs.raw_csdw = Some([0; 4]);
        }
        if kind == 3 {
            bad_obs.text_span = None;
        }
        if kind == 4 {
            bad_obs.text_span = Span::new(41, 4, 80);
        }
        if kind == 5 {
            bad_p[0].block = Some(1);
        }
        if kind == 6 {
            bad_p[0].packet_span = Span::new(41, 4, 80).unwrap();
        }
        let pieces = if kind == 7 { &bad_p[..0] } else { &bad_p[..n] };
        assert!(
            c.append_packet(
                source,
                bad_obs,
                scope(),
                if kind == 0 { &foreign } else { &data },
                pieces,
                &mut b
            )
            .is_err(),
            "kind={kind}"
        );
        assert!(snapshot(&c, &b) == before);
    }
}
#[test]
fn empty_core_pairs_keep_some_payload_and_none_or_exact_empty_text_span() {
    let (mut r, mut buf, _) = reader([frame(255, 1, b"", false), frame(0, 1, b"", true)].concat());
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    for i in 0..2 {
        r.next_packet_into(&mut buf, deadline()).unwrap();
        let source = CorePacketSource::new(&buf).unwrap();
        let mut obs = observation(source);
        if i == 1 {
            obs.text_span = None;
        }
        let list = source.admit_data_spans(&mut b).unwrap();
        let charge = list.metadata_bytes() + size_of::<[SetupSourcePiece; 2]>();
        b.try_add(size_of::<[SetupSourcePiece; 2]>()).unwrap();
        let data = list.format1_data().unwrap();
        let (p, n) = pieces(source, &data);
        assert_eq!(n, 0);
        let event = c
            .append_packet(source, obs, scope(), &data, &p[..n], &mut b)
            .unwrap();
        assert_eq!(
            event.kind(),
            if i == 0 {
                SetupStreamEventKind::Started
            } else {
                SetupStreamEventKind::Joined
            }
        );
        drop(list);
        b.try_release(charge).unwrap();
        if i == 0 {
            let mut unknown = obs;
            unknown.fields.channel = None;
            unknown.origin.packet_offset = None;
            c.observe_without_packet_info(unknown, &mut b).unwrap();
        }
        buf.clear();
    }
    assert_eq!(c.sequence.text_len(), 0);
    assert_eq!(c.sequence.pairs().len(), 2);
    assert_eq!(
        c.entries().map(|e| e.pair_ordinal).collect::<Vec<_>>(),
        [Some(0), None, Some(1)]
    );
    assert_eq!(
        c.entries().map(|e| (e.before, e.after)).collect::<Vec<_>>(),
        [(0, 0), (0, 0), (0, 0)]
    );
    assert_eq!(b.charged(), inventory(&c));
}

#[test]
fn unretained_core_events_never_reach_capture_or_heap_build() {
    let bytes = [frame(10, 1, b"A:b;", false), frame(11, 17, b"x", false)].concat();
    let (mut r, mut buf, _) = reader(bytes);
    let mut b = ManagedBudget::new(1 << 20);
    let mut stopped = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let mut prestart = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let mut other = CoreMappedCandidate::admit_core(8, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    append_current(&mut stopped, &buf, &mut b, scope());
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let obs = observation(packet);
    stopped.observe_packet(packet, obs, &mut b).unwrap();
    b.try_set_limit(b.charged()).unwrap();
    for c in [&mut stopped, &mut prestart, &mut other] {
        let before = snapshot(c, &b);
        for _ in 0..256 {
            let preview = c.state.preview_intervening(obs);
            let expected = preview.event();
            let event = c
                .transact(
                    Transition {
                        preview,
                        scope: None,
                        source: None,
                        heap: None,
                        packet: Some(packet),
                    },
                    &mut b,
                    |_| panic!("unretained event must not capture evidence"),
                    |_| panic!("unretained event must not build heap"),
                )
                .unwrap();
            assert_eq!(event, expected);
        }
        assert!(snapshot(c, &b) == before);
    }
}

#[test]
fn two_span_core_piece_boundaries_and_exact_count_are_source_bound() {
    let (mut r, mut buf, _) = reader(frame(10, 1, &vec![b'x'; BLOCK_BYTES + 17], false));
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    let mut b = ManagedBudget::new(1 << 22);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let list = source.admit_data_spans(&mut b).unwrap();
    // This external test input includes the extra descriptor being rejected.
    b.try_add(size_of::<[SetupSourcePiece; 3]>()).unwrap();
    let data = list.format1_data().unwrap();
    let (aligned, count) = pieces(source, &data);
    assert_eq!(count, 2);
    assert_eq!(data.text_spans().count(), 2);
    assert!(aligned[1].packet_span.len() > 1);
    let bound = source.packet_facts().packet_length() as usize;
    let end = source.info().ranges.data.end as usize;
    let mut bad = [aligned[0], aligned[1], aligned[1]];
    let before = snapshot(&c, &b);
    for kind in 0..3 {
        bad[..2].copy_from_slice(&aligned);
        let requested = match kind {
            0 => {
                // Same contiguous extent and total, but the split crosses the
                // original core DATA-span boundary by one byte.
                let first = aligned[0].packet_span;
                let second = aligned[1].packet_span;
                bad[0].packet_span = Span::new(first.start(), first.len() + 1, bound).unwrap();
                bad[1].packet_span =
                    Span::new(second.start() + 1, second.len() - 1, bound).unwrap();
                assert_eq!(
                    bad[0].packet_span.start() + bad[0].packet_span.len(),
                    bad[1].packet_span.start()
                );
                assert_eq!(bad[1].packet_span.start() + bad[1].packet_span.len(), end);
                &bad[..2]
            }
            1 => {
                bad[2] = SetupSourcePiece {
                    packet_span: Span::new(end, 0, bound).unwrap(),
                    block: None,
                };
                &bad[..3]
            }
            _ => &bad[..1],
        };
        assert!(
            matches!(
                c.append_packet(source, obs, scope(), &data, requested, &mut b),
                Err(AdmissionError::InconsistentBuild)
            ),
            "piece geometry case {kind} must refuse"
        );
        assert!(snapshot(&c, &b) == before, "piece geometry case {kind}");
    }
    // The original span-aligned descriptors remain usable after every refusal.
    assert_eq!(
        c.append_packet(source, obs, scope(), &data, &aligned, &mut b)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Started
    );
    assert_eq!(c.sequence.pairs().len(), 1);
    assert_eq!(c.entries().count(), 1);
}

// Test-only temporary owner. This manually drives the new staging seams;
// it is not the future production E3b input-preparation entrypoint.
struct StageInputs<'p> {
    spans: Vec<&'p [u8]>,
    pieces: Vec<SetupSourcePiece>,
}
fn stage_plan(c: &CoreMappedCandidate, packet: CorePacketSource<'_>) -> (Plan, usize) {
    let d = packet.data_spans().count();
    let mut skip = 4;
    let p = packet
        .data_spans()
        .filter(|s| {
            let n = skip.min(s.len());
            skip -= n;
            s.len() > n
        })
        .count();
    let text = packet.packet_facts().data_length() as usize - 4;
    let heap = crate::setup_provenance::heap_bytes_for_counts(1, p).unwrap() + text;
    let plan = plan::<CorePayload>(
        c.sequence.pairs.len(),
        c.sequence.pairs.capacity(),
        c.receipts.len(),
        c.receipts.capacity(),
        c.sequence.text_len,
        Some(text),
        Some(heap),
    )
    .unwrap();
    let temporary =
        size_of::<StageInputs<'_>>() + d * size_of::<&[u8]>() + p * size_of::<SetupSourcePiece>();
    (plan, temporary)
}
fn stage_core_text<'p>(
    c: &CoreMappedCandidate,
    packet: CorePacketSource<'p>,
    reserved: &BudgetReservation<'_>,
    spare: usize,
) -> Result<ValidatedText<'p, CorePayload>, AdmissionError> {
    let (p, _) = stage_plan(c, packet);
    let mut inputs = StageInputs {
        spans: Vec::new(),
        pieces: Vec::new(),
    };
    inputs
        .spans
        .try_reserve_exact(packet.data_spans().count() + spare)
        .map_err(AdmissionError::Allocation)?;
    inputs.spans.extend(packet.data_spans());
    let data = Format1Data::new(&inputs.spans).unwrap();
    inputs
        .pieces
        .try_reserve_exact(data.text_spans().count() + spare)
        .map_err(AdmissionError::Allocation)?;
    let mut offset = packet.info().ranges.data.start as usize + 4;
    for s in data.text_spans() {
        inputs.pieces.push(SetupSourcePiece {
            packet_span: Span::new(
                offset,
                s.len(),
                packet.packet_facts().packet_length() as usize,
            )
            .unwrap(),
            block: None,
        });
        offset += s.len();
    }
    let observation = observation(packet);
    let input = [SetupProvenanceInput {
        observation,
        text_len: data.text_len(),
        pieces: &inputs.pieces,
    }];
    let prepared = PreparedSetupFragment::new(&data, &input).unwrap();
    // The actual preparation agrees with the independently counted heap shape.
    let counted = crate::setup_provenance::heap_bytes_for_counts(1, inputs.pieces.len()).unwrap()
        + data.text_len();
    assert_eq!(prepared.planned_heap_bytes(), Some(counted));
    let op = Transition {
        preview: c.state.preview_fragment(observation, scope()),
        scope: Some(scope()),
        source: Some(Source {
            data: &data,
            pieces: &inputs.pieces,
        }),
        heap: Some(counted),
        packet: Some(packet),
    };
    let pending = CorePayload::capture(Some(packet), reserved)?;
    let pair = prepared.build(&data).map_err(AdmissionError::Pair)?;
    let built = built_for(p, Some(pair), Some(&data))?;
    let ready = c.validate_text_build(op, p, pending, built, reserved)?;
    let temporary = size_of::<StageInputs<'_>>()
        + inputs.spans.capacity() * size_of::<&[u8]>()
        + inputs.pieces.capacity() * size_of::<SetupSourcePiece>();
    ready.check_peak(reserved, temporary)?;
    // Returning proves ready borrows neither inputs, data nor input descriptors.
    Ok(ready)
}

#[test]
fn staged_core_build_releases_temporary_views_before_one_retained_commit() {
    let (mut r, mut buf, pool) = reader(frame(10, 1, &vec![b'x'; BLOCK_BYTES + 17], true));
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let before = b.charged();
    let (plan, temporary) = stage_plan(&c, packet);
    let reserved = b.reserve(plan.planned + temporary).unwrap();
    let ready = stage_core_text(&c, packet, &reserved, 8).unwrap();
    assert_eq!(c.sequence.pairs().len(), 0);
    assert_eq!(c.entries().count(), 0);
    assert!(c.state.first().is_none());
    assert_eq!(reserved.before_state().1, before);
    assert!(matches!(
        ready.check_peak(&reserved, usize::MAX),
        Err(AdmissionError::BudgetExhausted {
            phase: AdmissionPhase::ActualCapacity,
            overflowed: true,
            ..
        })
    ));
    let actual = ready.actual;
    assert_eq!(
        c.commit_text(ready, reserved).unwrap().kind(),
        SetupStreamEventKind::Started
    );
    assert_eq!(b.charged(), before + actual - plan.retired);
    assert_eq!(b.charged(), inventory(&c));
    buf.clear();
    drop(buf);
    drop(r);
    drop(pool);
    assert_eq!(
        c.sequence.pairs()[0].fragment().text_bytes().len(),
        BLOCK_BYTES + 17
    );
    assert!(
        matches!(&c.entries().next().unwrap().payload, CorePayload::Packet(info) if info.packet_facts().sequence() == 10)
    );
}

#[test]
fn staged_temporary_actual_peak_refuses_before_retirement_and_retries_exactly() {
    let (mut r, mut buf, _) =
        reader([frame(10, 1, b"A:b;", false), frame(11, 1, b"C:d;", false)].concat());
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    append_current(&mut c, &buf, &mut b, scope());
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let (plan, temporary) = stage_plan(&c, packet);
    assert!(plan.retired > 0);
    b.try_set_limit(b.charged() + plan.planned + temporary)
        .unwrap();
    let before = snapshot(&c, &b);
    let result = (|| {
        let reserved = b.reserve(plan.planned + temporary).unwrap();
        let ready = stage_core_text(&c, packet, &reserved, 1)?;
        c.commit_text(ready, reserved)
    })();
    assert!(matches!(
        result,
        Err(AdmissionError::BudgetExhausted {
            phase: AdmissionPhase::ActualCapacity,
            overflowed: false,
            ..
        })
    ));
    assert!(snapshot(&c, &b) == before);
    b.try_set_limit(1 << 24).unwrap();
    let reserved = b.reserve(plan.planned + temporary).unwrap();
    let ready = stage_core_text(&c, packet, &reserved, 1).unwrap();
    c.commit_text(ready, reserved).unwrap();
    assert_eq!(b.charged(), inventory(&c));
    assert_eq!(c.entries().count(), 2);
}

#[test]
fn staged_commit_rechecks_original_core_receiver_after_input_views_are_gone() {
    let bytes = frame(10, 1, b"A:b;", false);
    let (mut r, mut buf, _) = reader(bytes.clone());
    let (mut other_r, mut other_buf, _) = reader(bytes);
    r.next_packet_into(&mut buf, deadline()).unwrap();
    other_r
        .next_packet_into(&mut other_buf, deadline())
        .unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let foreign = CorePacketSource::new(&other_buf).unwrap();
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let before = snapshot(&c, &b);
    let (plan, temporary) = stage_plan(&c, packet);
    let reserved = b.reserve(plan.planned + temporary).unwrap();
    let mut ready = stage_core_text(&c, packet, &reserved, 0).unwrap();
    ready.packet = Some(foreign);
    assert!(matches!(
        c.commit_text(ready, reserved),
        Err(AdmissionError::InconsistentBuild)
    ));
    assert!(snapshot(&c, &b) == before);
}

#[test]
fn atomic_core_inputs_match_prepared_path_and_retain_only_final_inventory() {
    for text in [vec![], b"A:b;".to_vec(), vec![b'x'; BLOCK_BYTES + 17]] {
        for secondary in [false, true] {
            let bytes = [
                frame(10, 1, &text, secondary),
                frame(11, 1, b"", false),
                frame(12, 1, b"C:d;", true),
                frame(13, 17, b"event", false),
            ]
            .concat();
            let (mut r, mut buf, pool) = reader(bytes);
            let mut a = ManagedBudget::new(1 << 24);
            let mut b = ManagedBudget::new(1 << 24);
            let mut atomic = CoreMappedCandidate::admit_core(7, &mut a).unwrap();
            let mut prepared = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
            for ordinal in 0..4 {
                r.next_packet_into(&mut buf, deadline()).unwrap();
                let packet = CorePacketSource::new(&buf).unwrap();
                let obs = observation(packet);
                let s = if ordinal == 2 {
                    SetupJoinScope {
                        same_reviewed_binding: None,
                        ..scope()
                    }
                } else {
                    scope()
                };
                let expected = if ordinal == 3 {
                    prepared.observe_packet(packet, obs, &mut b).unwrap()
                } else {
                    append_current(&mut prepared, &buf, &mut b, s)
                };
                let actual = if ordinal == 3 {
                    atomic.observe_packet(packet, obs, &mut a).unwrap()
                } else {
                    atomic.append_core_packet(packet, obs, s, &mut a).unwrap()
                };
                assert_eq!(actual, expected);
                if ordinal == 0 {
                    let mut unknown = obs;
                    unknown.fields.channel = None;
                    unknown.origin.packet_offset = None;
                    assert_eq!(
                        atomic.observe_without_packet_info(unknown, &mut a).unwrap(),
                        prepared
                            .observe_without_packet_info(unknown, &mut b)
                            .unwrap()
                    );
                }
                assert!(atomic.state == prepared.state);
                for (x, y) in atomic.entries().zip(prepared.entries()) {
                    assert_eq!(x.receipt, y.receipt);
                    match (&x.payload, &y.payload) {
                        (CorePayload::Packet(x), CorePayload::Packet(y)) => {
                            assert!(info_snapshot(x.info()) == info_snapshot(y.info()))
                        }
                        (CorePayload::NoPacketInfo, CorePayload::NoPacketInfo) => (),
                        _ => panic!("payload availability changed"),
                    }
                }
                assert_eq!(atomic.entries().count(), prepared.entries().count());
                for (x, y) in atomic
                    .sequence
                    .pairs()
                    .iter()
                    .zip(prepared.sequence.pairs())
                {
                    assert_eq!(x.fragment().text_bytes(), y.fragment().text_bytes());
                    assert_eq!(x.provenance().fragments(), y.provenance().fragments());
                    assert_eq!(x.provenance().pieces(), y.provenance().pieces());
                }
                assert_eq!(a.charged(), inventory(&atomic));
                assert_eq!(b.charged(), inventory(&prepared));
                assert_eq!(a.charged(), b.charged());
                buf.clear();
                assert_eq!(buf.credits().pinned_capacity_bytes, 0);
            }
            drop(buf);
            drop(r);
            drop(pool);
            assert_eq!(atomic.entries().count(), prepared.entries().count());
            assert_eq!(a.charged(), inventory(&atomic));
        }
    }
}

#[test]
fn atomic_inputs_require_every_peak_component_before_temporary_builders() {
    use super::inputs::{InputCounts, TemporaryInputs};
    let (mut r, mut buf, _) = reader(frame(10, 1, b"A:b;", true));
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let obs = observation(packet);
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let counts = InputCounts::count(packet, obs, (b.limit(), b.charged())).unwrap();
    let p = plan::<CorePayload>(0, 0, 0, 0, 0, Some(4), counts.heap()).unwrap();
    let temporary = counts.temporary().unwrap();
    let total = p.planned + temporary;
    for component in [
        size_of::<TemporaryInputs<'_>>(),
        size_of::<&[u8]>(),
        size_of::<SetupSourcePiece>(),
        4,
        crate::setup_provenance::heap_bytes_for_counts(1, 1).unwrap(),
        size_of::<ProvenancedSetupFragment>(),
        size_of::<Entry<CorePayload>>(),
    ] {
        b.try_set_limit(b.charged() + total - component).unwrap();
        let before = snapshot(&c, &b);
        assert!(matches!(c.append_core_with(packet, obs, scope(), &mut b,
            |_, _, _| panic!("temporary build before complete peak"),
            |_| panic!("retained slots before complete peak")),
            Err(AdmissionError::BudgetExhausted { phase: AdmissionPhase::Preflight, requested: Some(n), .. }) if n == total));
        assert!(snapshot(&c, &b) == before);
    }
}

#[test]
fn atomic_in_validation_geometry_rejects_contiguous_wrong_split_and_foreign_text() {
    use super::inputs::TemporaryInputs;
    let bytes = frame(10, 1, &vec![b'x'; BLOCK_BYTES + 17], false);
    let (mut r, mut buf, _) = reader(bytes.clone());
    let (mut other_r, mut other_buf, _) = reader(bytes);
    r.next_packet_into(&mut buf, deadline()).unwrap();
    other_r
        .next_packet_into(&mut other_buf, deadline())
        .unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let foreign = CorePacketSource::new(&other_buf).unwrap();
    let obs = observation(packet);
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    for kind in 0..4 {
        let before = snapshot(&c, &b);
        let result = c.append_core_with(
            packet,
            obs,
            scope(),
            &mut b,
            |packet, counts, reserved| {
                let mut inputs = TemporaryInputs::build(
                    if kind == 1 { foreign } else { packet },
                    counts,
                    reserved,
                )?;
                assert_eq!(inputs.pieces.len(), 2);
                if kind == 0 {
                    let x = inputs.pieces[0].packet_span;
                    let y = inputs.pieces[1].packet_span;
                    let bound = packet.packet_facts().packet_length() as usize;
                    inputs.pieces[0].packet_span =
                        Span::new(x.start(), x.len() + 1, bound).unwrap();
                    inputs.pieces[1].packet_span =
                        Span::new(y.start() + 1, y.len() - 1, bound).unwrap();
                    // Geometry is contiguous with the correct total/count. Only
                    // in-validation association to ORIGINAL span boundaries rejects.
                }
                if kind == 2 {
                    inputs.pieces.pop();
                }
                if kind == 3 {
                    let end = packet.info().ranges.data.end as usize;
                    inputs.pieces.push(SetupSourcePiece {
                        packet_span: Span::new(
                            end,
                            0,
                            packet.packet_facts().packet_length() as usize,
                        )
                        .unwrap(),
                        block: None,
                    });
                }
                Ok(inputs)
            },
            inputs::default_buffers,
        );
        assert!(
            matches!(result, Err(AdmissionError::InconsistentBuild)),
            "kind={kind}: {result:?}"
        );
        assert!(snapshot(&c, &b) == before);
    }
    assert_eq!(
        c.append_core_packet(packet, obs, scope(), &mut b)
            .unwrap()
            .kind(),
        SetupStreamEventKind::Started
    );
}

#[test]
fn atomic_nontext_routing_never_prepares_inputs_even_at_zero_headroom() {
    let (mut r, mut buf, _) =
        reader([frame(10, 1, b"A:b;", false), frame(11, 17, b"event", true)].concat());
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let mut prestart = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    let mut other = CoreMappedCandidate::admit_core(8, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    c.append_core_packet(source, observation(source), scope(), &mut b)
        .unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let obs = observation(packet);
    b.try_set_limit(b.charged()).unwrap();
    let charge = b.charged();
    for candidate in [&mut c, &mut prestart, &mut other] {
        for _ in 0..1024 {
            candidate
                .append_core_with(
                    packet,
                    obs,
                    scope(),
                    &mut b,
                    |_, _, _| panic!("no-text route built temporary inputs"),
                    |_| panic!("no-text route built retained slots"),
                )
                .unwrap();
        }
    }
    assert_eq!(b.charged(), charge);
    assert_eq!(c.witnesses.iter().flatten().count(), 1);
    assert_eq!(prestart.entries().count(), 0);
    assert_eq!(other.entries().count(), 0);
}

#[test]
fn atomic_temporary_spare_capacities_and_late_slot_failures_roll_back_prior_owner() {
    use super::inputs::{InputCounts, TemporaryInputs};
    let (mut r, mut buf, _) =
        reader([frame(10, 1, b"A:b;", false), frame(11, 1, b"C:d;", true)].concat());
    let mut b = ManagedBudget::new(1 << 22);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    c.append_core_packet(packet, observation(packet), scope(), &mut b)
        .unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let obs = observation(packet);
    let counts = InputCounts::count(packet, obs, (b.limit(), b.charged())).unwrap();
    let planned = plan::<CorePayload>(
        c.sequence.pairs.len(),
        c.sequence.pairs.capacity(),
        c.receipts.len(),
        c.receipts.capacity(),
        c.sequence.text_len(),
        Some(4),
        counts.heap(),
    )
    .unwrap();
    let peak = planned.planned + counts.temporary().unwrap();
    for kind in 0..2 {
        b.try_set_limit(b.charged() + peak).unwrap();
        let before = snapshot(&c, &b);
        let result = c.append_core_with(
            packet,
            obs,
            scope(),
            &mut b,
            |p, n, r| {
                let mut temp = TemporaryInputs::build(p, n, r)?;
                if kind == 0 {
                    temp.spans.try_reserve_exact(temp.spans.capacity()).unwrap();
                } else {
                    temp.pieces
                        .try_reserve_exact(temp.pieces.capacity())
                        .unwrap();
                }
                Ok(temp)
            },
            inputs::default_buffers,
        );
        assert!(
            matches!(
                result,
                Err(AdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::ActualCapacity,
                    ..
                })
            ),
            "kind {kind}: {result:?}"
        );
        assert!(snapshot(&c, &b) == before);
    }
    b.try_set_limit(1 << 22).unwrap();
    for kind in 0..4 {
        let before = snapshot(&c, &b);
        let result = c.append_core_with(
            packet,
            obs,
            scope(),
            &mut b,
            |p, n, r| {
                if kind == 0 {
                    let mut bad: Vec<&[u8]> = Vec::new();
                    return Err(AdmissionError::Allocation(
                        bad.try_reserve_exact(usize::MAX).unwrap_err(),
                    ));
                }
                if kind == 1 {
                    let spans: Vec<_> = p.data_spans().collect();
                    let mut bad: Vec<SetupSourcePiece> = Vec::new();
                    let error = bad.try_reserve_exact(usize::MAX).unwrap_err();
                    assert!(!spans.is_empty());
                    return Err(AdmissionError::Allocation(error));
                }
                TemporaryInputs::build(p, n, r)
            },
            |p| {
                let pairs: Vec<ProvenancedSetupFragment> = if kind == 2 {
                    let mut bad: Vec<ProvenancedSetupFragment> = Vec::new();
                    return Err(AdmissionError::Allocation(
                        bad.try_reserve_exact(usize::MAX).unwrap_err(),
                    ));
                } else {
                    slots(p.pair_slots)?
                };
                let mut bad: Vec<Entry<CorePayload>> = Vec::new();
                let error = bad.try_reserve_exact(usize::MAX).unwrap_err();
                assert!(pairs.capacity() > 0);
                Err(AdmissionError::Allocation(error))
            },
        );
        assert!(
            matches!(result, Err(AdmissionError::Allocation(_))),
            "kind {kind}: {result:?}"
        );
        assert!(snapshot(&c, &b) == before);
    }
    let event = c
        .append_core_with(
            packet,
            obs,
            scope(),
            &mut b,
            |p, n, r| {
                let mut temp = TemporaryInputs::build(p, n, r)?;
                temp.spans.try_reserve_exact(8).unwrap();
                temp.pieces.try_reserve_exact(8).unwrap();
                Ok(temp)
            },
            |p| {
                Ok((
                    slots(p.pair_slots.map(|n| n + 1))?,
                    slots(p.receipt_slots.map(|n| n + 1))?,
                ))
            },
        )
        .unwrap();
    assert_eq!(event.kind(), SetupStreamEventKind::Joined);
    assert_eq!(c.entries().count(), 2);
    assert_eq!(b.charged(), inventory(&c));
    let charge = c.managed_bytes().unwrap();
    drop(c);
    assert_eq!(b.charged(), charge);
    b.try_release(charge).unwrap();
    assert_eq!(b.charged(), 0);
}

#[test]
fn atomic_header_and_short_data_refuse_before_any_builder_or_state_change() {
    let (mut r, mut buf, _) = reader(frame(10, 1, b"A:b;", false));
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let obs = observation(packet);
    let mut b = ManagedBudget::new(1 << 20);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    for kind in 0..6 {
        let mut bad = obs;
        match kind {
            0 => bad.fields.sequence = None,
            1 => bad.origin.packet_offset = None,
            2 => bad.raw_csdw = None,
            3 => bad.raw_csdw = Some([0; 4]),
            4 => bad.text_span = None,
            _ => bad.text_span = Span::new(29, 3, 32),
        }
        let before = snapshot(&c, &b);
        assert!(matches!(
            c.append_core_with(
                packet,
                bad,
                scope(),
                &mut b,
                |_, _, _| panic!("invalid source reached temporary builder"),
                |_| panic!("invalid source reached slots")
            ),
            Err(AdmissionError::InconsistentBuild)
        ));
        assert!(snapshot(&c, &b) == before);
    }
    let mut short = frame(10, 1, b"", false);
    short.truncate(28);
    short[4..8].copy_from_slice(&28u32.to_le_bytes());
    short[8..12].copy_from_slice(&3u32.to_le_bytes());
    let sum = short[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    short[22..24].copy_from_slice(&sum.to_le_bytes());
    let (mut r, mut short_buf, _) = reader(short);
    r.next_packet_into(&mut short_buf, deadline()).unwrap();
    let source = CorePacketSource::new(&short_buf).unwrap();
    let mut short_obs = obs;
    short_obs.text_span = None;
    let before = snapshot(&c, &b);
    assert!(matches!(
        c.append_core_with(
            source,
            short_obs,
            scope(),
            &mut b,
            |_, _, _| panic!("short DATA built inputs"),
            |_| panic!("short DATA built slots")
        ),
        Err(AdmissionError::Data(crate::Format1DataError::ShortData {
            len: 3
        }))
    ));
    assert!(snapshot(&c, &b) == before);
}

#[test]
fn atomic_core_inputs_have_no_two_span_limit_and_keep_old_body_maps_on_growth() {
    let text: Vec<u8> = (0..2 * BLOCK_BYTES + 17).map(|n| (n % 251) as u8).collect();
    let (mut r, mut buf, pool) =
        reader([frame(10, 1, &text, true), frame(11, 1, b"", false)].concat());
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = CoreMappedCandidate::admit_core(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    assert!(packet.data_spans().count() >= 3);
    c.append_core_packet(packet, observation(packet), scope(), &mut b)
        .unwrap();
    assert_eq!(c.sequence.pairs()[0].fragment().text_bytes(), text);
    assert!(c.sequence.pairs()[0].provenance().pieces().len() >= 3);
    let pointers = (
        c.sequence.pairs()[0].fragment().text_bytes().as_ptr(),
        c.sequence.pairs()[0].provenance().pieces().as_ptr(),
        c.sequence.pairs()[0].provenance().fragments().as_ptr(),
    );
    buf.clear();
    assert_eq!(buf.credits().pinned_capacity_bytes, 0);
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    c.append_core_packet(packet, observation(packet), scope(), &mut b)
        .unwrap();
    assert_eq!(
        pointers,
        (
            c.sequence.pairs()[0].fragment().text_bytes().as_ptr(),
            c.sequence.pairs()[0].provenance().pieces().as_ptr(),
            c.sequence.pairs()[0].provenance().fragments().as_ptr()
        )
    );
    buf.clear();
    drop(buf);
    drop(r);
    drop(pool);
    assert_eq!(c.sequence.pairs()[0].fragment().text_bytes(), text);
    assert_eq!(c.entries().count(), 2);
    assert_eq!(c.sequence.pairs()[1].provenance().pieces().len(), 0);
    assert_eq!(b.charged(), inventory(&c));
}

#[test]
fn host_summary_is_paid_before_admission_and_both_legacy_layouts_stay_fixed() {
    use super::summary::{HostCandidate, HostPayload};
    #[allow(dead_code)]
    struct OldCoreEntry {
        receipt: Receipt,
        payload: CorePayload,
    }
    #[allow(dead_code)]
    struct OldCoreWitness {
        entry: OldCoreEntry,
        pair_count: usize,
        changed: [bool; 3],
    }
    #[allow(dead_code)]
    struct OldCoreCandidate {
        state: JoinState,
        sequence: OwnedSetupSequence,
        receipts: Vec<OldCoreEntry>,
        witnesses: [Option<OldCoreWitness>; 3],
    }
    assert_eq!(size_of::<Entry<CorePayload>>(), size_of::<OldCoreEntry>());
    assert_eq!(
        size_of::<CoreMappedCandidate>(),
        size_of::<OldCoreCandidate>()
    );
    assert!(size_of::<HostCandidate>() > size_of::<CoreMappedCandidate>());
    assert!(size_of::<Entry<HostPayload>>() > size_of::<Entry<CorePayload>>());
    let mut b = ManagedBudget::new(size_of::<HostCandidate>() - 1);
    assert!(HostCandidate::admit_host(7, &mut b).is_err());
    assert_eq!(b.charged(), 0);
    b.try_set_limit(size_of::<HostCandidate>()).unwrap();
    let c = HostCandidate::admit_host(7, &mut b).unwrap();
    assert_eq!(c.managed_bytes(), Some(size_of::<HostCandidate>()));
    assert_eq!(b.charged(), size_of::<HostCandidate>());
    assert_eq!(c.text_summaries().count(), 0);
    println!(
        "host summary pointer_bits={} inline={}",
        usize::BITS,
        size_of::<HostCandidate>()
    );
}

#[test]
fn host_summary_intervals_keep_prestart_empty_pairs_full_witnesses_and_original_events() {
    use super::summary::{HostCandidate, LossClass as L, OrdinaryClass as O};
    let (mut r, mut buf, _) = reader(
        [
            frame(9, 17, b"before", false),
            frame(10, 1, b"A:b;", true),
            frame(11, 1, b"", false),
            frame(12, 1, b"C:d;", false),
            frame(13, 17, b"stop", false),
        ]
        .concat(),
    );
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = HostCandidate::admit_host(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    let first = c.observe_packet(source, obs, &mut b).unwrap();
    assert_eq!(first.observation(), obs);
    assert_eq!(c.pending_summary.ordinary(O::PreStart).count(), Some(1));
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    c.append_core_packet(source, obs, scope(), &mut b).unwrap();
    b.try_set_limit(b.charged()).unwrap();
    let mut unknown = obs;
    unknown.fields.channel = None;
    unknown.origin.packet_offset = Some(0);
    c.observe_without_packet_info(unknown, &mut b).unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    b.try_set_limit(1 << 24).unwrap();
    c.append_core_packet(source, obs, scope(), &mut b).unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    b.try_set_limit(b.charged()).unwrap();
    let unavailable = SetupJoinScope {
        same_reviewed_binding: None,
        ..scope()
    };
    c.append_core_packet(source, obs, unavailable, &mut b)
        .unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let obs = observation(source);
    let stop = c.observe_packet(source, obs, &mut b).unwrap();
    assert_eq!(stop.observation(), obs);
    let charge = b.charged();
    b.try_set_limit(charge).unwrap();
    let pointers = (
        c.sequence.pairs.as_ptr(),
        c.sequence.pairs.capacity(),
        c.receipts.as_ptr(),
        c.receipts.capacity(),
    );
    for _ in 0..4096 {
        assert_eq!(c.observe_packet(source, obs, &mut b).unwrap(), stop);
    }
    assert_eq!(b.charged(), charge);
    assert_eq!(
        pointers,
        (
            c.sequence.pairs.as_ptr(),
            c.sequence.pairs.capacity(),
            c.receipts.as_ptr(),
            c.receipts.capacity()
        )
    );
    let views: Vec<_> = c.text_summaries().collect();
    assert_eq!(views.len(), 2);
    assert_eq!(views[0].receipt().pair_ordinal, Some(0));
    assert_eq!(views[1].receipt().pair_ordinal, Some(1));
    assert_eq!(views[0].summary().ordinary(O::PreStart).count(), Some(1));
    assert_eq!(views[1].summary().ordinary(O::PreStart).count(), Some(0));
    assert_eq!(
        views[0].summary().ordinary(O::UnknownChannel).count(),
        Some(1)
    );
    assert_eq!(
        views[0].summary().loss(L::UnreadableChannel).count(),
        Some(1)
    );
    assert_eq!(
        views[0]
            .summary()
            .loss(L::UnreadableChannel)
            .first()
            .unwrap()
            .packet_offset,
        Some(0)
    );
    assert_eq!(views[1].summary().ordinary(O::PostStop).count(), Some(4096));
    assert_eq!(views[0].witnesses().count(), 1);
    assert_eq!(views[1].witnesses().count(), 2);
    assert_eq!(
        views[0]
            .witnesses()
            .next()
            .unwrap()
            .receipt
            .event
            .observation(),
        unknown
    );
    assert!(matches!(
        &views[0].witnesses().next().unwrap().receipt.payload.0,
        CorePayload::NoPacketInfo
    ));
    assert_eq!(views[1].witnesses().last().unwrap().receipt.event, stop);
    assert!(
        views
            .iter()
            .all(|v| v.label().contains("summary") && v.label().contains("not complete"))
    );
    assert_eq!(c.pending_summary.ordinary(O::PreStart).count(), Some(0));
}

#[derive(PartialEq, Eq)]
struct HostSnapshot {
    original: Snapshot,
    pending: summary::Summary,
    summaries: Vec<summary::Summary>,
}
fn host_snapshot(c: &summary::HostCandidate, b: &ManagedBudget) -> HostSnapshot {
    HostSnapshot {
        original: Snapshot {
            charge: b.charged(),
            state: c.state,
            text_len: c.sequence.text_len(),
            pair_buffer: (
                c.sequence.pairs.as_ptr() as usize,
                c.sequence.pairs.capacity(),
            ),
            entry_buffer: (c.receipts.as_ptr() as usize, c.receipts.capacity()),
            pairs: c
                .sequence
                .pairs()
                .iter()
                .map(|p| PairSnapshot {
                    text: p.fragment().text_bytes().to_vec(),
                    text_ptr: p.fragment().text_bytes().as_ptr() as usize,
                    text_cap: p.fragment().storage_inventory().text_capacity(),
                    fragments: p.provenance().fragments().to_vec(),
                    fragment_ptr: p.provenance().fragments().as_ptr() as usize,
                    fragment_cap: p.provenance().fragment_capacity(),
                    pieces: p.provenance().pieces().to_vec(),
                    piece_ptr: p.provenance().pieces().as_ptr() as usize,
                    piece_cap: p.provenance().piece_capacity(),
                })
                .collect(),
            entries: c
                .entries()
                .map(|e| (e.receipt, e.payload.info().map(|p| info_snapshot(p.info()))))
                .collect(),
            witnesses: c
                .witnesses
                .iter()
                .flatten()
                .map(|w| (w.pair_count, w.changed))
                .collect(),
        },
        pending: c.pending_summary,
        summaries: c.entries().map(|e| e.summary).collect(),
    }
}

#[test]
fn host_refusal_preserves_pending_and_attached_summaries_then_retries_once() {
    use super::summary::{HostCandidate, HostPayload, OrdinaryClass as O};
    let (mut r, mut buf, _) = reader(
        [
            frame(9, 17, b"pre", false),
            frame(10, 1, b"A:b;", false),
            frame(11, 1, b"", true),
        ]
        .concat(),
    );
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = HostCandidate::admit_host(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    c.observe_packet(p, observation(p), &mut b).unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    let o = observation(p);
    b.try_set_limit(b.charged()).unwrap();
    let before = host_snapshot(&c, &b);
    assert!(matches!(
        c.append_core_packet(p, o, scope(), &mut b),
        Err(AdmissionError::BudgetExhausted {
            phase: AdmissionPhase::Preflight,
            ..
        })
    ));
    assert!(host_snapshot(&c, &b) == before);
    b.try_set_limit(1 << 24).unwrap();
    c.append_core_packet(p, o, scope(), &mut b).unwrap();
    assert_eq!(
        c.text_summaries()
            .next()
            .unwrap()
            .summary()
            .ordinary(O::PreStart)
            .count(),
        Some(1)
    );
    let mut unknown = o;
    unknown.fields.channel = None;
    unknown.fields.sequence = None;
    unknown.origin.packet_offset = None;
    c.observe_without_packet_info(unknown, &mut b).unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    let o = observation(p);
    let before = host_snapshot(&c, &b);
    let result = c.append_core_with(
        p,
        o,
        scope(),
        &mut b,
        inputs::TemporaryInputs::build,
        |_p| {
            let mut v: Vec<Entry<HostPayload>> = Vec::new();
            Err(AdmissionError::Allocation(
                v.try_reserve_exact(usize::MAX).unwrap_err(),
            ))
        },
    );
    assert!(matches!(result, Err(AdmissionError::Allocation(_))));
    assert!(host_snapshot(&c, &b) == before);
    c.append_core_packet(p, o, scope(), &mut b).unwrap();
    let views: Vec<_> = c.text_summaries().collect();
    assert!(views[0].interval_closed());
    assert!(!views[1].interval_closed());
    assert_eq!(
        views[0].summary().ordinary(O::UnknownChannel).count(),
        Some(1)
    );
    assert_eq!(
        views[1].summary().ordinary(O::UnknownChannel).count(),
        Some(0)
    );
    assert_eq!(b.charged(), inventory(&c));
    drop(views);
    let charge = c.managed_bytes().unwrap();
    drop(c);
    assert_eq!(b.charged(), charge);
    b.try_release(charge).unwrap();
    assert_eq!(b.charged(), 0);
}

#[test]
fn host_recovery_and_unconfirmed_size_are_separate_located_source_facts() {
    use super::summary::{HostCandidate, LossClass as L, OrdinaryClass as O};
    use irig106_core::{SourceStamp, StableSource, WholePolicy};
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
    let mut bytes = vec![0x55; 100];
    bytes.extend(frame(10, 1, &vec![b'x'; BLOCK_BYTES + 17], true));
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let mut buf = PacketBuf::new(pool.clone()).unwrap();
    let mut r = WholePacketReader::seek_checked(
        Stable(Cursor::new(bytes)),
        WholePolicy::new(),
        pool.clone(),
    )
    .unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    assert_eq!((p.info().offset, p.info().recovered_bytes), (100, 100));
    assert!(matches!(
        p.info().admission.authorization,
        irig106_core::Authorization::Unconfirmed(_)
    ));
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = HostCandidate::admit_host(7, &mut b).unwrap();
    let o = observation(p);
    let mut other_budget = ManagedBudget::new(size_of::<HostCandidate>());
    let mut other = HostCandidate::admit_host(8, &mut other_budget).unwrap();
    let other_charge = other_budget.charged();
    assert_eq!(
        other
            .observe_packet(p, o, &mut other_budget)
            .unwrap()
            .observation(),
        o
    );
    assert_eq!(other_budget.charged(), other_charge);
    assert_eq!(
        other.pending_summary.loss(L::SkippedBeforePacket).count(),
        Some(1)
    );
    assert_eq!(
        other.pending_summary.loss(L::UnconfirmedSize).count(),
        Some(1)
    );
    assert_eq!(
        other.pending_summary.ordinary(O::OtherChannel).count(),
        Some(1)
    );
    assert_eq!(other.pending_summary.recovered_bytes(), Some(100));
    assert!(!other.pending_summary.sideband_unavailable());

    assert_eq!(
        c.append_core_packet(p, o, scope(), &mut b)
            .unwrap()
            .observation(),
        o
    );
    let view = c.text_summaries().next().unwrap();
    assert_eq!(view.summary().recovered_bytes(), Some(100));
    for class in [L::SkippedBeforePacket, L::UnconfirmedSize] {
        assert_eq!(view.summary().loss(class).count(), Some(1));
        assert_eq!(
            view.summary().loss(class).first().unwrap().packet_offset,
            Some(100)
        );
        assert_eq!(
            view.summary().loss(class).last().unwrap().packet_offset,
            Some(100)
        );
    }
    assert_eq!(view.summary().ordinary(O::OtherChannel).count(), Some(0));
    assert_eq!(view.summary().loss(L::UnreadableChannel).count(), Some(0));
    assert_eq!(view.summary().loss(L::UnreadableSequence).count(), Some(0));
    assert!(!view.summary().sideband_unavailable());
    assert!(matches!(
        c.receipts[0]
            .payload
            .info()
            .unwrap()
            .info()
            .admission
            .authorization,
        irig106_core::Authorization::Unconfirmed(_)
    ));
    buf.clear();
    assert_eq!(buf.credits().pinned_capacity_bytes, 0);
    drop(buf);
    drop(r);
    drop(pool);
    assert_eq!(
        c.text_summaries()
            .next()
            .unwrap()
            .summary()
            .recovered_bytes(),
        Some(100)
    );
    assert_eq!(b.charged(), inventory(&c));
}

#[test]
fn host_other_channel_counts_keep_original_zero_offsets_and_no_text_builder_at_full_budget() {
    use super::summary::{HostCandidate, LossClass as L, OrdinaryClass as O};
    fn other(seq: u8) -> Vec<u8> {
        let mut bytes = frame(seq, 17, b"OTHER", true);
        bytes[2..4].copy_from_slice(&8u16.to_le_bytes());
        let sum = bytes[..22].chunks_exact(2).fold(0u16, |s, w| {
            s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
        });
        bytes[22..24].copy_from_slice(&sum.to_le_bytes());
        bytes
    }
    let (mut r, mut buf, _) = reader(
        [
            other(9),
            frame(10, 1, b"SECRET_HOST_BODY", false),
            other(11),
        ]
        .concat(),
    );
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = HostCandidate::admit_host(7, &mut b).unwrap();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    let o = observation(p);
    b.try_set_limit(b.charged()).unwrap();
    let e = c
        .append_core_with(
            p,
            o,
            scope(),
            &mut b,
            |_, _, _| panic!("other channel prepared inputs"),
            |_| panic!("other channel grew slots"),
        )
        .unwrap();
    assert_eq!(e.kind(), SetupStreamEventKind::OtherChannel);
    assert_eq!(e.observation(), o);
    assert_eq!(
        c.pending_summary
            .ordinary(O::OtherChannel)
            .first()
            .unwrap()
            .packet_offset,
        Some(0)
    );
    b.try_set_limit(1 << 24).unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    c.append_core_packet(p, observation(p), scope(), &mut b)
        .unwrap();
    buf.clear();
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    let o = observation(p);
    b.try_set_limit(b.charged()).unwrap();
    let charge = b.charged();
    let ptrs = (
        c.sequence.pairs.as_ptr(),
        c.receipts.as_ptr(),
        c.sequence.pairs()[0].fragment().text_bytes().as_ptr(),
    );
    for _ in 0..1024 {
        assert_eq!(
            c.append_core_with(
                p,
                o,
                scope(),
                &mut b,
                |_, _, _| panic!("other channel built inputs"),
                |_| panic!("other channel built slots")
            )
            .unwrap()
            .observation(),
            o
        );
    }
    let view = c.text_summaries().next().unwrap();
    assert_eq!(view.summary().ordinary(O::OtherChannel).count(), Some(1025));
    assert_eq!(
        view.summary()
            .ordinary(O::OtherChannel)
            .first()
            .unwrap()
            .packet_offset,
        Some(0)
    );
    assert_eq!(
        view.summary().ordinary(O::OtherChannel).last(),
        Some(o.origin)
    );
    for class in [
        L::SkippedBeforePacket,
        L::UnconfirmedSize,
        L::UnreadableChannel,
        L::UnreadableSequence,
    ] {
        assert_eq!(view.summary().loss(class).count(), Some(0));
    }
    assert!(!view.summary().sideband_unavailable());
    assert_eq!(view.witnesses().count(), 0);
    let debug = format!("{view:?}");
    assert!(debug.contains("not complete per-packet"));
    assert!(debug.contains("pair_count: 1"));
    assert!(debug.contains("witness_count: 0"));
    assert!(!debug.contains("SECRET_HOST_BODY"));
    assert!(debug.len() < 6000);
    assert_eq!(b.charged(), charge);
    assert_eq!(
        ptrs,
        (
            c.sequence.pairs.as_ptr(),
            c.receipts.as_ptr(),
            c.sequence.pairs()[0].fragment().text_bytes().as_ptr()
        )
    );
    let mut bad = o;
    bad.fields.sequence = None;
    let before = host_snapshot(&c, &b);
    assert!(c.observe_packet(p, bad, &mut b).is_err());
    assert!(host_snapshot(&c, &b) == before);
}

#[test]
fn host_entry_summary_capacity_is_reserved_before_any_text_builder() {
    use super::summary::{HostCandidate, HostPayload};
    let (mut r, mut buf, _) = reader(frame(10, 1, b"A:b;", false));
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let p = CorePacketSource::new(&buf).unwrap();
    let o = observation(p);
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = HostCandidate::admit_host(7, &mut b).unwrap();
    let counts = inputs::InputCounts::count(p, o, (b.limit(), b.charged())).unwrap();
    let plan = plan::<HostPayload>(0, 0, 0, 0, 0, Some(4), counts.heap()).unwrap();
    let full = plan.planned + counts.temporary().unwrap();
    let summary_extra = size_of::<Entry<HostPayload>>() - size_of::<Entry<CorePayload>>();
    assert!(summary_extra > 0);
    b.try_set_limit(b.charged() + full - summary_extra).unwrap();
    let before = host_snapshot(&c, &b);
    assert!(
        matches!(c.append_core_with(p,o,scope(),&mut b,|_,_,_|panic!("uncharged host entry summary"),|_|panic!("uncharged host slots")),
        Err(AdmissionError::BudgetExhausted {phase:AdmissionPhase::Preflight,requested:Some(n),..}) if n==full)
    );
    assert!(host_snapshot(&c, &b) == before);
    b.try_set_limit(1 << 24).unwrap();
    c.append_core_packet(p, o, scope(), &mut b).unwrap();
    assert_eq!(b.charged(), inventory(&c));
}

#[test]
fn host_every_unretained_no_text_event_has_exactly_one_routing_counter() {
    use super::summary::{HostCandidate, OrdinaryClass as O};
    const CLASSES: [O; 5] = [
        O::OtherChannel,
        O::UnknownChannel,
        O::PreStart,
        O::PostStop,
        O::OtherUnchanged,
    ];
    fn active(c: &HostCandidate) -> &summary::Summary {
        c.receipts
            .last()
            .map(|e| &e.summary)
            .unwrap_or(&c.pending_summary)
    }
    // The unknown phase installs the barrier at the first 11; later 11s are
    // still +1 from LAST ADMITTED 10 and leave the existing barrier unchanged.
    let bytes = [
        frame(10, 1, b"A:b;", false),
        frame(11, 1, b"B:c;", true),
        frame(11, 1, b"B:c;", false),
        frame(11, 1, b"B:c;", true),
        frame(11, 1, b"B:c;", false),
        frame(12, 1, b"D:e;", false),
    ]
    .concat();
    let (mut r, mut buf, _) = reader(bytes);
    let mut b = ManagedBudget::new(1 << 24);
    let mut c = HostCandidate::admit_host(7, &mut b).unwrap();
    let mut unretained = 0;
    let mut fallback_origins = Vec::new();
    // Include pre-start and unknown-channel state-unchanged observations.
    for (channel, sequence, offset) in [(Some(7), Some(8), Some(0)), (None, None, None)] {
        let o = SetupPacketObservation {
            origin: crate::SetupPacketOrigin {
                recording: Some(1),
                input: Some(2),
                packet_ordinal: Some(0),
                packet_offset: offset,
            },
            fields: crate::SetupJoinFields {
                channel,
                data_type: Some(17),
                sequence,
                format: None,
                rccver: None,
            },
            raw_csdw: None,
            text_span: None,
        };
        let before = c.state;
        let previous = CLASSES.map(|class| active(&c).ordinary(class).count().unwrap());
        let e = c.observe_without_packet_info(o, &mut b).unwrap();
        assert_eq!(e.observation(), o);
        assert!(c.state == before);
        let current = CLASSES.map(|class| active(&c).ordinary(class).count().unwrap());
        let deltas: Vec<_> = current
            .into_iter()
            .zip(previous)
            .map(|(a, b)| a.checked_sub(b).unwrap())
            .collect();
        assert_eq!(deltas.iter().sum::<u64>(), 1);
        assert_eq!(deltas.iter().filter(|&&n| n == 1).count(), 1);
        unretained += 1;
    }
    for ordinal in 0..6 {
        r.next_packet_into(&mut buf, deadline()).unwrap();
        let p = CorePacketSource::new(&buf).unwrap();
        let o = observation(p);
        let before = c.state;
        let previous = CLASSES.map(|class| active(&c).ordinary(class).count().unwrap());
        let witnesses = c.witnesses.iter().flatten().count();
        let charge = b.charged();
        if ordinal > 0 {
            b.try_set_limit(charge).unwrap();
        }
        let phase = if ordinal == 0 {
            scope()
        } else {
            SetupJoinScope {
                same_candidate_phase: None,
                ..scope()
            }
        };
        let e = c.append_core_packet(p, o, phase, &mut b).unwrap();
        assert_eq!(e.observation(), o);
        let no_text = !matches!(
            e.kind(),
            SetupStreamEventKind::Started | SetupStreamEventKind::Joined
        );
        let unchanged = c.state == before;
        if (no_text && unchanged) || e.kind() == SetupStreamEventKind::OtherChannel {
            assert_eq!(c.witnesses.iter().flatten().count(), witnesses);
            assert_eq!(b.charged(), charge);
            let current = CLASSES.map(|class| active(&c).ordinary(class).count().unwrap());
            let deltas: Vec<_> = current
                .into_iter()
                .zip(previous)
                .map(|(a, b)| a.checked_sub(b).unwrap())
                .collect();
            assert_eq!(
                deltas.iter().sum::<u64>(),
                1,
                "ordinal={ordinal}, event={e:?}"
            );
            assert_eq!(deltas.iter().filter(|&&n| n == 1).count(), 1);
            unretained += 1;
        }
        match ordinal {
            0 => assert_eq!(e.kind(), SetupStreamEventKind::Started),
            1 => {
                assert_eq!(e.kind(), SetupStreamEventKind::Unavailable);
                assert!(!unchanged);
            }
            2..=4 => {
                assert_eq!(e.kind(), SetupStreamEventKind::Unavailable);
                assert!(unchanged);
                assert_eq!(
                    active(&c).ordinary(O::OtherUnchanged).count(),
                    Some((ordinal - 1) as u64)
                );
                fallback_origins.push(o.origin);
            }
            _ => {
                assert_eq!(e.kind(), SetupStreamEventKind::NotJoinable);
                assert!(!unchanged);
            }
        }
        buf.clear();
    }
    assert_eq!(unretained, 5);
    let view = c.text_summaries().next().unwrap();
    let fallback = view.summary().ordinary(O::OtherUnchanged);
    assert_eq!(fallback.count(), Some(3));
    assert_eq!(fallback.first(), fallback_origins.first().copied());
    assert_eq!(fallback.last(), fallback_origins.last().copied());
    assert_ne!(fallback.first(), fallback.last());
    assert_eq!(view.witnesses().count(), 2); // Barrier, then stop. Repeats are counts only.
    assert_eq!(b.charged(), inventory(&c));
}

#[test]
fn core_and_host_atomic_routes_share_linear_old_header_move_bounds() {
    fn run<E: PacketMode>() {
        let mut wire = Vec::new();
        for n in 0..1024 {
            wire.extend(frame(
                n as u8,
                1,
                if n % 2 == 0 { b"" } else { b"x" },
                false,
            ));
        }
        let (mut r, mut packet, pool) = reader(wire);
        let mut b = ManagedBudget::new(1 << 26);
        let mut c = MappedCandidate::<E>::admit_typed(7, &mut b).unwrap();
        super::super::SLOT_MOVES.with(|m| m.set([0; 3]));
        for n in 1..=1024 {
            assert!(matches!(
                r.next_packet_into(&mut packet, deadline()).unwrap(),
                Some(WholeEvent::Packet)
            ));
            let source = CorePacketSource::new(&packet).unwrap();
            let obs = observation(source);
            c.append_core_packet(source, obs, scope(), &mut b).unwrap();
            let moved = super::super::SLOT_MOVES.with(|m| m.get());
            assert!(moved[SlotStore::MappedPair as usize] < 2 * n);
            assert!(moved[SlotStore::MappedReceipt as usize] < 2 * n);
            packet.clear();
        }
        assert_eq!(b.charged(), inventory(&c));
        assert_eq!(packet.credits().pinned_capacity_bytes, 0);
        drop((packet, r, pool));
        assert_eq!(c.sequence.pairs().len(), 1024);
    }
    run::<CorePayload>();
    run::<summary::HostPayload>();
}

#[test]
fn staged_text_cannot_be_committed_to_an_equal_state_foreign_candidate() {
    let (mut reader, mut buf, _pool) = reader(frame(0, 1, b"A:b;", false));
    reader.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let mut budget = ManagedBudget::new(1 << 24);
    let mut original = CoreMappedCandidate::admit_core(7, &mut budget).unwrap();
    let mut foreign = CoreMappedCandidate::admit_core(7, &mut budget).unwrap();
    let prior = snapshot(&original, &budget);
    let other = snapshot(&foreign, &budget);
    let (plan, temporary) = stage_plan(&original, packet);
    let reserved = budget.reserve(plan.planned + temporary).unwrap();
    let ready = stage_core_text(&original, packet, &reserved, 0).unwrap();
    assert!(matches!(
        foreign.commit_text(ready, reserved),
        Err(AdmissionError::InconsistentBuild)
    ));
    assert!(snapshot(&original, &budget) == prior);
    assert!(snapshot(&foreign, &budget) == other);
    let reserved = budget.reserve(plan.planned + temporary).unwrap();
    let ready = stage_core_text(&original, packet, &reserved, 0).unwrap();
    original.commit_text(ready, reserved).unwrap();
    assert_eq!(original.sequence.pairs().len(), 1);
    assert_eq!(foreign.sequence.pairs().len(), 0);
}

mod aggregate;
