//! #204 slice 5a: mathematical observations, never effective-counter validation.
//! WP/WI fixture names: 106-24R1 Table 9-7 p.9-117, not an active/exhaustive rule.
use irig106_tmats::{
    AdmittedCounterPropertyUnion, AsciiIndexPosition as P, CounterIndexRead,
    CounterIndexSelection as Selection, CounterPropertySet, DecimalRepresentation as Rep, Group,
    IndexDomainRelation as Relation, IndexDomainRequestError, ManagedBudget, NamePartPattern,
    NamePattern, RawDecimalToken, Span, TmatsDocument,
};
use std::{cmp::Ordering, iter::FusedIterator};

fn whole(d: &TmatsDocument) -> Span {
    Span::new(0, d.source_bytes().len(), d.source_bytes().len()).unwrap()
}
fn upper(d: &TmatsDocument, rep: Rep) -> RawDecimalToken<'_> {
    d.raw_decimal_token(whole(d), rep).unwrap().unwrap()
}
fn part(index: usize) -> P {
    P::PartIndex { part: 0, index }
}
fn with_union<R>(
    source: &[u8],
    check: impl FnOnce(
        &AdmittedCounterPropertyUnion<'_, '_, '_, '_>,
        &TmatsDocument,
        &ManagedBudget,
    ) -> R,
) -> R {
    with_union_ordered(source, false, check)
}
fn with_union_ordered<R>(
    source: &[u8],
    reverse: bool,
    check: impl FnOnce(
        &AdmittedCounterPropertyUnion<'_, '_, '_, '_>,
        &TmatsDocument,
        &ManagedBudget,
    ) -> R,
) -> R {
    let mut budget = ManagedBudget::new(32 * 1024 * 1024);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let mut properties = [&wp, &wi].map(|p| {
        Selection::new(
            NamePattern::new(Group::D, true, p).unwrap(),
            &parents,
            part(3),
        )
        .unwrap()
    });
    if reverse {
        properties.reverse();
    }
    let set = CounterPropertySet::new(Group::D, 4, &properties).unwrap();
    let owner = {
        let qd = TmatsDocument::copy_source(b"1").unwrap();
        let q = qd.index_token(whole(&qd)).unwrap().unwrap();
        doc.admit_counter_property_union(set, &[&q; 4], &mut budget)
            .unwrap()
    };
    check(&owner, &doc, &budget)
}
fn fused<I: FusedIterator>(i: I) -> I {
    i
}

/// Interpretations: INT-038, INT-039, INT-040, INT-055
#[test]
fn literal_domains_keep_every_cross_property_witness_and_independent_count() {
    let pieces: &[&[u8]] = &[
        b"BROKEN;",
        b"D-1\\WP-1-1-1-3:14;",
        b"D-1\\WI-1-1-1-00:\xff;",
        b"D-1\\WP-1-1-1-01:;",
        b"D-1\\WI-1-1-1-1:bad;",
        b"D-1\\WP-1-1-1-2:x;",
        b"D-1\\WI-1-1-1-2:;",
        b"D-1\\WP-1-1-1-2:x;",
        b"D-1\\WP-1-1-1-2:x;",
        b"D-1\\WP-1-1-1-03:\xff;",
        b"D-1\\WI-1-1-1-18446744073709551617:;",
    ];
    type Expected = (&'static [u8], Relation, &'static [(usize, usize)]);
    let expected: &[Expected] = &[
        (b"0", Relation::Zero, &[(2, 1)]),
        (b"1", Relation::Within, &[(3, 0), (4, 1)]),
        (b"2", Relation::Within, &[(5, 0), (6, 1), (7, 0), (8, 0)]),
        (b"3", Relation::Above, &[(1, 0), (9, 0)]),
        (b"18446744073709551617", Relation::Above, &[(10, 1)]),
    ];
    let source = pieces.concat();
    with_union(&source, |u, doc, budget| {
        let charged = budget.charged();
        let managed = u.managed_bytes();
        let nd = TmatsDocument::copy_source(b"0002").unwrap();
        let n = upper(&nd, Rep::DecimalInteger);
        assert_eq!(u.distinct_count(), 5);
        let mut cursor = fused(u.positive_domain_groups(&n).unwrap());
        for ((digits, relation, positions), original) in expected.iter().zip(u.identity_groups()) {
            let classified = cursor.next().unwrap();
            assert_eq!(classified.relation(), *relation);
            let group = classified.group();
            assert_eq!(
                group.identity().canonical_digits().collect::<Vec<_>>(),
                *digits
            );
            assert!(std::ptr::eq(group.identity(), original.identity()));
            assert_eq!(group.witnesses().count(), positions.len());
            for (w, &(physical, property)) in group.witnesses().zip(*positions) {
                assert_eq!(w.physical_item().physical_ordinal(), physical);
                assert_eq!(w.assessment().property_ordinal(), property);
                assert!(std::ptr::eq(
                    w.physical_item(),
                    &u.physical_items()[physical]
                ));
                assert!(std::ptr::eq(
                    w.assessment(),
                    &u.assessments()[physical * 2 + property]
                ));
                let offset: usize = pieces[..physical].iter().map(|p| p.len()).sum();
                assert_eq!(
                    w.physical_item().raw_item().raw_bytes().as_ptr(),
                    doc.source_bytes()[offset..].as_ptr()
                );
                assert_eq!(
                    w.assessment().raw_span(),
                    Span::new(offset, pieces[physical].len(), source.len()).unwrap()
                );
                let CounterIndexRead::Aligned(e) = w.assessment().read().unwrap() else {
                    panic!("not aligned")
                };
                assert!(std::ptr::eq(w.token(), e.governed().token().unwrap()));
            }
        }
        assert!(cursor.next().is_none());
        assert!(cursor.next().is_none());
        for (raw, ordering) in [
            (b"0002".as_slice(), Ordering::Greater),
            (b"5", Ordering::Equal),
            (b"6", Ordering::Less),
        ] {
            let nd = TmatsDocument::copy_source(raw).unwrap();
            let n = upper(&nd, Rep::DecimalInteger);
            let count = u.compare_distinct_count(&n).unwrap();
            assert_eq!(count.observed_count(), 5);
            assert_eq!(count.ordering(), ordering);
        }
        assert_eq!(n.raw_bytes(), b"0002");
        assert!(n.noncanonical_warning().is_some());
        assert_eq!(budget.charged(), charged);
        assert_eq!(u.managed_bytes(), managed);
        assert_eq!(doc.source_bytes(), source);
    });
}

