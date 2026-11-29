use irig106_tmats::{
    Format1Data, ManagedBudget, ProvenancedSetupAdmissionError, ProvenancedSetupFragment,
    SetupJoinFields, SetupPacketObservation, SetupPacketOrigin, SetupProvenanceFragment,
    SetupProvenancePiece, SetupSourcePiece, Span,
};
use std::mem::size_of;

fn observation(len: usize) -> SetupPacketObservation {
    SetupPacketObservation {
        origin: SetupPacketOrigin {
            recording: Some(7),
            input: Some(0),
            packet_ordinal: Some(9),
            packet_offset: Some(1000),
        },
        fields: SetupJoinFields {
            channel: None,
            data_type: Some(1),
            sequence: Some(255),
            format: None,
            rccver: None,
        },
        raw_csdw: Some([1, 2, 3, 4]),
        text_span: Span::new(40, len, 1024),
    }
}
fn piece(start: usize, len: usize, block: u64) -> SetupSourcePiece {
    SetupSourcePiece {
        packet_span: Span::new(start, len, 1024).unwrap(),
        block: Some(block),
    }
}

#[test]
fn every_data_partition_pairs_one_copy_with_unchanged_geometry() {
    let raw = b"\x01\x02\x03\x04\xef\xbb\xbfX:;";
    let observed = observation(6);
    let pieces = [piece(40, 2, 11), piece(42, 4, 12)];
    for cuts in 0u16..512 {
        let mut spans = Vec::new();
        let mut start = 0;
        for end in 1..raw.len() {
            if cuts & (1 << (end - 1)) != 0 {
                spans.push(&raw[start..end]);
                start = end;
            }
        }
        spans.push(&raw[start..]);
        let data = Format1Data::new(&spans).unwrap();
        let mut budget = ManagedBudget::new(16384);
        let paired =
            ProvenancedSetupFragment::admit(&data, observed, &pieces, &mut budget).unwrap();
        assert_eq!(paired.fragment().text_bytes(), b"\xef\xbb\xbfX:;");
        assert_eq!(paired.fragment().csdw_bytes(), [1, 2, 3, 4]);
        assert_eq!(paired.provenance().fragments().len(), 1);
        assert_eq!(paired.provenance().fragments()[0].observation(), observed);
        assert_eq!(paired.provenance().text_len(), 6);
        let ranges = paired
            .provenance()
            .map_range(Span::new(1, 4, 6).unwrap())
            .unwrap()
            .collect::<Vec<_>>();
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].packet_span, Span::new(41, 1, 1024).unwrap());
        assert_eq!(ranges[1].packet_span, Span::new(42, 3, 1024).unwrap());
        assert_eq!(ranges[0].block, Some(11));
        assert_eq!(ranges[1].block, Some(12));
        let expected = size_of::<ProvenancedSetupFragment>()
            + 6
            + paired.provenance().fragment_capacity() * size_of::<SetupProvenanceFragment>()
            + paired.provenance().piece_capacity() * size_of::<SetupProvenancePiece>();
        assert_eq!(paired.managed_bytes(), Some(expected));
        assert_eq!(budget.charged(), expected);
    }
}

#[test]
fn source_mutation_and_drop_leave_bytes_and_scalar_observations_owned() {
    let mut budget = ManagedBudget::new(16384);
    let paired;
    let mut observed = observation(256);
    observed.origin.recording = None;
    observed.raw_csdw = None;
    let original = observed;
    {
        let mut packet = vec![1, 2, 3, 4];
        packet.extend(0..=255u8);
        let mut pieces = [piece(40, 256, 11)];
        {
            let spans = [packet.as_slice()];
            paired = ProvenancedSetupFragment::admit(
                &Format1Data::new(&spans).unwrap(),
                observed,
                &pieces,
                &mut budget,
            )
            .unwrap();
        }
        packet.fill(0);
        pieces[0].block = Some(999);
        assert_eq!(pieces[0].block, Some(999));
    }
    observed.origin.input = Some(999);
    assert_eq!(observed.origin.input, Some(999));
    assert_eq!(
        paired.fragment().text_bytes(),
        (0..=255u8).collect::<Vec<_>>()
    );
    assert_eq!(paired.provenance().fragments()[0].observation(), original);
    assert_eq!(paired.provenance().pieces()[0].source().block, Some(11));
    assert_eq!(paired.fragment().csdw_bytes(), [1, 2, 3, 4]);
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ProvenancedSetupFragment>();
}

