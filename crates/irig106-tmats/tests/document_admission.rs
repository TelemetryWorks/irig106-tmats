//! Owner budget policy: actual document capacity/atomicity, not full assembler proof.

use irig106_tmats::{
    AdmissionPhase, DocumentAdmissionError, FramedRegion, ManagedBudget, TmatsDocument,
};
use std::mem::size_of;
use std::sync::Mutex;

fn actual_charge(document: &TmatsDocument) -> usize {
    let inventory = document.storage_inventory();
    let expected = inventory.source_capacity()
        + inventory.region_capacity() * size_of::<FramedRegion>()
        + size_of::<TmatsDocument>();
    assert_eq!(inventory.managed_document_bytes(), Some(expected));
    expected
}

#[test]
fn semicolon_metadata_is_refused_before_admission_without_state_change() {
    let source = [b';'; 4096];
    let planned = 4096 + 4096 * size_of::<FramedRegion>() + size_of::<TmatsDocument>();
    let mut budget = ManagedBudget::new(planned - 1);
    budget.try_add(7).unwrap();
    let before = (budget.limit(), budget.charged());
    let error = TmatsDocument::admit_source(&source, &mut budget).unwrap_err();
    match error {
        DocumentAdmissionError::BudgetExhausted {
            phase,
            limit,
            charged,
            requested,
            overflowed,
            source_len,
            region_count,
        } => {
            assert_eq!(phase, AdmissionPhase::Preflight);
            assert_eq!((limit, charged, requested), (planned - 1, 7, Some(planned)));
            assert_eq!((source_len, region_count, overflowed), (4096, 4096, false));
        }
        other => panic!("unexpected typed failure: {other:?}"),
    }
    assert_eq!((budget.limit(), budget.charged()), before);
    assert_eq!(source, [b';'; 4096]);
}

#[test]
fn refused_second_document_preserves_first_and_explicit_retry_after_relief_succeeds() {
    let source = b"X:v;";
    let mut budget = ManagedBudget::default();
    let first = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let charge = actual_charge(&first);
    let planned = 4 + size_of::<FramedRegion>() + size_of::<TmatsDocument>();
    budget.try_set_limit(charge + planned - 1).unwrap();
    let before = (budget.limit(), budget.charged());
    assert!(matches!(
        TmatsDocument::admit_source(source, &mut budget),
        Err(DocumentAdmissionError::BudgetExhausted { .. })
    ));
    assert_eq!((budget.limit(), budget.charged()), before);
    assert_eq!(first.source_bytes(), source);
    assert_eq!(
        first.raw_items().next().unwrap().raw_value(),
        Some(&b"v"[..])
    );
    drop(first);
    assert_eq!(budget.charged(), charge); // No hidden ledger refund/retry.
    budget.try_release(charge).unwrap();
    assert_eq!(budget.charged(), 0);
    let retry = TmatsDocument::admit_source(source, &mut budget).unwrap();
    assert_eq!(retry.source_bytes(), source);
    assert_eq!(budget.charged(), actual_charge(&retry));
}

#[test]
fn actual_source_metadata_and_inline_control_are_charged_even_for_empty_text() {
    let mut empty_budget = ManagedBudget::new(size_of::<TmatsDocument>());
    let empty = TmatsDocument::admit_source(b"", &mut empty_budget).unwrap();
    assert_eq!(empty_budget.charged(), size_of::<TmatsDocument>());
    assert_eq!(empty.raw_items().count(), 0);
    let mut budget = ManagedBudget::default();
    let mut expected = 0;
    for source in [&b""[..], b";;;;", b"X:\0\xff;cut", b"\xef\xbb\xbfX:v;"] {
        let document = TmatsDocument::admit_source(source, &mut budget).unwrap();
        expected += actual_charge(&document);
        assert_eq!(budget.charged(), expected);
        let mut replay = Vec::new();
        document.write_to(&mut replay).unwrap();
        assert_eq!(replay, source);
        if source.starts_with(b"\xef\xbb\xbf") {
            assert!(document.check_leading_encoding_marker().is_err());
        }
        // Dropping without releasing remains conservatively charged.
    }
}

#[test]
fn threads_share_one_ledger_with_one_lock_covering_each_whole_admission() {
    let budget = Mutex::new(ManagedBudget::new(4096));
    let documents = std::thread::scope(|scope| {
        let first = scope.spawn(|| {
            let mut guard = budget.lock().unwrap();
            TmatsDocument::admit_source(b"X:a;", &mut guard).unwrap()
        });
        let second = scope.spawn(|| {
            let mut guard = budget.lock().unwrap();
            TmatsDocument::admit_source(b"Y:b;", &mut guard).unwrap()
        });
        [first.join().unwrap(), second.join().unwrap()]
    });
    let total: usize = documents.iter().map(actual_charge).sum();
    assert_eq!(budget.lock().unwrap().charged(), total);
    assert_eq!(documents[0].source_bytes(), b"X:a;");
    assert_eq!(documents[1].source_bytes(), b"Y:b;");
    drop(documents);
    budget.lock().unwrap().try_release(total).unwrap();
    assert_eq!(budget.lock().unwrap().charged(), 0);
}
