//! #210 source observations only. MNF/WP/WI: 106-24R1 Table 9-7 p.9-117.
use irig106_tmats::{
    AdmittedScopedCounterUnion, AsciiIndexPosition as P, AsciiIndexRead, AsciiNameShape as Shape,
    CounterIndexSelection as Selection, CounterOperandBinding as Binding,
    CounterOperandCandidate as Candidate, CounterOperandNameEvidence as Evidence,
    CounterOperandNameRead as Read, CounterOperandNameRelation as Relation,
    CounterOperandSourceError as E, CounterPropertySet, Group, IndexToken, ManagedBudget,
    NamePartPattern, NamePattern, Span, TmatsDocument,
};
use std::iter::FusedIterator;
const MAP: [(P, usize); 4] = [
    (P::Occurrence, 0),
    (P::PartIndex { part: 1, index: 0 }, 1),
    (P::PartIndex { part: 1, index: 1 }, 2),
    (P::PartIndex { part: 1, index: 2 }, 3),
];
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
    f: impl FnOnce(&AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>, &ManagedBudget) -> R,
) -> R {
    let mut budget = ManagedBudget::new(32 * 1024 * 1024);
    let doc = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let qdocs = values.map(|b| TmatsDocument::admit_source(b, &mut budget).unwrap());
    let tokens = qdocs.each_ref().map(token);
    let q = tokens.each_ref();
    let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let selections = [Selection::new(
        NamePattern::new(Group::D, true, &parts).unwrap(),
        &parents,
        part(3),
    )
    .unwrap()];
    let set = CounterPropertySet::new(Group::D, 4, &selections).unwrap();
    let owner = doc
        .admit_scoped_counter_union(set, &q, &mut budget)
        .unwrap();
    f(&owner, &budget)
}
fn mnf_parts() -> [NamePartPattern<'static>; 2] {
    [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ]
}
fn binding<'p, 'b>(
    parts: &'p [NamePartPattern<'p>],
    map: &'b [(P, usize)],
    arity: usize,
) -> Binding<'p, 'b> {
    Binding::new(NamePattern::new(Group::D, true, parts).unwrap(), arity, map).unwrap()
}
fn aligned<'a>(c: &'a Candidate<'_, '_, '_, '_>) -> &'a Evidence {
    let Read::Aligned(e) = c.read().unwrap() else {
        panic!("unaligned")
    };
    e
}
fn fused<I: FusedIterator>(i: I) -> I {
    i
}

