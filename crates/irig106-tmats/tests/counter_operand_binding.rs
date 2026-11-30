//! #210 metadata-only contract; MNF: 106-24R1 Table 9-7 p.9-117.
//! G\106 and R-x\TK1-n shapes: Table 9-2 p.9-10 / 9-4 p.9-48.
//! Synthetic arity/literal stress cases below are API oracles, not legal TMATS claims.
use irig106_tmats::{
    AsciiIndexPosition as P, AsciiNameShape, CounterOperandBinding as Binding,
    CounterOperandBindingError as E, Group, NamePartPattern, NamePattern, TmatsDocument,
};
fn index(part: usize, index: usize) -> P {
    P::PartIndex { part, index }
}
fn mnf_parts() -> [NamePartPattern<'static>; 2] {
    [
        NamePartPattern::new(b"MNF", 0).unwrap(),
        NamePartPattern::new(b"N", 3).unwrap(),
    ]
}
fn mnf<'a>(p: &'a [NamePartPattern<'a>]) -> NamePattern<'a> {
    NamePattern::new(Group::D, true, p).unwrap()
}
const MAP: [(P, usize); 4] = [
    (P::Occurrence, 0),
    (P::PartIndex { part: 1, index: 0 }, 1),
    (P::PartIndex { part: 1, index: 1 }, 2),
    (P::PartIndex { part: 1, index: 2 }, 3),
];

#[test]
fn explicit_mnf_mapping_retains_original_pattern_slice_and_order_without_inference() {
    let parts = mnf_parts();
    let pattern = mnf(&parts);
    let mapping = [MAP[3], MAP[0], MAP[1], MAP[2]];
    let binding = Binding::new(pattern, 4, &mapping).unwrap();
    assert_eq!(binding.logical_parent_arity(), 4);
    assert!(std::ptr::eq(binding.mappings(), &mapping[..]));
    assert_eq!(binding.mappings(), mapping);
    assert_eq!(binding.pattern().group(), Group::D);
    // Existing shape API observes retained metadata, not a new source-selection path.
    for (raw, expected) in [
        (
            b"D-1\\MNF\\N-2-3-4:2;".as_slice(),
            AsciiNameShape::ExactShape,
        ),
        (b"D-1\\MML\\N-2-3:2;", AsciiNameShape::LiteralMismatch),
    ] {
        let d = TmatsDocument::copy_source(raw).unwrap();
        assert_eq!(
            d.raw_items()
                .next()
                .unwrap()
                .probe_ascii_name_shape(&binding.pattern())
                .unwrap()
                .shape(),
            expected
        );
    }
    assert_eq!(mapping, [MAP[3], MAP[0], MAP[1], MAP[2]]);
}

#[test]
fn every_mapping_checks_declared_position_then_logical_query_bound() {
    let parts = mnf_parts();
    let pattern = mnf(&parts);
    for row in 0..4 {
        for position in [
            index(0, 0),
            index(1, 3),
            index(2, 0),
            index(usize::MAX, 0),
            index(1, usize::MAX),
        ] {
            let mut mapping = MAP;
            mapping[row] = (position, usize::MAX);
            assert_eq!(
                Binding::new(pattern, 4, &mapping).unwrap_err(),
                E::UndeclaredPosition {
                    mapping: row,
                    position
                }
            );
        }
        for query_index in [4, usize::MAX] {
            let mut mapping = MAP;
            mapping[row].1 = query_index;
            assert_eq!(
                Binding::new(pattern, 4, &mapping).unwrap_err(),
                E::QueryIndexOutOfBounds {
                    mapping: row,
                    query_index,
                    logical_parent_arity: 4
                }
            );
        }
        for query_index in 0..4 {
            let mut mapping = MAP;
            mapping[row].1 = query_index;
            assert!(Binding::new(pattern, 4, &mapping).is_ok());
        }
    }
    let zero = [NamePartPattern::new(b"106", 0).unwrap()];
    let pattern = NamePattern::new(Group::G, false, &zero).unwrap();
    assert_eq!(
        Binding::new(pattern, 1, &[(P::Occurrence, 0)]).unwrap_err(),
        E::UndeclaredPosition {
            mapping: 0,
            position: P::Occurrence
        }
    );
}

#[test]
fn basic_pair_errors_precede_duplicate_pairs_then_binding_count() {
    let parts = mnf_parts();
    let pattern = mnf(&parts);
    let duplicate = [
        (P::Occurrence, 0),
        (P::Occurrence, 1),
        (P::Occurrence, 2),
        MAP[1],
    ];
    assert_eq!(
        Binding::new(pattern, 4, &duplicate).unwrap_err(),
        E::DuplicatePosition {
            first: 0,
            second: 1,
            position: P::Occurrence
        }
    );
    let mut late = duplicate;
    late[3] = (index(0, 0), 0);
    assert_eq!(
        Binding::new(pattern, 4, &late).unwrap_err(),
        E::UndeclaredPosition {
            mapping: 3,
            position: index(0, 0)
        }
    );
    let mut early = late;
    early[0].1 = 4;
    assert_eq!(
        Binding::new(pattern, 4, &early).unwrap_err(),
        E::QueryIndexOutOfBounds {
            mapping: 0,
            query_index: 4,
            logical_parent_arity: 4
        }
    );
    // Duplicate refuses before count mismatch, even when both targets share a value.
    assert_eq!(
        Binding::new(pattern, 4, &[(P::Occurrence, 0), (P::Occurrence, 0)]).unwrap_err(),
        E::DuplicatePosition {
            first: 0,
            second: 1,
            position: P::Occurrence
        }
    );
    for len in 0..4 {
        assert_eq!(
            Binding::new(pattern, 4, &MAP[..len]).unwrap_err(),
            E::BindingCountMismatch {
                expected: 4,
                supplied: len
            }
        );
    }
}

#[test]
fn repeated_and_unused_query_positions_zero_slots_and_full_width_metadata_are_supported() {
    let parts = mnf_parts();
    let pattern = mnf(&parts);
    let mapping = MAP.map(|(p, _)| (p, 0));
    for arity in [1, 8, usize::MAX] {
        let b = Binding::new(pattern, arity, &mapping).unwrap();
        assert_eq!(b.logical_parent_arity(), arity);
        assert!(std::ptr::eq(b.mappings(), &mapping[..]));
    }
    assert_eq!(
        Binding::new(pattern, 0, &mapping).unwrap_err(),
        E::QueryIndexOutOfBounds {
            mapping: 0,
            query_index: 0,
            logical_parent_arity: 0
        }
    );
    // G\106 is ONLY a zero-slot API shape here, never asserted to be a counter.
    let parts = [NamePartPattern::new(b"106", 0).unwrap()];
    let zero = NamePattern::new(Group::G, false, &parts).unwrap();
    for arity in [0, 4, usize::MAX] {
        let b = Binding::new(zero, arity, &[]).unwrap();
        assert!(b.mappings().is_empty());
        assert_eq!(b.logical_parent_arity(), arity);
    }
    let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
    let wide = [
        (P::Occurrence, usize::MAX - 1),
        (index(0, 0), usize::MAX - 1),
    ];
    assert_eq!(
        Binding::new(pattern, usize::MAX, &wide).unwrap().mappings(),
        wide
    );
    let mut bad = wide;
    bad[1].1 = usize::MAX;
    assert_eq!(
        Binding::new(pattern, usize::MAX, &bad).unwrap_err(),
        E::QueryIndexOutOfBounds {
            mapping: 1,
            query_index: usize::MAX,
            logical_parent_arity: usize::MAX
        }
    );
}

#[test]
fn small_synthetic_shapes_and_all_mnf_permutations_prove_complete_position_coverage() {
    // Arity variations are explicit API-only metadata, not definitions of MNF/N.
    for occurrence in [false, true] {
        for a in 0..=3 {
            for b in 0..=3 {
                let parts = [
                    NamePartPattern::new(b"MNF", a).unwrap(),
                    NamePartPattern::new(b"N", b).unwrap(),
                ];
                let pattern = NamePattern::new(Group::D, occurrence, &parts).unwrap();
                let positions = std::iter::once(P::Occurrence)
                    .take(usize::from(occurrence))
                    .chain((0..a).map(|n| index(0, n)))
                    .chain((0..b).map(|n| index(1, n)))
                    .collect::<Vec<_>>();
                let mapping = positions
                    .iter()
                    .copied()
                    .map(|p| (p, 0))
                    .collect::<Vec<_>>();
                assert!(Binding::new(pattern, 1, &mapping).is_ok());
                for remove in 0..mapping.len() {
                    let short = mapping
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| *i != remove)
                        .map(|(_, v)| *v)
                        .collect::<Vec<_>>();
                    assert_eq!(
                        Binding::new(pattern, 1, &short).unwrap_err(),
                        E::BindingCountMismatch {
                            expected: positions.len(),
                            supplied: short.len()
                        }
                    );
                }
            }
        }
    }
    let parts = mnf_parts();
    let pattern = mnf(&parts);
    let mut seen = 0;
    for (a, &ma) in MAP.iter().enumerate() {
        for (b, &mb) in MAP.iter().enumerate() {
            for (c, &mc) in MAP.iter().enumerate() {
                for (d, &md) in MAP.iter().enumerate() {
                    if [a, b, c, d]
                        .iter()
                        .enumerate()
                        .any(|(i, v)| [a, b, c, d][..i].contains(v))
                    {
                        continue;
                    }
                    let mapping = [ma, mb, mc, md];
                    let binding = Binding::new(pattern, 4, &mapping).unwrap();
                    assert!(std::ptr::eq(binding.mappings(), &mapping[..]));
                    assert_eq!(binding.mappings(), mapping);
                    seen += 1;
                }
            }
        }
    }
    assert_eq!(seen, 24);
}

#[test]
fn metadata_debug_is_exact_and_bounded_even_for_long_literals_and_mappings() {
    let literal = vec![b'N'; 10_000];
    let parts = [NamePartPattern::new(&literal, 512).unwrap()];
    let pattern = NamePattern::new(Group::D, false, &parts).unwrap();
    let mapping = (0..512).map(|i| (index(0, i), 0)).collect::<Vec<_>>();
    let b = Binding::new(pattern, 1, &mapping).unwrap();
    assert_eq!(
        format!("{b:?}"),
        "CounterOperandBinding { group: D, logical_parent_arity: 1, mapping_count: 512, .. }"
    );
    assert!(format!("{b:#?}").len() < 200);
    assert!(std::ptr::eq(b.mappings(), mapping.as_slice()));
    assert_eq!(literal, vec![b'N'; 10_000]);
}
