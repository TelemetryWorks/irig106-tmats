//! #210 stage 4. MNF/MML/WP: 106-24R1 Table 9-7 p.9-117; local reads only.
use irig106_tmats::{
    AdmittedScopedCounterUnion, AsciiIndexPosition as P, CounterIndexSelection,
    CounterOperandBinding as Binding, CounterOperandLocalRead as Local, CounterPropertySet,
    DecimalLocalInvalid as Invalid, DecimalLocalRead as Read, DecimalNoTokenReasonKind as K,
    DecimalRange, DecimalRangeVerdict as Verdict, DecimalRepresentation, Group, ManagedBudget,
    NamePartPattern, NamePattern, Span, TmatsDocument,
};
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
/// Interpretations: INT-038, INT-039, INT-041, INT-055
#[test]
fn every_exact_repeat_reads_its_own_raw_value_and_keeps_warnings_and_all_failures() {
    let values: &[&[u8]] = &[
        b"02",
        b"02",
        b"9",
        b"00",
        b"",
        b" 2",
        b" \t2",
        b"1\r\n2",
        b" \xff2",
        b"+2",
        b"00000000000",
        b"014",
        b"8",
    ];
    let mut source = Vec::new();
    let mut starts = Vec::new();
    for value in values {
        source.extend_from_slice(br"D-1\MNF\N-1-1-2:");
        starts.push(source.len());
        source.extend_from_slice(value);
        source.push(b';');
    }
    fixture(&source, |scoped, binding, budget| {
        let retained = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let charged = budget.charged();
        let inventory = retained.managed_bytes();
        let capacity = retained.entry_capacity();
        assert_eq!(retained.entries().len(), values.len());
        for (i, candidate) in retained.entries().iter().enumerate() {
            let span = Span::new(starts[i], values[i].len(), source.len()).unwrap();
            assert_eq!(candidate.physical_ordinal(), i);
            let Local::Exact(read) = candidate
                .read_decimal_local(DecimalRange::new(1, 8).unwrap())
                .unwrap()
            else {
                panic!("lost exact occurrence {i}")
            };
            match read {
                Read::Accepted(token) => {
                    assert!(matches!(i, 0 | 1 | 12));
                    assert_eq!(token.raw_span(), span);
                    assert_eq!(token.raw_bytes(), values[i]);
                    assert_eq!(
                        token.raw_bytes().as_ptr(),
                        scoped.document().source_bytes()[starts[i]..].as_ptr()
                    );
                    assert_eq!(
                        token.representation(),
                        DecimalRepresentation::DecimalInteger
                    );
                    assert_eq!(token.canonical_digits(), if i == 12 { b"8" } else { b"2" });
                    if i < 2 {
                        assert_eq!(token.noncanonical_warning().unwrap().span(), span);
                    } else {
                        assert!(token.noncanonical_warning().is_none());
                    }
                }
                Read::Invalid(Invalid::Range {
                    token,
                    range,
                    verdict,
                }) => {
                    assert!(matches!(i, 2 | 3 | 11));
                    assert_eq!((range.min(), range.max()), (1, 8));
                    assert_eq!(
                        verdict,
                        if i == 3 {
                            Verdict::Below
                        } else {
                            Verdict::Above
                        }
                    );
                    assert_eq!(token.raw_span(), span);
                    assert_eq!(token.raw_bytes(), values[i]);
                    assert_eq!(
                        token.raw_bytes().as_ptr(),
                        scoped.document().source_bytes()[starts[i]..].as_ptr()
                    );
                    assert_eq!(
                        token.representation(),
                        DecimalRepresentation::DecimalInteger
                    );
                    if matches!(i, 3 | 11) {
                        assert_eq!(token.noncanonical_warning().unwrap().span(), span);
                    }
                }
                Read::Unavailable(e) => {
                    assert_eq!(i, 5);
                    assert_eq!(e.raw_span(), span);
                    assert_eq!(
                        e.reason(K::LeadingBlank).unwrap().span(),
                        Span::new(starts[i], 1, source.len()).unwrap()
                    );
                }
                Read::Invalid(Invalid::Syntax(e)) => {
                    assert!(matches!(i, 4 | 6 | 7 | 8 | 9 | 10));
                    assert_eq!(e.raw_span(), span);
                    let (kind, offset, len) = match i {
                        4 => (K::Empty, 0, 0),
                        6 => (K::Control, 1, 1),
                        7 => (K::Control, 1, 1),
                        8 => (K::HighByte, 1, 1),
                        9 => (K::Sign, 0, 1),
                        10 => (K::TooLong, 0, 11),
                        _ => unreachable!(),
                    };
                    assert_eq!(
                        e.reason(kind).unwrap().span(),
                        Span::new(starts[i] + offset, len, source.len()).unwrap()
                    );
                    if matches!(i, 6 | 8) {
                        assert_eq!(
                            e.reason(K::LeadingBlank).unwrap().span(),
                            Span::new(starts[i], 1, source.len()).unwrap()
                        );
                    }
                }
                Read::Invalid(Invalid::Membership { .. }) => {
                    panic!("numeric enum dispatch invented")
                }
            }
        }
        assert_ne!(
            retained.entries()[0]
                .physical_item()
                .raw_item()
                .raw_value()
                .unwrap()
                .as_ptr(),
            retained.entries()[1]
                .physical_item()
                .raw_item()
                .raw_value()
                .unwrap()
                .as_ptr()
        );
        assert_eq!(budget.charged(), charged);
        assert_eq!(retained.managed_bytes(), inventory);
        assert_eq!(retained.entry_capacity(), capacity);
        assert_eq!(scoped.document().source_bytes(), source);
    });
}
/// Interpretations: INT-035, INT-040
#[test]
fn nonexact_names_keep_their_entire_name_evidence_without_value_or_absence_results() {
    let source=b";BROKEN;D-1\\MNF\\N-1-x-2: \t2;D-2\\MNF\\N-1-1-2:2;D-1\\MNF\\N-1-1-1:2;D-1\\MNF\\N-1-1:2;D-1\\MN\xff\\N-1-1-2:2;D-1\\MML\\N-1-1:2;D-1\\MNF\\N-1-1-2:2";
    fixture(source, |scoped, binding, budget| {
        let retained = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let charged = budget.charged();
        assert_eq!(retained.entries().len(), 9);
        for candidate in retained.entries() {
            let name = *candidate.read().unwrap();
            let Local::NotExact(observed) = candidate
                .read_decimal_local(DecimalRange::new(1, 8).unwrap())
                .unwrap()
            else {
                panic!("false exact")
            };
            assert_eq!(observed, name);
        }
        assert_eq!(budget.charged(), charged);
        assert_eq!(scoped.document().source_bytes(), source);
    });
}
/// Interpretations: INT-040, INT-055
#[test]
fn supplied_range_is_applied_per_counter_pattern_without_default_or_ancestor_suppression() {
    fixture(
        br"D-1\MNF\N-1-1-2:9;D-1\MML\N-1-1:0;D-1\MML\N-1-1:9999;",
        |scoped, binding, budget| {
            let charge = budget.charged();
            let mut scan = scoped.counter_operand_candidates(binding).unwrap();
            let mnf = scan.next().unwrap();
            assert!(matches!(
                mnf.read_decimal_local(DecimalRange::new(1, 8).unwrap())
                    .unwrap(),
                Local::Exact(Read::Invalid(Invalid::Range {
                    verdict: Verdict::Above,
                    ..
                }))
            ));
            // API-only alternative rule: supplying another range does not authenticate it.
            assert!(
                matches!(mnf.read_decimal_local(DecimalRange::new(1,9999).unwrap()).unwrap(),Local::Exact(Read::Accepted(t))if t.raw_bytes()==b"9")
            );
            let parts = [
                NamePartPattern::new(b"MML", 0).unwrap(),
                NamePartPattern::new(b"N", 2).unwrap(),
            ];
            let map = [
                (P::Occurrence, 0),
                (P::PartIndex { part: 1, index: 0 }, 1),
                (P::PartIndex { part: 1, index: 1 }, 2),
            ];
            let mml =
                Binding::new(NamePattern::new(Group::D, true, &parts).unwrap(), 4, &map).unwrap();
            let mut scan = scoped.counter_operand_candidates(mml).unwrap();
            scan.next().unwrap();
            assert!(matches!(
                scan.next()
                    .unwrap()
                    .read_decimal_local(DecimalRange::new(1, 9999).unwrap())
                    .unwrap(),
                Local::Exact(Read::Invalid(Invalid::Range {
                    verdict: Verdict::Below,
                    ..
                }))
            ));
            assert!(
                matches!(scan.next().unwrap().read_decimal_local(DecimalRange::new(1,9999).unwrap()).unwrap(),Local::Exact(Read::Accepted(t))if t.raw_bytes()==b"9999")
            );
            assert_eq!(budget.charged(), charge);
        },
    );
}
#[test]
fn raw_token_outlives_temporary_candidate_controls_and_uses_receiving_document_not_foreign_copy() {
    fixture(br"D-1\MNF\N-1-1-2:02;", |scoped, binding, budget| {
        let foreign = TmatsDocument::copy_source(scoped.document().source_bytes()).unwrap();
        let charge = budget.charged();
        let result = {
            let mut scan = scoped.counter_operand_candidates(binding).unwrap();
            let candidate = scan.next().unwrap();
            candidate
                .read_decimal_local(DecimalRange::new(1, 8).unwrap())
                .unwrap()
        };
        let Local::Exact(Read::Accepted(token)) = result else {
            panic!("token lost")
        };
        assert_eq!(token.raw_bytes(), b"02");
        assert_eq!(token.canonical_digits(), b"2");
        assert_eq!(
            token.raw_bytes().as_ptr(),
            scoped.document().source_bytes()[16..].as_ptr()
        );
        assert_ne!(
            token.raw_bytes().as_ptr(),
            foreign.source_bytes()[16..].as_ptr()
        );
        assert_eq!(
            token.noncanonical_warning().unwrap().span(),
            Span::new(16, 2, 19).unwrap()
        );
        assert_eq!(budget.charged(), charge);
    });
}
#[test]
fn large_opaque_value_has_bounded_local_debug_and_no_extra_inventory_or_source_copy() {
    let mut source = br"D-1\MNF\N-1-1-2:".to_vec();
    source.extend(std::iter::repeat_n(0xff, 1024 * 1024));
    source.push(b';');
    fixture(&source, |scoped, binding, budget| {
        let retained = scoped
            .admit_counter_operand_candidates(binding, budget)
            .unwrap();
        let before = budget.charged();
        let inventory = retained.managed_bytes();
        let result = retained.entries()[0]
            .read_decimal_local(DecimalRange::new(1, 8).unwrap())
            .unwrap();
        assert!(
            matches!(&result,Local::Exact(Read::Invalid(Invalid::Syntax(e)))if e.reason(K::HighByte).unwrap().span()==Span::new(16,1,source.len()).unwrap())
        );
        assert!(format!("{result:?}").len() < 512);
        assert!(format!("{result:#?}").len() < 1024);
        assert_eq!(budget.charged(), before);
        assert_eq!(retained.managed_bytes(), inventory);
        assert_eq!(scoped.document().source_bytes(), source);
    });
}