/// Interpretations: INT-035, INT-038, INT-039, INT-040
#[test]
fn full_physical_scan_keeps_exact_repeats_values_and_every_distinct_unaligned_result() {
    let pieces: &[&[u8]] = &[
        b";",
        b"BROKEN;",
        b"D-1\\MNF\\N-1-1-1:2;",
        b"D-1\\MNF\\N-1-1-1:2;",
        b"G\\106:24;",
        b" d-01\\mNf\\n-01-1-01:\xff;",
        b"D-1\\WP-1-1-1-1:D-1\\MNF\\N-1-1-1:2;",
        b"D-1\\MNF\\N-1-x-1:v;",
        b"D-2\\MNF\\N-1-x-1:v;",
        b"D-1\\MNF\\N-1-1:v;",
        b"D-1\\MN\xff\\N-1-1-1:v;",
        b"D-1\\MNF\\N-1-1-1:2",
    ];
    let source = pieces.concat();
    fixture(&source, [b"1"; 4], |owner, budget| {
        let parts = mnf_parts();
        let map = MAP;
        let b = binding(&parts, &map, 4);
        let charge = budget.charged();
        let bytes = owner.managed_bytes();
        let candidates = fused(owner.counter_operand_candidates(b).unwrap()).collect::<Vec<_>>();
        assert_eq!(candidates.len(), 12);
        let mut offset = 0;
        for (ordinal, c) in candidates.iter().enumerate() {
            assert_eq!(c.physical_ordinal(), ordinal);
            assert!(std::ptr::eq(
                c.physical_item(),
                &owner.union().physical_items()[ordinal]
            ));
            assert!(std::ptr::eq(c.document(), owner.document()));
            assert!(std::ptr::eq(
                c.requested_parents(),
                owner.requested_parents()
            ));
            assert!(std::ptr::eq(c.binding().mappings(), &map[..]));
            assert_eq!(c.physical_item().raw_item().raw_bytes(), pieces[ordinal]);
            assert_eq!(
                c.physical_item().raw_item().region().raw_span(),
                Span::new(offset, pieces[ordinal].len(), source.len()).unwrap()
            );
            assert_eq!(
                c.physical_item().raw_item().raw_bytes().as_ptr(),
                owner.document().source_bytes()[offset..].as_ptr()
            );
            offset += pieces[ordinal].len();
        }
        for ordinal in [0, 1, 11] {
            let Read::Unaligned(p) = candidates[ordinal].read().unwrap() else {
                panic!("fabricated field")
            };
            assert_eq!(p.shape(), Shape::NoFramedName);
            assert!(matches!(
                candidates[ordinal].slots().unwrap(),
                AsciiIndexRead::Unaligned(_)
            ));
        }
        for ordinal in [2, 3, 5] {
            assert_eq!(aligned(&candidates[ordinal]).relation(), Relation::Exact);
            assert_eq!(aligned(&candidates[ordinal]).unreadable_slot_count(), 0);
        }
        assert_ne!(
            candidates[2]
                .physical_item()
                .raw_item()
                .raw_bytes()
                .as_ptr(),
            candidates[3]
                .physical_item()
                .raw_item()
                .raw_bytes()
                .as_ptr()
        );
        assert_eq!(
            candidates[5].physical_item().raw_item().raw_value(),
            Some(b"\xff".as_slice())
        );
        for ordinal in [4, 6] {
            let Read::Unaligned(p) = candidates[ordinal].read().unwrap() else {
                panic!("wrong family")
            };
            assert_eq!(p.shape(), Shape::LiteralMismatch);
        }
        assert_eq!(
            aligned(&candidates[7]).relation(),
            Relation::UnresolvedIndices
        );
        assert_eq!(aligned(&candidates[7]).unreadable_slot_count(), 1);
        let span = Span::new(
            pieces[..8].iter().map(|p| p.len()).sum::<usize>() + 2,
            1,
            source.len(),
        )
        .unwrap();
        assert_eq!(
            aligned(&candidates[8]).relation(),
            Relation::Contradictory {
                mapping: 0,
                position: P::Occurrence,
                span
            }
        );
        assert_eq!(aligned(&candidates[8]).unreadable_slot_count(), 1);
        let Read::Unaligned(p) = candidates[9].read().unwrap() else {
            panic!("wrong slots")
        };
        assert_eq!(p.shape(), Shape::WrongShape);
        let Read::Unaligned(p) = candidates[10].read().unwrap() else {
            panic!("damage erased")
        };
        let high = pieces[..10].iter().map(|p| p.len()).sum::<usize>() + 6;
        assert_eq!(
            p.shape(),
            Shape::NeedsDamageAnalysis {
                first_high_byte: Span::new(high, 1, source.len()).unwrap()
            }
        );
        let mut replay = fused(owner.counter_operand_candidates(b).unwrap());
        for expected in 0..12 {
            assert_eq!(replay.next().unwrap().physical_ordinal(), expected);
        }
        assert!(replay.next().is_none());
        assert!(replay.next().is_none());
        assert_eq!(budget.charged(), charge);
        assert_eq!(owner.managed_bytes(), bytes);
        assert_eq!(owner.document().source_bytes(), source);
    });
}

