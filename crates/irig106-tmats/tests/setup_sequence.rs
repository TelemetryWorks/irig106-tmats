use irig106_tmats::{
    Format1Data, ManagedBudget, OwnedSetupSequence, ProvenancedSetupFragment, SetupJoinFields,
    SetupPacketObservation, SetupPacketOrigin, SetupSequenceAdoptionError, SetupSourcePiece, Span,
};
use std::mem::size_of;

fn pair(body: &[u8], ordinal: u64, budget: &mut ManagedBudget) -> ProvenancedSetupFragment {
    let mut packet = vec![0x0e, 0, 0, 0];
    packet.extend_from_slice(body);
    let spans = [packet.as_slice()];
    let observation = SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(7),
            input: Some(0),
            packet_ordinal: Some(ordinal),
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
        text_span: Span::new(40, body.len(), 1024),
    };
    let pieces = [SetupSourcePiece {
        packet_span: observation.text_span.unwrap(),
        block: Some(ordinal),
    }];
    ProvenancedSetupFragment::admit(
        &Format1Data::new(&spans).unwrap(),
        observation,
        &pieces,
        budget,
    )
    .unwrap()
}

#[test]
fn explicit_adoption_moves_all_owner_buffers_and_keeps_order_duplicates_and_empty_entries() {
    let mut budget = ManagedBudget::new(16384);
    let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    let mut pointers = Vec::new();
    for (body, ordinal) in [
        (b"X:a;".as_slice(), 9),
        (b"", 4),
        (b"X:a;", 9),
        (b"\0\xff", 2),
    ] {
        let mut incoming = Some(pair(body, ordinal, &mut budget));
        let owner = incoming.as_ref().unwrap();
        pointers.push((
            owner.fragment().text_bytes().as_ptr(),
            owner.provenance().fragments().as_ptr(),
            owner.provenance().pieces().as_ptr(),
        ));
        let before = budget.charged();
        let receipt = sequence.try_adopt(&mut incoming, &mut budget).unwrap();
        assert!(incoming.is_none());
        assert_eq!(receipt.charged_before(), before);
        assert_eq!(receipt.charged_after(), budget.charged());
        assert_eq!(
            receipt.retired_source_inline_bytes(),
            size_of::<ProvenancedSetupFragment>()
        );
        assert_eq!(sequence.managed_bytes(), Some(budget.charged()));
    }
    assert_eq!(sequence.text_len(), 10);
    assert_eq!(sequence.pairs().len(), 4);
    assert_eq!(
        sequence.text_spans().collect::<Vec<_>>(),
        [b"X:a;".as_slice(), b"", b"X:a;", b"\0\xff"]
    );
    for (owner, (text, fragments, pieces)) in sequence.pairs().iter().zip(pointers) {
        assert_eq!(owner.fragment().text_bytes().as_ptr(), text);
        assert_eq!(owner.provenance().fragments().as_ptr(), fragments);
        assert_eq!(owner.provenance().pieces().as_ptr(), pieces);
    }
    let ordinals = sequence
        .pairs()
        .iter()
        .map(|p| {
            p.provenance().fragments()[0]
                .observation()
                .origin
                .packet_ordinal
        })
        .collect::<Vec<_>>();
    assert_eq!(ordinals, [Some(9), Some(4), Some(9), Some(2)]);
    let nested_heap = sequence
        .pairs()
        .iter()
        .map(|p| p.managed_bytes().unwrap() - size_of::<ProvenancedSetupFragment>())
        .sum::<usize>();
    let expected = size_of::<OwnedSetupSequence>()
        + sequence.pair_capacity() * size_of::<ProvenancedSetupFragment>()
        + nested_heap;
    assert_eq!(sequence.managed_bytes(), Some(expected));
    assert_eq!(budget.charged(), expected);
    assert_eq!(
        format!("{sequence:?}"),
        format!(
            "OwnedSetupSequence {{ pair_count: 4, text_len: 10, managed_bytes: Some({expected}), .. }}"
        )
    );
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<OwnedSetupSequence>();
}

#[test]
fn construction_peak_refusal_keeps_both_owners_and_then_explicit_retry_moves_once() {
    let mut budget = ManagedBudget::new(16384);
    budget.try_add(7).unwrap();
    let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    let mut incoming = Some(pair(b"X:a;", 1, &mut budget));
    let before = budget.charged();
    let pointer = incoming.as_ref().unwrap().fragment().text_bytes().as_ptr();
    let source_charge = incoming.as_ref().unwrap().managed_bytes().unwrap();
    budget.try_set_limit(before).unwrap();
    assert!(matches!(
        sequence.try_adopt(&mut incoming, &mut budget),
        Err(SetupSequenceAdoptionError::BudgetExhausted {
            phase: irig106_tmats::AdmissionPhase::Preflight,
            ..
        })
    ));
    assert_eq!(budget.charged(), before);
    assert_eq!(
        incoming.as_ref().unwrap().fragment().text_bytes().as_ptr(),
        pointer
    );
    assert_eq!(
        incoming.as_ref().unwrap().managed_bytes(),
        Some(source_charge)
    );
    assert!(sequence.pairs().is_empty());
    assert_eq!(sequence.pair_capacity(), 0);
    assert_eq!(sequence.text_len(), 0);
    // The final layout fits before; temporary slot backing still needs headroom.
    budget
        .try_set_limit(before + size_of::<ProvenancedSetupFragment>())
        .unwrap();
    let receipt = sequence.try_adopt(&mut incoming, &mut budget).unwrap();
    assert!(incoming.is_none());
    assert_eq!(sequence.pairs().len(), 1);
    assert_eq!(
        sequence.pairs()[0].fragment().text_bytes().as_ptr(),
        pointer
    );
    assert_eq!(
        receipt.peak_additional_bytes(),
        size_of::<ProvenancedSetupFragment>()
    );
    assert_eq!(receipt.retired_slot_bytes(), 0);
    assert_eq!(budget.charged(), before);
    let charge = sequence.managed_bytes().unwrap();
    drop(sequence);
    assert_eq!(budget.charged(), 7 + charge);
    budget.try_release(charge).unwrap();
    assert_eq!(budget.charged(), 7);
}

#[test]
fn empty_input_is_not_a_source_and_empty_sequence_still_has_inline_charge() {
    let inline = size_of::<OwnedSetupSequence>();
    let mut budget = ManagedBudget::new(inline - 1);
    assert!(OwnedSetupSequence::admit_empty(&mut budget).is_err());
    assert_eq!(budget.charged(), 0);
    budget.try_set_limit(inline).unwrap();
    let mut sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
    assert_eq!(budget.charged(), inline);
    assert_eq!(sequence.managed_bytes(), Some(inline));
    assert!(matches!(
        sequence.try_adopt(&mut None, &mut budget),
        Err(SetupSequenceAdoptionError::MissingSource)
    ));
    assert_eq!(budget.charged(), inline);
    assert_eq!(sequence.text_len(), 0);
}
