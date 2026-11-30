//! #194 slice 3b, INT-035–040; WP: 106-24R1 Table 9-7 p.9-117.
use irig106_tmats::{
    AdmissionPhase, AdmittedCounterIdentityIndex, AsciiIndexPosition as P,
    CounterCandidatesAdmissionError as E, CounterIndexCandidate, CounterIndexRead as R,
    CounterIndexSelection as Selection, CounterIndexSelectionError as Request, Group, IndexToken,
    ManagedBudget, NamePartPattern, NamePattern, ProjectionError, Span, TmatsDocument,
};
use std::mem::size_of;
fn part(index: usize) -> P {
    P::PartIndex { part: 0, index }
}
fn token(doc: &TmatsDocument) -> IndexToken<'_> {
    doc.index_token(Span::new(0, doc.source_bytes().len(), doc.source_bytes().len()).unwrap())
        .unwrap()
        .unwrap()
}
fn parts() -> [NamePartPattern<'static>; 1] {
    [NamePartPattern::new(b"WP", 4).unwrap()]
}

#[test]
fn complete_entries_and_canonical_groups_keep_every_source_witness_and_unknown() {
    let pieces: &[&[u8]] = &[
        b";",
        b"D-1\\WP-1-1-1-10:a;",
        b"D-1\\WP-1-1-1-02:b;",
        b"D-1\\WP-1-1-1-02:b;",
        b"D-1\\WP-1-1-1-2:;",
        b"D-1\\WP-1-1-1-0:\xff;",
        b"D-2\\WP-1-1-1-2:other;",
        b"D-1\\WP-1-1-x-2:unknown;",
        b"D-1\\WP-1-1-1-x:unusable;",
        b"D-1\\WP-1-1-1:v;",
        b"D-1\\W\xff-1-1-1-2:damage;",
        b"G\\PN:v;",
        b"BROKEN;",
        b"D-1\\WP-1-1-1-18446744073709551617:huge;",
        b"D-1\\WP-1-1-1-00018446744073709551617:alias;",
        b"D-1\\WP-1-1-1-0\r\n2:controls;",
        b"D-1\\WP-1-1-1-10:a;",
        b"D-1\\WP-1-1-1-2",
    ];
    let raw = pieces.concat();
    let mut budget = ManagedBudget::new(65536);
    let doc = TmatsDocument::admit_source(&raw, &mut budget).unwrap();
    let before = budget.charged();
    let parents = [P::Occurrence, part(0), part(1), part(2)];
    let owner = {
        let parts = parts();
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let selection = Selection::new(pattern, &parents, part(3)).unwrap();
        let query_doc = TmatsDocument::copy_source(b"01").unwrap();
        let query = token(&query_doc);
        doc.admit_counter_identity_index(selection, &[&query; 4], &mut budget)
            .unwrap()
    };
    assert_eq!(owner.entries().len(), 18);
    let mut offset = 0;
    for (ordinal, (&piece, entry)) in pieces.iter().zip(owner.entries()).enumerate() {
        assert_eq!(entry.physical_ordinal(), ordinal);
        assert_eq!(entry.raw_item().raw_bytes(), piece);
        assert_eq!(
            entry.raw_item().region().raw_span(),
            Span::new(offset, piece.len(), raw.len()).unwrap()
        );
        assert_eq!(
            entry.raw_item().raw_bytes().as_ptr(),
            doc.source_bytes()[offset..].as_ptr()
        );
        offset += piece.len();
    }
    let sorted = owner
        .identity_witnesses()
        .map(|w| w.entry().physical_ordinal())
        .collect::<Vec<_>>();
    assert_eq!(sorted, [5, 2, 3, 4, 15, 1, 16, 13, 14]);
    let expected: &[(&[u8], &[usize])] = &[
        (b"0", &[5]),
        (b"2", &[2, 3, 4, 15]),
        (b"10", &[1, 16]),
        (b"18446744073709551617", &[13, 14]),
    ];
    let groups = owner.identity_groups().collect::<Vec<_>>();
    assert_eq!(groups.len(), expected.len());
    for (group, (digits, ordinals)) in groups.iter().zip(expected) {
        assert_eq!(
            group.identity().canonical_digits().collect::<Vec<_>>(),
            *digits
        );
        assert_eq!(
            group
                .witnesses()
                .map(|w| w.entry().physical_ordinal())
                .collect::<Vec<_>>(),
            *ordinals
        );
        for witness in group.witnesses() {
            let entry = &owner.entries()[witness.entry().physical_ordinal()];
            assert!(std::ptr::eq(witness.entry(), entry));
            let R::Aligned(e) = entry.read().unwrap() else {
                panic!("indexed unaligned entry")
            };
            assert!(std::ptr::eq(witness.token(), e.governed().token().unwrap()));
            assert_eq!(
                witness.token().raw_bytes().as_ptr(),
                e.governed().raw_bytes().as_ptr()
            );
        }
    }
    assert_eq!(groups[1].identity().raw_bytes(), b"02");
    assert!(groups[1].identity().noncanonical_finding().is_some());
    assert_eq!(
        owner.entries()[4].raw_item().raw_value(),
        Some(b"".as_slice())
    );
    assert_eq!(
        owner.entries()[5].raw_item().raw_value(),
        Some(b"\xff".as_slice())
    );
    let R::Aligned(unknown) = owner.entries()[7].read().unwrap() else {
        panic!("lost unknown-parent tuple")
    };
    assert_eq!(unknown.unreadable_parent_count(), 1);
    assert_eq!(unknown.governed().raw_bytes(), b"2");
    assert!(owner.entries()[9].prefix_constraint().unwrap().is_some());
    assert!(owner.entries()[10].prefix_constraint().unwrap().is_some());
    assert_eq!(
        owner.managed_bytes(),
        Some(
            size_of::<AdmittedCounterIdentityIndex<'_, '_>>()
                + owner.entry_capacity() * size_of::<CounterIndexCandidate<'_, '_>>()
                + owner.index_capacity() * size_of::<usize>()
        )
    );
    assert_eq!(budget.charged(), before + owner.managed_bytes().unwrap());
    assert_eq!(doc.source_bytes(), raw);
    // Moving the owner never invalidates internal position references.
    let moved = Box::new(owner);
    assert_eq!(
        moved
            .identity_witnesses()
            .map(|w| w.entry().physical_ordinal())
            .collect::<Vec<_>>(),
        sorted
    );
    let before = budget.charged();
    let _ = moved.identity_groups().count();
    assert_eq!(budget.charged(), before);
}

