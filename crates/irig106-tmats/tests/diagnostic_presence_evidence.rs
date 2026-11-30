//! Per-item positive/negative/unfinished evidence, never document absence.
use irig106_tmats::{AsciiIndexPosition as P, DiagnosticFamilyConstraint as F, DiagnosticPresenceError as E, DiagnosticPresenceEvidence as R, Group, ManagedBudget, NamePartPattern, NamePattern, ProjectionError, Span, TmatsDocument};
fn id()->[NamePartPattern<'static>;1] { // 106-24R1 Table 9-3 p.9-18 AN1 condition.
    [NamePartPattern::new(b"ID",0).unwrap()]
}
fn wp()->[NamePartPattern<'static>;1] { // 106-24R1 Table 9-7 p.9-117.
    [NamePartPattern::new(b"WP",4).unwrap()]
}

/// Interpretations: INT-035, INT-036, INT-038, INT-039, INT-042
#[test]
fn exact_presence_ignores_values_and_keeps_all_canonical_duplicates() {
    let p=id();let p=NamePattern::new(Group::T,true,&p).unwrap();let query=TmatsDocument::copy_source(b"T-1\\ID:query-only;").unwrap();let key=query.raw_items().next().unwrap().match_name(&p).unwrap().unwrap();
    let source=b";T-1\\ID:;t-01\\i\rd:\xff;T-1\\ID:bad;T-1\\ID:;T-2\\ID:other;";let doc=TmatsDocument::copy_source(source).unwrap();
    let expected=[R::NoDiagnosticName,R::Exact,R::Exact,R::Exact,R::Exact,R::ExcludedIndex{position:P::Occurrence,source_span:Span::new(42,1,source.len()).unwrap()}];
    for (item,expected) in doc.raw_items().zip(expected) {assert_eq!(item.diagnostic_presence_evidence(&p,&key),Ok(expected));}
    assert_eq!(doc.source_bytes(),source);let mut replay=Vec::new();doc.write_to(&mut replay).unwrap();assert_eq!(replay,source);
    // Query values/document supply no actual candidates in the scanned document.
    let other=TmatsDocument::copy_source(b"R-1\\ID:x;").unwrap();assert!(matches!(other.raw_items().next().unwrap().diagnostic_presence_evidence(&p,&key),Ok(R::ExcludedFamily(F::ExcludedGroup))));
}

/// Interpretations: INT-038, INT-040, INT-042
#[test]
fn aligned_bad_parent_never_shifts_governed_index_and_known_mismatch_wins() {
    let p=wp();let p=NamePattern::new(Group::D,true,&p).unwrap();
    let queries=TmatsDocument::copy_source(b"D-1\\WP-1-1-1-2:v;D-1\\WP-1-1-2-2:v;D-1\\WP-1-1-1-3:v;D-2\\WP-1-1-1-2:v;").unwrap();
    let keys=queries.raw_items().map(|i|i.match_name(&p).unwrap().unwrap()).collect::<Vec<_>>();let source=b"D-1\\WP-1-1-x-2:v;";let doc=TmatsDocument::copy_source(source).unwrap();let item=doc.raw_items().next().unwrap();
    for key in &keys[..2] {assert_eq!(item.diagnostic_presence_evidence(&p,key),Ok(R::CompatibleIndexDamage));}
    assert_eq!(item.diagnostic_presence_evidence(&p,&keys[2]),Ok(R::ExcludedIndex{position:P::PartIndex{part:0,index:3},source_span:Span::new(13,1,17).unwrap()}));
    assert_eq!(item.diagnostic_presence_evidence(&p,&keys[3]),Ok(R::ExcludedIndex{position:P::Occurrence,source_span:Span::new(2,1,17).unwrap()}));
    for source in [b"D-1\\WP-1-1-x-2-9:v;".as_slice(),b"D-1\\WP-1-1-x:v;"] {let doc=TmatsDocument::copy_source(source).unwrap();let item=doc.raw_items().next().unwrap();assert_eq!(item.diagnostic_presence_evidence(&p,&keys[0]),Ok(R::AnalysisRequired));assert!(matches!(item.diagnostic_presence_evidence(&p,&keys[3]),Ok(R::ExcludedIndex{position:P::Occurrence,..}))));}
}

/// Interpretations: INT-035, INT-037, INT-040, INT-042
#[test]
fn separator_free_witnesses_confirm_blockers_without_creating_fields_or_keys() {
    let p=id();let p=NamePattern::new(Group::T,true,&p).unwrap();let queries=TmatsDocument::copy_source(b"T-1\\ID:v;T-2\\ID:v;").unwrap();let keys=queries.raw_items().map(|i|i.match_name(&p).unwrap().unwrap()).collect::<Vec<_>>();
    for source in [b"T-1\\I\xffD:a;".as_slice(),b"T-1\\I\xff:a;",b"T-1\\ID\xff:a;",b"T-1\\ID:a",b"T-1\\I",b"T-1\\"] {
        let doc=TmatsDocument::copy_source(source).unwrap();let item=doc.raw_items().next().unwrap();
        assert_eq!(item.diagnostic_presence_evidence(&p,&keys[0]),Ok(R::CompatibleNameCompletion),"{source:?}");
        assert!(matches!(item.diagnostic_presence_evidence(&p,&keys[1]),Ok(R::ExcludedIndex{position:P::Occurrence,..})));
        assert!(!matches!(item.match_name(&p),Ok(Some(_))));
        if !source.ends_with(b";"){assert!(item.raw_code_name().is_none());assert_eq!(doc.literal_name_candidates(b"T-1\\ID").unwrap().count(),0);}
        assert_eq!(doc.source_bytes(),source);
    }
    for source in [b"T-1\xffD:a;".as_slice(),b"T-1\\I\xff2:a;",b"T-\xff\\ID:a;",b"T-1",b"T-1\\I\xffD-2:a;"] {
        let doc=TmatsDocument::copy_source(source).unwrap();assert_eq!(doc.raw_items().next().unwrap().diagnostic_presence_evidence(&p,&keys[0]),Ok(R::AnalysisRequired),"{source:?}");
    }
    let doc=TmatsDocument::copy_source(b"T-1\\D\xffI:a;").unwrap();assert!(matches!(doc.raw_items().next().unwrap().diagnostic_presence_evidence(&p,&keys[0]),Ok(R::ExcludedFamily(F::ExcludedLiteral{..}))));
}

#[test]
fn request_errors_precede_no_name_and_markers_still_refuse_first() {
    let p=id();let p=NamePattern::new(Group::T,true,&p).unwrap();let query=TmatsDocument::copy_source(b"T-1\\ID:v;").unwrap();let key=query.raw_items().next().unwrap().match_name(&p).unwrap().unwrap();
    let other=id();let other=NamePattern::new(Group::R,true,&other).unwrap();
    for source in [b"BROKEN;".as_slice(),b";",b" \r\n\x00\x1a",b"R-2\\ID:v;",b"T-1\\ID:v;"] {
        let doc=TmatsDocument::copy_source(source).unwrap();let item=doc.raw_items().next().unwrap();assert_eq!(item.diagnostic_presence_evidence(&other,&key),Err(E::KeyPatternMismatch));
    }
    for marker in [b"\xef\xbb\xbf".as_slice(),b"\xfe\xff",b"\xff\xfe",b"\0\0\xfe\xff"] {let source=[marker,b";T-1\\I"].concat();let doc=TmatsDocument::copy_source(&source).unwrap();for item in doc.raw_items(){assert!(matches!(item.diagnostic_presence_evidence(&other,&key),Err(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))));}}
}
