//! Retained Q5 diagnostic literal matches, never field/record qualification.
use irig106_tmats::{
    AdmissionPhase, AdmittedLiteralNameCandidates, LiteralCandidatesAdmissionError,
    LiteralNameCandidate, LiteralNameQueryError, ManagedBudget, ProjectionError, Span,
    TmatsDocument,
};
use std::mem::size_of;

#[test]
fn retained_literal_matches_and_foreign_errors_keep_raw_order_and_borrowed_source() {
    let source = b";odd*:a;ODD*:;other:x;T\xff:v;odd*:\xff;oddXYZ:y;odd*:a;tail";
    let mut budget = ManagedBudget::new(65536);
    let document = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let before = budget.charged();
    let collection = {
        let mut query = b"ODD*".to_vec();
        let collection = document
            .admit_literal_name_candidates(&query, &mut budget)
            .unwrap();
        query.fill(b'x');
        drop(query); // retained candidates borrow the document, NOT the query
        collection
    };
    let expected = [
        (1, 1, 7, b"a".as_slice(), true),
        (2, 8, 6, b"".as_slice(), true),
        (4, 22, 5, b"v".as_slice(), false),
        (5, 27, 7, b"\xff".as_slice(), true),
        (7, 43, 7, b"a".as_slice(), true),
    ];
    assert_eq!(collection.entries().len(), 5);
    for (entry, (ordinal, start, len, value, matched)) in collection.entries().iter().zip(expected)
    {
        assert_eq!(entry.physical_ordinal(), ordinal);
        assert_eq!(entry.match_status().is_ok(), matched);
        assert_eq!(entry.raw_item().raw_value(), Some(value));
        assert_eq!(entry.raw_item().raw_bytes(), &source[start..start + len]);
        assert_eq!(
            entry.raw_item().raw_bytes().as_ptr(),
            document.source_bytes()[start..].as_ptr()
        );
        if !matched {
            assert_eq!(
                entry.match_status(),
                Err(ProjectionError::NonAsciiByte(
                    Span::new(23, 1, source.len()).unwrap()
                ))
            );
        }
    }
    let expected_charge = size_of::<AdmittedLiteralNameCandidates<'_>>()
        + collection.entry_capacity() * size_of::<LiteralNameCandidate<'_>>();
    assert_eq!(collection.managed_bytes(), Some(expected_charge));
    assert_eq!(budget.charged(), before + expected_charge);
    assert_eq!(
        format!("{collection:?}"),
        "AdmittedLiteralNameCandidates { entry_count: 5, .. }"
    );
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn aggregate_refusal_keeps_prior_collection_and_explicit_release_allows_retry() {
    let mut budget = ManagedBudget::new(65536);
    budget.try_add(7).unwrap();
    let document = TmatsDocument::admit_source(b"odd*:a;odd*:a;", &mut budget).unwrap();
    let first = document
        .admit_literal_name_candidates(b"odd*", &mut budget)
        .unwrap();
    let charge = first.managed_bytes().unwrap();
    let before = budget.charged();
    let pointer = first.entries().as_ptr();
    budget.try_set_limit(before).unwrap();
    assert!(
        matches!(document.admit_literal_name_candidates(b"odd*", &mut budget),
        Err(LiteralCandidatesAdmissionError::BudgetExhausted {
            phase: AdmissionPhase::Preflight, charged, requested: Some(n), ..
        }) if charged == before && n == charge)
    );
    assert_eq!(budget.charged(), before);
    assert_eq!(first.entries().as_ptr(), pointer);
    assert_eq!(first.entries().len(), 2);
    assert_eq!(document.source_bytes(), b"odd*:a;odd*:a;");
    drop(first);
    assert_eq!(budget.charged(), before); // Drop never silently refunds
    budget.try_release(charge).unwrap();
    let retry = document
        .admit_literal_name_candidates(b"odd*", &mut budget)
        .unwrap();
    assert_eq!(retry.entries().len(), 2);
    assert_eq!(budget.charged(), before);
}

#[test]
fn empty_and_error_only_collections_are_charged_but_invalid_queries_refuse_first() {
    let mut budget = ManagedBudget::new(65536);
    let document = TmatsDocument::admit_source(b"T\xff:v;", &mut budget).unwrap();
    let before = budget.charged();
    let errors = document
        .admit_literal_name_candidates(b"unknown", &mut budget)
        .unwrap();
    assert_eq!(errors.entries().len(), 1);
    assert!(errors.entries()[0].match_status().is_err());
    assert_eq!(budget.charged(), before + errors.managed_bytes().unwrap());
    let empty_doc = TmatsDocument::copy_source(b"other:v;tail").unwrap();
    let before = budget.charged();
    let empty = empty_doc
        .admit_literal_name_candidates(b"unknown", &mut budget)
        .unwrap();
    assert!(empty.entries().is_empty());
    assert_eq!(empty.entry_capacity(), 0);
    assert_eq!(
        budget.charged(),
        before + size_of::<AdmittedLiteralNameCandidates<'_>>()
    );
    let before = budget.charged();
    budget.try_set_limit(before).unwrap();
    assert!(matches!(
        document.admit_literal_name_candidates(b"\xff", &mut budget),
        Err(LiteralCandidatesAdmissionError::Query(
            LiteralNameQueryError::Query(_)
        ))
    ));
    assert_eq!(budget.charged(), before);
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xfe\xff",
        b"\0\0\xfe\xff",
    ] {
        let marked = TmatsDocument::copy_source(marker).unwrap();
        assert!(matches!(
            marked.admit_literal_name_candidates(b"unknown", &mut budget),
            Err(LiteralCandidatesAdmissionError::Query(
                LiteralNameQueryError::DocumentEncodingMarker(_)
            ))
        ));
        assert_eq!(budget.charged(), before);
    }
}
