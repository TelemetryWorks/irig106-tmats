//! #204 second 5a slice. WP/WI: 106-24R1 Table 9-7 p.9-117; no active member rule.
use irig106_tmats::{
    AdmittedCounterPropertyUnion, AsciiIndexPosition as P, CounterIndexSelection as Selection,
    CounterPropertySet, CounterUnionGroup, DecimalRepresentation as Rep, Group,
    IndexDomainRelation as Relation, IndexDomainRequestError, ManagedBudget, NamePartPattern,
    NamePattern, RawDecimalToken, Span, TmatsDocument,
};
use std::iter::FusedIterator;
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
fn fused<I: FusedIterator>(cursor: I) -> I {
    cursor
}
fn positions(group: &CounterUnionGroup<'_, '_, '_>) -> Vec<(usize, usize)> {
    group
        .witnesses()
        .map(|w| {
            (
                w.physical_item().physical_ordinal(),
                w.assessment().property_ordinal(),
            )
        })
        .collect()
}

/// Interpretations: INT-038, INT-039, INT-040, INT-055
#[test]
fn literal_edges_and_interior_gaps_retain_all_original_neighbor_associations() {
    let fields: &[&[u8]] = &[
        b"BROKEN;",
        b"D-1\\WP-1-1-1-05:\xff;",
        b"D-1\\WI-1-1-1-00:;",
        b"D-1\\WI-1-1-1-01:;",
        b"D-1\\WP-1-1-1-3:bad;",
        b"D-1\\WI-1-1-1-03:;",
        b"D-1\\WP-1-1-1-3:bad;",
        b"D-1\\WP-1-1-1-3:bad;",
        b"D-1\\WI-1-1-1-5:;",
        b"D-1\\WP-1-1-1-10:v;",
    ];
    let raw = fields.concat();
    type Neighbour = &'static [(usize, usize)];
    let expected: &[(&[u8], Neighbour, Option<Neighbour>)] = &[
        (b"2", &[(3, 1)], Some(&[(4, 0), (5, 1), (6, 0), (7, 0)])),
        (
            b"4",
            &[(4, 0), (5, 1), (6, 0), (7, 0)],
            Some(&[(1, 0), (8, 1)]),
        ),
        (b"6", &[(1, 0), (8, 1)], None),
    ];
    with_union(&raw, false, |u, doc, budget| {
        let nd = TmatsDocument::copy_source(b"0006").unwrap();
        let n = upper(&nd, Rep::DecimalInteger);
        let charge = budget.charged();
        let managed = u.managed_bytes();
        let mut cursor = fused(u.positive_domain_gaps(&n).unwrap());
        for (digits, before, after) in expected {
            let gap = cursor.next().unwrap();
            assert_eq!(fused(gap.lower_digits()).collect::<Vec<_>>(), *digits);
            assert_eq!(fused(gap.upper_digits()).collect::<Vec<_>>(), *digits);
            assert_eq!(positions(gap.before_group().unwrap()), *before);
            assert_eq!(gap.after_group().map(positions), after.map(|a| a.to_vec()));
            for group in [gap.before_group(), gap.after_group()]
                .into_iter()
                .flatten()
            {
                for w in group.witnesses() {
                    let physical = w.physical_item().physical_ordinal();
                    let property = w.assessment().property_ordinal();
                    assert!(std::ptr::eq(
                        w.physical_item(),
                        &u.physical_items()[physical]
                    ));
                    assert!(std::ptr::eq(
                        w.assessment(),
                        &u.assessments()[physical * 2 + property]
                    ));
                    let offset: usize = fields[..physical].iter().map(|p| p.len()).sum();
                    assert_eq!(
                        w.physical_item().raw_item().raw_bytes().as_ptr(),
                        doc.source_bytes()[offset..].as_ptr()
                    );
                    assert_eq!(
                        w.assessment().raw_span(),
                        Span::new(offset, fields[physical].len(), raw.len()).unwrap()
                    );
                    let original = u
                        .identity_witnesses()
                        .find(|x| x.physical_item().physical_ordinal() == physical)
                        .unwrap();
                    assert!(std::ptr::eq(w.token(), original.token()));
                }
            }
            assert_eq!(format!("{gap:?}"), "CounterUnionGap { .. }");
        }
        assert!(cursor.next().is_none());
        assert!(cursor.next().is_none());
        assert_eq!(u.positive_domain_gaps(&n).unwrap().count(), 3);
        assert_eq!(
            u.positive_domain_groups(&n)
                .unwrap()
                .map(|g| g.relation())
                .collect::<Vec<_>>(),
            [
                Relation::Zero,
                Relation::Within,
                Relation::Within,
                Relation::Within,
                Relation::Above
            ]
        );
        assert_eq!(n.raw_bytes(), b"0006");
        assert!(n.noncanonical_warning().is_some());
        assert_eq!(budget.charged(), charge);
        assert_eq!(u.managed_bytes(), managed);
        assert_eq!(doc.source_bytes(), raw);
    });
}

