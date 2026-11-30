//! #200 slice 4a contract: metadata requests, never TMATS validity or activation.
//! WP/WI/MNF: 106-24R1 Table 9-7 p.9-117; CO/CO-n Table 9-11 p.9-166.
use irig106_tmats::{
    AsciiIndexPosition as P, CounterIndexSelection as Selection, CounterPropertySet,
    CounterPropertySetError as E, Group, ManagedBudget, NamePartPattern, NamePattern,
    TmatsDocument,
};
fn part(index: usize) -> P {
    P::PartIndex { part: 0, index }
}
fn selection<'p, 'm>(
    group: Group,
    parts: &'p [NamePartPattern<'p>],
    parents: &'m [P],
) -> Selection<'p, 'm> {
    Selection::new(
        NamePattern::new(group, true, parts).unwrap(),
        parents,
        P::Occurrence,
    )
    .unwrap()
}

#[test]
fn explicit_wp_wi_metadata_borrows_the_original_slice_and_every_role() {
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let properties = [
        Selection::new(
            NamePattern::new(Group::D, true, &wp).unwrap(),
            &parents,
            part(3),
        )
        .unwrap(),
        Selection::new(
            NamePattern::new(Group::D, true, &wi).unwrap(),
            &parents,
            part(3),
        )
        .unwrap(),
    ];
    let mut budget = ManagedBudget::new(7);
    budget.try_add(7).unwrap();
    let descriptor = CounterPropertySet::new(Group::D, 4, &properties).unwrap();
    assert_eq!(descriptor.group(), Group::D);
    assert_eq!(descriptor.parent_arity(), 4);
    assert!(std::ptr::eq(descriptor.properties(), properties.as_slice()));
    for (actual, original) in descriptor.properties().iter().zip(&properties) {
        assert!(std::ptr::eq(actual, original));
        assert!(std::ptr::eq(actual.parent_positions(), parents.as_slice()));
        assert_eq!(actual.governed_position(), part(3));
    }
    assert_eq!(budget.charged(), 7);
    assert_eq!(
        format!("{descriptor:?}"),
        "CounterPropertySet { group: D, parent_arity: 4, property_count: 2, .. }"
    );
    let copied = descriptor;
    let view = copied.properties();
    assert!(std::ptr::eq(view, properties.as_slice()));
}

#[test]
fn empty_and_explicit_parent_arity_are_request_errors_without_source_or_credit() {
    for arity in [0, 1, usize::MAX] {
        assert_eq!(
            CounterPropertySet::new(Group::D, arity, &[]).err(),
            Some(E::EmptyProperties)
        );
    }
    let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
    let no = [];
    let one = [P::Occurrence];
    let two = [part(2), P::Occurrence];
    for parents in [no.as_slice(), one.as_slice(), two.as_slice()] {
        let properties = [selection(Group::D, &parts, parents)];
        for expected in [0, 1, 2, usize::MAX] {
            let result = CounterPropertySet::new(Group::D, expected, &properties);
            if parents.len() == expected {
                assert_eq!(result.unwrap().parent_arity(), expected)
            } else {
                assert_eq!(
                    result.err(),
                    Some(E::PropertyParentArityMismatch {
                        property: 0,
                        expected,
                        supplied: parents.len()
                    })
                );
            }
        }
    }
    // These are local metadata constructors; marker/no-name source is not read.
    let source = b"\xef\xbb\xbfBROKEN;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let budget = ManagedBudget::new(0);
    let properties = [selection(Group::D, &parts, &[])];
    assert_eq!(
        CounterPropertySet::new(Group::D, 1, &properties).err(),
        Some(E::PropertyParentArityMismatch {
            property: 0,
            expected: 1,
            supplied: 0
        })
    );
    assert_eq!(doc.source_bytes(), source);
    assert_eq!(budget.charged(), 0);
}