/// Interpretations: INT-038, INT-039, INT-040, INT-055
#[test]
fn every_small_source_set_and_bound_matches_an_independent_integer_oracle() {
    for mask in 0..128_u32 {
        let values: Vec<_> = (0..7_u32).rev().filter(|v| mask & (1 << v) != 0).collect();
        let mut raw = Vec::new();
        for v in &values {
            raw.extend_from_slice(
                format!("D-1\\WP-1-1-1-00{v}:bad;D-1\\WI-1-1-1-{v}:;D-1\\WI-1-1-1-{v}:;")
                    .as_bytes(),
            );
        }
        with_union(&raw, |u, _, budget| {
            let charge = budget.charged();
            assert_eq!(u.distinct_count(), mask.count_ones() as usize);
            for n in 0..=8_u32 {
                let nd = TmatsDocument::copy_source(format!("000{n}").as_bytes()).unwrap();
                let upper = upper(&nd, Rep::DecimalInteger);
                let comparison = u.compare_distinct_count(&upper).unwrap();
                assert_eq!(comparison.observed_count(), mask.count_ones() as usize);
                assert_eq!(comparison.ordering(), mask.count_ones().cmp(&n));
                let mut cursor = fused(u.positive_domain_groups(&upper).unwrap());
                for v in (0..7_u32).filter(|v| mask & (1 << v) != 0) {
                    let g = cursor.next().unwrap();
                    assert_eq!(
                        g.relation(),
                        if v == 0 {
                            Relation::Zero
                        } else if v <= n {
                            Relation::Within
                        } else {
                            Relation::Above
                        },
                        "mask={mask}, v={v}, n={n}"
                    );
                    assert_eq!(
                        g.group().identity().canonical_digits().collect::<Vec<_>>(),
                        v.to_string().as_bytes()
                    );
                    let first = values.iter().position(|x| *x == v).unwrap() * 3;
                    assert_eq!(
                        g.group()
                            .witnesses()
                            .map(|w| (
                                w.physical_item().physical_ordinal(),
                                w.assessment().property_ordinal()
                            ))
                            .collect::<Vec<_>>(),
                        [(first, 0), (first + 1, 1), (first + 2, 1)]
                    );
                }
                assert!(cursor.next().is_none());
                assert!(cursor.next().is_none());
            }
            assert_eq!(budget.charged(), charge);
        });
    }
}

