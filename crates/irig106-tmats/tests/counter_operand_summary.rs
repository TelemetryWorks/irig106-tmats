//! #215 slice 3. MNF/WP: 106-24R1 Table 9-7 p.9-117; diagnostic counts only.
use irig106_tmats::{
    AdmittedScopedCounterUnion, AsciiIndexPosition as P, CounterIndexSelection,
    CounterOperandBinding as Binding, CounterOperandLocalRead as Local, CounterPropertySet,
    DecimalLocalInvalid, DecimalLocalRead, DecimalNoTokenReasonKind as K, DecimalRange,
    DiagnosticPresenceStatus as Status, Group, ManagedBudget, NamePartPattern, NamePattern, Span,
    TmatsDocument,
};
use std::iter::FusedIterator;
fn fused<T: FusedIterator>(v: T) -> T {
    v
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
/// Interpretations: INT-035, INT-038, INT-039, INT-040, INT-041, INT-042, INT-055
#[test]
fn complete_summary_keeps_local_outcomes_and_uncertainty_despite_known_presence() {
    let pieces: &[&[u8]] = &[
        b";",
        br"D-1\MNF\N-2-3-4:02;",
        br"D-1\MNF\N-2-3-4:02;",
        b" d-01\\mnf\\n-02-3-004:\xff;",
        br"D-1\MNF\N-2-3-4:9;",
        br"D-1\MNF\N-2-3-4:;",
        br"D-1\MNF\N-2-3-4: 2;",
        br"D-1\MNF\N-2-x-4:v;",
        b"D-1\\MN\xff\\N-2-3-4:v;",
        br"D-1\MNF\N-2-3:v;",
        b"D-2\\MN\xff\\N-2-3-4:v;",
        br"R-1\ID:v;",
        b"BROKEN;",
        br"D-1\MNF\N-2-3-4:2",
    ];
    let source = pieces.concat();
    fixture(&source, |scoped, binding, budget| {
        let inventory = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let before = budget.charged();
        let bytes = inventory.managed_bytes();
        let pointer = inventory.entries().as_ptr();
        let range = DecimalRange::new(1, 8).unwrap();
        let summary = inventory.diagnostic_summary(range).unwrap();
        assert!(std::ptr::eq(summary.inventory(), &inventory));
        assert_eq!((summary.range().min(), summary.range().max()), (1, 8));
        let c = summary.counts();
        assert_eq!(
            (
                c.scanned_regions(),
                c.exact_matches(),
                c.compatible_damage(),
                c.analysis_required(),
                c.excluded_regions(),
                c.layout_regions()
            ),
            (14, 6, 3, 2, 2, 1)
        );
        assert_eq!(
            (
                c.accepted_values(),
                c.unavailable_values(),
                c.invalid_values()
            ),
            (2, 1, 3)
        );
        assert_eq!(summary.status(), Status::Present);
        let mut start = 0;
        let mut first_pointer = None;
        for (ordinal, item) in fused(summary.items().unwrap()).enumerate() {
            assert_eq!(item.physical_ordinal(), ordinal);
            assert!(std::ptr::eq(
                item.candidate(),
                &inventory.entries()[ordinal]
            ));
            assert_eq!((item.range().min(), item.range().max()), (1, 8));
            match ordinal {
                1 | 2 => {
                    let Some(Ok(Local::Exact(DecimalLocalRead::Accepted(t)))) = item.local_read()
                    else {
                        panic!("local token lost")
                    };
                    assert_eq!(t.raw_bytes(), b"02");
                    assert_eq!(t.canonical_digits(), b"2");
                    assert_eq!(
                        t.raw_bytes().as_ptr(),
                        scoped.document().source_bytes()[start + 16..].as_ptr()
                    );
                    assert_eq!(
                        t.noncanonical_warning().unwrap().span(),
                        Span::new(start + 16, 2, source.len()).unwrap()
                    );
                    if ordinal == 1 {
                        first_pointer = Some(t.raw_bytes().as_ptr())
                    } else {
                        assert_ne!(first_pointer.unwrap(), t.raw_bytes().as_ptr());
                    }
                }
                3..=5 => assert!(matches!(
                    item.local_read(),
                    Some(Ok(Local::Exact(DecimalLocalRead::Invalid(_))))
                )),
                6 => assert!(matches!(
                    item.local_read(),
                    Some(Ok(Local::Exact(DecimalLocalRead::Unavailable(_))))
                )),
                _ => assert!(item.local_read().is_none()),
            }
            start += pieces[ordinal].len();
        }
        assert_eq!(summary.items().unwrap().count(), 14);
        assert_eq!(budget.charged(), before);
        assert_eq!(inventory.managed_bytes(), bytes);
        assert_eq!(inventory.entries().as_ptr(), pointer);
        assert_eq!(scoped.document().source_bytes(), source);
    });
}
/// Interpretations: INT-039, INT-041, INT-042, INT-055
#[test]
fn independent_category_subsets_and_reverse_orders_keep_presence_and_local_counts_separate() {
    let pieces: &[&[u8]] = &[
        br"D-1\MNF\N-2-3-4:02;",
        br"D-1\MNF\N-2-3-4: 2;",
        br"D-1\MNF\N-2-3-4:9;",
        b"D-1\\MN\xff\\N-2-3-4:v;",
        b"BROKEN;",
        br"R-1\ID:v;",
        b";",
    ];
    for mask in 0..128usize {
        for reverse in [false, true] {
            let order: Vec<usize> = if reverse {
                (0..7).rev().collect()
            } else {
                (0..7).collect()
            };
            let mut source = Vec::new();
            for i in order {
                if mask & (1usize << i) != 0 {
                    source.extend_from_slice(pieces[i]);
                }
            }
            fixture(&source, |scoped, binding, budget| {
                let inventory = scoped
                    .admit_counter_operand_candidates(binding, budget)
                    .unwrap();
                let summary = inventory
                    .diagnostic_summary(DecimalRange::new(1, 8).unwrap())
                    .unwrap();
                let c = summary.counts();
                let bit = |i: usize| usize::from((mask & (1usize << i)) != 0usize);
                let exact = bit(0) + bit(1) + bit(2);
                assert_eq!(
                    (
                        c.accepted_values(),
                        c.unavailable_values(),
                        c.invalid_values()
                    ),
                    (bit(0), bit(1), bit(2))
                );
                assert_eq!(
                    (
                        c.exact_matches(),
                        c.compatible_damage(),
                        c.analysis_required(),
                        c.excluded_regions(),
                        c.layout_regions()
                    ),
                    (exact, bit(3), bit(4), bit(5), bit(6))
                );
                assert_eq!(c.scanned_regions(), mask.count_ones() as usize);
                let expected = if exact > 0 {
                    Status::Present
                } else if bit(3) > 0 {
                    Status::CannotEvaluate
                } else if bit(4) > 0 {
                    Status::AnalysisRequired
                } else {
                    Status::Absent
                };
                assert_eq!(summary.status(), expected);
            });
        }
    }
}
/// Interpretations: INT-035, INT-042
#[test]
fn empty_cut_layout_and_high_bytes_never_create_a_semantic_absence_or_default() {
    for (source, status) in [
        (b"".as_slice(), Status::Absent),
        (b";; \r", Status::Absent),
        (br"R-1\", Status::Absent),
        (b"BROKEN;", Status::AnalysisRequired),
        (b"BROKEN \r;", Status::AnalysisRequired),
        (b"\xff;", Status::AnalysisRequired),
        (br"D-1\MNF\N-2-3-4:2", Status::CannotEvaluate),
        (br"D-1\MNF\N-2-x-4:v;", Status::CannotEvaluate),
        (b"D-1\xffD:v;", Status::AnalysisRequired),
    ] {
        fixture(source, |scoped, binding, budget| {
            let inventory = scoped
                .admit_counter_operand_candidates(binding, budget)
                .unwrap();
            let summary = inventory
                .diagnostic_summary(DecimalRange::new(1, 8).unwrap())
                .unwrap();
            assert_eq!(summary.status(), status);
            assert_eq!(summary.counts().exact_matches(), 0);
            assert_eq!(
                (
                    summary.counts().accepted_values(),
                    summary.counts().unavailable_values(),
                    summary.counts().invalid_values()
                ),
                (0, 0, 0)
            );
            assert!(std::ptr::eq(summary.inventory().scoped_owner(), scoped));
        });
    }
    for byte in (0..=0x20).chain(std::iter::once(0x7f)) {
        fixture(&[byte, b';'], |scoped, binding, budget| {
            let inventory = scoped
                .admit_counter_operand_candidates(binding, budget)
                .unwrap();
            let summary = inventory
                .diagnostic_summary(DecimalRange::new(1, 8).unwrap())
                .unwrap();
            assert_eq!(summary.counts().layout_regions(), 1);
            assert_eq!(summary.status(), Status::Absent);
        });
    }
    for byte in 0x80..=0xff {
        fixture(&[byte, b';'], |scoped, binding, budget| {
            let inventory = scoped
                .admit_counter_operand_candidates(binding, budget)
                .unwrap();
            let summary = inventory
                .diagnostic_summary(DecimalRange::new(1, 8).unwrap())
                .unwrap();
            assert_eq!(summary.counts().layout_regions(), 0);
            assert_eq!(summary.counts().analysis_required(), 1);
            assert_eq!(summary.status(), Status::AnalysisRequired);
        });
    }
}
#[test]
fn summary_keeps_actual_inventory_and_range_including_empty_shared_sentinels() {
    fixture(b"", |scoped, binding, budget| {
        let first = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let second = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        assert_eq!(first.entries().as_ptr(), second.entries().as_ptr());
        let a = first
            .diagnostic_summary(DecimalRange::new(1, 8).unwrap())
            .unwrap();
        let b = second
            .diagnostic_summary(DecimalRange::new(1, 9999).unwrap())
            .unwrap();
        assert!(std::ptr::eq(a.inventory(), &first));
        assert!(std::ptr::eq(b.inventory(), &second));
        assert!(!std::ptr::eq(a.inventory(), b.inventory()));
        assert_eq!((a.range().max(), b.range().max()), (8, 9999));
        assert_eq!(a.items().unwrap().count(), 0);
        assert_eq!(b.items().unwrap().count(), 0);
    });
    fixture(br"D-1\MNF\N-2-3-4:9;", |scoped, binding, budget| {
        let inventory = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let a = inventory
            .diagnostic_summary(DecimalRange::new(1, 8).unwrap())
            .unwrap();
        // API-only alternate range: mechanically accepted does not review this rule.
        let b = inventory
            .diagnostic_summary(DecimalRange::new(1, 9999).unwrap())
            .unwrap();
        assert_eq!(
            (a.counts().invalid_values(), a.counts().accepted_values()),
            (1, 0)
        );
        assert_eq!(
            (b.counts().invalid_values(), b.counts().accepted_values()),
            (0, 1)
        );
        assert_eq!((a.range().max(), b.range().max()), (8, 9999));
        assert!(std::ptr::eq(a.inventory(), b.inventory()));
        assert_eq!(b.items().unwrap().next().unwrap().range().max(), 9999);
    });
}
#[test]
fn observations_and_summary_debug_stay_bounded_and_replayable_over_large_opaque_values() {
    fixture(br"R-1\ID:v;", |scoped, binding, budget| {
        let inventory = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let summary = inventory
            .diagnostic_summary(DecimalRange::new(1, 8).unwrap())
            .unwrap();
        assert_eq!(
            format!("{summary:?}"),
            "CounterOperandDiagnosticSummary { range: DecimalRange { min: 1, max: 8 }, counts: CounterOperandDiagnosticCounts { scanned: 1, exact: 0, compatible: 0, analysis: 0, excluded: 1, layout: 0, accepted: 0, unavailable: 0, invalid: 0 }, .. }"
        );
        let item = summary.items().unwrap().next().unwrap();
        assert_eq!(
            format!("{item:?}"),
            "CounterOperandObservation { physical_ordinal: 0, range: DecimalRange { min: 1, max: 8 }, presence: Ok(ExcludedFamily(ExcludedGroup)), local: None, .. }"
        );
    });

    let mut source = br"D-1\MNF\N-2-3-4:".to_vec();
    source.extend(std::iter::repeat_n(0xff, 1024 * 1024));
    source.push(b';');
    fixture(&source, |scoped, binding, budget| {
        let inventory = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let charge = budget.charged();
        let bytes = inventory.managed_bytes();
        let range = DecimalRange::new(1, 8).unwrap();
        let summary = inventory.diagnostic_summary(range).unwrap();
        assert_eq!(
            (
                summary.counts().exact_matches(),
                summary.counts().invalid_values()
            ),
            (1, 1)
        );
        assert_eq!(summary.status(), Status::Present);
        let mut a = fused(summary.items().unwrap());
        let mut b = fused(inventory.diagnostic_observations(range).unwrap());
        let item = a.next().unwrap();
        assert!(
            matches!(item.local_read(),Some(Ok(Local::Exact(DecimalLocalRead::Invalid(DecimalLocalInvalid::Syntax(e)))))if e.reason(K::HighByte).unwrap().span()==Span::new(16,1,source.len()).unwrap())
        );
        assert_eq!(b.next().unwrap().physical_ordinal(), 0);
        assert!(a.next().is_none());
        assert!(a.next().is_none());
        assert!(b.next().is_none());
        assert!(format!("{summary:?}").len() < 768);
        assert!(format!("{summary:#?}").len() < 1536);
        assert!(format!("{item:?}").len() < 1024);
        assert!(format!("{item:#?}").len() < 2048);
        assert_eq!(budget.charged(), charge);
        assert_eq!(inventory.managed_bytes(), bytes);
        assert_eq!(scoped.document().source_bytes(), source);
    });
}