#[test]
fn explicit_group_is_checked_for_every_group_and_every_property() {
    // Enum mechanics only: this does NOT declare WP vocabulary outside D.
    let groups = [
        Group::G,
        Group::T,
        Group::R,
        Group::M,
        Group::P,
        Group::D,
        Group::B,
        Group::S,
        Group::Q,
        Group::C,
        Group::H,
        Group::V,
        Group::X,
    ];
    let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
    for expected in groups {
        for actual in groups {
            let properties = [selection(actual, &parts, &[])];
            let result = CounterPropertySet::new(expected, 0, &properties);
            if expected == actual {
                assert_eq!(result.unwrap().group(), expected)
            } else {
                assert_eq!(
                    result.err(),
                    Some(E::PropertyGroupMismatch {
                        property: 0,
                        expected,
                        actual
                    })
                );
            }
        }
    }
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let tk = [NamePartPattern::new(b"TK1", 1).unwrap()]; // 106-24R1 Table 9-4 p.9-48.
    let properties = [
        selection(Group::D, &parts, &[]),
        selection(Group::D, &wi, &[]),
        selection(Group::R, &tk, &[]),
    ];
    assert_eq!(
        CounterPropertySet::new(Group::D, 0, &properties).err(),
        Some(E::PropertyGroupMismatch {
            property: 2,
            expected: Group::D,
            actual: Group::R
        })
    );
}

#[test]
fn all_basic_checks_precede_overlap_and_follow_per_property_group_then_arity_order() {
    let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
    let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
    let one = [P::Occurrence];
    let a = selection(Group::D, &wp, &[]);
    let properties = [a, a, selection(Group::D, &wi, &one)];
    assert_eq!(
        CounterPropertySet::new(Group::D, 0, &properties).err(),
        Some(E::PropertyParentArityMismatch {
            property: 2,
            expected: 0,
            supplied: 1
        })
    );
    let properties = [a, a, selection(Group::R, &wi, &one)]; // API-only wrong-group request.
    assert_eq!(
        CounterPropertySet::new(Group::D, 0, &properties).err(),
        Some(E::PropertyGroupMismatch {
            property: 2,
            expected: Group::D,
            actual: Group::R
        })
    );
    let properties = [
        selection(Group::D, &wp, &one),
        selection(Group::R, &wi, &[]),
    ];
    assert_eq!(
        CounterPropertySet::new(Group::D, 0, &properties).err(),
        Some(E::PropertyParentArityMismatch {
            property: 0,
            expected: 0,
            supplied: 1
        })
    );
    let properties = [selection(Group::R, &wp, &one)];
    assert_eq!(
        CounterPropertySet::new(Group::D, 0, &properties).err(),
        Some(E::PropertyGroupMismatch {
            property: 0,
            expected: Group::D,
            actual: Group::R
        })
    );
}

#[test]
fn separate_buffers_case_arity_occurrence_and_role_changes_never_distinguish_families() {
    let upper = b"WP".to_vec();
    let lower = b"wp".to_vec();
    let a = [NamePartPattern::new(&upper, 4).unwrap()];
    let b = [NamePartPattern::new(&lower, 5).unwrap()];
    assert_ne!(upper.as_ptr(), lower.as_ptr());
    let first = selection(Group::D, &a, &[]);
    let changed =
        Selection::new(NamePattern::new(Group::D, false, &b).unwrap(), &[], part(4)).unwrap();
    for properties in [[first, changed], [changed, first], [first, first]] {
        assert_eq!(
            CounterPropertySet::new(Group::D, 0, &properties).err(),
            Some(E::FamilyOverlap {
                first: 0,
                second: 1
            })
        );
    }
    let parents_a = [P::Occurrence];
    let parents_b = [part(0)];
    let properties = [
        Selection::new(
            NamePattern::new(Group::D, true, &a).unwrap(),
            &parents_a,
            part(3),
        )
        .unwrap(),
        selection(Group::D, &b, &parents_b),
    ];
    assert_eq!(
        CounterPropertySet::new(Group::D, 1, &properties).err(),
        Some(E::FamilyOverlap {
            first: 0,
            second: 1
        })
    );
    // Real CO and CO-n shapes are separate attributes, but unsupported in one set.
    let co = [NamePartPattern::new(b"CO", 0).unwrap()];
    let con = [NamePartPattern::new(b"CO", 1).unwrap()];
    let properties = [
        selection(Group::C, &co, &[]),
        selection(Group::C, &con, &[]),
    ];
    assert_eq!(
        CounterPropertySet::new(Group::C, 0, &properties).err(),
        Some(E::FamilyOverlap {
            first: 0,
            second: 1
        })
    );
    assert_eq!(upper, b"WP");
    assert_eq!(lower, b"wp");
}

