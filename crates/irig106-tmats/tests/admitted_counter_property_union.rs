//! #200 slice 4c. MNF/WP/WI: 106-24R1 Table 9-7 p.9-117, not an active rule.
use irig106_tmats::{
    AdmissionPhase, AdmittedCounterPropertyUnion, AsciiIndexPosition as P, AsciiNameShape as Shape,
    CounterCandidatesAdmissionError as E, CounterIndexRead as R,
    CounterIndexSelection as Selection, CounterIndexSelectionError as Request,
    CounterPropertyAssessment, CounterPropertySet, CounterUnionItem,
    DiagnosticParentPrefixRelation as Prefix, Group, IndexToken, ManagedBudget, NamePartPattern,
    NamePattern, ProjectionError, Span, TmatsDocument,
};
use std::mem::size_of;
fn part(index: usize) -> P {
    P::PartIndex { part: 0, index }
}
fn pattern<'p>(parts: &'p [NamePartPattern<'p>]) -> NamePattern<'p> {
    NamePattern::new(Group::D, true, parts).unwrap()
}
fn token(doc: &TmatsDocument) -> IndexToken<'_> {
    doc.index_token(Span::new(0, doc.source_bytes().len(), doc.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}

#[test]
fn literal_wp_wi_union_keeps_one_physical_inventory_all_relations_and_every_witness() {
    let pieces: &[&[u8]] = &[
        b"D-1\\MNF\\N-1-1-1:2;",
        b"D-1\\WP-1-1-1-1:\xff;",
        b"D-1\\WI-1-1-1-01:0;",
        b"D-1\\WP-1-1-1-2:14;",
        b"D-1\\WI-1-1-1-2:;",
        b"D-1\\WP-1-1-1-2:14;",
        b"D-1\\WP-1-1-1-2:14;",
    ];
    let source = pieces.concat();
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(&source, &mut budget).unwrap();
    let before = budget.charged();
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let properties = [
        Selection::new(pattern(&wp), &parents, part(3)).unwrap(),
        Selection::new(pattern(&wi), &parents, part(3)).unwrap(),
    ];
    let owner = {
        let set = CounterPropertySet::new(Group::D, 4, &properties).unwrap();
        let qdoc = TmatsDocument::copy_source(b"01").unwrap();
        let q = token(&qdoc);
        doc.admit_counter_property_union(set, &[&q; 4], &mut budget)
            .unwrap()
    };
    assert!(std::ptr::eq(
        owner.property_set().properties(),
        properties.as_slice()
    ));
    assert_eq!(owner.physical_items().len(), 7);
    assert_eq!(owner.assessments().len(), 14);
    let mut offset = 0;
    for (physical, &piece) in pieces.iter().enumerate() {
        let item = &owner.physical_items()[physical];
        assert_eq!(item.physical_ordinal(), physical);
        assert_eq!(item.raw_item().raw_bytes(), piece);
        assert_eq!(
            item.raw_item().raw_bytes().as_ptr(),
            doc.source_bytes()[offset..].as_ptr()
        );
        let span = Span::new(offset, piece.len(), source.len()).unwrap();
        assert_eq!(item.raw_item().region().raw_span(), span);
        let row = owner.assessments_for(physical).unwrap();
        assert_eq!(row.len(), 2);
        for (property, a) in row.iter().enumerate() {
            assert_eq!(
                (a.physical_ordinal(), a.property_ordinal()),
                (physical, property)
            );
            assert_eq!(a.raw_span(), span);
            assert!(std::ptr::eq(
                a,
                &owner.assessments()[physical * 2 + property]
            ));
        }
        offset += piece.len();
    }
    assert!(owner.assessments_for(7).is_none());
    assert!(owner.assessments_for(usize::MAX).is_none());
    type ExpectedGroup = (&'static [u8], &'static [(usize, usize)]);
    let expected: &[ExpectedGroup] = &[
        (b"1", &[(1, 0), (2, 1)]),
        (b"2", &[(3, 0), (4, 1), (5, 0), (6, 0)]),
    ];
    let groups = owner.identity_groups().collect::<Vec<_>>();
    assert_eq!(groups.len(), 2);
    for (group, (digits, locations)) in groups.iter().zip(expected) {
        assert_eq!(
            group.identity().canonical_digits().collect::<Vec<_>>(),
            *digits
        );
        assert_eq!(
            group
                .witnesses()
                .map(|w| (
                    w.physical_item().physical_ordinal(),
                    w.assessment().property_ordinal()
                ))
                .collect::<Vec<_>>(),
            *locations
        );
        for w in group.witnesses() {
            let physical = w.assessment().physical_ordinal();
            let property = w.assessment().property_ordinal();
            assert!(std::ptr::eq(
                w.physical_item(),
                &owner.physical_items()[physical]
            ));
            assert!(std::ptr::eq(
                w.assessment(),
                &owner.assessments()[physical * 2 + property]
            ));
            let R::Aligned(e) = w.assessment().read().unwrap() else {
                panic!("unindexed proof")
            };
            assert!(std::ptr::eq(w.token(), e.governed().token().unwrap()));
        }
    }
    assert_eq!(
        owner.physical_items()[1].raw_item().raw_value(),
        Some(b"\xff".as_slice())
    );
    assert_eq!(
        owner.physical_items()[4].raw_item().raw_value(),
        Some(b"".as_slice())
    );
    assert_eq!(
        owner.physical_items()[5].raw_item().raw_bytes(),
        owner.physical_items()[6].raw_item().raw_bytes()
    );
    assert_ne!(
        owner.physical_items()[5].raw_item().raw_bytes().as_ptr(),
        owner.physical_items()[6].raw_item().raw_bytes().as_ptr()
    );
    let alias = owner.assessments_for(2).unwrap()[1].read().unwrap();
    let R::Aligned(alias) = alias else {
        panic!("lost alias")
    };
    assert!(
        alias
            .governed()
            .token()
            .unwrap()
            .noncanonical_finding()
            .is_some()
    );
    let charge = size_of::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>()
        + owner.physical_capacity() * size_of::<CounterUnionItem<'_>>()
        + owner.assessment_capacity() * size_of::<CounterPropertyAssessment<'_, '_>>()
        + owner.index_capacity() * size_of::<usize>();
    assert_eq!(owner.managed_bytes(), Some(charge));
    assert_eq!(budget.charged(), before + charge);
    let moved = Box::new(owner);
    assert_eq!(moved.identity_witnesses().count(), 6);
    assert_eq!(moved.identity_groups().count(), 2);
    assert_eq!(doc.source_bytes(), source);
    assert_eq!(budget.charged(), before + charge);
}

#[test]
fn all_unindexed_unknown_unassigned_and_raw_only_relations_are_retained() {
    let pieces: &[&[u8]] = &[
        b";",
        b"BROKEN;",
        b"D-1\\WP-1-1-x-2:v;",
        b"D-2\\WP-1-1-1-2:v;",
        b"D-1\\WP-1-1-1-x:v;",
        b"D-1\\WP-1-1-1:v;",
        b"D-1\\W\xff-1-1-1-2:v;",
        b"D-2\\W\xff-1-1-1-2:v;",
        b"G\\PN:v;",
        b"D-1\\WP-1-1-1-2",
    ];
    let source = pieces.concat();
    let doc = TmatsDocument::copy_source(&source).unwrap();
    let mut budget = ManagedBudget::new(65536);
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let properties = [
        Selection::new(pattern(&wp), &parents, part(3)).unwrap(),
        Selection::new(pattern(&wi), &parents, part(3)).unwrap(),
    ];
    let set = CounterPropertySet::new(Group::D, 4, &properties).unwrap();
    let qdoc = TmatsDocument::copy_source(b"1").unwrap();
    let q = token(&qdoc);
    let owner = doc
        .admit_counter_property_union(set, &[&q; 4], &mut budget)
        .unwrap();
    assert_eq!(owner.physical_items().len(), 10);
    assert_eq!(owner.assessments().len(), 20);
    assert_eq!(owner.index_capacity(), 0);
    assert_eq!(owner.identity_groups().count(), 0);
    let mut offset = 0;
    for (i, piece) in pieces.iter().enumerate() {
        let row = owner.assessments_for(i).unwrap();
        assert_eq!(row.len(), 2);
        for (p, a) in row.iter().enumerate() {
            assert_eq!((a.physical_ordinal(), a.property_ordinal()), (i, p));
            assert_eq!(
                a.raw_span(),
                Span::new(offset, piece.len(), source.len()).unwrap()
            );
        }
        offset += piece.len();
    }
    let R::Aligned(e) = owner.assessments_for(2).unwrap()[0].read().unwrap() else {
        panic!("lost unknown m")
    };
    assert_eq!(e.unreadable_parent_count(), 1);
    assert_eq!(e.governed().raw_bytes(), b"2");
    assert!(
        matches!(owner.assessments_for(2).unwrap()[1].read(),Ok(R::Unaligned(p)) if p.shape()==Shape::LiteralMismatch)
    );
    for a in owner.assessments_for(6).unwrap() {
        assert_eq!(
            a.prefix_constraint().unwrap(),
            Some(Prefix::NoContradiction)
        );
    }
    for a in owner.assessments_for(7).unwrap() {
        assert!(matches!(
            a.prefix_constraint().unwrap(),
            Some(Prefix::ExcludedParent { parent: 0, .. })
        ));
    }
    for i in [0, 1, 9] {
        for a in owner.assessments_for(i).unwrap() {
            assert!(matches!(a.read(),Ok(R::Unaligned(p)) if p.shape()==Shape::NoFramedName));
            assert_eq!(a.prefix_constraint().unwrap(), None);
        }
    }
    assert_eq!(doc.source_bytes(), source);
    assert_eq!(budget.charged(), owner.managed_bytes().unwrap());
}

#[test]
fn source_and_property_permutations_keep_cross_property_ties_in_physical_order() {
    // API-only role map: WP's parent is occurrence, WI's is the first part index.
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let pa = [P::Occurrence];
    let pb = [part(0)];
    let declared = [
        Selection::new(pattern(&wp), &pa, part(3)).unwrap(),
        Selection::new(pattern(&wi), &pb, part(3)).unwrap(),
    ];
    let qdoc = TmatsDocument::copy_source(b"1").unwrap();
    let q = token(&qdoc);
    let pieces = [
        b"D-1\\WP-1-1-1-2:v;".as_slice(),
        b"D-9\\WI-1-1-1-1:\xff;",
        b"D-1\\WP-1-1-1-01:;",
    ];
    for source_order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let source = source_order
            .iter()
            .flat_map(|&i| pieces[i])
            .copied()
            .collect::<Vec<_>>();
        let doc = TmatsDocument::copy_source(&source).unwrap();
        for property_order in [[0, 1], [1, 0]] {
            let properties = [declared[property_order[0]], declared[property_order[1]]];
            let set = CounterPropertySet::new(Group::D, 1, &properties).unwrap();
            let mut budget = ManagedBudget::new(65536);
            let owner = doc
                .admit_counter_property_union(set, &[&q], &mut budget)
                .unwrap();
            let expected = (0..2)
                .flat_map(|rank| {
                    source_order
                        .iter()
                        .enumerate()
                        .filter_map(move |(i, &p)| ((p == 0) == (rank == 1)).then_some(i))
                })
                .collect::<Vec<_>>();
            assert_eq!(
                owner
                    .identity_witnesses()
                    .map(|w| w.physical_item().physical_ordinal())
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(owner.identity_groups().count(), 2);
            for w in owner.identity_witnesses() {
                let original = source_order[w.physical_item().physical_ordinal()];
                let property = usize::from(original == 1);
                assert_eq!(property_order[w.assessment().property_ordinal()], property);
            }
            assert_eq!(owner.physical_items().len(), 3);
            assert_eq!(owner.assessments().len(), 6);
            assert_eq!(doc.source_bytes(), source);
        }
    }
}

#[test]
fn arbitrary_length_and_zero_identities_union_across_properties_without_conversion() {
    let huge = b"9".repeat(10000);
    let largest = [b"1".as_slice(), &b"0".repeat(10000)].concat();
    let values: &[(bool, &[u8])] = &[
        (false, &largest),
        (true, b"18446744073709551617"),
        (false, b"18446744073709551616"),
        (true, b"0000"),
        (false, &huge),
        (true, b"0018446744073709551616"),
    ];
    let mut source = Vec::new();
    for &(wi, value) in values {
        source.extend_from_slice(if wi {
            b"D-1\\WI-1-1-1-"
        } else {
            b"D-1\\WP-1-1-1-"
        });
        source.extend_from_slice(value);
        source.extend_from_slice(b":v;");
    }
    let doc = TmatsDocument::copy_source(&source).unwrap();
    let mut budget = ManagedBudget::new(65536);
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let properties = [
        Selection::new(pattern(&wp), &[], part(3)).unwrap(),
        Selection::new(pattern(&wi), &[], part(3)).unwrap(),
    ];
    let set = CounterPropertySet::new(Group::D, 0, &properties).unwrap();
    let owner = doc
        .admit_counter_property_union(set, &[], &mut budget)
        .unwrap();
    assert_eq!(
        owner
            .identity_witnesses()
            .map(|w| w.physical_item().physical_ordinal())
            .collect::<Vec<_>>(),
        [3, 2, 5, 1, 4, 0]
    );
    assert_eq!(owner.identity_groups().count(), 5);
    assert_eq!(doc.source_bytes(), source);
}

#[test]
fn refusal_preserves_prior_union_and_drop_needs_explicit_release_before_retry() {
    let doc = TmatsDocument::copy_source(b"D-1\\WP-1-1-1-2:v;D-1\\WI-1-1-1-2:v;").unwrap();
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let properties = [
        Selection::new(pattern(&wp), &[], part(3)).unwrap(),
        Selection::new(pattern(&wi), &[], part(3)).unwrap(),
    ];
    let set = CounterPropertySet::new(Group::D, 0, &properties).unwrap();
    let mut budget = ManagedBudget::new(65536);
    budget.try_add(7).unwrap();
    let first = doc
        .admit_counter_property_union(set, &[], &mut budget)
        .unwrap();
    let bytes = first.managed_bytes().unwrap();
    let before = budget.charged();
    let pointers = (
        first.physical_items().as_ptr(),
        first.assessments().as_ptr(),
    );
    let capacities = (
        first.physical_capacity(),
        first.assessment_capacity(),
        first.index_capacity(),
    );
    let token_pointer = first
        .identity_witnesses()
        .next()
        .unwrap()
        .token()
        .raw_bytes()
        .as_ptr();
    budget.try_set_limit(before).unwrap();
    assert!(
        matches!(doc.admit_counter_property_union(set,&[],&mut budget),Err(E::BudgetExhausted {phase:AdmissionPhase::Preflight,charged,requested:Some(n),..}) if charged==before && n==bytes)
    );
    assert_eq!(budget.charged(), before);
    assert_eq!(
        (
            first.physical_items().as_ptr(),
            first.assessments().as_ptr()
        ),
        pointers
    );
    assert_eq!(
        (
            first.physical_capacity(),
            first.assessment_capacity(),
            first.index_capacity()
        ),
        capacities
    );
    assert_eq!(
        first
            .identity_witnesses()
            .next()
            .unwrap()
            .token()
            .raw_bytes()
            .as_ptr(),
        token_pointer
    );
    assert_eq!(
        first.identity_groups().next().unwrap().witnesses().count(),
        2
    );
    drop(first);
    assert_eq!(budget.charged(), before);
    budget.try_release(bytes).unwrap();
    let retry = doc
        .admit_counter_property_union(set, &[], &mut budget)
        .unwrap();
    assert_eq!(budget.charged(), before);
    assert_eq!(retry.physical_items().len(), 2);
}

#[test]
fn empty_request_guards_and_semicolon_only_budget_admission_are_explicit() {
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let parents = [P::Occurrence];
    let properties = [
        Selection::new(pattern(&wp), &parents, part(3)).unwrap(),
        Selection::new(pattern(&wi), &parents, part(3)).unwrap(),
    ];
    let set = CounterPropertySet::new(Group::D, 1, &properties).unwrap();
    let qdoc = TmatsDocument::copy_source(b"1").unwrap();
    let q = token(&qdoc);
    let mut budget = ManagedBudget::new(65536);
    budget.try_add(7).unwrap();
    let empty = TmatsDocument::copy_source(b"").unwrap();
    let owner = empty
        .admit_counter_property_union(set, &[&q], &mut budget)
        .unwrap();
    assert!(owner.physical_items().is_empty());
    assert!(owner.assessments().is_empty());
    assert_eq!(
        (
            owner.physical_capacity(),
            owner.assessment_capacity(),
            owner.index_capacity()
        ),
        (0, 0, 0)
    );
    assert_eq!(
        owner.managed_bytes(),
        Some(size_of::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>())
    );
    let before = budget.charged();
    budget.try_set_limit(before).unwrap();
    for source in [b"".as_slice(), b"BROKEN;", b";", b" \r\n"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert!(matches!(
            doc.admit_counter_property_union(set, &[], &mut budget),
            Err(E::Request(Request::ParentArityMismatch {
                expected: 1,
                supplied: 0
            }))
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
            doc.admit_counter_property_union(set, &[], &mut budget),
            Err(E::Request(Request::Projection(
                ProjectionError::UnsupportedLeadingMarker(_)
            )))
        ));
        assert_eq!(budget.charged(), before);
    }
    let source = vec![b';'; 4096];
    let doc = TmatsDocument::copy_source(&source).unwrap(); // owner-only charge oracle, backing remains caller-owned here
    let planned = size_of::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>()
        + 4096 * size_of::<CounterUnionItem<'_>>()
        + 8192 * size_of::<CounterPropertyAssessment<'_, '_>>();
    let mut budget = ManagedBudget::new(7 + planned - 1);
    budget.try_add(7).unwrap();
    assert!(
        matches!(doc.admit_counter_property_union(set,&[&q],&mut budget),Err(E::BudgetExhausted {phase:AdmissionPhase::Preflight,charged:7,requested:Some(n),overflowed:false,..}) if n==planned)
    );
    assert_eq!(budget.charged(), 7);
    assert_eq!(doc.source_bytes(), source);
}

#[test]
fn metadata_only_debug_and_fused_views_never_expand_large_opaque_payload() {
    let mut source = b"D-1\\WP-1-1-1-2:".to_vec();
    source.resize(source.len() + 1024 * 1024, 0xff);
    source.push(b';');
    let doc = TmatsDocument::copy_source(&source).unwrap();
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let properties = [Selection::new(pattern(&wp), &[], part(3)).unwrap()];
    let set = CounterPropertySet::new(Group::D, 0, &properties).unwrap();
    let mut budget = ManagedBudget::new(65536);
    let owner = doc
        .admit_counter_property_union(set, &[], &mut budget)
        .unwrap();
    let before = budget.charged();
    assert_eq!(
        format!("{owner:?}"),
        "AdmittedCounterPropertyUnion { physical_count: 1, property_count: 1, assessment_count: 1, identity_witness_count: 1, .. }"
    );
    assert!(format!("{owner:#?}").len() < 250);
    let mut groups = owner.identity_groups();
    let group = groups.next().unwrap();
    assert_eq!(
        format!("{group:?}"),
        "CounterUnionGroup { witness_count: 1, .. }"
    );
    assert!(groups.next().is_none());
    assert!(groups.next().is_none());
    let mut witnesses = group.witnesses();
    let w = witnesses.next().unwrap();
    assert_eq!(
        format!("{w:?}"),
        "CounterUnionWitness { physical_ordinal: 0, property_ordinal: 0, .. }"
    );
    assert!(witnesses.next().is_none());
    assert!(witnesses.next().is_none());
    assert_eq!(
        owner.physical_items()[0]
            .raw_item()
            .raw_value()
            .unwrap()
            .as_ptr(),
        doc.raw_items()
            .next()
            .unwrap()
            .raw_value()
            .unwrap()
            .as_ptr()
    );
    assert_eq!(budget.charged(), before);
    assert_eq!(doc.source_bytes(), source);
}
