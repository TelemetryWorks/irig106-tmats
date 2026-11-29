//! One-document retained metadata only; backing/source/record scope is separate.
use irig106_tmats::{
    AdmissionPhase, AdmittedNameCandidates, Group, IndexToken, ManagedBudget, NameCandidate,
    NameCandidatesAdmissionError, NameMatchError, NamePartPattern, NamePattern, NameSegment,
    ProjectionError, TmatsDocument,
};
use std::mem::size_of;
const RAW: &[u8] =
    b";;R-1\\TK1-3:a;R-2\\TK1-1:;r-01\\tK1-03:\xff;R-1\\TK1-3:a;T-1\\T\xffK1-3:v;R-1\\TK1-3";
fn parts() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Table 9-4 R-x\TK1-n, p. 9-48.
    [NamePartPattern::new(b"TK1", 1).unwrap()]
}
fn plan(entries: usize, matched: usize) -> usize {
    size_of::<AdmittedNameCandidates<'_>>()
        + entries * size_of::<NameCandidate<'_>>()
        + matched * (size_of::<NameSegment<'_>>() + size_of::<IndexToken<'_>>())
}

#[test]
fn collection_keeps_literal_members_errors_and_charges_embedded_captures_once() {
    let document = TmatsDocument::copy_source(RAW).unwrap();
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let mut budget = ManagedBudget::new(7 + plan(5, 4));
    budget.try_add(7).unwrap();
    let collection = document
        .admit_name_candidates(pattern, &mut budget)
        .unwrap();
    let inventory = collection.storage_inventory();
    assert_eq!(inventory.entry_count(), 5);
    assert_eq!(inventory.matched_count(), 4);
    assert_eq!(inventory.entry_capacity(), 5);
    assert_eq!(inventory.managed_collection_bytes(), Some(plan(5, 4)));
    assert_eq!(budget.charged(), 7 + plan(5, 4));
    assert_eq!(
        format!("{collection:?}"),
        "AdmittedNameCandidates { entry_count: 5, matched_count: 4, .. }"
    );
    for (candidate, (ordinal, start, len, value)) in collection.entries().iter().zip([
        (2, 2, 12, &b"a"[..]),
        (3, 14, 11, &b""[..]),
        (4, 25, 14, &b"\xff"[..]),
        (5, 39, 12, &b"a"[..]),
        (6, 51, 13, &b"v"[..]),
    ]) {
        assert_eq!(candidate.physical_ordinal(), ordinal);
        assert_eq!(candidate.raw_item().region().raw_span().start(), start);
        assert_eq!(candidate.raw_item().region().raw_span().len(), len);
        assert_eq!(candidate.raw_item().raw_value(), Some(value));
        assert_eq!(
            candidate.raw_item().raw_bytes().as_ptr(),
            document.source_bytes()[start..].as_ptr()
        );
        if ordinal == 6 {
            match candidate.matched_name().unwrap_err() {
                NameMatchError::Projection(ProjectionError::NonAsciiByte(span)) => {
                    assert_eq!((span.start(), span.len()), (56, 1))
                }
                error => panic!("unexpected projection error {error:?}"),
            }
        } else {
            assert!(candidate.matched_name().is_ok());
        }
    }
    drop(collection);
    assert_eq!(budget.charged(), 7 + plan(5, 4));
    budget.try_release(plan(5, 4)).unwrap();
    assert_eq!(budget.charged(), 7);
    let mut replay = Vec::new();
    document.write_to(&mut replay).unwrap();
    assert_eq!(replay, RAW);
}

#[test]
fn refusal_preserves_prior_collection_and_explicit_relief_allows_retry() {
    let document = TmatsDocument::copy_source(RAW).unwrap();
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let mut budget = ManagedBudget::new(plan(5, 4));
    let prior = document
        .admit_name_candidates(pattern, &mut budget)
        .unwrap();
    let before = (budget.limit(), budget.charged());
    match document
        .admit_name_candidates(pattern, &mut budget)
        .unwrap_err()
    {
        NameCandidatesAdmissionError::BudgetExhausted {
            phase,
            charged,
            requested,
            ..
        } => {
            assert_eq!(phase, AdmissionPhase::Preflight);
            assert_eq!(charged, plan(5, 4));
            assert_eq!(requested, Some(plan(5, 4)));
        }
        error => panic!("unexpected refusal {error:?}"),
    }
    assert_eq!((budget.limit(), budget.charged()), before);
    assert_eq!(prior.entries().len(), 5);
    assert_eq!(prior.entries()[0].raw_item().raw_value(), Some(&b"a"[..]));
    drop(prior);
    assert_eq!(budget.charged(), plan(5, 4));
    budget.try_release(plan(5, 4)).unwrap();
    assert_eq!(budget.charged(), 0);
    let retried = document
        .admit_name_candidates(pattern, &mut budget)
        .unwrap();
    assert_eq!(retried.entries().len(), 5);
    assert_eq!(budget.charged(), plan(5, 4));
    assert_eq!(document.source_bytes(), RAW);
}

#[test]
fn empty_and_error_only_collections_do_not_allocate_capture_vectors_from_metadata() {
    let parts = parts();
    let hostile = [NamePartPattern::new(b"TK1", usize::MAX).unwrap()];
    for pattern in [
        NamePattern::new(Group::R, true, &parts).unwrap(),
        NamePattern::new(Group::R, true, &hostile).unwrap(),
    ] {
        let empty = TmatsDocument::copy_source(b"G\\PN:x;").unwrap();
        let mut budget = ManagedBudget::new(plan(0, 0));
        let collection = empty.admit_name_candidates(pattern, &mut budget).unwrap();
        assert!(collection.entries().is_empty());
        assert_eq!(budget.charged(), plan(0, 0));
        let error_only = TmatsDocument::copy_source(b"T-1\\T\xffK1-3:v;").unwrap();
        let mut budget = ManagedBudget::new(plan(1, 0));
        let collection = error_only
            .admit_name_candidates(pattern, &mut budget)
            .unwrap();
        assert_eq!(collection.entries().len(), 1);
        assert!(collection.entries()[0].matched_name().is_err());
        assert_eq!(collection.storage_inventory().matched_count(), 0);
        assert_eq!(collection.storage_inventory().capture_heap_bytes(), Some(0));
        assert_eq!(budget.charged(), plan(1, 0));
    }
    let document = TmatsDocument::copy_source(b"R-1\\TK1-3:a;").unwrap();
    let pattern = NamePattern::new(Group::R, true, &hostile).unwrap();
    let mut budget = ManagedBudget::new(plan(0, 0));
    assert!(
        document
            .admit_name_candidates(pattern, &mut budget)
            .unwrap()
            .entries()
            .is_empty()
    );
}

#[test]
fn marker_gate_refuses_before_a_zero_budget_or_empty_inventory() {
    let document = TmatsDocument::copy_source(b"\xef\xbb\xbf").unwrap();
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let mut budget = ManagedBudget::new(0);
    match document
        .admit_name_candidates(pattern, &mut budget)
        .unwrap_err()
    {
        NameCandidatesAdmissionError::DocumentEncodingMarker(marker) => {
            assert_eq!((marker.span().start(), marker.span().len()), (0, 3))
        }
        error => panic!("unexpected marker refusal {error:?}"),
    }
    assert_eq!(budget.charged(), 0);
    assert_eq!(document.source_bytes(), b"\xef\xbb\xbf");
}