#[test]
fn aggregate_refusal_preserves_prior_pair_and_retry_needs_explicit_relief() {
    let spans: &[&[u8]] = &[b"\x01\x02\x03\x04X:a;"];
    let data = Format1Data::new(spans).unwrap();
    let pieces = [piece(40, 4, 11)];
    let mut budget = ManagedBudget::new(16384);
    budget.try_add(7).unwrap();
    let first =
        ProvenancedSetupFragment::admit(&data, observation(4), &pieces, &mut budget).unwrap();
    let charge = first.managed_bytes().unwrap();
    let pointer = first.fragment().text_bytes().as_ptr();
    budget.try_set_limit(7 + charge).unwrap();
    assert!(matches!(
        ProvenancedSetupFragment::admit(&data, observation(4), &pieces, &mut budget),
        Err(ProvenancedSetupAdmissionError::BudgetExhausted { .. })
    ));
    assert_eq!(budget.charged(), 7 + charge);
    assert_eq!(first.fragment().text_bytes().as_ptr(), pointer);
    assert_eq!(first.fragment().text_bytes(), b"X:a;");
    assert_eq!(
        first.provenance().fragments()[0].observation(),
        observation(4)
    );
    assert_eq!(first.managed_bytes(), Some(charge));
    drop(first);
    assert_eq!(budget.charged(), 7 + charge);
    budget.try_release(charge).unwrap();
    assert_eq!(budget.charged(), 7);
    let retried =
        ProvenancedSetupFragment::admit(&data, observation(4), &pieces, &mut budget).unwrap();
    assert_eq!(budget.charged(), 7 + retried.managed_bytes().unwrap());
    assert_eq!(retried.fragment().text_bytes(), b"X:a;");
    assert_eq!(
        format!("{retried:?}"),
        format!(
            "ProvenancedSetupFragment {{ text_len: 4, source_piece_count: 1, managed_bytes: Some({charge}), .. }}"
        )
    );
}

#[test]
fn empty_text_and_reported_input_errors_never_publish_a_partial_pair() {
    let spans: &[&[u8]] = &[b"\x01\x02\x03\x04"];
    let data = Format1Data::new(spans).unwrap();
    let mut budget = ManagedBudget::new(16384);
    let mut observed = observation(0);
    observed.text_span = None;
    let empty = ProvenancedSetupFragment::admit(&data, observed, &[], &mut budget).unwrap();
    assert!(empty.fragment().text_bytes().is_empty());
    assert_eq!(empty.provenance().fragments().len(), 1);
    assert_eq!(empty.provenance().fragments()[0].observation(), observed);
    let before = budget.charged();
    observed.raw_csdw = Some([9, 8, 7, 6]);
    assert!(matches!(
        ProvenancedSetupFragment::admit(&data, observed, &[], &mut budget),
        Err(ProvenancedSetupAdmissionError::PrefixMismatch { .. })
    ));
    assert_eq!(budget.charged(), before);
    let body_spans: &[&[u8]] = &[b"\x01\x02\x03\x04X:a;"];
    let body = Format1Data::new(body_spans).unwrap();
    observed = observation(4);
    observed.text_span = None;
    assert!(matches!(
        ProvenancedSetupFragment::admit(&body, observed, &[], &mut budget),
        Err(ProvenancedSetupAdmissionError::Provenance(_))
    ));
    assert_eq!(budget.charged(), before);
    assert!(empty.fragment().text_bytes().is_empty());
}

#[test]
fn public_preflight_includes_text_metadata_and_enclosing_inline() {
    let spans: &[&[u8]] = &[b"\x01\x02\x03\x04X:a;"];
    let data = Format1Data::new(spans).unwrap();
    let pieces = [piece(40, 4, 11)];
    let planned = size_of::<ProvenancedSetupFragment>()
        + 4
        + size_of::<SetupProvenanceFragment>()
        + size_of::<SetupProvenancePiece>();
    let mut budget = ManagedBudget::new(7 + planned - 1);
    budget.try_add(7).unwrap();
    assert!(
        matches!(ProvenancedSetupFragment::admit(&data, observation(4), &pieces, &mut budget), Err(ProvenancedSetupAdmissionError::BudgetExhausted { phase: irig106_tmats::AdmissionPhase::Preflight, charged: 7, requested: Some(n), overflowed: false, .. }) if n == planned)
    );
    assert_eq!(budget.charged(), 7);
    assert_eq!(data.csdw_bytes(), [1, 2, 3, 4]);
    assert_eq!(
        data.text_spans().flatten().copied().collect::<Vec<_>>(),
        b"X:a;"
    );
}
