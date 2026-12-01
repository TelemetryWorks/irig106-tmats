//! Managed raw framing only, no record/revision or semantic field authority.
use irig106_tmats::{
    AdmissionPhase, AdmittedSetupFrames, Format1Data, FramedRegion, ManagedBudget,
    OwnedSetupSequence, ProvenancedSetupFragment, SetupFramesAdmissionError, SetupFramingError,
    SetupJoinFields, SetupPacketObservation, SetupPacketOrigin, SetupSourcePiece, Span,
};
use std::mem::size_of;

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
        let cut = body.len() / 2;
        let pieces = [
            SetupSourcePiece {
                packet_span: Span::new(4, cut, packet.len()).unwrap(),
                block: Some(ordinal as u64),
            },
            SetupSourcePiece {
                packet_span: Span::new(4 + cut, body.len() - cut, packet.len()).unwrap(),
                block: None,
            },
        ];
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

#[test]
fn every_frame_borrows_original_text_and_maps_both_fragment_and_source_piece_seams() {
    let raw = b"A:b:c;;BROKEN;Z:";
    let mut budget = ManagedBudget::new(1 << 20);
    let sequence = sequence(
        &[b"", b"A", b":b:", b"c;;BR", b"", b"OKEN;", b"Z:", b""],
        &mut budget,
    );
    let before = budget.charged();
    let addresses: Vec<_> = sequence
        .pairs()
        .iter()
        .flat_map(|p| p.fragment().text_bytes().iter().map(|b| b as *const u8))
        .collect();
    let expected_maps: Vec<_> = sequence
        .pairs()
        .iter()
        .enumerate()
        .flat_map(|(fragment, p)| {
            let n = p.fragment().text_bytes().len();
            (0..n).map(move |within| {
                (
                    fragment,
                    4 + within,
                    usize::from(within >= n / 2),
                    if within < n / 2 {
                        Some(fragment as u64)
                    } else {
                        None
                    },
                )
            })
        })
        .collect();
    let owner = sequence.admit_framed_source(&mut budget).unwrap();
    assert!(std::ptr::eq(owner.sequence(), &sequence));
    assert!(std::ptr::eq(owner.source().sequence(), &sequence));
    assert_eq!(
        owner
            .regions()
            .iter()
            .map(|r| (r.raw_span().start(), r.raw_span().len()))
            .collect::<Vec<_>>(),
        [(0, 6), (6, 1), (7, 7), (14, 2)]
    );
    assert_eq!(
        owner.region_heap_bytes(),
        Some(owner.region_capacity() * size_of::<FramedRegion>())
    );
    assert_eq!(
        owner.managed_bytes(),
        Some(size_of::<AdmittedSetupFrames<'_>>() + owner.region_heap_bytes().unwrap())
    );
    assert_eq!(budget.charged(), before + owner.managed_bytes().unwrap());
    let charged = budget.charged();
    let mut items = owner.items();
    for (ordinal, region) in owner.regions().iter().enumerate() {
        let item = items.next().unwrap();
        assert!(std::ptr::eq(item.owner(), &owner));
        assert_eq!(item.physical_ordinal(), ordinal);
        assert_eq!(item.region(), *region);
        let mut offset = region.raw_span().start();
        for piece in item.raw_text().unwrap() {
            for byte in piece {
                assert_eq!(*byte, raw[offset]);
                assert_eq!(byte as *const u8, addresses[offset]);
                offset += 1;
            }
        }
        assert_eq!(offset, region.raw_span().start() + region.raw_span().len());
        let mut mapped = 0;
        for location in item.map_raw().unwrap() {
            for delta in 0..location.assembled.len() {
                let at = location.assembled.start() + delta;
                let (fragment, packet, piece, block) = expected_maps[at];
                assert_eq!(
                    (
                        location.fragment_ordinal,
                        location.packet_span.start() + delta,
                        location.piece_ordinal,
                        location.block
                    ),
                    (fragment, packet, piece, block)
                );
                assert_eq!(
                    location.observation.origin.packet_ordinal,
                    Some(fragment as u64)
                );
                mapped += 1;
            }
        }
        assert_eq!(mapped, region.raw_span().len());
        if let Some(value) = region.value_span() {
            assert_eq!(
                owner
                    .source()
                    .text_range(value)
                    .unwrap()
                    .flatten()
                    .copied()
                    .collect::<Vec<_>>(),
                b"b:c"
            );
        }
    }
    assert!(items.next().is_none());
    assert!(items.next().is_none());
    assert_eq!(budget.charged(), charged);
}

#[test]
fn empty_source_identity_duplicates_and_marker_prefixed_raw_frames_are_retained() {
    let mut budget = ManagedBudget::new(1 << 20);
    let a = sequence(&[], &mut budget);
    let b = sequence(&[b"", b""], &mut budget);
    let before = budget.charged();
    let first = a.admit_framed_source(&mut budget).unwrap();
    let second = b.admit_framed_source(&mut budget).unwrap();
    assert!(std::ptr::eq(first.sequence(), &a));
    assert!(std::ptr::eq(second.sequence(), &b));
    assert!(!std::ptr::eq(first.sequence(), second.sequence()));
    assert_eq!(first.regions().as_ptr(), second.regions().as_ptr());
    assert_eq!(first.region_capacity(), 0);
    assert_eq!(first.items().count(), 0);
    assert_eq!(
        first.managed_bytes(),
        Some(size_of::<AdmittedSetupFrames<'_>>())
    );
    assert_eq!(
        budget.charged(),
        before + 2 * size_of::<AdmittedSetupFrames<'_>>()
    );
    let repeated = sequence(&[b"A:;A", b":;"], &mut budget);
    let owner = repeated.admit_framed_source(&mut budget).unwrap();
    assert_eq!(
        owner
            .items()
            .map(|i| (i.physical_ordinal(), i.region().raw_span().start()))
            .collect::<Vec<_>>(),
        [(0, 0), (1, 3)]
    );
    let marked = sequence(&[b"\xef", b"\xbb\xbfA:;"], &mut budget);
    let owner = marked.admit_framed_source(&mut budget).unwrap();
    assert!(owner.source().check_leading_encoding_marker().is_err());
    assert_eq!(owner.regions().len(), 1); // Raw framing never upgrades semantic eligibility.
}

#[test]
fn aggregate_refusal_keeps_prior_owner_and_charge_until_explicit_release_and_retry() {
    let mut budget = ManagedBudget::new(1 << 20);
    let sequence = sequence(&[b"A:", b";B:;"], &mut budget);
    let source_charge = budget.charged();
    let owner = sequence.admit_framed_source(&mut budget).unwrap();
    let pointer = owner.regions().as_ptr();
    let charged = budget.charged();
    let planned = size_of::<AdmittedSetupFrames<'_>>() + 2 * size_of::<FramedRegion>();
    budget.try_set_limit(charged + planned - 1).unwrap();
    let error = sequence.admit_framed_source(&mut budget).err().unwrap();
    assert!(
        matches!(error,SetupFramesAdmissionError::BudgetExhausted {phase:AdmissionPhase::Preflight,charged:c,requested:Some(n),..} if c==charged && n==planned)
    );
    assert_eq!(budget.charged(), charged);
    assert_eq!(owner.regions().as_ptr(), pointer);
    budget.try_set_limit(1 << 20).unwrap();
    let second = sequence.admit_framed_source(&mut budget).unwrap();
    let second_charge = second.managed_bytes().unwrap();
    let first_charge = owner.managed_bytes().unwrap();
    drop(owner);
    assert_eq!(budget.charged(), charged + second_charge);
    budget.try_release(first_charge).unwrap();
    drop(second);
    budget.try_release(second_charge).unwrap();
    assert_eq!(budget.charged(), source_charge);
}

#[test]
fn errors_and_owner_item_debug_are_bounded_and_inspection_does_not_consume_source() {
    use std::{
        error::Error,
        fmt::{self, Write},
    };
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
    let scan = SetupFramingError::InconsistentSource;
    assert_eq!(scan.to_string(), "inconsistent setup framing source");
    let err = SetupFramesAdmissionError::Scan(scan);
    assert_eq!(
        err.to_string(),
        "setup framing scan failed: inconsistent setup framing source"
    );
    assert!(
        err.source()
            .unwrap()
            .downcast_ref::<SetupFramingError>()
            .is_some()
    );
    let mut budget = ManagedBudget::new(8 << 20);
    let two = sequence(&[b"A:;", b"B:;"], &mut budget);
    let two_frames = two.admit_framed_source(&mut budget).unwrap();
    let second = two_frames.items().nth(1).unwrap();
    assert_eq!(
        format!("{two_frames:?}"),
        "AdmittedSetupFrames { region_count: 2, .. }"
    );
    assert_eq!(
        format!("{second:?}"),
        "SetupFramedItem { physical_ordinal: 1, raw_span: Span { start: 3, len: 3 }, .. }"
    );
    let payload = vec![0xff; 1 << 20];
    let sequence = sequence(&[b"A:", &payload, b";"], &mut budget);
    let owner = sequence.admit_framed_source(&mut budget).unwrap();
    let item = owner.items().next().unwrap();
    assert_eq!(
        format!("{owner:?}"),
        "AdmittedSetupFrames { region_count: 1, .. }"
    );
    assert_eq!(
        format!("{item:?}"),
        "SetupFramedItem { physical_ordinal: 0, raw_span: Span { start: 0, len: 1048579 }, .. }"
    );
    write!(&mut Sink(0), "{owner:?}").unwrap();
    write!(&mut Sink(0), "{owner:#?}").unwrap();
    write!(&mut Sink(0), "{item:?}").unwrap();
    write!(&mut Sink(0), "{item:#?}").unwrap();
    assert_eq!(
        item.raw_text().unwrap().map(|p| p.len()).sum::<usize>(),
        payload.len() + 3
    );
    assert_eq!(owner.items().count(), 1);
}

#[test]
fn distinct_fragmentations_keep_assembled_byte_equality_without_sharing_source_identity() {
    let mut budget = ManagedBudget::new(1 << 20);
    let left = sequence(&[b"A:b:c;"], &mut budget);
    let right = sequence(&[b"A:", b"", b"b:", b"c;"], &mut budget);
    assert!(!std::ptr::eq(&left, &right));
    assert_ne!(left.pairs().len(), right.pairs().len());
    assert!(
        left.text_source()
            .located_bytes()
            .map(|(_, b)| *b)
            .eq(right.text_source().located_bytes().map(|(_, b)| *b))
    );
    let a = left.admit_framed_source(&mut budget).unwrap();
    let b = right.admit_framed_source(&mut budget).unwrap();
    assert_eq!(a.regions(), b.regions());
    assert!(std::ptr::eq(a.sequence(), &left));
    assert!(std::ptr::eq(b.sequence(), &right));
    assert!(!std::ptr::eq(a.sequence(), b.sequence()));
    let ai = a.items().next().unwrap();
    let bi = b.items().next().unwrap();
    assert!(
        ai.raw_text()
            .unwrap()
            .flatten()
            .copied()
            .eq(bi.raw_text().unwrap().flatten().copied())
    );
    assert!(bi.map_raw().unwrap().count() > ai.map_raw().unwrap().count());
    // Equality is reportable evidence only; neither view is rebound to the other.
}
