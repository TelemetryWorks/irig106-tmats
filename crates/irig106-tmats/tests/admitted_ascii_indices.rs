//! One admitted source item, not registry coverage or a counter/presence verdict.
use irig106_tmats::{
    AdmissionPhase, AdmittedAsciiIndices, AsciiIndexAdmission as A, AsciiIndexPosition as P,
    AsciiIndexSlot, AsciiIndicesAdmissionError as E, AsciiNameShape,
    DiagnosticParentCompatibility as C, Group, ManagedBudget, NamePartPattern, NamePattern,
    ParentSelectionError, ProjectionError, Span, TmatsDocument,
};
use std::mem::size_of;

fn wp() -> [NamePartPattern<'static>; 1] {
    // 106-24R1 Ch9 Table 9-7 p.9-117.
    [NamePartPattern::new(b"WP", 4).unwrap()]
}
const PARENTS: [P; 4] = [
    P::Occurrence,
    P::PartIndex { part: 0, index: 0 },
    P::PartIndex { part: 0, index: 1 },
    P::PartIndex { part: 0, index: 2 },
];

/// Interpretations: INT-035, INT-038, INT-040
#[test]
fn retains_physical_identity_raw_positions_and_unknown_parent_without_shifting() {
    let source = b";BROKEN;D-1\\WP-1-1-x-2:v;D-1\\WP-1-1-x-2:v;";
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let before = budget.charged();
    let evidence = {
        let parts = wp();
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let A::Aligned(evidence) = doc.admit_ascii_indices(2, &pattern, &mut budget).unwrap()
        else {
            panic!("unaligned")
        };
        evidence
    }; // no borrow of temporary pattern
    assert_eq!(evidence.physical_ordinal(), 2);
    assert_eq!(evidence.raw_item().raw_bytes(), b"D-1\\WP-1-1-x-2:v;");
    assert_eq!(
        evidence.raw_item().raw_bytes().as_ptr(),
        doc.source_bytes()[8..].as_ptr()
    );
    assert_eq!(evidence.slots().len(), 5);
    for (slot, (position, start, raw)) in evidence.slots().iter().zip([
        (P::Occurrence, 10, b"1".as_slice()),
        (P::PartIndex { part: 0, index: 0 }, 15, b"1"),
        (P::PartIndex { part: 0, index: 1 }, 17, b"1"),
        (P::PartIndex { part: 0, index: 2 }, 19, b"x"),
        (P::PartIndex { part: 0, index: 3 }, 21, b"2"),
    ]) {
        assert_eq!(slot.position(), position);
        assert_eq!(slot.raw_bytes(), raw);
        assert_eq!(slot.raw_span(), Span::new(start, 1, source.len()).unwrap());
        assert_eq!(
            slot.raw_bytes().as_ptr(),
            doc.source_bytes()[start..].as_ptr()
        );
    }
    let expected = size_of::<AdmittedAsciiIndices<'_>>()
        + evidence.slot_capacity() * size_of::<AsciiIndexSlot<'_>>();
    assert_eq!(evidence.managed_bytes(), Some(expected));
    assert_eq!(budget.charged(), before + expected);
    let one = evidence.slots()[0].token().unwrap();
    let two = evidence.slots()[4].token().unwrap();
    assert_eq!(
        evidence.parent_compatibility(&PARENTS, &[one, one, one, one]),
        Ok(C::Compatible)
    );
    assert_eq!(
        evidence.parent_compatibility(&PARENTS, &[one, one, one, two]),
        Ok(C::Compatible)
    );
    assert_eq!(
        evidence.parent_compatibility(&PARENTS, &[two, one, one, one]),
        Ok(C::Contradictory { position: 0 })
    );
    assert_eq!(
        format!("{evidence:?}"),
        "AdmittedAsciiIndices { physical_ordinal: 2, slot_count: 5, .. }"
    );
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let A::Aligned(duplicate) = doc.admit_ascii_indices(3, &pattern, &mut budget).unwrap() else {
        panic!()
    };
    assert_eq!(duplicate.physical_ordinal(), 3);
    assert_eq!(
        duplicate.slots()[0].raw_span(),
        Span::new(27, 1, source.len()).unwrap()
    );
    assert_eq!(doc.source_bytes(), source);
}