/// Interpretations: INT-038, INT-040, INT-055
#[test]
fn full_upper_width_and_arbitrary_length_indices_never_narrow_or_saturate() {
    let huge = vec![b'9'; 10_000];
    let values: &[&[u8]] = &[
        b"000",
        b"4294967295",
        b"4294967296",
        b"4294967297",
        b"9999999999",
        b"10000000000",
        b"18446744073709551616",
        b"18446744073709551617",
        &huge,
    ];
    let mut source = Vec::new();
    for value in values.iter().rev() {
        source.extend_from_slice(b"D-1\\WP-1-1-1-");
        source.extend_from_slice(value);
        source.extend_from_slice(b":;");
    }
    use Relation::{Above, Within, Zero};
    with_union(&source, |u, _, _| {
        for (raw, expected) in [
            (
                b"4294967296".as_slice(),
                [
                    Zero, Within, Within, Above, Above, Above, Above, Above, Above,
                ],
            ),
            (
                b"9999999999",
                [
                    Zero, Within, Within, Within, Within, Above, Above, Above, Above,
                ],
            ),
        ] {
            let nd = TmatsDocument::copy_source(raw).unwrap();
            let n = upper(&nd, Rep::DecimalInteger);
            assert_eq!(u.distinct_count(), 9);
            assert_eq!(
                u.compare_distinct_count(&n).unwrap().ordering(),
                Ordering::Less
            );
            let mut cursor = u.positive_domain_groups(&n).unwrap();
            for (ordinal, relation) in expected.into_iter().enumerate() {
                let g = cursor.next().unwrap();
                assert_eq!(g.relation(), relation);
                let w = g.group().witnesses().next().unwrap();
                assert_eq!(w.physical_item().physical_ordinal(), 8 - ordinal);
                assert_eq!(w.token().raw_bytes(), values[ordinal]);
            }
            assert!(cursor.next().is_none());
        }
    });
}

/// Interpretations: INT-040
#[test]
fn matching_mathematics_never_erases_unknown_unassigned_or_unfinished_assessments() {
    let source = b"D-1\\WP-1-1-1-1:;D-1\\WI-1-1-1-2:;D-1\\WP-1-1-x-2:v;D-1\\WP-1-1-1:v;D-1\\W\xff-1-1-1-2:v;";
    with_union(source, |u, doc, budget| {
        let charged = budget.charged();
        assert_eq!(u.assessments().len(), 10);
        let before = format!("{:?}", u.assessments());
        let nd = TmatsDocument::copy_source(b"2").unwrap();
        let n = upper(&nd, Rep::DecimalInteger);
        assert_eq!(
            u.compare_distinct_count(&n).unwrap().ordering(),
            Ordering::Equal
        );
        assert_eq!(
            u.positive_domain_groups(&n)
                .unwrap()
                .map(|g| g.relation())
                .collect::<Vec<_>>(),
            [Relation::Within, Relation::Within]
        );
        let CounterIndexRead::Aligned(e) = u.assessments_for(2).unwrap()[0].read().unwrap() else {
            panic!("unknown parent missing")
        };
        assert_eq!(e.unreadable_parent_count(), 1);
        assert_eq!(
            e.governed()
                .token()
                .unwrap()
                .canonical_digits()
                .collect::<Vec<_>>(),
            b"2"
        );
        assert_eq!(format!("{:?}", u.assessments()), before);
        assert_eq!(u.physical_items().len(), 5);
        assert_eq!(doc.source_bytes(), source);
        assert_eq!(budget.charged(), charged);
    });
}

#[test]
fn enum_refusal_is_data_independent_and_empty_and_zero_are_distinct() {
    for source in [
        b"".as_slice(),
        b";;\r\n",
        b"D-1\\WP-1-1-1-0:;",
        b"D-1\\WP-1-1-1-2:;",
    ] {
        with_union(source, |u, _, budget| {
            let before = budget.charged();
            for raw in [b"0".as_slice(), b"0002", b"9999999999"] {
                let nd = TmatsDocument::copy_source(raw).unwrap();
                let n = upper(&nd, Rep::NumericEnumerationCode);
                let warning = n.noncanonical_warning();
                let ptr = n.raw_bytes().as_ptr();
                let error = IndexDomainRequestError::RepresentationMismatch {
                    actual: Rep::NumericEnumerationCode,
                };
                assert_eq!(u.compare_distinct_count(&n).err(), Some(error));
                assert_eq!(u.positive_domain_groups(&n).err(), Some(error));
                assert_eq!(n.raw_bytes(), raw);
                assert_eq!(n.raw_bytes().as_ptr(), ptr);
                assert_eq!(n.raw_span(), whole(&nd));
                assert_eq!(n.noncanonical_warning(), warning);
                assert_eq!(n.representation(), Rep::NumericEnumerationCode);
            }
            let nd = TmatsDocument::copy_source(b"0").unwrap();
            let n = upper(&nd, Rep::DecimalInteger);
            let count = u.compare_distinct_count(&n).unwrap();
            let is_empty = source.is_empty() || source.starts_with(b";");
            assert_eq!(count.observed_count(), usize::from(!is_empty));
            assert_eq!(
                count.ordering(),
                if is_empty {
                    Ordering::Equal
                } else {
                    Ordering::Greater
                }
            );
            assert_eq!(
                u.positive_domain_groups(&n)
                    .unwrap()
                    .map(|g| g.relation())
                    .collect::<Vec<_>>(),
                if is_empty {
                    vec![]
                } else if source.ends_with(b"0:;") {
                    vec![Relation::Zero]
                } else {
                    vec![Relation::Above]
                }
            );
            assert_eq!(budget.charged(), before);
        });
    }
}