#[test]
fn independent_family_classes_pin_whole_ordered_parts_and_pair_error_ordinals() {
    // API-only path vectors, NOT additional reviewed D attributes. Class IDs are
    // independently assigned from whole literal sequences, not production code.
    let a = [NamePartPattern::new(b"WP", 4).unwrap()];
    let b = [NamePartPattern::new(b"wp", 5).unwrap()];
    let c = [NamePartPattern::new(b"WI", 4).unwrap()];
    let d = [
        NamePartPattern::new(b"WP", 0).unwrap(),
        NamePartPattern::new(b"N", 1).unwrap(),
    ];
    let e = [
        NamePartPattern::new(b"wp", 2).unwrap(),
        NamePartPattern::new(b"n", 3).unwrap(),
    ];
    let f = [
        NamePartPattern::new(b"W", 1).unwrap(),
        NamePartPattern::new(b"P", 1).unwrap(),
    ];
    let g = [
        NamePartPattern::new(b"N", 1).unwrap(),
        NamePartPattern::new(b"WP", 0).unwrap(),
    ];
    let h = [
        NamePartPattern::new(b"WP", 0).unwrap(),
        NamePartPattern::new(b"MN", 1).unwrap(),
    ];
    let paths = [
        a.as_slice(),
        b.as_slice(),
        c.as_slice(),
        d.as_slice(),
        e.as_slice(),
        f.as_slice(),
        g.as_slice(),
        h.as_slice(),
    ];
    let classes = [0, 0, 1, 2, 2, 3, 4, 5];
    for (i, &left) in paths.iter().enumerate() {
        for (j, &right) in paths.iter().enumerate() {
            let properties = [
                selection(Group::D, left, &[]),
                selection(Group::D, right, &[]),
            ];
            let result = CounterPropertySet::new(Group::D, 0, &properties);
            if classes[i] == classes[j] {
                assert_eq!(
                    result.err(),
                    Some(E::FamilyOverlap {
                        first: 0,
                        second: 1
                    }),
                    "pair {i}/{j}"
                );
            } else {
                assert_eq!(result.unwrap().properties().len(), 2, "pair {i}/{j}");
            }
        }
    }
    let wp = selection(Group::D, &a, &[]);
    let wi = selection(Group::D, &c, &[]);
    let wn = selection(Group::D, &d, &[]);
    let wn_alias = selection(Group::D, &e, &[]);
    let properties = [wp, wi, wi, wp];
    assert_eq!(
        CounterPropertySet::new(Group::D, 0, &properties).err(),
        Some(E::FamilyOverlap {
            first: 0,
            second: 3
        })
    );
    let properties = [wp, wi, wn, wn_alias];
    assert_eq!(
        CounterPropertySet::new(Group::D, 0, &properties).err(),
        Some(E::FamilyOverlap {
            first: 2,
            second: 3
        })
    );
}