/// Interpretations: INT-038, INT-040
#[test]
fn parent_selection_validates_every_position_and_compares_canonical_identity() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let doc = TmatsDocument::copy_source(b"D-00\\WP-1\r\n0-18446744073709551616-x-2:v;").unwrap();
    let mut budget = ManagedBudget::new(65536);
    let A::Aligned(e) = doc.admit_ascii_indices(0, &pattern, &mut budget).unwrap() else {
        panic!()
    };
    // Query identities from another document, never imported evidence.
    let queries = TmatsDocument::copy_source(
        b"R-0\\TK1-10:v;R-18446744073709551616\\TK1-18446744073709551617:v;",
    )
    .unwrap();
    let qp = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let qp = NamePattern::new(Group::R, true, &qp).unwrap();
    let keys = queries
        .raw_items()
        .map(|item| item.match_name(&qp).unwrap().unwrap())
        .collect::<Vec<_>>();
    let zero = keys[0].occurrence().unwrap();
    let ten = &keys[0].segments()[0].indices()[0];
    let big = keys[1].occurrence().unwrap();
    let bigger = &keys[1].segments()[0].indices()[0];
    assert_eq!(
        e.parent_compatibility(&PARENTS, &[zero, ten, big, zero]),
        Ok(C::Compatible)
    );
    assert_eq!(
        e.parent_compatibility(&PARENTS, &[zero, ten, bigger, zero]),
        Ok(C::Contradictory { position: 2 })
    );
    assert_eq!(
        e.parent_compatibility(&PARENTS, &[zero]),
        Err(ParentSelectionError::ArityMismatch {
            expected: 4,
            supplied: 1
        })
    );
    assert_eq!(
        e.parent_compatibility(&[], &[zero]),
        Err(ParentSelectionError::ArityMismatch {
            expected: 0,
            supplied: 1
        })
    );
    // The declared parent order is explicit, not the natural slot prefix.
    assert_eq!(
        e.parent_compatibility(
            &[P::PartIndex { part: 0, index: 1 }, P::Occurrence],
            &[big, zero]
        ),
        Ok(C::Compatible)
    );
    assert_eq!(
        e.parent_compatibility(
            &[P::PartIndex { part: 0, index: 2 }, P::Occurrence],
            &[zero, big]
        ),
        Ok(C::Contradictory { position: 1 })
    );
    let missing = P::PartIndex { part: 9, index: 0 };
    // An earlier contradiction must not hide an invalid later selection.
    assert_eq!(
        e.parent_compatibility(&[P::Occurrence, missing], &[big, zero]),
        Err(ParentSelectionError::MissingPosition {
            parent: 1,
            position: missing
        })
    );
    assert_eq!(e.parent_compatibility(&[], &[]), Ok(C::Compatible));
    assert_eq!(budget.charged(), e.managed_bytes().unwrap());
}