#[test]
fn explicit_nonfinal_governed_role_and_all_permutations_preserve_source_ties() {
    // API-only role mapping: occurrence governed; only WP0/WP3 are parents.
    let parts = parts();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [part(0), part(3)];
    let selection = Selection::new(pattern, &parents, P::Occurrence).unwrap();
    let q1 = TmatsDocument::copy_source(b"1").unwrap();
    let q2 = TmatsDocument::copy_source(b"2").unwrap();
    let t1 = token(&q1);
    let t2 = token(&q2);
    let pieces = [
        b"D-10\\WP-1-x-x-2:a;".as_slice(),
        b"D-02\\WP-1-x-x-2:b;",
        b"D-2\\WP-1-x-x-2:c;",
    ];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let raw = order
            .iter()
            .flat_map(|&i| pieces[i])
            .copied()
            .collect::<Vec<_>>();
        let doc = TmatsDocument::copy_source(&raw).unwrap();
        let mut budget = ManagedBudget::new(65536);
        let owner = doc
            .admit_counter_identity_index(selection, &[&t1, &t2], &mut budget)
            .unwrap();
        let expected = order
            .iter()
            .enumerate()
            .filter_map(|(i, &p)| (p != 0).then_some(i))
            .collect::<Vec<_>>();
        let mut groups = owner.identity_groups();
        let two = groups.next().unwrap();
        assert_eq!(two.identity().canonical_digits().collect::<Vec<_>>(), b"2");
        assert_eq!(
            two.witnesses()
                .map(|w| w.entry().physical_ordinal())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            groups
                .next()
                .unwrap()
                .identity()
                .canonical_digits()
                .collect::<Vec<_>>(),
            b"10"
        );
        assert!(groups.next().is_none());
        assert!(groups.next().is_none());
        assert_eq!(doc.source_bytes(), raw);
    }
}

