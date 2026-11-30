//! Managed raw evidence only, not automatic diagnostic family relevance.
use irig106_tmats::{
    AdmittedDiagnosticName, AsciiIndexPosition as P, DiagnosticNameAdmissionError as E,
    DiagnosticParentPrefixRelation as R, Group, ManagedBudget, NamePartPattern, NamePattern,
    ProjectionError, TmatsDocument,
};
use std::mem::size_of;

#[test]
fn fixed_inline_charge_keeps_raw_item_ordinal_and_all_eof_bytes_without_a_copy() {
    let source = b";BROKEN;D-1\\MNF\\N-1-2:v;D-1\\MNF\\N-1-2:v";
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let before = budget.charged();
    for (ordinal, start, len) in [(2, 8, 16), (3, 24, 15)] {
        let charge = {
            let evidence = doc
                .admit_diagnostic_name(ordinal, &mut budget)
                .unwrap()
                .unwrap();
            assert_eq!(evidence.physical_ordinal(), ordinal);
            assert_eq!(evidence.raw_item().raw_bytes(), &source[start..start + len]);
            assert_eq!(
                evidence.raw_item().raw_bytes().as_ptr(),
                doc.source_bytes()[start..].as_ptr()
            );
            assert_eq!(
                evidence.managed_bytes(),
                size_of::<AdmittedDiagnosticName<'_>>()
            );
            if ordinal == 3 {
                assert!(evidence.raw_item().raw_code_name().is_none());
                assert!(evidence.raw_item().diagnostic_eof_name().unwrap().is_some());
            }
            evidence.managed_bytes()
        }; // Inline owner leaves scope; the ledger is not silently refunded.
        assert_eq!(budget.charged(), before + charge);
        budget.try_release(charge).unwrap();
        assert_eq!(budget.charged(), before);
    }
    fn send_sync<T: Send + Sync>() {}
    send_sync::<AdmittedDiagnosticName<'_>>();
    assert_eq!(doc.source_bytes(), source);
}

#[test]
fn exact_fit_refusal_prior_owner_and_explicit_relief_then_retry() {
    let source = b"D-1\\WP-1-1-2:v;";
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let initial = budget.charged();
    let charge = size_of::<AdmittedDiagnosticName<'_>>();
    budget.try_set_limit(initial + charge).unwrap();
    let before = {
        let first = doc.admit_diagnostic_name(0, &mut budget).unwrap().unwrap();
        let before = budget.charged();
        let pointer = first.raw_item().raw_bytes().as_ptr();
        assert_eq!(before, budget.limit());
        assert!(
            matches!(doc.admit_diagnostic_name(0,&mut budget),Err(E::BudgetExhausted(e)) if e.charged()==before && e.requested()==charge && e.limit()==before && !e.overflowed())
        );
        assert_eq!(budget.charged(), before);
        assert_eq!(first.raw_item().raw_bytes().as_ptr(), pointer);
        let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let query = TmatsDocument::copy_source(b"D-2\\WP-1-1-1-1:v;").unwrap();
        let key = query
            .raw_items()
            .next()
            .unwrap()
            .match_name(&pattern)
            .unwrap()
            .unwrap();
        assert!(matches!(
            first.raw_item().diagnostic_parent_prefix(
                &pattern,
                &[P::Occurrence],
                &[key.occurrence().unwrap()]
            ),
            Ok(Some(R::ExcludedParent { parent: 0, .. }))
        ));
        assert_eq!(budget.charged(), before);
        assert_eq!(
            format!("{first:?}"),
            "AdmittedDiagnosticName { physical_ordinal: 0, raw_span: Span { start: 0, len: 15 }, .. }"
        );
        before
    }; // Ending ownership does not release ledger credit.
    assert_eq!(budget.charged(), before);
    budget.try_release(charge).unwrap();
    let retry = doc.admit_diagnostic_name(0, &mut budget).unwrap().unwrap();
    assert_eq!(retry.raw_item().raw_bytes(), source);
    assert_eq!(budget.charged(), before);
}

#[test]
fn no_diagnostic_name_or_marker_never_charges_and_inline_overflow_is_typed() {
    let doc = TmatsDocument::copy_source(b";BROKEN;\r\n\x00\x1a").unwrap();
    let mut budget = ManagedBudget::new(0);
    for ordinal in 0..3 {
        assert!(
            doc.admit_diagnostic_name(ordinal, &mut budget)
                .unwrap()
                .is_none()
        );
        assert_eq!(budget.charged(), 0);
    }
    assert!(matches!(
        doc.admit_diagnostic_name(usize::MAX, &mut budget),
        Err(E::MissingPhysicalItem {
            physical_ordinal: usize::MAX
        })
    ));
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xfe\xff",
        b"\xff\xfe",
        b"\x00\x00\xfe\xff",
    ] {
        let mut s = marker.to_vec();
        s.extend_from_slice(b";D-1\\WP-1-1-2:v;");
        let doc = TmatsDocument::copy_source(&s).unwrap();
        for ordinal in 0..2 {
            assert!(matches!(
                doc.admit_diagnostic_name(ordinal, &mut budget),
                Err(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))
            ));
            assert_eq!(budget.charged(), 0);
        }
    }
    let doc = TmatsDocument::copy_source(b"D-1\\WP-1-1-2:v;").unwrap();
    let mut budget = ManagedBudget::new(usize::MAX);
    budget.try_add(usize::MAX).unwrap();
    assert!(
        matches!(doc.admit_diagnostic_name(0,&mut budget),Err(E::BudgetExhausted(e)) if e.charged()==usize::MAX && e.overflowed() && e.requested()==size_of::<AdmittedDiagnosticName<'_>>())
    );
    assert_eq!(budget.charged(), usize::MAX);
}