/// Interpretations: INT-038, INT-055
#[test]
fn group_outlives_foreign_upper_while_debug_and_accounting_remain_bounded() {
    let mut raw = b"D-1\\WP-1-1-1-01:".to_vec();
    raw.resize(raw.len() + 1024 * 1024, 0xff);
    raw.push(b';');
    let result = with_union(&raw, |u, doc, budget| {
        let before = budget.charged();
        let caps = (
            u.physical_capacity(),
            u.assessment_capacity(),
            u.index_capacity(),
        );
        let managed = u.managed_bytes();
        let (g, count) = {
            let nd = TmatsDocument::copy_source(b"0001").unwrap();
            let n = upper(&nd, Rep::DecimalInteger);
            let pointer = n.canonical_digits().as_ptr();
            let g = u.positive_domain_groups(&n).unwrap().next().unwrap();
            let count = u.compare_distinct_count(&n).unwrap();
            assert_eq!(n.canonical_digits().as_ptr(), pointer);
            assert_eq!(n.raw_bytes(), b"0001");
            assert!(n.noncanonical_warning().is_some());
            (g, count)
        };
        assert_eq!(g.relation(), Relation::Within);
        assert_eq!(g.group().identity().raw_bytes(), b"01");
        assert!(g.group().identity().noncanonical_finding().is_some());
        assert_eq!(
            format!("{g:?}"),
            "CounterUnionDomainGroup { relation: Within, group: CounterUnionGroup { witness_count: 1, .. } }"
        );
        assert!(format!("{g:#?}").len() < 200);
        assert_eq!(
            format!("{count:?}"),
            "IndexCardinalityComparison { observed_count: 1, ordering: Equal }"
        );
        assert_eq!(doc.source_bytes(), raw);
        assert_eq!(budget.charged(), before);
        assert_eq!(u.managed_bytes(), managed);
        assert_eq!(
            (
                u.physical_capacity(),
                u.assessment_capacity(),
                u.index_capacity()
            ),
            caps
        );
        count
    });
    // The count is Copy mathematical metadata; no source/rule/record authority survives in it.
    assert_eq!(result.observed_count(), 1);
    assert_eq!(result.ordering(), Ordering::Equal);
}

/// Interpretations: INT-038, INT-039, INT-040
#[test]
fn source_and_property_permutations_keep_math_and_original_associations() {
    let fields: &[&[u8]] = &[
        b"D-1\\WI-1-1-1-2:;",
        b"D-1\\WP-1-1-1-01:bad;",
        b"D-1\\WI-1-1-1-1:;",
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
        for reverse in [false, true] {
            with_union_ordered(&source, reverse, |u, _, _| {
                let nd = TmatsDocument::copy_source(b"2").unwrap();
                let n = upper(&nd, Rep::DecimalInteger);
                assert_eq!(u.distinct_count(), 2);
                assert_eq!(
                    u.compare_distinct_count(&n).unwrap().ordering(),
                    Ordering::Equal
                );
                let mut cursor = u.positive_domain_groups(&n).unwrap();
                for digit in [b'1', b'2'] {
                    let g = cursor.next().unwrap();
                    assert_eq!(g.relation(), Relation::Within);
                    assert_eq!(
                        g.group().identity().canonical_digits().collect::<Vec<_>>(),
                        [digit]
                    );
                    let expected = permutation
                        .iter()
                        .enumerate()
                        .filter(|(_, original)| {
                            if digit == b'1' {
                                **original != 0
                            } else {
                                **original == 0
                            }
                        })
                        .map(|(physical, &original)| {
                            let property = usize::from(original != 1) ^ usize::from(reverse);
                            (physical, property)
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(
                        g.group()
                            .witnesses()
                            .map(|w| (
                                w.physical_item().physical_ordinal(),
                                w.assessment().property_ordinal()
                            ))
                            .collect::<Vec<_>>(),
                        expected
                    );
                }
                assert!(cursor.next().is_none());
            });
        }
    }
}
