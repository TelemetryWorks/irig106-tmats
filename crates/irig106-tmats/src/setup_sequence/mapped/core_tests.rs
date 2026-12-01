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
fn frame(seq: u8, kind: u8, text: &[u8], secondary: bool) -> Vec<u8> {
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
fn reader(bytes: Vec<u8>) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf, BlockPool) {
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
fn observation(source: CorePacketSource<'_>) -> SetupPacketObservation {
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
fn inventory(c: &CoreMappedCandidate) -> usize {
    size_of::<CoreMappedCandidate>()
        + c.sequence.pair_capacity() * size_of::<ProvenancedSetupFragment>()
        + c.receipts.capacity() * size_of::<Entry<CorePayload>>()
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
