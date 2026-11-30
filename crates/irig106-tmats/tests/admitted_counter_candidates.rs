//! #194 slice 3a, INT-035–040; WP: 106-24R1 Table 9-7 p.9-117.
use irig106_tmats::{
    AdmissionPhase, AdmittedCounterIndexCandidates, AsciiIndexPosition as P, AsciiNameShape as S,
    CounterCandidatesAdmissionError as E, CounterIndexCandidate, CounterIndexRead as R,
    CounterIndexSelection, CounterIndexSelectionError, DiagnosticParentCompatibility,
    DiagnosticParentPrefixRelation as Prefix, Group, IndexToken, ManagedBudget, NamePartPattern,
    NamePattern, ProjectionError, Span, TmatsDocument,
};
use std::mem::size_of;
fn idx(doc: &TmatsDocument) -> IndexToken<'_> {
    doc.index_token(Span::new(0, doc.source_bytes().len(), doc.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}
fn part(index: usize) -> P {
    P::PartIndex { part: 0, index }
}

#[test]
fn retained_all_regions_keep_adjacent_copies_and_source_facts_without_query_retention() {
    let source = b";D-1\\WP-1-1-1-2:a;D-1\\WP-1-1-1-2:a;D-1\\WP-1-1-x-2:;D-2\\WP-1-1-1:v;D-1\\W\xff-1-1-1-2:v;G\\PN:v;BROKEN;D-1\\WP-1-1-1-2:a;tail";
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let before = budget.charged();
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let owner = {
        let parts = [NamePartPattern::new(b"wp", 4).unwrap()];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let selection = CounterIndexSelection::new(pattern, &parents, part(3)).unwrap();
        let query_source = TmatsDocument::copy_source(b"01").unwrap();
        let query = idx(&query_source);
        doc.admit_counter_index_candidates(selection, &[&query; 4], &mut budget)
            .unwrap()
    };
    let entries = owner.entries();
    assert_eq!(entries.len(), 10);
    for (i, (start, len)) in [
        (0, 1),
        (1, 17),
        (18, 17),
        (35, 16),
        (51, 15),
        (66, 17),
        (83, 7),
        (90, 7),
        (97, 17),
        (114, 4),
    ]
    .into_iter()
    .enumerate()
    {
        let entry = &entries[i];
        assert_eq!(entry.physical_ordinal(), i);
        assert_eq!(
            entry.raw_item().region().raw_span(),
            Span::new(start, len, source.len()).unwrap()
        );
        assert_eq!(entry.raw_item().raw_bytes(), &source[start..start + len]);
        assert_eq!(
            entry.raw_item().raw_bytes().as_ptr(),
            doc.source_bytes()[start..].as_ptr()
        );
        match entry.read().unwrap() {
            R::Aligned(e) => {
                assert!((1..=3).contains(&i) || i == 8);
                assert_eq!(e.governed().raw_bytes(), b"2");
                assert_eq!(
                    e.parent_compatibility(),
                    DiagnosticParentCompatibility::Compatible
                );
                assert_eq!(e.unreadable_parent_count(), usize::from(i == 3));
            }
            R::Unaligned(probe) => match i {
                0 | 7 | 9 => assert_eq!(probe.shape(), S::NoFramedName),
                4 => assert_eq!(probe.shape(), S::WrongShape),
                5 => assert!(matches!(probe.shape(), S::NeedsDamageAnalysis { .. })),
                6 => assert_eq!(probe.shape(), S::LiteralMismatch),
                _ => panic!("lost aligned evidence"),
            },
        }
        let prefix = match i {
            4 => Some(Prefix::ExcludedParent {
                parent: 0,
                source_span: Span::new(53, 1, source.len()).unwrap(),
            }),
            5 => Some(Prefix::NoContradiction),
            _ => None,
        };
        assert_eq!(entry.prefix_constraint().unwrap(), prefix);
    }
    assert_eq!(
        entries[1].raw_item().raw_bytes(),
        entries[2].raw_item().raw_bytes()
    );
    assert_ne!(
        entries[1].raw_item().raw_bytes().as_ptr(),
        entries[2].raw_item().raw_bytes().as_ptr()
    );
    assert_eq!(
        entries[1].raw_item().raw_bytes(),
        entries[8].raw_item().raw_bytes()
    );
    assert_ne!(
        entries[1].raw_item().raw_bytes().as_ptr(),
        entries[8].raw_item().raw_bytes().as_ptr()
    );
    assert_eq!(entries[3].raw_item().raw_value(), Some(b"".as_slice()));
    let expected = size_of::<AdmittedCounterIndexCandidates<'_, '_>>()
        + owner.entry_capacity() * size_of::<CounterIndexCandidate<'_, '_>>();
    assert_eq!(owner.managed_bytes(), Some(expected));
    assert_eq!(budget.charged(), before + expected);
    assert_eq!(
        format!("{owner:?}"),
        "AdmittedCounterIndexCandidates { entry_count: 10, .. }"
    );
    assert_eq!(doc.source_bytes(), source);
}

#[test]
fn aggregate_refusal_preserves_prior_owner_then_explicit_release_allows_retry() {
    let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let selection = CounterIndexSelection::new(pattern, &[], part(3)).unwrap();
    let source = b"D-1\\WP-1-1-1-2:a;D-1\\WP-1-1-1-2:a;";
    let mut budget = ManagedBudget::new(65536);
    budget.try_add(7).unwrap();
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let first = doc
        .admit_counter_index_candidates(selection, &[], &mut budget)
        .unwrap();
    let charge = first.managed_bytes().unwrap();
    let before = budget.charged();
    let pointer = first.entries().as_ptr();
    let text_pointer = first.entries()[0].raw_item().raw_bytes().as_ptr();
    let capacity = first.entry_capacity();
    budget.try_set_limit(before).unwrap();
    assert!(
        matches!(doc.admit_counter_index_candidates(selection,&[],&mut budget),
        Err(E::BudgetExhausted { phase: AdmissionPhase::Preflight, charged, requested: Some(n), overflowed:false,.. }) if charged==before && n==charge)
    );
    assert_eq!(budget.charged(), before);
    assert_eq!(first.entries().as_ptr(), pointer);
    assert_eq!(first.entry_capacity(), capacity);
    assert_eq!(first.entries().len(), 2);
    assert_eq!(
        first.entries()[0].raw_item().raw_bytes().as_ptr(),
        text_pointer
    );
    assert_eq!(doc.source_bytes(), source);
    drop(first);
    assert_eq!(budget.charged(), before);
    budget.try_release(charge).unwrap();
    let retry = doc
        .admit_counter_index_candidates(selection, &[], &mut budget)
        .unwrap();
    assert_eq!(retry.entries().len(), 2);
    assert_eq!(budget.charged(), before);
}

#[test]
fn empty_and_unaligned_owners_charge_control_and_slots_but_request_errors_never_debit() {
    let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let selection = CounterIndexSelection::new(pattern, &[], part(3)).unwrap();
    let mut budget = ManagedBudget::new(65536);
    budget.try_add(7).unwrap();
    for source in [b"".as_slice(), b";BROKEN;tail", b"D-1\\W\xff:v;"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let before = budget.charged();
        let owner = doc
            .admit_counter_index_candidates(selection, &[], &mut budget)
            .unwrap();
        assert_eq!(
            owner.entries().len(),
            if source.is_empty() {
                0
            } else if source[0] == b';' {
                3
            } else {
                1
            }
        );
        assert!(
            owner
                .entries()
                .iter()
                .all(|e| matches!(e.read(), Ok(R::Unaligned(_))))
        );
        assert_eq!(budget.charged(), before + owner.managed_bytes().unwrap());
        if source.is_empty() {
            assert_eq!(owner.entry_capacity(), 0);
            assert_eq!(
                owner.managed_bytes(),
                Some(size_of::<AdmittedCounterIndexCandidates<'_, '_>>())
            );
        }
    }
    let query_doc = TmatsDocument::copy_source(b"1").unwrap();
    let query = idx(&query_doc);
    budget.try_set_limit(budget.charged()).unwrap();
    let before = budget.charged();
    for source in [b"".as_slice(), b"BROKEN;", b" \t\r\n", b"G\\PN:v;"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert!(matches!(
            doc.admit_counter_index_candidates(selection, &[&query], &mut budget),
            Err(E::Request(
                CounterIndexSelectionError::ParentArityMismatch {
                    expected: 0,
                    supplied: 1
                }
            ))
        ));
        assert_eq!(budget.charged(), before);
        let parents = [P::Occurrence];
        let needs_parent = CounterIndexSelection::new(pattern, &parents, part(3)).unwrap();
        assert!(matches!(
            doc.admit_counter_index_candidates(needs_parent, &[], &mut budget),
            Err(E::Request(
                CounterIndexSelectionError::ParentArityMismatch {
                    expected: 1,
                    supplied: 0
                }
            ))
        ));
        assert_eq!(budget.charged(), before);
    }
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xfe\xff",
        b"\0\0\xfe\xff",
        b"\xff\xfe\0\0",
    ] {
        let doc = TmatsDocument::copy_source(marker).unwrap();
        assert!(matches!(
            doc.admit_counter_index_candidates(selection, &[&query], &mut budget),
            Err(E::Request(CounterIndexSelectionError::Projection(
                ProjectionError::UnsupportedLeadingMarker(_)
            )))
        ));
        assert_eq!(budget.charged(), before);
    }
}

#[test]
fn large_opaque_value_never_expands_owner_debug_or_copies_payload() {
    let mut source = b"D-1\\WP-1-1-1-2:".to_vec();
    source.resize(source.len() + 1024 * 1024, 0xff);
    source.push(b';');
    let doc = TmatsDocument::copy_source(&source).unwrap();
    let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let selection = CounterIndexSelection::new(pattern, &[], part(3)).unwrap();
    let mut budget = ManagedBudget::new(65536);
    let owner = doc
        .admit_counter_index_candidates(selection, &[], &mut budget)
        .unwrap();
    assert_eq!(
        format!("{owner:?}"),
        "AdmittedCounterIndexCandidates { entry_count: 1, .. }"
    );
    assert!(format!("{owner:#?}").len() < 200);
    assert_eq!(
        owner.entries()[0].raw_item().raw_value().unwrap().as_ptr(),
        doc.raw_items()
            .next()
            .unwrap()
            .raw_value()
            .unwrap()
            .as_ptr()
    );
    assert_eq!(doc.source_bytes(), source);
}
