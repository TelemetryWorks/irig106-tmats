//! Actual published reader/pool bridge; no synthetic PacketInfo or TMATS semantics.
use irig106_core::{
    BLOCK_BYTES, BlockPool, DataChecksumState, PacketBuf, WholeEvent, WholePacketReader,
    WholePolicy,
};
use irig106_tmats::{CorePacketSource, ManagedBudget, OwnedSetupFragment, SpanListAdmissionError};
use irig106_types::PacketFacts;
use std::{
    io::Cursor,
    time::{Duration, Instant},
};

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(5)
}

// Independent primary-header fixture, per 106-24R1 §11.2.1.1 and the
// existing ADR-0036 raw DATA boundary. Not a production reader/checksum path.
fn frame(text: &[u8], secondary: bool, checksum: bool, corrupt: bool) -> Vec<u8> {
    let h = if secondary { 36 } else { 24 };
    let data_len = 4 + text.len();
    let width = usize::from(checksum);
    let len = (h + data_len + width + 3) & !3;
    let mut b = vec![0xa5; len];
    b[..24].fill(0);
    b[..2].copy_from_slice(&[0x25, 0xeb]);
    b[2..4].copy_from_slice(&7u16.to_le_bytes());
    b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    b[8..12].copy_from_slice(&(data_len as u32).to_le_bytes());
    b[12] = 9;
    b[13] = 255;
    b[14] = if secondary { 0x80 } else { 0 } | u8::from(checksum);
    b[15] = 1;
    if secondary {
        b[24..36].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 0x34, 0x12, 106, 0]);
    }
    b[h..h + 4].copy_from_slice(&[14, 0, 0, 0]);
    b[h + 4..h + data_len].copy_from_slice(text);
    if checksum {
        let sum = b[h..len - 1].iter().fold(0u8, |s, &x| s.wrapping_add(x));
        b[len - 1] = sum ^ u8::from(corrupt);
    }
    let sum = b[..22].chunks_exact(2).fold(0u16, |s, w| {
        s.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    b[22..24].copy_from_slice(&sum.to_le_bytes());
    b
}
fn reader(
    bytes: Vec<u8>,
    verify: bool,
) -> (WholePacketReader<Cursor<Vec<u8>>>, PacketBuf, BlockPool) {
    let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
    let buffer = PacketBuf::new(pool.clone()).unwrap();
    // Explicit test-host authorization for above-soft packets on a stream.
    let policy = WholePolicy::new()
        .with_stream_opt_in(true)
        .with_data_checksum_verification(verify);
    (
        WholePacketReader::stream(Cursor::new(bytes), policy, pool.clone()).unwrap(),
        buffer,
        pool,
    )
}

#[test]
fn actual_packet_source_binds_original_data_facts_and_complete_sideband() {
    for large in [false, true] {
        let text = if large {
            vec![0xff; BLOCK_BYTES + 17]
        } else {
            b"A:b;\0\xff".to_vec()
        };
        let (mut r, mut buf, _) = reader(frame(&text, true, true, false), true);
        let mut budget = ManagedBudget::default();
        assert!(CorePacketSource::new(&buf).is_none());
        assert_eq!(budget.charged(), 0);
        assert!(matches!(
            r.next_packet_into(&mut buf, deadline()).unwrap(),
            Some(WholeEvent::Packet)
        ));
        let source = CorePacketSource::new(&buf).unwrap();
        assert!(std::ptr::eq(source.info(), buf.info().unwrap()));
        let facts: PacketFacts = source.packet_facts();
        assert_eq!(facts, buf.info().unwrap().packet_facts());
        assert_eq!(
            (
                facts.channel_id(),
                facts.sequence(),
                facts.data_type_version(),
                facts.data_type()
            ),
            (7, 255, 9, 1)
        );
        let sec = source.info().secondary_integrity.unwrap();
        assert_eq!(
            (sec.byte_sum, sec.word_sum, sec.reserved, sec.stored),
            (106, 0x2644, 0x1234, 106)
        );
        assert!(sec.byte_valid());
        assert!(!sec.word_valid());
        let list = source.admit_data_spans(&mut budget).unwrap();
        assert!(std::ptr::eq(list.evidence(), buf.info().unwrap()));
        assert!(std::ptr::eq(list.source_identity(), &buf));
        let original: Vec<_> = buf.data_spans().collect();
        assert_eq!(list.spans().len(), if large { 2 } else { 1 });
        for (actual, expected) in list.spans().iter().zip(original) {
            assert!(std::ptr::eq(*actual, expected));
        }
        assert_eq!(
            list.spans()
                .iter()
                .flat_map(|s| s.iter())
                .copied()
                .collect::<Vec<_>>(),
            [vec![14, 0, 0, 0], text].concat()
        );
        assert_eq!(list.format1_data().unwrap().csdw_bytes(), [14, 0, 0, 0]);
        assert_eq!(budget.charged(), list.metadata_bytes());
        let charge = list.metadata_bytes();
        drop(list);
        assert_eq!(budget.charged(), charge);
        budget.try_release(charge).unwrap();
        buf.clear();
        assert!(CorePacketSource::new(&buf).is_none());
    }
}

#[test]
fn failed_secondary_readings_remain_original_source_evidence() {
    let mut bytes = frame(b"A:b;", true, false, false);
    // Neither the literal byte sum (106) nor word sum (0x2644).
    bytes[34..36].copy_from_slice(&107u16.to_le_bytes());
    let (mut r, mut buf, _) = reader(bytes, true);
    assert!(matches!(
        r.next_packet_into(&mut buf, deadline()).unwrap(),
        Some(WholeEvent::Packet)
    ));
    let source = CorePacketSource::new(&buf).unwrap();
    assert!(std::ptr::eq(source.info(), buf.info().unwrap()));
    let sec = source.info().secondary_integrity.unwrap();
    assert_eq!(
        (sec.byte_sum, sec.word_sum, sec.reserved, sec.stored),
        (106, 0x2644, 0x1234, 107)
    );
    assert!(!sec.byte_valid());
    assert!(!sec.word_valid());
    let mut budget = ManagedBudget::default();
    let list = source.admit_data_spans(&mut budget).unwrap();
    assert!(std::ptr::eq(list.evidence(), buf.info().unwrap()));
    assert!(std::ptr::eq(list.source_identity(), &buf));
    assert_eq!(list.evidence().secondary_integrity, Some(sec));
    assert_eq!(list.format1_data().unwrap().text_len(), 4);
}

#[test]
fn debug_counts_data_spans_when_only_trailer_occupies_second_block() {
    // DATA ends exactly at the first block boundary; filler/checksum use block 2.
    let bytes = frame(&vec![b'X'; BLOCK_BYTES - 28], false, true, false);
    let (mut r, mut buf, _) = reader(bytes, true);
    r.next_packet_into(&mut buf, deadline()).unwrap();
    assert_eq!(buf.frame_spans().count(), 2);
    assert_eq!(buf.data_spans().count(), 1);
    let source = CorePacketSource::new(&buf).unwrap();
    assert_eq!(
        format!("{source:?}"),
        format!(
            "CorePacketSource {{ data_len: {}, span_count: 1, .. }}",
            BLOCK_BYTES - 24
        )
    );
}

#[test]
fn core_checksum_dispositions_pass_through_without_upgrade() {
    for (declared, verify, corrupt) in [
        (false, true, false),
        (true, false, true),
        (true, true, false),
        (true, true, true),
    ] {
        let (mut r, mut buf, _) = reader(frame(b"A:b;", true, declared, corrupt), verify);
        r.next_packet_into(&mut buf, deadline()).unwrap();
        let source = CorePacketSource::new(&buf).unwrap();
        let state = source.info().ranges.data_checksum;
        match (declared, verify, corrupt, state) {
            (false, _, _, DataChecksumState::Absent)
            | (true, false, _, DataChecksumState::NotChecked)
            | (true, true, false, DataChecksumState::Verified { width: 1, .. })
            | (true, true, true, DataChecksumState::Mismatch { width: 1, .. }) => (),
            other => panic!("changed checksum evidence: {other:?}"),
        }
        let mut b = ManagedBudget::default();
        let list = source.admit_data_spans(&mut b).unwrap();
        assert_eq!(list.evidence().ranges, buf.info().unwrap().ranges);
        assert_eq!(
            list.evidence().secondary_integrity,
            buf.info().unwrap().secondary_integrity
        );
        assert_eq!(
            format!("{:?}", list.evidence().admission),
            format!("{:?}", buf.info().unwrap().admission)
        );
    }
}

#[test]
fn refused_current_packet_list_and_copy_allow_explicit_retry() {
    let (mut r, mut buf, _) = reader(frame(b"A:b;", false, false, false), true);
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    let ptr = buf.data_spans().next().unwrap().as_ptr();
    let facts = source.packet_facts();
    let mut b = ManagedBudget::new(7);
    b.try_add(7).unwrap();
    assert!(matches!(
        source.admit_data_spans(&mut b),
        Err(SpanListAdmissionError::BudgetExhausted(_))
    ));
    assert_eq!(b.charged(), 7);
    assert_eq!(source.packet_facts(), facts);
    assert_eq!(buf.data_spans().next().unwrap().as_ptr(), ptr);
    b.try_set_limit(4096).unwrap();
    let list = source.admit_data_spans(&mut b).unwrap();
    let before = b.charged();
    b.try_set_limit(before).unwrap();
    assert!(OwnedSetupFragment::admit(&list.format1_data().unwrap(), &mut b).is_err());
    assert_eq!(b.charged(), before);
    assert_eq!(buf.data_spans().next().unwrap().as_ptr(), ptr);
    b.try_set_limit(4096).unwrap();
    let owned = OwnedSetupFragment::admit(&list.format1_data().unwrap(), &mut b).unwrap();
    assert_eq!(owned.text_bytes(), b"A:b;");
    let metadata = list.metadata_bytes();
    drop(list);
    b.try_release(metadata).unwrap();
    buf.clear();
    assert_eq!(owned.text_bytes(), b"A:b;");
    assert_eq!(
        b.charged(),
        7 + owned.storage_inventory().managed_fragment_bytes().unwrap()
    );
}

#[test]
fn retained_setup_text_exceeds_core_pool_while_packets_release_all_credits() {
    let text = vec![b'X'; BLOCK_BYTES + 17];
    let one = frame(&text, false, false, false);
    let (mut r, mut buf, pool) = reader(one.repeat(8), true);
    let mut b = ManagedBudget::new(16 * 1024 * 1024);
    // Test harness collection is not a production retained-owner API.
    let mut retained = Vec::new();
    for ordinal in 0..8 {
        assert!(matches!(
            r.next_packet_into(&mut buf, deadline()).unwrap(),
            Some(WholeEvent::Packet)
        ));
        assert_eq!(buf.frame_spans().count(), 2);
        let source = CorePacketSource::new(&buf).unwrap();
        assert_eq!(
            source.packet_facts().byte_offset(),
            ordinal * one.len() as u64
        );
        let list = source.admit_data_spans(&mut b).unwrap();
        retained.push(OwnedSetupFragment::admit(&list.format1_data().unwrap(), &mut b).unwrap());
        let metadata = list.metadata_bytes();
        drop(list);
        b.try_release(metadata).unwrap();
        buf.clear();
        assert_eq!(buf.credits().pinned_capacity_bytes, 0);
        assert_eq!(pool.stats().unwrap().general_bytes, 0);
        assert_eq!(pool.stats().unwrap().coalesced_bytes, 0);
        assert!(retained.iter().all(|p| p.text_bytes() == text));
    }
    assert!(b.charged() > pool.stats().unwrap().budget_bytes);
    assert!(r.next_packet_into(&mut buf, deadline()).unwrap().is_none());
    let charge = retained
        .iter()
        .map(|p| p.storage_inventory().managed_fragment_bytes().unwrap())
        .sum();
    assert_eq!(b.charged(), charge);
    drop(retained);
    b.try_release(charge).unwrap();
    assert_eq!(b.charged(), 0);
}

#[test]
fn source_debug_is_metadata_only_for_large_packet() {
    let (mut r, mut buf, _) = reader(
        frame(&vec![0xff; BLOCK_BYTES + 17], false, false, false),
        true,
    );
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let source = CorePacketSource::new(&buf).unwrap();
    assert_eq!(
        format!("{source:?}"),
        format!(
            "CorePacketSource {{ data_len: {}, span_count: 2, .. }}",
            BLOCK_BYTES + 21
        )
    );
    assert!(format!("{source:#?}").len() < 150);
}
