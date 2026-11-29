//! Standalone capture admission; legacy lookups and backing owners are separate.
use irig106_tmats::{
    AdmissionPhase, Group, IndexToken, ManagedBudget, NameCaptureAdmissionError, NameMatch,
    NameMatchError, NamePartPattern, NamePattern, NameSegment, ProjectionError, TmatsDocument,
};
use std::mem::size_of;
fn parts() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Ch9 Table 9-4 R-x\TK1-n, p. 9-48.
    [NamePartPattern::new(b"TK1", 1).unwrap()]
}
fn planned() -> usize {
    size_of::<NameMatch<'_>>() + size_of::<NameSegment<'_>>() + size_of::<IndexToken<'_>>()
}

#[test]
fn exact_fit_matches_literal_spans_and_existing_identity_without_auto_refund() {
    let source = b"r-01\\tK1-003:\xff;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let item = document.raw_items().next().unwrap();
    let mut budget = ManagedBudget::new(7 + planned());
    budget.try_add(7).unwrap();
    let matched = item
        .admit_name_match(&pattern, &mut budget)
        .unwrap()
        .unwrap();
    assert_eq!(matched, item.match_name(&pattern).unwrap().unwrap());
    assert_eq!(matched.occurrence().unwrap().raw_bytes(), b"01");
    assert_eq!(matched.segments()[0].indices()[0].raw_bytes(), b"003");
    assert_eq!(matched.raw_name_span().start(), 0);
    assert_eq!(matched.raw_name_span().len(), 12);
    assert_eq!(matched.noncanonical_findings().count(), 2);
    let actual = matched.storage_inventory().managed_capture_bytes().unwrap();
    assert_eq!(actual, planned());
    assert_eq!(budget.charged(), 7 + actual);
    drop(matched);
    assert_eq!(budget.charged(), 7 + actual);
    budget.try_release(actual).unwrap();
    assert_eq!(budget.charged(), 7);
    assert_eq!(item.raw_value(), Some(&b"\xff"[..]));
    assert_eq!(document.source_bytes(), source);
}

#[test]
fn refusal_preserves_prior_capture_and_explicit_retry_after_relief_succeeds() {
    let document = TmatsDocument::copy_source(b"R-1\\TK1-3:a;").unwrap();
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let item = document.raw_items().next().unwrap();
    let mut budget = ManagedBudget::new(planned());
    let prior = item
        .admit_name_match(&pattern, &mut budget)
        .unwrap()
        .unwrap();
    let before = (budget.limit(), budget.charged());
    match item.admit_name_match(&pattern, &mut budget).unwrap_err() {
        NameCaptureAdmissionError::BudgetExhausted {
            phase,
            charged,
            requested,
            overflowed,
            ..
        } => {
            assert_eq!(phase, AdmissionPhase::Preflight);
            assert_eq!(charged, planned());
            assert_eq!(requested, Some(planned()));
            assert!(!overflowed);
        }
        error => panic!("unexpected refusal {error:?}"),
    }
    assert_eq!((budget.limit(), budget.charged()), before);
    assert_eq!(prior, item.match_name(&pattern).unwrap().unwrap());
    let charge = prior.storage_inventory().managed_capture_bytes().unwrap();
    drop(prior);
    assert_eq!(budget.charged(), charge);
    budget.try_release(charge).unwrap();
    assert_eq!(budget.charged(), 0); // No automatic retry/buffering.
    let retried = item
        .admit_name_match(&pattern, &mut budget)
        .unwrap()
        .unwrap();
    assert_eq!(retried, item.match_name(&pattern).unwrap().unwrap());
    assert_eq!(budget.charged(), charge);
    assert_eq!(document.source_bytes(), b"R-1\\TK1-3:a;");
}

