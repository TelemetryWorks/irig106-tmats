use irig106_tmats::{
    Format1Data, ManagedBudget, OwnedSetupFragment, OwnedSetupFragments,
    SetupFragmentsAdmissionError,
};
use std::mem::size_of;

#[test]
fn ordered_fragments_keep_one_prefix_each_without_combining_or_borrowing_sources() {
    let mut budget = ManagedBudget::new(4096);
    let mut retained = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
    let cases: &[(&[u8], &[u8])] = &[
        (b"\x01\x02\x03\x04G\\PN:a", b"G\\PN:a"),
        (b"\x05\x06\x07\x08b;\0\xff", b"b;\0\xff"),
        (b"\x09\x0a\x0b\x0c", b""),
    ];
    for (raw, _) in cases {
        let mut source = raw.to_vec();
        {
            let spans = [source.as_slice()];
            retained
                .try_append(&Format1Data::new(&spans).unwrap(), &mut budget)
                .unwrap();
        }
        source.fill(0);
    }
    assert_eq!(retained.text_len(), 10);
    assert_eq!(retained.fragments().len(), 3);
    assert_eq!(
        retained.text_spans().collect::<Vec<_>>(),
        [b"G\\PN:a".as_slice(), b"b;\0\xff", b""]
    );
    for (fragment, (_, expected)) in retained.fragments().iter().zip(cases) {
        assert_eq!(fragment.text_bytes(), *expected);
    }
    assert_eq!(retained.fragments()[0].csdw_bytes(), [1, 2, 3, 4]);
    assert_eq!(retained.fragments()[1].csdw_bytes(), [5, 6, 7, 8]);
    assert_eq!(retained.fragments()[2].csdw_bytes(), [9, 10, 11, 12]);
    // Independent formula: ten literal text bytes, slot capacity, collection inline.
    assert_eq!(
        retained.fragments()[0].storage_inventory().text_capacity(),
        6
    );
    assert_eq!(
        retained.fragments()[1].storage_inventory().text_capacity(),
        4
    );
    assert_eq!(
        retained.fragments()[2].storage_inventory().text_capacity(),
        0
    );
    let expected = size_of::<OwnedSetupFragments>()
        + retained.fragment_capacity() * size_of::<OwnedSetupFragment>()
        + 10;
    assert_eq!(budget.charged(), expected);
    assert_eq!(retained.managed_bytes(), Some(expected));
    assert_eq!(
        format!("{retained:?}"),
        format!(
            "OwnedSetupFragments {{ fragment_count: 3, text_len: 10, managed_bytes: {:?}, .. }}",
            retained.managed_bytes()
        )
    );
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<OwnedSetupFragments>();
}

#[test]
fn refusal_keeps_prior_bytes_capacities_pointers_and_charge_then_explicit_retry() {
    let spans: &[&[u8]] = &[b"1234X:a;"];
    let data = Format1Data::new(spans).unwrap();
    let mut budget = ManagedBudget::new(4096);
    let mut retained = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
    retained.try_append(&data, &mut budget).unwrap();
    let before = retained.managed_bytes().unwrap();
    let pointer = retained.fragments()[0].text_bytes().as_ptr();
    let slots = retained.fragment_capacity();
    let slot_pointer = retained.fragments().as_ptr();
    budget.try_set_limit(before).unwrap();
    assert!(matches!(
        retained.try_append(&data, &mut budget),
        Err(SetupFragmentsAdmissionError::BudgetExhausted { .. })
    ));
    assert_eq!(budget.charged(), before);
    assert_eq!(retained.managed_bytes(), Some(before));
    assert_eq!(retained.fragment_capacity(), slots);
    assert_eq!(retained.fragments().as_ptr(), slot_pointer);
    assert_eq!(retained.text_len(), 4);
    assert_eq!(retained.fragments().len(), 1);
    assert_eq!(retained.fragments()[0].text_bytes(), b"X:a;");
    assert_eq!(retained.fragments()[0].text_bytes().as_ptr(), pointer);
    // Capacity relief is explicit; the refused append was not buffered.
    budget.try_set_limit(4096).unwrap();
    assert_eq!(retained.fragments().len(), 1);
    retained.try_append(&data, &mut budget).unwrap();
    assert_eq!(retained.fragments().len(), 2);
    assert_eq!(retained.fragments()[0].text_bytes().as_ptr(), pointer);
    assert_eq!(budget.charged(), retained.managed_bytes().unwrap());
    let charge = retained.managed_bytes().unwrap();
    drop(retained);
    assert_eq!(budget.charged(), charge);
    budget.try_release(charge).unwrap();
    assert_eq!(budget.charged(), 0);
}

#[test]
fn shared_ledger_refuses_other_collection_until_real_relief_then_retries() {
    let spans: &[&[u8]] = &[b"1234X:;"];
    let data = Format1Data::new(spans).unwrap();
    let mut budget = ManagedBudget::new(4096);
    let mut first = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
    let mut second = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
    first.try_append(&data, &mut budget).unwrap();
    let charge = budget.charged();
    budget.try_set_limit(charge).unwrap();
    assert!(second.try_append(&data, &mut budget).is_err());
    assert!(second.fragments().is_empty());
    let released = first.managed_bytes().unwrap();
    drop(first);
    budget.try_release(released).unwrap();
    second.try_append(&data, &mut budget).unwrap();
    assert_eq!(second.fragments()[0].text_bytes(), b"X:;");
    assert_eq!(budget.charged(), second.managed_bytes().unwrap());
}

#[test]
fn empty_collection_is_charged_and_zero_limit_refuses_without_allocation() {
    let mut budget = ManagedBudget::new(0);
    assert!(matches!(
        OwnedSetupFragments::admit_empty(&mut budget),
        Err(SetupFragmentsAdmissionError::BudgetExhausted { .. })
    ));
    assert_eq!(budget.charged(), 0);
    let inline = size_of::<OwnedSetupFragments>();
    budget.try_set_limit(inline).unwrap();
    let retained = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
    assert_eq!(retained.fragment_capacity(), 0);
    assert_eq!(retained.text_len(), 0);
    assert_eq!(retained.managed_bytes(), Some(inline));
    assert_eq!(budget.charged(), inline);
}