/// Interpretations: INT-038, INT-039, INT-040, INT-055
#[test]
fn all_small_source_sets_and_bounds_match_independent_missing_runs_and_witnesses() {
    for mask in 0..256_u32 {
        let values: Vec<_> = (0..8_u32).rev().filter(|v| mask & (1 << v) != 0).collect();
        let mut source = Vec::new();
        for v in &values {
            source.extend_from_slice(
                format!("D-1\\WP-1-1-1-00{v}:bad;D-1\\WI-1-1-1-{v}:;D-1\\WI-1-1-1-{v}:;")
                    .as_bytes(),
            );
        }
        with_union(&source, false, |u, _, budget| {
            let charge = budget.charged();
            for n in 0..=9_u32 {
                // Independent integer set-difference/run oracle, bounded test data only.
                let mut expected = Vec::new();
                let mut run = None;
                for v in 1..=n + 1 {
                    let missing = v <= n && (v >= 8 || mask & (1 << v) == 0);
                    match (run, missing) {
                        (None, true) => run = Some(v),
                        (Some(start), false) => {
                            expected.push((start, v - 1));
                            run = None;
                        }
                        _ => {}
                    }
                }
                let nd = TmatsDocument::copy_source(format!("000{n}").as_bytes()).unwrap();
                let bound = upper(&nd, Rep::DecimalInteger);
                let mut cursor = fused(u.positive_domain_gaps(&bound).unwrap());
                for (lo, hi) in expected {
                    let gap = cursor.next().unwrap();
                    assert_eq!(
                        gap.lower_digits().collect::<Vec<_>>(),
                        lo.to_string().as_bytes(),
                        "mask={mask}, N={n}"
                    );
                    assert_eq!(
                        gap.upper_digits().collect::<Vec<_>>(),
                        hi.to_string().as_bytes()
                    );
                    for (neighbor, value) in [
                        (gap.before_group(), if lo > 1 { Some(lo - 1) } else { None }),
                        (gap.after_group(), if hi < n { Some(hi + 1) } else { None }),
                    ] {
                        match (neighbor, value) {
                            (Some(group), Some(v)) => {
                                assert_eq!(
                                    group.identity().canonical_digits().collect::<Vec<_>>(),
                                    v.to_string().as_bytes()
                                );
                                let ordinal = values.iter().position(|x| *x == v).unwrap() * 3;
                                assert_eq!(
                                    positions(group),
                                    [(ordinal, 0), (ordinal + 1, 1), (ordinal + 2, 1)]
                                );
                            }
                            (None, None) => {}
                            _ => panic!("wrong domain edge"),
                        }
                    }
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
fn canonical_adjacent_right_aliases_and_digit_length_changes_do_not_invent_gaps() {
    for suffix in [b"03".as_slice(), b"0\r\n3"] {
        let mut raw = b"D-1\\WP-1-1-1-2:;D-1\\WI-1-1-1-".to_vec();
        raw.extend_from_slice(suffix);
        raw.extend_from_slice(b":;D-1\\WP-1-1-1-3:;");
        with_union(&raw, false, |u, _, _| {
            let nd = TmatsDocument::copy_source(b"3").unwrap();
            let n = upper(&nd, Rep::DecimalInteger);
            let mut cursor = u.positive_domain_gaps(&n).unwrap();
            let g = cursor.next().unwrap();
            assert_eq!(g.lower_digits().collect::<Vec<_>>(), b"1");
            assert_eq!(g.upper_digits().collect::<Vec<_>>(), b"1");
            assert!(g.before_group().is_none());
            assert_eq!(positions(g.after_group().unwrap()), [(0, 0)]);
            assert!(cursor.next().is_none());
            let right = u.identity_groups().nth(1).unwrap();
            assert_eq!(right.identity().raw_bytes(), suffix);
            assert_eq!(positions(&right), [(1, 1), (2, 0)]);
        });
    }
    let raw=b"D-1\\WP-1-1-1-09:;D-1\\WI-1-1-1-010:;D-1\\WP-1-1-1-11:;D-1\\WI-1-1-1-19:;D-1\\WP-1-1-1-20:;D-1\\WI-1-1-1-99:;D-1\\WP-1-1-1-100:;";
    with_union(raw, false, |u, _, _| {
        let nd = TmatsDocument::copy_source(b"100").unwrap();
        let n = upper(&nd, Rep::DecimalInteger);
        assert_eq!(
            u.positive_domain_gaps(&n)
                .unwrap()
                .map(|g| (
                    g.lower_digits().collect::<Vec<_>>(),
                    g.upper_digits().collect::<Vec<_>>()
                ))
                .collect::<Vec<_>>(),
            [
                (b"1".to_vec(), b"8".to_vec()),
                (b"12".to_vec(), b"18".to_vec()),
                (b"21".to_vec(), b"98".to_vec())
            ]
        );
    });
}

/// Interpretations: INT-038, INT-040, INT-055
#[test]
fn empty_zero_and_huge_excess_keep_one_compact_domain_interval_without_expansion() {
    let huge = vec![b'9'; 10_000];
    let mut source =
        b"D-1\\WP-1-1-1-0:;D-1\\WI-1-1-1-18446744073709551617:;D-1\\WP-1-1-1-".to_vec();
    source.extend_from_slice(&huge);
    source.extend_from_slice(b":;");
    for raw in [b"".as_slice(), source.as_slice()] {
        with_union(raw, false, |u, _, _| {
            for bytes in [b"0".as_slice(), b"02", b"9999999999"] {
                let nd = TmatsDocument::copy_source(bytes).unwrap();
                let n = upper(&nd, Rep::DecimalInteger);
                let mut cursor = u.positive_domain_gaps(&n).unwrap();
                if bytes == b"0" {
                    assert!(cursor.next().is_none());
                } else {
                    let g = cursor.next().unwrap();
                    assert!(g.before_group().is_none());
                    assert!(g.after_group().is_none());
                    assert_eq!(g.lower_digits().collect::<Vec<_>>(), b"1");
                    assert_eq!(
                        g.upper_digits().collect::<Vec<_>>(),
                        if bytes == b"02" {
                            b"2".as_slice()
                        } else {
                            bytes
                        }
                    );
                }
                assert!(cursor.next().is_none());
                assert!(cursor.next().is_none());
            }
        });
    }
}

/// Interpretations: INT-040
#[test]
fn empty_gap_output_cannot_erase_zero_excess_or_compatible_unknown_evidence() {
    let raw=b"D-1\\WP-1-1-1-1:;D-1\\WI-1-1-1-2:;D-1\\WP-1-1-1-0:;D-1\\WI-1-1-1-9:;D-1\\WP-1-1-x-2:bad;D-1\\WP-1-1-1:v;D-1\\W\xff-1-1-1-2:v;";
    with_union(raw, false, |u, doc, budget| {
        let nd = TmatsDocument::copy_source(b"2").unwrap();
        let n = upper(&nd, Rep::DecimalInteger);
        let charge = budget.charged();
        let snapshot = format!("{:?}", u.assessments());
        assert!(u.positive_domain_gaps(&n).unwrap().next().is_none());
        assert_eq!(u.compare_distinct_count(&n).unwrap().observed_count(), 4);
        assert_eq!(
            u.positive_domain_groups(&n)
                .unwrap()
                .map(|g| g.relation())
                .collect::<Vec<_>>(),
            [
                Relation::Zero,
                Relation::Within,
                Relation::Within,
                Relation::Above
            ]
        );
        assert_eq!(u.assessments().len(), 14);
        assert_eq!(format!("{:?}", u.assessments()), snapshot);
        assert_eq!(doc.source_bytes(), raw);
        assert_eq!(budget.charged(), charge);
    });
}

#[test]
fn enum_refusal_precedes_empty_and_zero_shortcuts_and_preserves_the_token() {
    for source in [
        b"".as_slice(),
        b";;",
        b"D-1\\WP-1-1-1-0:;",
        b"D-1\\WI-1-1-1-1:;",
    ] {
        with_union(source, false, |u, _, budget| {
            let charge = budget.charged();
            for raw in [b"0".as_slice(), b"0002", b"9999999999"] {
                let nd = TmatsDocument::copy_source(raw).unwrap();
                let n = upper(&nd, Rep::NumericEnumerationCode);
                let ptr = n.raw_bytes().as_ptr();
                let canonical = n.canonical_digits().as_ptr();
                let warning = n.noncanonical_warning();
                assert_eq!(
                    u.positive_domain_gaps(&n).err(),
                    Some(IndexDomainRequestError::RepresentationMismatch {
                        actual: Rep::NumericEnumerationCode
                    })
                );
                assert_eq!(n.raw_span(), whole(&nd));
                assert_eq!(n.raw_bytes(), raw);
                assert_eq!(n.raw_bytes().as_ptr(), ptr);
                assert_eq!(n.canonical_digits().as_ptr(), canonical);
                assert_eq!(n.noncanonical_warning(), warning);
                assert_eq!(n.representation(), Rep::NumericEnumerationCode);
            }
            assert_eq!(budget.charged(), charge);
        });
    }
}

/// Interpretations: INT-038, INT-039, INT-040
#[test]
fn source_and_property_permutations_preserve_each_neighbor_occurrence() {
    let fields: &[&[u8]] = &[
        b"D-1\\WI-1-1-1-01:;",
        b"D-1\\WP-1-1-1-3:;",
        b"D-1\\WI-1-1-1-03:;",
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
            with_union(&source, reverse, |u, _, _| {
                let nd = TmatsDocument::copy_source(b"3").unwrap();
                let n = upper(&nd, Rep::DecimalInteger);
                let mut cursor = u.positive_domain_gaps(&n).unwrap();
                let g = cursor.next().unwrap();
                assert_eq!(g.lower_digits().collect::<Vec<_>>(), b"2");
                assert_eq!(g.upper_digits().collect::<Vec<_>>(), b"2");
                for (group, identity) in [
                    (g.before_group().unwrap(), 1),
                    (g.after_group().unwrap(), 3),
                ] {
                    let expected = permutation
                        .iter()
                        .enumerate()
                        .filter(|(_, original)| {
                            if identity == 1 {
                                **original == 0
                            } else {
                                **original != 0
                            }
                        })
                        .map(|(physical, &original)| {
                            (physical, usize::from(original != 1) ^ usize::from(reverse))
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(positions(group), expected);
                }
                assert!(cursor.next().is_none());
            });
        }
    }
}

#[test]
fn gap_debug_and_digit_views_stay_bounded_fused_and_leave_all_storage_intact() {
    let mut raw = b"D-1\\WP-1-1-1-01:".to_vec();
    raw.resize(raw.len() + 1024 * 1024, 0xff);
    raw.push(b';');
    with_union(&raw, false, |u, doc, budget| {
        let nd = TmatsDocument::copy_source(b"0003").unwrap();
        let n = upper(&nd, Rep::DecimalInteger);
        let charge = budget.charged();
        let managed = u.managed_bytes();
        let capacities = (
            u.physical_capacity(),
            u.assessment_capacity(),
            u.index_capacity(),
        );
        let mut cursor = fused(u.positive_domain_gaps(&n).unwrap());
        let g = cursor.next().unwrap();
        assert_eq!(format!("{g:?}"), "CounterUnionGap { .. }");
        assert_eq!(format!("{g:#?}"), "CounterUnionGap { .. }");
        assert_eq!(g.before_group().unwrap().identity().raw_bytes(), b"01");
        assert!(
            g.before_group()
                .unwrap()
                .identity()
                .noncanonical_finding()
                .is_some()
        );
        assert_eq!(fused(g.lower_digits()).collect::<Vec<_>>(), b"2");
        assert_eq!(fused(g.upper_digits()).collect::<Vec<_>>(), b"3");
        assert!(g.after_group().is_none());
        let mut digits = fused(g.lower_digits());
        assert_eq!(digits.next(), Some(b'2'));
        assert!(digits.next().is_none());
        assert!(digits.next().is_none());
        assert!(cursor.next().is_none());
        assert!(cursor.next().is_none());
        assert_eq!(u.positive_domain_gaps(&n).unwrap().count(), 1);
        assert_eq!(doc.source_bytes(), raw);
        assert_eq!(budget.charged(), charge);
        assert_eq!(u.managed_bytes(), managed);
        assert_eq!(
            (
                u.physical_capacity(),
                u.assessment_capacity(),
                u.index_capacity()
            ),
            capacities
        );
    });
}