#[test]
fn refusal_keeps_prior_evidence_and_explicit_release_enables_retry() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let doc = TmatsDocument::copy_source(b"D-1\\WP-1-1-x-2:v;").unwrap();
    let mut budget = ManagedBudget::new(
        7 + size_of::<AdmittedAsciiIndices<'_>>() + 5 * size_of::<AsciiIndexSlot<'_>>(),
    );
    budget.try_add(7).unwrap();
    let A::Aligned(first) = doc.admit_ascii_indices(0, &pattern, &mut budget).unwrap() else {
        panic!()
    };
    assert_eq!(budget.charged(), budget.limit()); // Exact fit is admitted.
    let charge = first.managed_bytes().unwrap();
    let before = budget.charged();
    let pointer = first.slots().as_ptr();
    budget.try_set_limit(before).unwrap();
    assert!(
        matches!(doc.admit_ascii_indices(0,&pattern,&mut budget),Err(E::BudgetExhausted{phase:AdmissionPhase::Preflight,charged,requested:Some(n),..}) if charged==before && n==charge)
    );
    assert_eq!(budget.charged(), before);
    assert_eq!(first.slots().as_ptr(), pointer);
    assert_eq!(first.slots().len(), 5);
    drop(first);
    assert_eq!(budget.charged(), before);
    budget.try_release(charge).unwrap();
    let A::Aligned(retry) = doc.admit_ascii_indices(0, &pattern, &mut budget).unwrap() else {
        panic!()
    };
    assert_eq!(retry.slots().len(), 5);
    assert_eq!(budget.charged(), before);
    assert_eq!(doc.source_bytes(), b"D-1\\WP-1-1-x-2:v;");
}

#[test]
fn unaligned_and_missing_items_never_charge_and_zero_slots_still_charge_inline() {
    let parts = wp();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let doc =
        TmatsDocument::copy_source(b"D-1\\WP-1-1-2:v;D-1\\ID:v;D-1\\WP-1-1-1-\xff:v;BROKEN;tail")
            .unwrap();
    let mut budget = ManagedBudget::new(0);
    for (ordinal, expected) in [
        (0, AsciiNameShape::WrongShape),
        (1, AsciiNameShape::LiteralMismatch),
        (
            2,
            AsciiNameShape::NeedsDamageAnalysis {
                first_high_byte: Span::new(37, 1, 52).unwrap(),
            },
        ),
        (3, AsciiNameShape::NoFramedName),
        (4, AsciiNameShape::NoFramedName),
    ] {
        let A::Unaligned(probe) = doc
            .admit_ascii_indices(ordinal, &pattern, &mut budget)
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(probe.shape(), expected);
        assert_eq!(budget.charged(), 0);
    }
    assert!(matches!(
        doc.admit_ascii_indices(usize::MAX, &pattern, &mut budget),
        Err(E::MissingPhysicalItem {
            physical_ordinal: usize::MAX
        })
    ));
    let hostile_parts = [NamePartPattern::new(b"WP", usize::MAX).unwrap()];
    let hostile = NamePattern::new(Group::D, true, &hostile_parts).unwrap();
    let exact = TmatsDocument::copy_source(b"D-1\\WP-1-1-x-2:v;").unwrap();
    assert!(
        matches!(exact.admit_ascii_indices(0, &hostile, &mut budget), Ok(A::Unaligned(probe)) if probe.shape() == AsciiNameShape::WrongShape)
    );
    assert_eq!(budget.charged(), 0);
    let marked = TmatsDocument::copy_source(b"\xef\xbb\xbfD-1\\WP-1-1-1-1:v;").unwrap();
    assert!(matches!(
        marked.admit_ascii_indices(0, &pattern, &mut budget),
        Err(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))
    ));
    let doc = TmatsDocument::copy_source(b"G\\106:24;").unwrap();
    let parts = [NamePartPattern::new(b"106", 0).unwrap()];
    let pattern = NamePattern::new(Group::G, false, &parts).unwrap();
    budget
        .try_set_limit(size_of::<AdmittedAsciiIndices<'_>>())
        .unwrap();
    let A::Aligned(empty) = doc.admit_ascii_indices(0, &pattern, &mut budget).unwrap() else {
        panic!()
    };
    assert!(empty.slots().is_empty());
    assert_eq!(empty.slot_capacity(), 0);
    assert_eq!(
        empty.managed_bytes(),
        Some(size_of::<AdmittedAsciiIndices<'_>>())
    );
    assert_eq!(budget.charged(), size_of::<AdmittedAsciiIndices<'_>>());
}