/// Interpretations: INT-038, INT-040
#[test]
fn unreadable_slots_never_shift_and_first_mapping_contradiction_keeps_all_unknowns() {
    let pieces: &[&[u8]] = &[
        b"D-x\\MNF\\N-2-1-:v;",
        b"D-2\\MNF\\N-x-1-3:v;",
        b"D-1\\MNF\\N-1-x-1:v;",
    ];
    let source = pieces.concat();
    fixture(&source, [b"1"; 4], |owner, _| {
        let parts = mnf_parts();
        let map = [MAP[3], MAP[0], MAP[1], MAP[2]];
        let b = binding(&parts, &map, 4);
        let cs = owner
            .counter_operand_candidates(b)
            .unwrap()
            .collect::<Vec<_>>();
        assert_eq!(
            aligned(&cs[0]).relation(),
            Relation::Contradictory {
                mapping: 2,
                position: P::PartIndex { part: 1, index: 0 },
                span: Span::new(10, 1, source.len()).unwrap()
            }
        );
        assert_eq!(aligned(&cs[0]).unreadable_slot_count(), 2);
        assert_eq!(
            aligned(&cs[1]).relation(),
            Relation::Contradictory {
                mapping: 0,
                position: P::PartIndex { part: 1, index: 2 },
                span: Span::new(pieces[0].len() + 14, 1, source.len()).unwrap()
            }
        );
        assert_eq!(aligned(&cs[1]).unreadable_slot_count(), 1);
        assert_eq!(aligned(&cs[2]).relation(), Relation::UnresolvedIndices);
        let AsciiIndexRead::Aligned(slots) = cs[2].slots().unwrap() else {
            panic!()
        };
        let slots = fused(slots).map(Result::unwrap).collect::<Vec<_>>();
        assert_eq!(
            slots.iter().map(|s| s.raw_bytes()).collect::<Vec<_>>(),
            [b"1".as_slice(), b"1", b"x", b"1"]
        );
        assert!(slots[2].token().is_none());
        assert_eq!(slots[3].position(), P::PartIndex { part: 1, index: 2 });
    });
}

#[test]
fn reordered_pairs_read_declared_query_indices_instead_of_mapping_ordinals() {
    let pieces: &[&[u8]] = &[
        br"D-1\MNF\N-1-1-2:v;",
        br"D-1\MNF\N-1-1-1:v;",
        br"D-2\MNF\N-1-1-2:v;",
    ];
    let source = pieces.concat();
    fixture(&source, [b"1", b"1", b"1", b"2"], |owner, budget| {
        let charge = budget.charged();
        let parts = mnf_parts();
        let map = [MAP[3], MAP[0], MAP[1], MAP[2]];
        let b = binding(&parts, &map, 4);
        let cs = owner
            .counter_operand_candidates(b)
            .unwrap()
            .collect::<Vec<_>>();
        assert_eq!(cs.len(), 3);
        assert_eq!(aligned(&cs[0]).relation(), Relation::Exact);
        assert_eq!(
            aligned(&cs[1]).relation(),
            Relation::Contradictory {
                mapping: 0,
                position: P::PartIndex { part: 1, index: 2 },
                span: Span::new(pieces[0].len() + 14, 1, source.len()).unwrap(),
            }
        );
        assert_eq!(
            aligned(&cs[2]).relation(),
            Relation::Contradictory {
                mapping: 1,
                position: P::Occurrence,
                span: Span::new(pieces[0].len() + pieces[1].len() + 2, 1, source.len()).unwrap(),
            }
        );
        for (ordinal, candidate) in cs.iter().enumerate() {
            assert_eq!(candidate.physical_ordinal(), ordinal);
            assert_eq!(aligned(candidate).unreadable_slot_count(), 0);
            assert!(std::ptr::eq(candidate.binding().mappings(), map.as_slice()));
        }
        assert_eq!(budget.charged(), charge);
        assert_eq!(owner.document().source_bytes(), source);
    });
}

#[test]
fn actual_query_arity_is_guarded_before_empty_layout_or_no_name_success() {
    for raw in [b"".as_slice(), b";;", b"BROKEN;", b"D-1\\MNF\\N-1-1-1:v"] {
        fixture(raw, [b"1"; 4], |owner, budget| {
            let parts = mnf_parts();
            let charge = budget.charged();
            for arity in [3, 5, usize::MAX] {
                let map = MAP.map(|(p, _)| (p, 0));
                let b = binding(&parts, &map, arity);
                assert_eq!(
                    owner.counter_operand_candidates(b).err(),
                    Some(E::ParentArityMismatch {
                        expected: arity,
                        supplied: 4
                    })
                );
            }
            assert_eq!(budget.charged(), charge);
        });
    }
}