#[test]
fn arbitrary_length_identities_never_use_fixed_width_or_raw_spelling_order() {
    let huge = b"9".repeat(10000);
    let larger = [b"1".as_slice(), &b"0".repeat(10000)].concat();
    let values: &[&[u8]] = &[
        &larger,
        b"18446744073709551617",
        b"18446744073709551616",
        b"0001",
        b"0",
        &huge,
        b"10",
        b"2",
    ];
    let mut raw = Vec::new();
    for v in values {
        raw.extend_from_slice(b"D-1\\WP-1-1-1-");
        raw.extend_from_slice(v);
        raw.extend_from_slice(b":v;");
    }
    let doc = TmatsDocument::copy_source(&raw).unwrap();
    let mut budget = ManagedBudget::new(65536);
    let parts = parts();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let selection = Selection::new(pattern, &[], part(3)).unwrap();
    let owner = doc
        .admit_counter_identity_index(selection, &[], &mut budget)
        .unwrap();
    assert_eq!(
        owner
            .identity_witnesses()
            .map(|w| w.entry().physical_ordinal())
            .collect::<Vec<_>>(),
        [4, 3, 7, 6, 2, 1, 5, 0]
    );
    assert_eq!(owner.identity_groups().count(), 8);
    assert_eq!(doc.source_bytes(), raw);
}

#[test]
fn refused_combined_admission_preserves_prior_owner_and_explicit_release_allows_retry() {
    let doc = TmatsDocument::copy_source(b"D-1\\WP-1-1-1-2:a;D-1\\WP-1-1-1-2:a;").unwrap();
    let parts = parts();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let selection = Selection::new(pattern, &[], part(3)).unwrap();
    let mut budget = ManagedBudget::new(65536);
    budget.try_add(7).unwrap();
    let first = doc
        .admit_counter_identity_index(selection, &[], &mut budget)
        .unwrap();
    let charge = first.managed_bytes().unwrap();
    let before = budget.charged();
    let entries = first.entries().as_ptr();
    let capacity = (first.entry_capacity(), first.index_capacity());
    let source = first
        .identity_witnesses()
        .next()
        .unwrap()
        .token()
        .raw_bytes()
        .as_ptr();
    budget.try_set_limit(before).unwrap();
    assert!(
        matches!(doc.admit_counter_identity_index(selection,&[],&mut budget),Err(E::BudgetExhausted {phase:AdmissionPhase::Preflight,charged,requested:Some(n),..}) if charged==before && n==charge)
    );
    assert_eq!(budget.charged(), before);
    assert_eq!(first.entries().as_ptr(), entries);
    assert_eq!((first.entry_capacity(), first.index_capacity()), capacity);
    assert_eq!(
        first
            .identity_witnesses()
            .next()
            .unwrap()
            .token()
            .raw_bytes()
            .as_ptr(),
        source
    );
    assert_eq!(
        first.identity_groups().next().unwrap().witnesses().count(),
        2
    );
    drop(first);
    assert_eq!(budget.charged(), before);
    budget.try_release(charge).unwrap();
    let retry = doc
        .admit_counter_identity_index(selection, &[], &mut budget)
        .unwrap();
    assert_eq!(retry.entries().len(), 2);
    assert_eq!(budget.charged(), before);
}

#[test]
fn empty_unindexed_and_bad_requests_remain_distinct_and_debug_is_bounded() {
    let parts = parts();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence];
    let selection = Selection::new(pattern, &parents, part(3)).unwrap();
    let qdoc = TmatsDocument::copy_source(b"1").unwrap();
    let q = token(&qdoc);
    let mut budget = ManagedBudget::new(65536);
    for source in [
        b"".as_slice(),
        b";BROKEN;tail",
        b"D-2\\WP-1-1-1-2:v;D-x\\WP-1-1-1-2:v;D-1\\WP-1-1-1-x:v;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let before = budget.charged();
        let owner = doc
            .admit_counter_identity_index(selection, &[&q], &mut budget)
            .unwrap();
        assert_eq!(owner.index_capacity(), 0);
        assert_eq!(owner.identity_witnesses().count(), 0);
        assert_eq!(owner.identity_groups().count(), 0);
        assert_eq!(budget.charged(), before + owner.managed_bytes().unwrap());
        if source.is_empty() {
            assert_eq!(owner.entry_capacity(), 0);
            assert_eq!(
                owner.managed_bytes(),
                Some(size_of::<AdmittedCounterIdentityIndex<'_, '_>>())
            );
        }
    }
    budget.try_set_limit(budget.charged()).unwrap();
    let before = budget.charged();
    for source in [b"".as_slice(), b"BROKEN;", b" \r\n", b"G\\PN:v;"] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        assert!(matches!(
            doc.admit_counter_identity_index(selection, &[], &mut budget),
            Err(E::Request(Request::ParentArityMismatch {
                expected: 1,
                supplied: 0
            }))
        ));
        assert_eq!(budget.charged(), before);
    }
    for marker in [
        b"\xef\xbb\xbf".as_slice(),
        b"\xff\xfe",
        b"\xfe\xff",
        b"\0\0\xfe\xff",
        b"\xff\xfe\0\0",
    ] {
        let doc = TmatsDocument::copy_source(marker).unwrap();
        assert!(matches!(
            doc.admit_counter_identity_index(selection, &[], &mut budget),
            Err(E::Request(Request::Projection(
                ProjectionError::UnsupportedLeadingMarker(_)
            )))
        ));
        assert_eq!(budget.charged(), before);
    }
    let mut source = b"D-1\\WP-1-1-1-02:".to_vec();
    source.resize(source.len() + 1024 * 1024, 0xff);
    source.push(b';');
    let doc = TmatsDocument::copy_source(&source).unwrap();
    let mut budget = ManagedBudget::new(65536);
    let owner = doc
        .admit_counter_identity_index(selection, &[&q], &mut budget)
        .unwrap();
    assert_eq!(
        format!("{owner:?}"),
        "AdmittedCounterIdentityIndex { entry_count: 1, identity_witness_count: 1, .. }"
    );
    assert!(format!("{owner:#?}").len() < 200);
    let mut witnesses = owner.identity_witnesses();
    let w = witnesses.next().unwrap();
    assert_eq!(
        format!("{w:?}"),
        "CounterIdentityWitness { physical_ordinal: 0, .. }"
    );
    assert!(witnesses.next().is_none());
    assert!(witnesses.next().is_none());
    let g = owner.identity_groups().next().unwrap();
    assert_eq!(
        format!("{g:?}"),
        "CounterIdentityGroup { witness_count: 1, .. }"
    );
    assert_eq!(doc.source_bytes(), source);
}

