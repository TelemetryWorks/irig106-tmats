//! Single-fragment ownership only; no joining, provenance or real core adapter.
use irig106_tmats::{
    AdmissionPhase, Format1Data, ManagedBudget, OwnedSetupFragment, PairedDataSpans,
    SetupFragmentAdmissionError,
};
use std::{cell::Cell, mem::size_of, rc::Rc};
fn charge(bytes: usize) -> usize {
    size_of::<OwnedSetupFragment>() + bytes
}

#[test]
fn all_small_partitions_copy_raw_text_and_one_prefix_only() {
    let raw = b"\x01\x02\x03\x04\xef\xbb\xbfX:;";
    for mask in 0..512 {
        let mut parts = vec![&raw[..0]];
        let mut start = 0;
        for end in 1..raw.len() {
            if mask & (1 << (end - 1)) != 0 {
                parts.push(&raw[start..end]);
                start = end;
            }
        }
        parts.push(&raw[start..]);
        parts.push(&raw[..0]);
        let data = Format1Data::new(&parts).unwrap();
        let mut budget = ManagedBudget::new(charge(6));
        let fragment = OwnedSetupFragment::admit(&data, &mut budget).unwrap();
        assert_eq!(fragment.text_bytes(), b"\xef\xbb\xbfX:;");
        assert_eq!(fragment.csdw_bytes(), [1, 2, 3, 4]);
        assert_eq!(fragment.storage_inventory().text_len(), 6);
        assert_eq!(
            fragment.storage_inventory().managed_fragment_bytes(),
            Some(charge(6))
        );
        assert_eq!(budget.charged(), charge(6));
        assert_eq!(
            format!("{fragment:?}"),
            "OwnedSetupFragment { text_len: 6, text_capacity: 6, .. }"
        );
        assert_eq!(raw, b"\x01\x02\x03\x04\xef\xbb\xbfX:;");
    }
}

#[test]
fn owned_copy_survives_caller_mutation_drop_and_contains_every_byte() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<OwnedSetupFragment>();
    let mut source = vec![0, 1, 2, 3];
    source.extend(0..=255);
    let mut budget = ManagedBudget::new(charge(256));
    let fragment = {
        let pieces = [&source[..2], &source[2..9], &source[9..]];
        let data = Format1Data::new(&pieces).unwrap();
        let result = OwnedSetupFragment::admit(&data, &mut budget).unwrap();
        assert_ne!(result.text_bytes().as_ptr(), source[4..].as_ptr());
        result
    };
    source.fill(0);
    drop(source);
    assert_eq!(fragment.text_bytes(), &(0..=255).collect::<Vec<u8>>());
    assert_eq!(fragment.csdw_bytes(), [0, 1, 2, 3]);
    assert_eq!(budget.charged(), charge(256));
}

#[test]
fn refusal_keeps_prior_text_and_charge_then_explicit_relief_allows_retry() {
    let parts: &[&[u8]] = &[b"\0\0", b"\0\0X:;"];
    let data = Format1Data::new(parts).unwrap();
    let mut budget = ManagedBudget::new(7 + charge(3));
    budget.try_add(7).unwrap();
    let prior = OwnedSetupFragment::admit(&data, &mut budget).unwrap();
    let before = (budget.limit(), budget.charged());
    match OwnedSetupFragment::admit(&data, &mut budget).unwrap_err() {
        SetupFragmentAdmissionError::BudgetExhausted {
            phase,
            charged,
            requested,
            ..
        } => {
            assert_eq!(phase, AdmissionPhase::Preflight);
            assert_eq!(charged, 7 + charge(3));
            assert_eq!(requested, Some(charge(3)));
        }
        other => panic!("unexpected refusal {other:?}"),
    }
    assert_eq!((budget.limit(), budget.charged()), before);
    assert_eq!(prior.text_bytes(), b"X:;");
    drop(prior);
    assert_eq!(budget.charged(), 7 + charge(3));
    budget.try_release(charge(3)).unwrap();
    assert_eq!(budget.charged(), 7);
    let retried = OwnedSetupFragment::admit(&data, &mut budget).unwrap();
    assert_eq!(retried.text_bytes(), b"X:;");
    assert_eq!(budget.charged(), before.1);
}

#[test]
fn empty_text_still_charges_inline_metadata_without_claiming_completeness() {
    let parts: &[&[u8]] = &[b"\x01", b"\x02\x03\x04"];
    let data = Format1Data::new(parts).unwrap();
    let mut budget = ManagedBudget::new(charge(0));
    let fragment = OwnedSetupFragment::admit(&data, &mut budget).unwrap();
    assert!(fragment.text_bytes().is_empty());
    assert_eq!(fragment.csdw_bytes(), [1, 2, 3, 4]);
    assert_eq!(fragment.storage_inventory().text_capacity(), 0);
    assert_eq!(budget.charged(), charge(0));
}

#[test]
fn paired_current_packet_source_is_released_while_owned_text_remains() {
    struct Packet {
        bytes: Vec<u8>,
        drops: Rc<Cell<usize>>,
    }
    impl Drop for Packet {
        fn drop(&mut self) {
            self.drops.set(self.drops.get() + 1);
        }
    }
    let drops = Rc::new(Cell::new(0));
    let mut budget = ManagedBudget::default();
    let fragment = {
        let packet = Packet {
            bytes: b"\0\0\0\0X:;".to_vec(),
            drops: Rc::clone(&drops),
        };
        let evidence = "unchanged evidence";
        let source = "packet identity";
        let pair = PairedDataSpans::admit(
            || [&packet.bytes[..2], &packet.bytes[2..]].into_iter(),
            &evidence,
            &source,
            &mut budget,
        )
        .unwrap();
        let fragment =
            OwnedSetupFragment::admit(&pair.format1_data().unwrap(), &mut budget).unwrap();
        let metadata = pair.metadata_bytes();
        drop(pair);
        budget.try_release(metadata).unwrap();
        assert_eq!(drops.get(), 0);
        fragment
    };
    assert_eq!(drops.get(), 1);
    assert_eq!(fragment.text_bytes(), b"X:;");
    assert_eq!(budget.charged(), charge(3));
    // This is a borrow/ownership oracle, not a real BlockPool/API progress test.
}
