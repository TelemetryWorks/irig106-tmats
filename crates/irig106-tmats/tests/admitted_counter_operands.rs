//! #210 stage 3. MNF/WP: 106-24R1 Table 9-7 p.9-117; source/name evidence only.
use irig106_tmats::{
    AdmissionPhase, AdmittedCounterOperandCandidates as Retained, AdmittedScopedCounterUnion,
    AsciiIndexPosition as P, AsciiNameShape as Shape, CounterIndexSelection,
    CounterOperandAdmissionError as E, CounterOperandBinding as Binding, CounterOperandCandidate,
    CounterOperandNameRead as Read, CounterOperandNameRelation as Relation,
    CounterOperandSourceError, CounterPropertySet, Group, IndexToken, ManagedBudget,
    NamePartPattern, NamePattern, Span, TmatsDocument,
};
use std::mem::size_of;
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
    let qdocs = [b"1".as_slice(), b"1", b"1", b"2"]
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
/// Interpretations: INT-035, INT-038, INT-039, INT-040
#[test]
fn all_physical_candidates_retain_duplicates_original_scope_binding_and_raw_evidence() {
    let pieces: &[&[u8]] = &[
        b";",
        br"D-1\MNF\N-1-1-2:02;",
        br"D-1\MNF\N-1-1-2:02;",
        b"d-01\\mnf\\n-1-1-02:\xff;",
        br"D-1\MNF\N-1-x-2:;",
        br"D-2\MNF\N-1-x-2:v;",
        br"D-1\MNF\N-1-1:v;",
        b"D-1\\MN\xff\\N-1-1-2:v;",
        b"BROKEN;",
        br"D-1\WP-1-1-1-2:D-1\MNF\N-1-1-2:v;",
        br"D-1\MNF\N-1-1-2:2",
    ];
    let source = pieces.concat();
    fixture(&source, |scoped, binding, budget| {
        let before = budget.charged();
        let scoped_bytes = scoped.managed_bytes();
        let retained = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        assert!(std::ptr::eq(retained.scoped_owner(), scoped));
        assert!(std::ptr::eq(
            retained.binding().mappings(),
            binding.mappings()
        ));
        let expected = size_of::<Retained<'_, '_, '_, '_>>()
            + retained.entry_capacity() * size_of::<CounterOperandCandidate<'_, '_, '_, '_>>();
        assert_eq!(retained.managed_bytes(), Some(expected));
        assert_eq!(budget.charged(), before + expected);
        assert_eq!(retained.entries().len(), pieces.len());
        let mut start = 0;
        for (ordinal, entry) in retained.entries().iter().enumerate() {
            assert_eq!(entry.physical_ordinal(), ordinal);
            assert!(std::ptr::eq(
                entry.physical_item(),
                &scoped.union().physical_items()[ordinal]
            ));
            assert!(std::ptr::eq(entry.document(), scoped.document()));
            assert!(std::ptr::eq(
                entry.requested_parents(),
                scoped.requested_parents()
            ));
            assert!(std::ptr::eq(entry.binding().mappings(), binding.mappings()));
            let raw = entry.physical_item().raw_item();
            assert_eq!(raw.raw_bytes(), pieces[ordinal]);
            assert_eq!(
                raw.region().raw_span(),
                Span::new(start, pieces[ordinal].len(), source.len()).unwrap()
            );
            assert_eq!(
                raw.raw_bytes().as_ptr(),
                scoped.document().source_bytes()[start..].as_ptr()
            );
            match entry.read().unwrap() {
                Read::Aligned(e) => match ordinal {
                    1..=3 => assert_eq!(e.relation(), Relation::Exact),
                    4 => assert_eq!(e.relation(), Relation::UnresolvedIndices),
                    5 => assert_eq!(
                        e.relation(),
                        Relation::Contradictory {
                            mapping: 1,
                            position: P::Occurrence,
                            span: Span::new(start + 2, 1, source.len()).unwrap()
                        }
                    ),
                    _ => panic!("fabricated exact shape"),
                },
                Read::Unaligned(p) => match ordinal {
                    0 | 8 | 10 => assert_eq!(p.shape(), Shape::NoFramedName),
                    6 => assert_eq!(p.shape(), Shape::WrongShape),
                    7 => assert!(matches!(p.shape(), Shape::NeedsDamageAnalysis { .. })),
                    9 => assert_eq!(p.shape(), Shape::LiteralMismatch),
                    _ => panic!("lost aligned evidence"),
                },
            }
            start += pieces[ordinal].len();
        }
        assert_ne!(
            retained.entries()[1]
                .physical_item()
                .raw_item()
                .raw_bytes()
                .as_ptr(),
            retained.entries()[2]
                .physical_item()
                .raw_item()
                .raw_bytes()
                .as_ptr()
        );
        let charge = budget.charged();
        assert_eq!(scoped.managed_bytes(), scoped_bytes);
        for _ in 0..2 {
            assert_eq!(
                retained
                    .entries()
                    .iter()
                    .filter(|e| matches!(e.read(), Ok(Read::Aligned(_))))
                    .count(),
                5
            );
        }
        assert_eq!(budget.charged(), charge);
        assert_eq!(scoped.document().source_bytes(), source);
    });
}
#[test]
fn empty_retention_keeps_actual_owner_binding_and_charges_its_inline_header() {
    fixture(b"", |scoped, binding, budget| {
        let before = budget.charged();
        let owner = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        assert!(owner.entries().is_empty());
        assert_eq!(owner.entry_capacity(), 0);
        assert!(std::ptr::eq(owner.scoped_owner(), scoped));
        assert!(std::ptr::eq(owner.binding().mappings(), binding.mappings()));
        assert_eq!(
            owner.managed_bytes(),
            Some(size_of::<Retained<'_, '_, '_, '_>>())
        );
        assert_eq!(budget.charged(), before + owner.managed_bytes().unwrap());
    });
}
#[test]
fn query_request_errors_precede_even_empty_or_no_name_credit_checks() {
    for source in [b"".as_slice(), b";;", b"BROKEN;", br"D-1\MNF\N"] {
        fixture(source, |scoped, binding, budget| {
            let charge = budget.charged();
            budget.try_set_limit(charge).unwrap();
            let bad = Binding::new(binding.pattern(), 5, binding.mappings()).unwrap();
            assert!(matches!(
                scoped.admit_counter_operand_candidates(bad, budget),
                Err(E::Request(CounterOperandSourceError::ParentArityMismatch {
                    expected: 5,
                    supplied: 4
                }))
            ));
            assert_eq!(budget.charged(), charge);
        });
    }
}
#[test]
fn refusal_preserves_prior_inventory_then_explicit_release_allows_retry_and_drop_does_not_refund() {
    fixture(
        br"D-1\MNF\N-1-1-2:;D-1\MNF\N-1-1-2:;",
        |scoped, binding, budget| {
            let before = budget.charged();
            let first = scoped
                .admit_counter_operand_candidates(binding, budget)
                .unwrap();
            let bytes = first.managed_bytes().unwrap();
            let pointer = first.entries().as_ptr();
            let charged = budget.charged();
            budget.try_set_limit(charged).unwrap();
            assert!(
                matches!(scoped.admit_counter_operand_candidates(binding,budget),Err(E::BudgetExhausted{phase:AdmissionPhase::Preflight,charged:c,..})if c==charged)
            );
            assert_eq!(first.entries().as_ptr(), pointer);
            assert_eq!(first.entries().len(), 2);
            assert_eq!(budget.charged(), charged);
            drop(first);
            assert_eq!(budget.charged(), charged);
            budget.try_release(bytes).unwrap();
            assert_eq!(budget.charged(), before);
            let retry = scoped
                .admit_counter_operand_candidates(binding, budget)
                .unwrap();
            assert_eq!(budget.charged(), before + retry.managed_bytes().unwrap());
            assert_eq!(retry.entries().len(), 2);
            assert!(std::ptr::eq(retry.scoped_owner(), scoped));
        },
    );
}
#[test]
fn retained_debug_is_exact_and_bounded_over_a_large_opaque_value() {
    let mut source = br"D-1\MNF\N-1-1-2:".to_vec();
    source.extend(std::iter::repeat_n(0xff, 1024 * 1024));
    source.push(b';');
    fixture(&source, |scoped, binding, budget| {
        let owner = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let charge = budget.charged();
        assert_eq!(
            format!("{owner:?}"),
            "AdmittedCounterOperandCandidates { entry_count: 1, .. }"
        );
        assert!(format!("{owner:#?}").len() < 128);
        assert_eq!(budget.charged(), charge);
        assert_eq!(
            owner.entries()[0]
                .physical_item()
                .raw_item()
                .raw_value()
                .unwrap()
                .len(),
            1024 * 1024
        );
    });
}