/// Interpretations: INT-038
#[test]
fn zero_slots_and_reused_unused_query_positions_are_explicit_not_counter_roles() {
    // G\106 / TK1: API-shape only, Tables 9-2 p.9-10 / 9-4 p.9-48.
    fixture(
        b"G\\106:24;R-01\\TK1-01:;R-1\\TK1-02:;R-1\\TK10-1:;",
        [b"1"; 4],
        |owner, _| {
            let parts = [NamePartPattern::new(b"106", 0).unwrap()];
            let b =
                Binding::new(NamePattern::new(Group::G, false, &parts).unwrap(), 4, &[]).unwrap();
            let cs = owner
                .counter_operand_candidates(b)
                .unwrap()
                .collect::<Vec<_>>();
            assert_eq!(aligned(&cs[0]).relation(), Relation::Exact);
            let AsciiIndexRead::Aligned(mut slots) = cs[0].slots().unwrap() else {
                panic!()
            };
            assert!(slots.next().is_none());
            let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
            let map = [(P::Occurrence, 0), (part(0), 0)];
            let b =
                Binding::new(NamePattern::new(Group::R, true, &parts).unwrap(), 4, &map).unwrap();
            let cs = owner
                .counter_operand_candidates(b)
                .unwrap()
                .collect::<Vec<_>>();
            assert_eq!(aligned(&cs[1]).relation(), Relation::Exact);
            assert!(matches!(
                aligned(&cs[2]).relation(),
                Relation::Contradictory { mapping: 1, .. }
            ));
            let Read::Unaligned(p) = cs[3].read().unwrap() else {
                panic!()
            };
            assert_eq!(p.shape(), Shape::LiteralMismatch);
        },
    );
}

/// Interpretations: INT-038
#[test]
fn canonical_zero_control_and_above_u64_name_indices_are_never_narrowed() {
    let raw =
        b"D-00018446744073709551616\\MNF\\N-00-1-03:v;D-18446744073709551617\\MNF\\N-0-1-3:v;";
    fixture(
        raw,
        [b"18446744073709551616", b"0", b"1", b"3"],
        |owner, _| {
            let parts = mnf_parts();
            let b = binding(&parts, &MAP, 4);
            let cs = owner
                .counter_operand_candidates(b)
                .unwrap()
                .collect::<Vec<_>>();
            assert_eq!(aligned(&cs[0]).relation(), Relation::Exact);
            assert!(matches!(
                aligned(&cs[1]).relation(),
                Relation::Contradictory { mapping: 0, .. }
            ));
            let AsciiIndexRead::Aligned(slots) = cs[0].slots().unwrap() else {
                panic!()
            };
            let s = slots.map(Result::unwrap).collect::<Vec<_>>();
            assert_eq!(s[0].raw_bytes(), b"00018446744073709551616");
            assert!(s[0].token().unwrap().noncanonical_finding().is_some());
        },
    );
    fixture(
        b"D-1\r\n0\\MNF\\N-1-1-1:v;",
        [b"10", b"1", b"1", b"1"],
        |owner, _| {
            let parts = mnf_parts();
            let b = binding(&parts, &MAP, 4);
            assert_eq!(
                aligned(&owner.counter_operand_candidates(b).unwrap().next().unwrap()).relation(),
                Relation::Exact
            );
        },
    );
}

#[test]
fn huge_names_opaque_values_and_debug_never_allocate_captures_or_expand_payload() {
    let huge = vec![b'9'; 10_000];
    let mut raw = b"D-000".to_vec();
    raw.extend_from_slice(&huge);
    raw.extend_from_slice(b"\\MNF\\N-1-1-1:");
    raw.resize(raw.len() + 1024 * 1024, 0xff);
    raw.push(b';');
    fixture(&raw, [&huge, b"1", b"1", b"1"], |owner, budget| {
        let parts = mnf_parts();
        let map = MAP;
        let b = binding(&parts, &map, 4);
        let charge = budget.charged();
        let before = owner.managed_bytes();
        let c = {
            let mut it = owner.counter_operand_candidates(b).unwrap();
            let c = it.next().unwrap();
            assert!(it.next().is_none());
            c
        };
        assert_eq!(aligned(&c).relation(), Relation::Exact);
        assert_eq!(
            format!("{c:?}"),
            format!(
                "CounterOperandCandidate {{ physical_ordinal: 0, raw_span: Span {{ start: 0, len: {} }}, status: \"ok\", .. }}",
                raw.len()
            )
        );
        assert!(format!("{c:#?}").len() < 250);
        assert_eq!(budget.charged(), charge);
        assert_eq!(owner.managed_bytes(), before);
        assert_eq!(
            c.physical_item().raw_item().raw_value().unwrap().len(),
            1024 * 1024
        );
        assert_eq!(c.document().source_bytes(), raw);
        assert!(std::ptr::eq(
            c.requested_parents(),
            owner.requested_parents()
        ));
    });
}
