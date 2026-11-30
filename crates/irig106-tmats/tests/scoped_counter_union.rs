//! #207 structural document/query binding; WP/WI: 106-24R1 Table 9-7 p.9-117.
use irig106_tmats::{
    AdmissionPhase, AdmittedCounterPropertyUnion, AdmittedScopedCounterUnion,
    AsciiIndexPosition as P, CounterCandidatesAdmissionError as E,
    CounterIndexSelection as Selection, CounterIndexSelectionError as Request,
    CounterPropertyAssessment, CounterPropertySet, CounterUnionItem, Group, IndexToken,
    ManagedBudget, NamePartPattern, NamePattern, ProjectionError, Span, TmatsDocument,
};
use std::mem::size_of;
fn part(index: usize) -> P {
    P::PartIndex { part: 0, index }
}
fn token(d: &TmatsDocument) -> IndexToken<'_> {
    d.index_token(Span::new(0, d.source_bytes().len(), d.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}
fn fixture<R>(
    source: &[u8],
    values: [&[u8]; 4],
    check: impl FnOnce(
        &TmatsDocument,
        CounterPropertySet<'_, '_, '_>,
        &[&IndexToken<'_>],
        &mut ManagedBudget,
    ) -> R,
) -> R {
    let mut budget = ManagedBudget::new(32 * 1024 * 1024);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let qdocs = values.map(|b| TmatsDocument::admit_source(b, &mut budget).unwrap());
    let tokens = qdocs.each_ref().map(token);
    let requested = tokens.each_ref();
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let properties = [&wp, &wi].map(|p| {
        Selection::new(
            NamePattern::new(Group::D, true, p).unwrap(),
            &parents,
            part(3),
        )
        .unwrap()
    });
    let set = CounterPropertySet::new(Group::D, 4, &properties).unwrap();
    check(&doc, set, &requested, &mut budget)
}
fn inventory(o: &AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>) -> usize {
    size_of::<AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>>()
        + o.union().physical_capacity() * size_of::<CounterUnionItem<'_>>()
        + o.union().assessment_capacity() * size_of::<CounterPropertyAssessment<'_, '_>>()
        + o.union().index_capacity() * size_of::<usize>()
}

/// Interpretations: INT-038, INT-039, INT-040
#[test]
fn fresh_scopes_retain_exact_document_query_and_literal_contributors() {
    let raw=b"BROKEN;D-1\\WP-1-1-1-1:bad;D-1\\WP-1-1-2-3:;D-1\\WI-1-1-1-01:\xff;D-1\\WP-1-1-1-2:;D-1\\WI-1-1-2-03:;D-1\\WP-1-1-2-4:;EOF";
    for (m, expected) in [
        (b"1".as_slice(), vec![(1, 0), (3, 1), (4, 0)]),
        (b"2", vec![(2, 0), (5, 1), (6, 0)]),
    ] {
        fixture(raw, [b"1", b"1", b"1", m], |doc, set, q, budget| {
            let before = budget.charged();
            let owner = doc.admit_scoped_counter_union(set, q, budget).unwrap();
            assert!(std::ptr::eq(owner.document(), doc));
            assert!(std::ptr::eq(owner.requested_parents(), q));
            for (a, b) in owner.requested_parents().iter().zip(q) {
                assert!(std::ptr::eq(*a, *b));
            }
            assert!(std::ptr::eq(
                owner.union().property_set().properties(),
                set.properties()
            ));
            assert_eq!(owner.union().physical_items().len(), 8);
            assert_eq!(owner.union().assessments().len(), 16);
            let expected_items = doc.raw_items().collect::<Vec<_>>();
            for (i, item) in owner.union().physical_items().iter().enumerate() {
                assert_eq!(item.physical_ordinal(), i);
                assert_eq!(item.raw_item().region(), expected_items[i].region());
                assert!(std::ptr::eq(
                    item.raw_item().raw_bytes(),
                    expected_items[i].raw_bytes()
                ));
            }
            assert_eq!(
                owner
                    .union()
                    .identity_witnesses()
                    .map(|w| (
                        w.physical_item().physical_ordinal(),
                        w.assessment().property_ordinal()
                    ))
                    .collect::<Vec<_>>(),
                expected
            );
            let actual = inventory(&owner);
            assert_eq!(owner.managed_bytes(), Some(actual));
            assert_eq!(budget.charged(), before + actual);
            assert_eq!(
                actual,
                owner.union().managed_bytes().unwrap()
                    - size_of::<AdmittedCounterPropertyUnion<'_, '_, '_, '_>>()
                    + size_of::<AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>>()
            );
            let moved = Box::new(owner);
            assert!(std::ptr::eq(moved.document(), doc));
            assert!(std::ptr::eq(moved.requested_parents(), q));
            drop(moved);
            assert_eq!(budget.charged(), before + actual);
            budget.try_release(actual).unwrap();
            assert_eq!(budget.charged(), before);
        });
    }
}

#[test]
fn empty_and_no_positive_unions_preserve_distinct_objects_and_original_tuples() {
    for raw in [b"".as_slice(), b";;", b"BROKEN;", b"D-9\\WP-1-1-1-2:v;"] {
        fixture(raw, [b"1"; 4], |doc, set, q, budget| {
            let other = TmatsDocument::admit_source(raw, budget).unwrap();
            assert_eq!(doc.source_bytes(), other.source_bytes());
            assert!(!std::ptr::eq(doc, &other));
            if raw.is_empty() {
                assert!(std::ptr::eq(doc.source_bytes(), other.source_bytes()));
            }
            let qdoc2 = TmatsDocument::admit_source(b"2", budget).unwrap();
            let two = token(&qdoc2);
            let q2 = [q[0], q[1], q[2], &two];
            let a = doc.admit_scoped_counter_union(set, q, budget).unwrap();
            let b = other.admit_scoped_counter_union(set, &q2, budget).unwrap();
            let c = doc.admit_scoped_counter_union(set, &q2, budget).unwrap();
            assert!(std::ptr::eq(a.document(), doc));
            assert!(std::ptr::eq(b.document(), &other));
            assert!(std::ptr::eq(c.document(), doc));
            assert!(std::ptr::eq(a.requested_parents(), q));
            assert!(std::ptr::eq(b.requested_parents(), &q2[..]));
            assert!(std::ptr::eq(c.requested_parents(), &q2[..]));
            assert_eq!(
                a.requested_parents()[3]
                    .canonical_digits()
                    .collect::<Vec<_>>(),
                b"1"
            );
            assert_eq!(
                b.requested_parents()[3]
                    .canonical_digits()
                    .collect::<Vec<_>>(),
                b"2"
            );
            assert_eq!(a.union().distinct_count(), 0);
            assert_eq!(b.union().distinct_count(), 0);
            assert_eq!(c.union().distinct_count(), 0);
        });
    }
}

/// Interpretations: INT-038, INT-040
#[test]
fn foreign_query_spellings_and_repeated_references_remain_identity_inputs_only() {
    fixture(
        b"D-1\\WP-10-00-2-03:v;",
        [b"01", b"1\r\n0", b"00", b"2"],
        |doc, set, q, budget| {
            let owner = doc.admit_scoped_counter_union(set, q, budget).unwrap();
            assert_eq!(owner.union().distinct_count(), 1);
            for (a, b) in owner.requested_parents().iter().zip(q) {
                assert!(std::ptr::eq(*a, *b));
                assert_eq!(a.raw_span(), b.raw_span());
                assert_eq!(a.raw_bytes().as_ptr(), b.raw_bytes().as_ptr());
                assert_eq!(a.noncanonical_finding(), b.noncanonical_finding());
            }
            let member = owner.union().identity_witnesses().next().unwrap();
            assert_eq!(member.token().canonical_digits().collect::<Vec<_>>(), b"3");
            assert_eq!(
                member.physical_item().raw_item().raw_bytes().as_ptr(),
                doc.source_bytes().as_ptr()
            );
        },
    );
    fixture(b"D-1\\WP-1-1-1-2:v;", [b"1"; 4], |doc, set, q, budget| {
        let repeated = [q[0]; 4];
        let owner = doc
            .admit_scoped_counter_union(set, &repeated, budget)
            .unwrap();
        assert!(std::ptr::eq(owner.requested_parents(), &repeated[..]));
        assert!(
            owner
                .requested_parents()
                .iter()
                .all(|t| std::ptr::eq(*t, q[0]))
        );
        assert_eq!(owner.union().distinct_count(), 1);
    });
}

#[test]
fn refusal_preserves_scoped_owner_then_explicit_release_allows_retry() {
    fixture(
        b"D-1\\WP-1-1-1-1:v;D-1\\WI-1-1-1-2:;",
        [b"1"; 4],
        |doc, set, q, budget| {
            let base = budget.charged();
            let prior = doc.admit_scoped_counter_union(set, q, budget).unwrap();
            let bytes = inventory(&prior);
            let before = budget.charged();
            let pointers = (
                prior.union().physical_items().as_ptr(),
                prior.union().assessments().as_ptr(),
            );
            budget.try_set_limit(before + bytes - 1).unwrap();
            assert!(
                matches!(doc.admit_scoped_counter_union(set,q,budget),Err(E::BudgetExhausted{phase:AdmissionPhase::Preflight,charged,requested:Some(n),..}) if charged==before && n==bytes)
            );
            assert_eq!(budget.charged(), before);
            assert!(std::ptr::eq(prior.document(), doc));
            assert!(std::ptr::eq(prior.requested_parents(), q));
            assert_eq!(
                (
                    prior.union().physical_items().as_ptr(),
                    prior.union().assessments().as_ptr()
                ),
                pointers
            );
            assert_eq!(prior.union().identity_witnesses().count(), 2);
            drop(prior);
            assert_eq!(budget.charged(), before);
            budget.try_release(bytes).unwrap();
            assert_eq!(budget.charged(), base);
            let retry = doc.admit_scoped_counter_union(set, q, budget).unwrap();
            assert_eq!(retry.managed_bytes(), Some(bytes));
            assert_eq!(budget.charged(), base + bytes);
            drop(retry);
            budget.try_release(bytes).unwrap();
            assert_eq!(budget.charged(), base);
        },
    );
}

#[test]
fn request_guards_precede_empty_header_admission_and_marker_outranks_bad_query() {
    for raw in [b"".as_slice(), b"BROKEN;", b";\r\n", b"EOF"] {
        fixture(raw, [b"1"; 4], |doc, set, q, budget| {
            let before = budget.charged();
            assert!(matches!(
                doc.admit_scoped_counter_union(set, &q[..3], budget),
                Err(E::Request(Request::ParentArityMismatch {
                    expected: 4,
                    supplied: 3
                }))
            ));
            assert_eq!(budget.charged(), before);
        });
    }
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xfe\xff",
        b"\xff\xfe\0\0",
        b"\0\0\xfe\xff",
    ] {
        fixture(marker, [b"1"; 4], |doc, set, q, budget| {
            let before = budget.charged();
            let error = doc
                .admit_scoped_counter_union(set, &q[..3], budget)
                .unwrap_err();
            assert!(matches!(
                error,
                E::Request(Request::Projection(
                    ProjectionError::UnsupportedLeadingMarker(_)
                ))
            ));
            assert_eq!(budget.charged(), before);
        });
    }
    fixture(b"", [b"1"; 4], |doc, set, q, budget| {
        let before = budget.charged();
        let inline = size_of::<AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>>();
        budget.try_set_limit(before + inline - 1).unwrap();
        assert!(
            matches!(doc.admit_scoped_counter_union(set,q,budget),Err(E::BudgetExhausted{phase:AdmissionPhase::Preflight,charged,requested:Some(n),..}) if charged==before && n==inline)
        );
        assert_eq!(budget.charged(), before);
    });
}

#[test]
fn long_tuple_and_token_debug_never_formats_inputs_or_opaque_source() {
    let mut budget = ManagedBudget::new(32 * 1024 * 1024);
    let mut raw = b"D-1\\WP-1-1-1-2:".to_vec();
    raw.resize(raw.len() + 1024 * 1024, 0xff);
    raw.push(b';');
    let doc = TmatsDocument::admit_source(&raw, &mut budget).unwrap();
    let digits = vec![b'9'; 10_000];
    let qdoc = TmatsDocument::admit_source(&digits, &mut budget).unwrap();
    let q = token(&qdoc);
    let parents = [P::Occurrence; 512];
    let requested = [&q; 512];
    let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
    let properties = [Selection::new(
        NamePattern::new(Group::D, true, &parts).unwrap(),
        &parents,
        part(3),
    )
    .unwrap()];
    let set = CounterPropertySet::new(Group::D, 512, &properties).unwrap();
    let owner = doc
        .admit_scoped_counter_union(set, &requested, &mut budget)
        .unwrap();
    let charge = budget.charged();
    assert_eq!(
        format!("{owner:?}"),
        format!(
            "AdmittedScopedCounterUnion {{ source_len: {}, parent_count: 512, physical_count: 1, property_count: 1, .. }}",
            raw.len()
        )
    );
    assert!(format!("{owner:#?}").len() < 300);
    assert!(std::ptr::eq(owner.requested_parents(), &requested[..]));
    assert_eq!(owner.requested_parents()[0].raw_bytes(), digits);
    assert_eq!(owner.document().source_bytes(), raw);
    assert_eq!(budget.charged(), charge);
    assert_eq!(owner.union().distinct_count(), 0);
}

/// Interpretations: INT-038, INT-039, INT-040
#[test]
fn source_and_descriptor_permutations_keep_bindings_and_mathematical_neighbors() {
    let fields: &[&[u8]] = &[
        b"D-1\\WP-1-1-1-1:;",
        b"D-1\\WI-1-1-1-01:;",
        b"D-1\\WP-1-1-1-3:;",
    ];
    for permutation in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let source = permutation
            .iter()
            .flat_map(|&p| fields[p].iter().copied())
            .collect::<Vec<_>>();
        fixture(&source, [b"1"; 4], |doc, set, q, budget| {
            let swapped = [set.properties()[1], set.properties()[0]];
            for (reverse, properties) in
                [set, CounterPropertySet::new(Group::D, 4, &swapped).unwrap()]
                    .into_iter()
                    .enumerate()
            {
                let owner = doc
                    .admit_scoped_counter_union(properties, q, budget)
                    .unwrap();
                assert!(std::ptr::eq(owner.document(), doc));
                assert!(std::ptr::eq(owner.requested_parents(), q));
                assert!(std::ptr::eq(
                    owner.union().property_set().properties(),
                    properties.properties()
                ));
                let nd = TmatsDocument::copy_source(b"3").unwrap();
                let n = nd
                    .raw_decimal_token(
                        Span::new(0, 1, 1).unwrap(),
                        irig106_tmats::DecimalRepresentation::DecimalInteger,
                    )
                    .unwrap()
                    .unwrap();
                let mut gaps = owner.union().positive_domain_gaps(&n).unwrap();
                let gap = gaps.next().unwrap();
                assert_eq!(gap.lower_digits().collect::<Vec<_>>(), b"2");
                assert_eq!(gap.upper_digits().collect::<Vec<_>>(), b"2");
                for (group, which) in [
                    (gap.before_group().unwrap(), 1),
                    (gap.after_group().unwrap(), 3),
                ] {
                    let expected = permutation
                        .iter()
                        .enumerate()
                        .filter(|(_, v)| if which == 1 { **v != 2 } else { **v == 2 })
                        .map(|(physical, &original)| {
                            let property = usize::from(original == 1) ^ reverse;
                            (physical, property)
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(
                        group
                            .witnesses()
                            .map(|w| (
                                w.physical_item().physical_ordinal(),
                                w.assessment().property_ordinal()
                            ))
                            .collect::<Vec<_>>(),
                        expected
                    );
                }
                assert!(gaps.next().is_none());
            }
        });
    }
}
