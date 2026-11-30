use irig106_tmats::{
    DefinitionCardinality as C, Group, ManagedBudget, NamePartPattern, NamePattern,
    ScalarDuplicateRefusal as E, TmatsDocument,
};

/// Requirements: L3-READ-031
/// Interpretations: INT-038, INT-039
#[test]
fn identical_empty_and_invalid_values_are_all_located_without_a_winner() {
    // PROGRAM NAME G\PN, 106-24R1 Table 9-2 p.9-10; scalar under INT-039.
    let parts = [NamePartPattern::new(b"PN", 0).unwrap()];
    let pattern = NamePattern::new(Group::G, false, &parts).unwrap();
    let source = b";G\\PN:a;T-1\\T\xffK1-3:v;g\\pn:;G\\PN:\xff;G\\PN:a;";
    let mut budget = ManagedBudget::default();
    let document = TmatsDocument::admit_source(source, &mut budget).unwrap();
    let candidates = document.admit_name_candidates(pattern, &mut budget).unwrap();
    let before = budget.charged();
    let mut groups = candidates.scalar_duplicates(C::SingleEntry).unwrap();
    assert_eq!(format!("{groups:?}"), "ScalarDuplicates { .. }");
    let group = groups.next().unwrap();
    assert_eq!(format!("{group:?}"), "ScalarDuplicate { .. }");
    assert_eq!(group.members().map(|c| c.physical_ordinal()).collect::<Vec<_>>(), [1,3,4,5]);
    assert_eq!(group.locations().map(|s| (s.start(), s.len())).collect::<Vec<_>>(), [(1,4),(21,4),(27,4),(34,4)]);
    assert_eq!(group.members().map(|c| c.raw_item().raw_value().unwrap()).collect::<Vec<_>>(), [&b"a"[..],&b""[..],&b"\xff"[..],&b"a"[..]]);
    for member in group.members() {
        let raw = member.raw_item();
        assert_eq!(raw.raw_bytes().as_ptr(), document.source_bytes()[raw.region().raw_span().start()..].as_ptr());
    }
    assert!(groups.next().is_none());
    assert!(groups.next().is_none());
    assert_eq!(group.members().count(),4);
    assert_eq!(group.members().count(),4);
    assert_eq!(candidates.entries().len(),5);
    assert!(candidates.entries()[1].matched_name().is_err());
    assert_eq!(budget.charged(),before);
    let mut replay = Vec::new();document.write_to(&mut replay).unwrap();
    assert_eq!(replay,source);
}

/// Requirements: L3-READ-031
/// Interpretations: INT-038, INT-039
#[test]
fn each_numbered_slot_is_separate_with_all_repeats_in_source_order() {
    // R-x\TK1-n, 106-24R1 Table 9-4 p.9-48; one scalar track/channel ID per slot.
    let parts = [NamePartPattern::new(b"TK1",1).unwrap()];
    let pattern = NamePattern::new(Group::R,true,&parts).unwrap();
    let source = b"R-1\\TK1-3:a;R-2\\TK1-3:b;r-01\\tk1-003:c;R-1\\TK1-3:a;R-2\\TK1-3:b;R-1\\TK1-4:d;";
    let doc = TmatsDocument::copy_source(source).unwrap();
    let mut budget=ManagedBudget::default();
    let candidates=doc.admit_name_candidates(pattern,&mut budget).unwrap();
    let groups=candidates.scalar_duplicates(C::SingleEntry).unwrap().collect::<Vec<_>>();
    assert_eq!(groups.len(),2);
    assert_eq!(groups[0].members().map(|c|c.physical_ordinal()).collect::<Vec<_>>(),[0,2,3]);
    assert_eq!(groups[1].members().map(|c|c.physical_ordinal()).collect::<Vec<_>>(),[1,4]);
    assert_eq!(candidates.index_spelling_collisions().count(),1);
    assert_eq!(groups[0].members().map(|c|c.matched_name().unwrap().noncanonical_findings().count()).collect::<Vec<_>>(),[0,2,0]);
}

/// Interpretations: INT-039
#[test]
fn cardinality_is_explicit_and_group_com_is_not_a_comment_collection() {
    // COMMENTS G\COM, Table 9-2 p.9-13, and R-x\COM Table 9-4 p.9-84.
    for (group,occurrence,source) in [
        (Group::G,false,&b"G\\COM:one;G\\COM:two;COMMENT:standalone;COMMENT:again;"[..]),
        (Group::R,true,&b"R-1\\COM:one;R-1\\COM:two;COMMENT:standalone;COMMENT:again;"[..]),
    ] {
        let parts=[NamePartPattern::new(b"COM",0).unwrap()];
        let p=NamePattern::new(group,occurrence,&parts).unwrap();
        let d=TmatsDocument::copy_source(source).unwrap();
        let mut budget=ManagedBudget::default();
        let entries=d.admit_name_candidates(p,&mut budget).unwrap();
        assert_eq!(entries.entries().len(),2);
        assert_eq!(entries.scalar_duplicates(C::Unreviewed).unwrap_err(), E::UnreviewedCardinality);
        assert_eq!(entries.scalar_duplicates(C::OrderedCollection).unwrap_err(), E::OrderedCollection);
        assert_eq!(entries.scalar_duplicates(C::SingleEntry).unwrap().next().unwrap().members().count(),2);
        // No call remembers the scalar choice or changes the raw collection.
        assert_eq!(entries.scalar_duplicates(C::Unreviewed).unwrap_err(), E::UnreviewedCardinality);
        assert_eq!(d.raw_items().filter(|i|i.is_standalone_comment()==Ok(true)).count(),2);
        assert_eq!(d.source_bytes(),source);
    }
}