#[test]
fn literal_digits_and_prefixes_are_not_indices_or_partial_matches() {
    // TK1 comes from Table 9-4 p.9-48; TK01/TK10 are API-only comparator vectors.
    let a = [NamePartPattern::new(b"TK1", 1).unwrap()];
    let b = [NamePartPattern::new(b"TK01", 1).unwrap()];
    let c = [NamePartPattern::new(b"TK10", 1).unwrap()];
    let lower = [NamePartPattern::new(b"tK1", 1).unwrap()];
    for right in [b.as_slice(), c.as_slice()] {
        let properties = [
            selection(Group::R, &a, &[]),
            selection(Group::R, right, &[]),
        ];
        assert_eq!(
            CounterPropertySet::new(Group::R, 0, &properties)
                .unwrap()
                .properties()
                .len(),
            2
        );
        let reversed = [properties[1], properties[0]];
        assert_eq!(
            CounterPropertySet::new(Group::R, 0, &reversed)
                .unwrap()
                .properties()
                .len(),
            2
        );
    }
    let properties = [
        selection(Group::R, &lower, &[]),
        selection(Group::R, &a, &[]),
    ];
    assert_eq!(
        CounterPropertySet::new(Group::R, 0, &properties).err(),
        Some(E::FamilyOverlap {
            first: 0,
            second: 1
        })
    );
}

#[test]
fn hostile_numeric_arities_large_literals_and_original_role_slices_stay_borrowed() {
    let mut literal_a = vec![b'A'; 1024 * 1024];
    let mut literal_b = literal_a.clone();
    *literal_b.last_mut().unwrap() = b'B';
    let a = [NamePartPattern::new(&literal_a, usize::MAX).unwrap()];
    let b = [NamePartPattern::new(&literal_b, 0).unwrap()];
    let parents_a = [P::Occurrence, P::Occurrence];
    let parents_b = [P::Occurrence, P::Occurrence];
    let properties = [
        selection(Group::D, &a, &parents_a),
        selection(Group::D, &b, &parents_b),
    ];
    let descriptor = CounterPropertySet::new(Group::D, 2, &properties).unwrap();
    assert!(std::ptr::eq(descriptor.properties(), properties.as_slice()));
    assert!(std::ptr::eq(
        descriptor.properties()[0].parent_positions(),
        parents_a.as_slice()
    ));
    assert_eq!(
        descriptor.properties()[0].parent_positions(),
        [P::Occurrence, P::Occurrence]
    );
    assert_eq!(
        format!("{descriptor:?}"),
        "CounterPropertySet { group: D, parent_arity: 2, property_count: 2, .. }"
    );
    assert!(format!("{descriptor:#?}").len() < 200);
    let same_family = [
        selection(Group::D, &a, &[]),
        Selection::new(
            NamePattern::new(Group::D, true, &a).unwrap(),
            &[],
            part(usize::MAX - 1),
        )
        .unwrap(),
    ];
    assert_eq!(
        CounterPropertySet::new(Group::D, 0, &same_family).err(),
        Some(E::FamilyOverlap {
            first: 0,
            second: 1
        })
    );
    // These Vecs are caller metadata; descriptor holds no owner/copy of literals.
    assert_eq!(literal_a[0], b'A');
    assert_eq!(literal_b.last(), Some(&b'B'));
    literal_a.clear(); // descriptor's last use ended; no hidden retention remains.
    assert!(literal_a.is_empty());
}

#[test]
fn three_same_family_properties_report_the_earliest_second_ordinal() {
    // #201 F10: reverse inner pair order must not change (0,1) to (0,2).
    let a = [NamePartPattern::new(b"WP", 4).unwrap()];
    let b = [NamePartPattern::new(b"wp", 4).unwrap()];
    let c = [NamePartPattern::new(b"Wp", 4).unwrap()];
    let properties = [
        selection(Group::D, &a, &[]),
        selection(Group::D, &b, &[]),
        selection(Group::D, &c, &[]),
    ];
    assert_eq!(
        CounterPropertySet::new(Group::D, 0, &properties).err(),
        Some(E::FamilyOverlap {
            first: 0,
            second: 1
        })
    );
}