#[test]
fn nonmatches_and_hostile_metadata_do_not_debit_even_a_zero_budget() {
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for source in [
        &b"R-1\\TK1-3\\X:a;"[..],
        b"R-1/TK1-3:a;",
        b"R-1\\TK1-3",
        b"BROKEN;",
        b"T-1\\TK1-3:a;",
    ] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let mut budget = ManagedBudget::new(0);
        let result = document
            .raw_items()
            .next()
            .unwrap()
            .admit_name_match(&pattern, &mut budget)
            .unwrap();
        assert!(result.is_none());
        assert_eq!((budget.limit(), budget.charged()), (0, 0));
        assert_eq!(document.source_bytes(), source);
    }
    let document = TmatsDocument::copy_source(b"R-1\\TK1-3:a;").unwrap();
    let hostile = [NamePartPattern::new(b"TK1", usize::MAX).unwrap()];
    let hostile = NamePattern::new(Group::R, true, &hostile).unwrap();
    let mut budget = ManagedBudget::new(0);
    assert!(
        document
            .raw_items()
            .next()
            .unwrap()
            .admit_name_match(&hostile, &mut budget)
            .unwrap()
            .is_none()
    );
    assert_eq!(budget.charged(), 0);
}

#[test]
fn projection_refusal_keeps_cause_source_and_ledger() {
    let parts = parts();
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    for source in [&b"R-1\\T\xffK1-3:a;"[..], &b"\xef\xbb\xbfR-1\\TK1-3:a;"[..]] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let mut budget = ManagedBudget::default();
        budget.try_add(7).unwrap();
        let error = document
            .raw_items()
            .next()
            .unwrap()
            .admit_name_match(&pattern, &mut budget)
            .unwrap_err();
        match error {
            NameCaptureAdmissionError::Match(NameMatchError::Projection(
                ProjectionError::NonAsciiByte(span),
            )) => assert_eq!((span.start(), span.len()), (5, 1)),
            NameCaptureAdmissionError::Match(NameMatchError::Projection(
                ProjectionError::UnsupportedLeadingMarker(marker),
            )) => assert_eq!((marker.span().start(), marker.span().len()), (0, 3)),
            error => panic!("unexpected projection error {error:?}"),
        }
        assert_eq!(budget.charged(), 7);
        let mut replay = Vec::new();
        document.write_to(&mut replay).unwrap();
        assert_eq!(replay, source);
    }
}

#[test]
fn nested_and_unindexed_admission_use_exact_source_validated_counts() {
    // 106-24R1 Tables 9-2 p. 9-10 and 9-7 p. 9-117.
    let g_parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let d_parts = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    for (source, pattern, segments, indices, occurrence) in [
        (
            &b"G\\PN:;"[..],
            NamePattern::new(Group::G, false, &g_parts).unwrap(),
            1,
            0,
            false,
        ),
        (
            &b"D-01\\MNF\\N-002-3-0004:v;"[..],
            NamePattern::new(Group::D, true, &d_parts).unwrap(),
            2,
            3,
            true,
        ),
    ] {
        let document = TmatsDocument::copy_source(source).unwrap();
        let expected = size_of::<NameMatch<'_>>()
            + segments * size_of::<NameSegment<'_>>()
            + indices * size_of::<IndexToken<'_>>();
        let mut budget = ManagedBudget::new(7 + expected);
        budget.try_add(7).unwrap();
        let item = document.raw_items().next().unwrap();
        let admitted = item
            .admit_name_match(&pattern, &mut budget)
            .unwrap()
            .unwrap();
        assert_eq!(admitted, item.match_name(&pattern).unwrap().unwrap());
        let inventory = admitted.storage_inventory();
        assert_eq!(inventory.segment_count(), segments);
        assert_eq!(inventory.path_index_count(), Some(indices));
        assert_eq!(inventory.has_occurrence(), occurrence);
        assert_eq!(inventory.managed_capture_bytes(), Some(expected));
        assert_eq!(budget.charged(), 7 + expected);
        assert_eq!(document.source_bytes(), source);
    }
}
