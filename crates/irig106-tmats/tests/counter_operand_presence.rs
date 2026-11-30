//! #215 slice 2. MNF/WP fixture context: 106-24R1 Table 9-7 p.9-117.
use irig106_tmats::{
    AdmittedScopedCounterUnion, AsciiIndexPosition as P, CounterIndexSelection,
    CounterOperandBinding as Binding, CounterPropertySet, DecimalLocalInvalid, DecimalLocalRead,
    DecimalNoTokenReasonKind, DecimalRange, DiagnosticFamilyConstraint,
    DiagnosticPresenceEvidence as Evidence, Group, ManagedBudget, NamePartPattern, NamePattern,
    Span, TmatsDocument,
};
use std::iter::FusedIterator;
fn fused<T: FusedIterator>(value: T) -> T {
    value
}
const MAP: [(P, usize); 4] = [
    (P::PartIndex { part: 1, index: 2 }, 3),
    (P::Occurrence, 0),
    (P::PartIndex { part: 1, index: 0 }, 1),
    (P::PartIndex { part: 1, index: 1 }, 2),
];
fn fixture<R>(
    source: &[u8],
    f: impl FnOnce(
        &AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>,
        Binding<'_, '_>,
        &mut ManagedBudget,
    ) -> R,
) -> R {
    let mut budget = ManagedBudget::new(32 * 1024 * 1024);
    let document = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let qdocs = [b"1".as_slice(), b"2", b"3", b"4"]
        .map(|s| TmatsDocument::admit_source(s, &mut budget).unwrap());
    let tokens = qdocs
        .each_ref()
        .map(|d| d.index_token(Span::new(0, 1, 1).unwrap()).unwrap().unwrap());
    let requested = tokens.each_ref();
    let member = [NamePartPattern::new(b"WP", 4).unwrap()];
    let parents = [
        P::Occurrence,
        P::PartIndex { part: 0, index: 0 },
        P::PartIndex { part: 0, index: 1 },
        P::PartIndex { part: 0, index: 2 },
    ];
    let selections = [CounterIndexSelection::new(
        NamePattern::new(Group::D, true, &member).unwrap(),
        &parents,
        P::PartIndex { part: 0, index: 3 },
    )
    .unwrap()];
    let set = CounterPropertySet::new(Group::D, 4, &selections).unwrap();
    let scoped = document
        .admit_scoped_counter_union(set, &requested, &mut budget)
        .unwrap();
    let parts = [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ];
    let binding = Binding::new(NamePattern::new(Group::D, true, &parts).unwrap(), 4, &MAP).unwrap();
    f(&scoped, binding, &mut budget)
}
fn pieces() -> [&'static [u8]; 13] {
    [
        b";",
        br"D-1\MNF\N-2-3-4:02;",
        br"D-1\MNF\N-2-3-4:02;",
        b" d-01\\mnf\\n-02-3-004:\xff;",
        br"D-1\MNF\N-2-x-4:v;",
        br"D-2\MNF\N-2-x-5:v;",
        br"D-1\MNF\N-2-3:v;",
        b"D-1\\MN\xff\\N-2-3-4:v;",
        b"D-2\\MN\xff\\N-2-3-4:v;",
        b"D-1\xffD:v;",
        br"R-1\ID:v;",
        b"BROKEN;",
        br"D-1\MNF\N-2-3-4:2",
    ]
}
/// Interpretations: INT-035, INT-038, INT-039, INT-040, INT-042
#[test]
fn every_physical_candidate_keeps_its_source_and_independent_presence_proof_in_order() {
    let pieces = pieces();
    let source = pieces.concat();
    fixture(&source, |scoped, binding, budget| {
        let retained = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let charge = budget.charged();
        let inventory = retained.managed_bytes();
        let capacity = retained.entry_capacity();
        let items = fused(retained.diagnostic_presence_items().unwrap()).collect::<Vec<_>>();
        assert_eq!(items.len(), 13);
        let mut start = 0;
        for (ordinal, item) in items.iter().enumerate() {
            assert_eq!(item.physical_ordinal(), ordinal);
            assert!(std::ptr::eq(item.candidate(), &retained.entries()[ordinal]));
            let raw = item.candidate().physical_item().raw_item();
            assert_eq!(raw.raw_bytes(), pieces[ordinal]);
            assert_eq!(
                raw.raw_bytes().as_ptr(),
                scoped.document().source_bytes()[start..].as_ptr()
            );
            let expected = match ordinal {
                0 | 11 => Evidence::NoDiagnosticName,
                1..=3 => Evidence::Exact,
                4 => Evidence::CompatibleIndexDamage,
                5 => Evidence::ExcludedIndex {
                    position: P::PartIndex { part: 1, index: 2 },
                    source_span: Span::new(start + 14, 1, source.len()).unwrap(),
                },
                6 | 9 => Evidence::AnalysisRequired,
                7 | 12 => Evidence::CompatibleNameCompletion,
                8 => Evidence::ExcludedIndex {
                    position: P::Occurrence,
                    source_span: Span::new(start + 2, 1, source.len()).unwrap(),
                },
                10 => Evidence::ExcludedFamily(DiagnosticFamilyConstraint::ExcludedGroup),
                _ => unreachable!(),
            };
            assert_eq!(item.evidence().unwrap(), expected, "physical {ordinal}");
            start += pieces[ordinal].len();
        }
        assert_ne!(
            items[1]
                .candidate()
                .physical_item()
                .raw_item()
                .raw_bytes()
                .as_ptr(),
            items[2]
                .candidate()
                .physical_item()
                .raw_item()
                .raw_bytes()
                .as_ptr()
        );
        assert!(
            matches!(items[3].candidate().read_decimal_local(DecimalRange::new(1,8).unwrap()).unwrap(),irig106_tmats::CounterOperandLocalRead::Exact(DecimalLocalRead::Invalid(DecimalLocalInvalid::Syntax(e)))if e.reason(DecimalNoTokenReasonKind::HighByte).is_some())
        );
        let eof = items[12].candidate();
        assert!(
            eof.physical_item()
                .raw_item()
                .region()
                .code_name_span()
                .is_none()
        );
        assert!(matches!(
            eof.read_decimal_local(DecimalRange::new(1, 8).unwrap())
                .unwrap(),
            irig106_tmats::CounterOperandLocalRead::NotExact(_)
        ));
        assert_eq!(budget.charged(), charge);
        assert_eq!(retained.managed_bytes(), inventory);
        assert_eq!(retained.entry_capacity(), capacity);
        assert_eq!(scoped.document().source_bytes(), source);
    });
}
/// Interpretations: INT-038, INT-040, INT-042
#[test]
fn all_twenty_four_binding_orders_use_positions_and_first_mapping_contradiction() {
    let pieces = [
        br"D-1\MNF\N-2-3-4:v;".as_slice(),
        br"D-2\MNF\N-2-3-5:v;",
        br"D-1\MNF\N-2-x-4:v;",
        b"D-2\\MN\xff\\N-2-3-4:v;",
    ];
    let source = pieces.concat();
    fixture(&source, |scoped, binding, budget| {
        let original = [
            (P::Occurrence, 0),
            (P::PartIndex { part: 1, index: 0 }, 1),
            (P::PartIndex { part: 1, index: 1 }, 2),
            (P::PartIndex { part: 1, index: 2 }, 3),
        ];
        let before = budget.charged();
        let mut count = 0;
        for a in 0..4 {
            for b in 0..4 {
                for c in 0..4 {
                    for d in 0..4 {
                        let order = [a, b, c, d];
                        if order
                            .iter()
                            .enumerate()
                            .any(|(i, v)| order[..i].contains(v))
                        {
                            continue;
                        }
                        let map = order.map(|i| original[i]);
                        let binding = Binding::new(binding.pattern(), 4, &map).unwrap();
                        let retained = scoped
                            .admit_counter_operand_candidates(binding, budget)
                            .unwrap();
                        let items = retained
                            .diagnostic_presence_items()
                            .unwrap()
                            .collect::<Vec<_>>();
                        assert_eq!(items.len(), 4);
                        assert_eq!(items[0].evidence().unwrap(), Evidence::Exact);
                        let position = map
                            .iter()
                            .find_map(|(p, _)| {
                                matches!(p, P::Occurrence | P::PartIndex { part: 1, index: 2 })
                                    .then_some(*p)
                            })
                            .unwrap();
                        let offset = if position == P::Occurrence { 2 } else { 14 };
                        assert_eq!(
                            items[1].evidence().unwrap(),
                            Evidence::ExcludedIndex {
                                position,
                                source_span: Span::new(pieces[0].len() + offset, 1, source.len())
                                    .unwrap()
                            }
                        );
                        assert_eq!(
                            items[2].evidence().unwrap(),
                            Evidence::CompatibleIndexDamage
                        );
                        assert_eq!(
                            items[3].evidence().unwrap(),
                            Evidence::ExcludedIndex {
                                position: P::Occurrence,
                                source_span: Span::new(
                                    pieces[..3].iter().map(|p| p.len()).sum::<usize>() + 2,
                                    1,
                                    source.len()
                                )
                                .unwrap()
                            }
                        );
                        for (ordinal, item) in items.iter().enumerate() {
                            assert_eq!(item.physical_ordinal(), ordinal);
                            assert!(std::ptr::eq(
                                item.candidate().binding().mappings(),
                                map.as_slice()
                            ));
                        }
                        drop(items);
                        let bytes = retained.managed_bytes().unwrap();
                        drop(retained);
                        budget.try_release(bytes).unwrap();
                        assert_eq!(budget.charged(), before);
                        count += 1;
                    }
                }
            }
        }
        assert_eq!(count, 24);
    });
}
/// Interpretations: INT-042
#[test]
fn legacy_and_bound_proof_classes_agree_without_changing_their_witness_orders() {
    let source = pieces().concat();
    fixture(&source, |scoped, binding, budget| {
        // Test comparator capture only; the bound library path allocates no key.
        let key_doc = TmatsDocument::copy_source(br"D-01\MNF\N-02-3-004:v;").unwrap();
        let pattern = binding.pattern();
        let key = key_doc
            .raw_items()
            .next()
            .unwrap()
            .match_name(&pattern)
            .unwrap()
            .unwrap();
        let retained = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let charge = budget.charged();
        for item in retained.diagnostic_presence_items().unwrap() {
            let legacy = item
                .candidate()
                .physical_item()
                .raw_item()
                .diagnostic_presence_evidence(&pattern, &key)
                .unwrap();
            if item.physical_ordinal() == 5 {
                assert!(matches!(
                    legacy,
                    Evidence::ExcludedIndex {
                        position: P::Occurrence,
                        ..
                    }
                ));
                assert!(matches!(
                    item.evidence().unwrap(),
                    Evidence::ExcludedIndex {
                        position: P::PartIndex { part: 1, index: 2 },
                        ..
                    }
                ));
            } else {
                assert_eq!(item.evidence().unwrap(), legacy);
            }
        }
        assert_eq!(budget.charged(), charge);
    });
}
#[test]
fn empty_and_large_value_views_are_fused_replayable_and_bounded_without_extra_inventory() {
    for source in [Vec::new(), {
        let mut source = br"D-1\MNF\N-2-3-4:".to_vec();
        source.extend(std::iter::repeat_n(0xff, 1024 * 1024));
        source.push(b';');
        source
    }] {
        fixture(&source, |scoped, binding, budget| {
            let retained = scoped
                .admit_counter_operand_candidates(binding, budget)
                .unwrap();
            let charge = budget.charged();
            let inventory = retained.managed_bytes();
            let mut one = fused(retained.diagnostic_presence_items().unwrap());
            let mut two = fused(retained.diagnostic_presence_items().unwrap());
            if source.is_empty() {
                assert!(one.next().is_none());
                assert!(two.next().is_none());
            } else {
                let first = one.next().unwrap();
                assert_eq!(first.evidence().unwrap(), Evidence::Exact);
                assert_eq!(
                    format!("{first:?}"),
                    format!(
                        "CounterOperandPresenceItem {{ physical_ordinal: 0, raw_span: Span {{ start: 0, len: {} }}, evidence: Ok(Exact), .. }}",
                        source.len()
                    )
                );
                assert!(format!("{first:#?}").len() < 512);
                assert!(one.next().is_none());
                assert_eq!(two.next().unwrap().evidence().unwrap(), Evidence::Exact);
            }
            assert!(one.next().is_none());
            assert!(one.next().is_none());
            assert_eq!(budget.charged(), charge);
            assert_eq!(retained.managed_bytes(), inventory);
        });
    }
}
#[test]
fn a_second_actual_query_changes_its_own_proofs_without_rebinding_the_first_inventory() {
    fixture(
        br"D-1\MNF\N-2-3-4:v;D-1\MNF\N-2-3-5:v;",
        |scoped, binding, budget| {
            let original = scoped
                .admit_counter_operand_candidates(binding, budget)
                .unwrap();
            let other_doc = TmatsDocument::admit_source(b"5", budget).unwrap();
            let other = other_doc
                .index_token(Span::new(0, 1, 1).unwrap())
                .unwrap()
                .unwrap();
            let q = scoped.requested_parents();
            let requested = [q[0], q[1], q[2], &other];
            let other_scoped = scoped
                .document()
                .admit_scoped_counter_union(scoped.union().property_set(), &requested, budget)
                .unwrap();
            let second = other_scoped
                .admit_counter_operand_candidates(binding, budget)
                .unwrap();
            let charge = budget.charged();
            let first = original
                .diagnostic_presence_items()
                .unwrap()
                .collect::<Vec<_>>();
            let next = second
                .diagnostic_presence_items()
                .unwrap()
                .collect::<Vec<_>>();
            assert_eq!(first[0].evidence().unwrap(), Evidence::Exact);
            assert_eq!(next[1].evidence().unwrap(), Evidence::Exact);
            assert!(matches!(
                first[1].evidence().unwrap(),
                Evidence::ExcludedIndex {
                    position: P::PartIndex { part: 1, index: 2 },
                    ..
                }
            ));
            assert!(matches!(
                next[0].evidence().unwrap(),
                Evidence::ExcludedIndex {
                    position: P::PartIndex { part: 1, index: 2 },
                    ..
                }
            ));
            assert!(std::ptr::eq(
                next[0].candidate().requested_parents(),
                requested.as_slice()
            ));
            assert!(std::ptr::eq(first[0].candidate().requested_parents(), q));
            assert_eq!(budget.charged(), charge);
        },
    );
}