#[test]
fn large_interleaving_preserves_every_equal_identity_in_physical_order() {
    let values = (0..96).map(|i| (i * 37 + 11) % 5).collect::<Vec<_>>();
    let mut raw = Vec::new();
    for (i, value) in values.iter().enumerate() {
        raw.extend_from_slice(b"D-1\\WP-1-1-1-");
        raw.extend_from_slice([b"000".as_slice(), b"0", b""][i % 3]);
        raw.push(b'0' + *value as u8);
        raw.extend_from_slice(b":v;");
    }
    let doc = TmatsDocument::copy_source(&raw).unwrap();
    let mut budget = ManagedBudget::new(1_000_000);
    let parts = parts();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let selection = Selection::new(pattern, &[], part(3)).unwrap();
    let owner = doc
        .admit_counter_identity_index(selection, &[], &mut budget)
        .unwrap();
    let expected = (0..5)
        .flat_map(|n| {
            values
                .iter()
                .enumerate()
                .filter_map(move |(i, &v)| (v == n).then_some(i))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        owner
            .identity_witnesses()
            .map(|w| w.entry().physical_ordinal())
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(owner.entries().len(), 96);
    assert_eq!(owner.identity_groups().count(), 5);
    assert_eq!(doc.source_bytes(), raw);
}

#[test]
fn zero_and_above_u64_matching_parents_remain_known_canonical_facts() {
    // Structural scope only: this makes no legal-domain judgment about parents.
    let parts = parts();
    let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
    let parents = [P::Occurrence];
    let selection = Selection::new(pattern, &parents, part(3)).unwrap();
    for (query,source) in [
        (b"0".as_slice(),b"D-0\\WP-1-1-1-2:a;D-00\\WP-1-1-1-1:b;D-1\\WP-1-1-1-3:c;".as_slice()),
        (b"18446744073709551616",b"D-18446744073709551616\\WP-1-1-1-2:a;D-0018446744073709551616\\WP-1-1-1-1:b;D-18446744073709551617\\WP-1-1-1-3:c;"),
    ] {
        let qdoc=TmatsDocument::copy_source(query).unwrap();let q=token(&qdoc);
        let doc=TmatsDocument::copy_source(source).unwrap();let mut budget=ManagedBudget::new(65536);
        let owner=doc.admit_counter_identity_index(selection,&[&q],&mut budget).unwrap();
        assert_eq!(owner.entries().len(),3);
        assert_eq!(owner.identity_witnesses().map(|w|w.entry().physical_ordinal()).collect::<Vec<_>>(),[1,0]);
        for w in owner.identity_witnesses() {
            let R::Aligned(e)=w.entry().read().unwrap() else {panic!("lost aligned parent")};
            assert_eq!(e.unreadable_parent_count(),0);
        }
        assert_eq!(doc.source_bytes(),source);
    }
}
