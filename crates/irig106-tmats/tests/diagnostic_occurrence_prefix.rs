//! Slice 4a: a proved prefix can exclude a scope, never establish full relevance.
use irig106_tmats::{
    AsciiNameShape as Shape, DiagnosticLiteralEnd as End,
    DiagnosticOccurrenceError as Error, DiagnosticOccurrenceRelation as Relation,
    Group, ManagedBudget, NamePartPattern, NamePattern, ProjectionError, Span,
    TmatsDocument,
};
// T-x\ID: 106-24R1 Ch9 Table 9-3 p.9-18, T-x\AN1's presence condition.
fn id_parts() -> [NamePartPattern<'static>;1] { [NamePartPattern::new(b"ID",0).unwrap()] }

/// Interpretations: INT-035, INT-038, INT-040, INT-042
#[test]
fn clean_header_excludes_other_occurrences_before_any_suffix_analysis() {
    let parts=id_parts();let pattern=NamePattern::new(Group::T,true,&parts).unwrap();
    let queries=TmatsDocument::copy_source(b"T-1\\ID:a;T-2\\ID:a;").unwrap();
    let keys=queries.raw_items().map(|i|i.match_name(&pattern).unwrap().unwrap()).collect::<Vec<_>>();
    let one=keys[0].occurrence().unwrap();let two=keys[1].occurrence().unwrap();
    for (source,end) in [
        (b"T-1\\I".as_slice(),End::EofSuffix),(b"T-1\\",End::EofSuffix),
        (b"T-1\\ID:a",End::Complete),(b"T-1\\I\xffD:a;",End::Complete),
        (b"T-1\\ID\xff:a;",End::Complete),(b"T-1\\\xff:a;",End::Complete)] {
        let doc=TmatsDocument::copy_source(source).unwrap();let item=doc.raw_items().next().unwrap();
        let prefix=item.diagnostic_occurrence_prefix(&pattern).unwrap().unwrap();
        assert_eq!(prefix.raw_span(),item.region().raw_span());assert_eq!(prefix.name_end(),end);
        assert_eq!(prefix.occurrence_span(),Some(Span::new(2,1,source.len()).unwrap()));
        assert_eq!(prefix.occurrence().unwrap().raw_bytes(),b"1");
        assert_eq!(prefix.compare(two),Relation::ExcludedOccurrence);
        assert_eq!(prefix.compare(one),Relation::NoContradiction); // NOT compatible/unknown/present.
        if !source.ends_with(b";") {
            assert!(item.region().code_name_span().is_none());
            assert!(item.raw_code_name().is_none());
            assert_eq!(doc.literal_name_candidates(b"T-1\\ID").unwrap().count(),0);
        }
        assert_eq!(doc.source_bytes(),source);let mut replay=Vec::new();doc.write_to(&mut replay).unwrap();assert_eq!(replay,source);
    }
    // Wrong index arity cannot erase the separately closed occurrence prefix.
    // 106-24R1 Table 9-7 p.9-117, exact WP literal family.
    let parts=[NamePartPattern::new(b"WP",4).unwrap()];let wp=NamePattern::new(Group::D,true,&parts).unwrap();
    let doc=TmatsDocument::copy_source(b"D-1\\WP-1-1-2:v;").unwrap();let item=doc.raw_items().next().unwrap();
    assert_eq!(item.probe_ascii_name_shape(&wp).unwrap().shape(),Shape::WrongShape);
    let prefix=item.diagnostic_occurrence_prefix(&wp).unwrap().unwrap();
    assert_eq!(prefix.compare(two),Relation::ExcludedOccurrence);assert_eq!(prefix.compare(one),Relation::NoContradiction);
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn high_or_unclosed_header_never_becomes_a_canonical_fact() {
    let parts=id_parts();let pattern=NamePattern::new(Group::T,true,&parts).unwrap();
    let query=TmatsDocument::copy_source(b"T-10\\ID:a;").unwrap();let key=query.raw_items().next().unwrap().match_name(&pattern).unwrap().unwrap();let ten=key.occurrence().unwrap();
    for source in [b"T-1".as_slice(),b"T-1\r\n ",b"T-1\xff\\ID:a;",b"T-\xff1\\ID:a;",b"T\xff-1\\ID:a;",b"\xffT-1\\ID:a;",b"T--1\\ID:a;",b"T-1-2\\ID:a;",b"TT-1\\ID:a;",b"T-1:a\\ID;"] {
        let doc=TmatsDocument::copy_source(source).unwrap();let item=doc.raw_items().next().unwrap();
        let prefix=item.diagnostic_occurrence_prefix(&pattern).unwrap().unwrap();
        assert!(prefix.occurrence_span().is_none(),"{source:?}");assert!(prefix.occurrence().is_none());
        assert_eq!(prefix.compare(ten),Relation::NoContradiction);assert_eq!(doc.source_bytes(),source);
    }
    for (source,raw) in [(b"T-\\ID:a;".as_slice(),b"".as_slice()),(b"T-x\\ID:a;",b"x"),(b"T-+1\\ID:a;",b"+1"),(b"T- 1\\ID:a;",b" 1"),(b"T-1 \\ID:a;",b"1 "),(b"T-\t\\ID:a;",b"\t")] {
        let doc=TmatsDocument::copy_source(source).unwrap();let prefix=doc.raw_items().next().unwrap().diagnostic_occurrence_prefix(&pattern).unwrap().unwrap();
        assert_eq!(prefix.occurrence_span(),Some(Span::new(2,raw.len(),source.len()).unwrap()));assert!(prefix.occurrence().is_none());assert_eq!(prefix.compare(ten),Relation::NoContradiction);
    }
}

/// Interpretations: INT-036, INT-037, INT-038, INT-042
#[test]
fn raw_header_coordinates_controls_canonical_identity_and_case_are_preserved() {
    let source=b"COMMENT:v; \tt-0\r\n01\\I\xffD:a;";
    let mut budget=ManagedBudget::new(65536);let doc=TmatsDocument::admit_source(source,&mut budget).unwrap();let before=budget.charged();
    let prefix={let parts=id_parts();let pattern=NamePattern::new(Group::T,true,&parts).unwrap();let item=doc.raw_items().nth(1).unwrap();item.diagnostic_occurrence_prefix(&pattern).unwrap().unwrap()};
    assert_eq!(prefix.raw_span(),Span::new(10,17,source.len()).unwrap());
    assert_eq!(prefix.name_span(),Span::new(10,14,source.len()).unwrap());
    assert_eq!(prefix.occurrence_span(),Some(Span::new(14,5,source.len()).unwrap()));
    let token=prefix.occurrence().unwrap();assert_eq!(token.raw_bytes(),b"0\r\n01");
    assert_eq!(token.raw_bytes().as_ptr(),doc.source_bytes()[14..].as_ptr());assert_eq!(token.canonical_digits().collect::<Vec<_>>(),b"1");
    assert_eq!(token.noncanonical_finding().unwrap().span(),prefix.occurrence_span().unwrap());
    assert_eq!(budget.charged(),before);assert_eq!(doc.source_bytes(),source);
    let parts=id_parts();let pattern=NamePattern::new(Group::T,true,&parts).unwrap();
    for (spelling,query,equal) in [(b"00".as_slice(),b"0".as_slice(),true),(b"0018446744073709551616",b"18446744073709551616",true),(b"18446744073709551616",b"0",false),(b"18446744073709551617",b"1",false)] {
        let mut s=b"T-".to_vec();s.extend_from_slice(spelling);s.extend_from_slice(b"\\I\xffD:a;");
        let mut q=b"t-".to_vec();q.extend_from_slice(query);q.extend_from_slice(b"\\id:v;");
        let doc=TmatsDocument::copy_source(&s).unwrap();let other=TmatsDocument::copy_source(&q).unwrap();let key=other.raw_items().next().unwrap().match_name(&pattern).unwrap().unwrap();
        let prefix=doc.raw_items().next().unwrap().diagnostic_occurrence_prefix(&pattern).unwrap().unwrap();
        assert_eq!(prefix.compare(key.occurrence().unwrap()),if equal{Relation::NoContradiction}else{Relation::ExcludedOccurrence});
    }
}

/// Interpretations: INT-035, INT-037, INT-040, INT-042
#[test]
fn group_contradictions_precede_remaining_unknowns_but_no_name_is_not_absence() {
    let parts=id_parts();let pattern=NamePattern::new(Group::T,true,&parts).unwrap();
    let query=TmatsDocument::copy_source(b"T-1\\ID:a;").unwrap();let key=query.raw_items().next().unwrap().match_name(&pattern).unwrap().unwrap();let one=key.occurrence().unwrap();
    for source in [b"R-\xff\\ID:a;".as_slice(),b"r-2\\I",b"D-1\\WP-1-1-x-2:v;"] {
        let doc=TmatsDocument::copy_source(source).unwrap();let prefix=doc.raw_items().next().unwrap().diagnostic_occurrence_prefix(&pattern).unwrap().unwrap();assert_eq!(prefix.compare(one),Relation::ExcludedGroup);
    }
    for source in [b"BROKEN;".as_slice(),b";",b" \r\n\x00\x1a"] {
        let doc=TmatsDocument::copy_source(source).unwrap();assert!(doc.raw_items().next().unwrap().diagnostic_occurrence_prefix(&pattern).unwrap().is_none());
    }
    for marker in [b"\xef\xbb\xbf".as_slice(),b"\xfe\xff",b"\xff\xfe",b"\x00\x00\xfe\xff",b"\xff\xfe\x00\x00"] {
        let mut source=marker.to_vec();source.extend_from_slice(b";T-1\\I");let doc=TmatsDocument::copy_source(&source).unwrap();
        for item in doc.raw_items(){assert!(matches!(item.diagnostic_occurrence_prefix(&pattern),Err(Error::Projection(ProjectionError::UnsupportedLeadingMarker(_)))));}
    }
    let no_occ_parts=[NamePartPattern::new(b"PN",0).unwrap()];let no_occ=NamePattern::new(Group::G,false,&no_occ_parts).unwrap();
    assert!(matches!(query.raw_items().next().unwrap().diagnostic_occurrence_prefix(&no_occ),Err(Error::PatternWithoutOccurrence)));
}
