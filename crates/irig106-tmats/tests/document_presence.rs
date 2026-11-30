//! One supplied document/full key; no governing-record or field qualification.
use irig106_tmats::{DiagnosticPresenceError as E, DiagnosticPresenceEvidence as V, DiagnosticPresenceStatus as S, Group, ManagedBudget, NamePartPattern, NamePattern, ProjectionError, TmatsDocument};
fn id()->[NamePartPattern<'static>;1] { // 106-24R1 Table 9-3 p.9-18, AN1 condition.
    [NamePartPattern::new(b"ID",0).unwrap()]
}

/// Interpretations: INT-035, INT-038, INT-039, INT-042
#[test]
fn complete_scan_exact_presence_wins_and_every_duplicate_and_diagnostic_survives() {
    let p=id();let p=NamePattern::new(Group::T,true,&p).unwrap();let q=TmatsDocument::copy_source(b"T-1\\ID:query-only;").unwrap();let key=q.raw_items().next().unwrap().match_name(&p).unwrap().unwrap();
    let source=b";T-1\\I\xffD:v;T-1\xffD:v;BROKEN;T-1\\ID:;t-01\\id:\xff;T-1\\ID:bad;T-2\\ID:v; \r\n\0\x1a";
    let doc=TmatsDocument::copy_source(source).unwrap();let query=doc.diagnostic_presence(p,&key).unwrap();let summary=query.summary().unwrap();
    assert_eq!(summary.status(),S::Present);assert_eq!(summary.scanned_regions(),9);assert_eq!(summary.exact_matches(),3);assert_eq!(summary.compatible_damage(),1);assert_eq!(summary.analysis_required(),2);assert_eq!(summary.excluded_regions(),1);assert_eq!(summary.layout_regions(),2);
    assert_eq!(summary.known_is_specified(),Some(true));assert_eq!(summary.known_is_not_specified(),Some(false));
    let expected=[V::NoDiagnosticName,V::CompatibleNameCompletion,V::AnalysisRequired,V::NoDiagnosticName,V::Exact,V::Exact,V::Exact];
    let items=query.items().collect::<Vec<_>>();assert_eq!(items.len(),9);
    for (ordinal,item) in items.iter().enumerate(){assert_eq!(item.physical_ordinal(),ordinal);if ordinal<7{assert_eq!(item.evidence(),Ok(expected[ordinal]));}assert_eq!(item.raw_item().raw_bytes().as_ptr(),doc.source_bytes()[item.raw_item().region().raw_span().start()..].as_ptr());}
    assert_eq!(query.summary().unwrap(),summary);assert_eq!(doc.source_bytes(),source);let mut replay=Vec::new();doc.write_to(&mut replay).unwrap();assert_eq!(replay,source);
    assert!(doc.non_ascii_findings().count()>0);assert!(doc.framing_findings().count()>0);
}

/// Interpretations: INT-037, INT-040, INT-042
#[test]
fn zero_exact_distinguishes_confirmed_blockers_unfinished_analysis_and_proven_absence() {
    let p=id();let p=NamePattern::new(Group::T,true,&p).unwrap();let q=TmatsDocument::copy_source(b"T-1\\ID:v;").unwrap();let key=q.raw_items().next().unwrap().match_name(&p).unwrap().unwrap();
    for (source,status,compatible,analysis) in [
        (b"T-1\\I\xffD:v;".as_slice(),S::CannotEvaluate,1,0),
        (b"T-1\\I\xffD:v;T-1\xffD:v;",S::CannotEvaluate,1,1),
        (b"COMMENT:x;T-1\\I",S::CannotEvaluate,1,0),
        (b"T-1\\ID:a",S::CannotEvaluate,1,0),
        (b"T-1\xffD:v;",S::AnalysisRequired,0,1),
        (b"T-1\\I\xff2:v;",S::AnalysisRequired,0,1),
        (b"BROKEN;",S::AnalysisRequired,0,1),
        (b"T-1\\ID;",S::AnalysisRequired,0,1),
        (b"R-1\\ID:v;T-2\\I\xffD:v;",S::Absent,0,0),
        (b"COMMENT:x;T-2\\I",S::Absent,0,0),
        (b"T-1\\D\xffI:v;",S::Absent,0,0),
        (b"",S::Absent,0,0),
    ] {
        let doc=TmatsDocument::copy_source(source).unwrap();let summary=doc.diagnostic_presence(p,&key).unwrap().summary().unwrap();
        assert_eq!(summary.status(),status,"{source:?}");assert_eq!(summary.exact_matches(),0);assert_eq!(summary.compatible_damage(),compatible);assert_eq!(summary.analysis_required(),analysis);
        assert_eq!(summary.known_is_specified(),if status==S::Absent{Some(false)}else{None});assert_eq!(summary.known_is_not_specified(),if status==S::Absent{Some(true)}else{None});assert_eq!(doc.source_bytes(),source);
    }
}

/// Interpretations: INT-035, INT-042
#[test]
fn no_name_is_harmless_only_for_the_independent_layout_set() {
    const LAYOUT:&[u8]=b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x20\x7f";
    let p=id();let p=NamePattern::new(Group::T,true,&p).unwrap();let q=TmatsDocument::copy_source(b"T-1\\ID:v;").unwrap();let key=q.raw_items().next().unwrap().match_name(&p).unwrap().unwrap();
    for byte in 0..=255u8 {
        if byte==b':' || byte==b';' {continue;}
        let source=[byte,b';'];let doc=TmatsDocument::copy_source(&source).unwrap();let summary=doc.diagnostic_presence(p,&key).unwrap().summary().unwrap();
        assert_eq!(summary.status(),if LAYOUT.contains(&byte){S::Absent}else{S::AnalysisRequired},"byte={byte}");assert_eq!(summary.layout_regions(),usize::from(LAYOUT.contains(&byte)));assert_eq!(summary.scanned_regions(),1);
    }
    for source in [b";;;;".as_slice(),b" \r\n;\0\x1a\x7f",b"\0\x1a\x7f "] {let doc=TmatsDocument::copy_source(source).unwrap();let summary=doc.diagnostic_presence(p,&key).unwrap().summary().unwrap();assert_eq!(summary.status(),S::Absent);assert_eq!(summary.scanned_regions(),summary.layout_regions());}
}

#[test]
fn factory_validates_empty_and_no_name_requests_and_markers_first() {
    let p=id();let p=NamePattern::new(Group::T,true,&p).unwrap();let q=TmatsDocument::copy_source(b"T-1\\ID:v;").unwrap();let key=q.raw_items().next().unwrap().match_name(&p).unwrap().unwrap();let op=id();let op=NamePattern::new(Group::R,true,&op).unwrap();
    for source in [b"".as_slice(),b"BROKEN;",b";",b"T-1\\ID:v;"]{let doc=TmatsDocument::copy_source(source).unwrap();assert!(matches!(doc.diagnostic_presence(op,&key),Err(E::KeyPatternMismatch)));}
    for marker in [b"\xef\xbb\xbf".as_slice(),b"\xfe\xff",b"\xff\xfe",b"\0\0\xfe\xff",b"\xff\xfe\0\0"]{let doc=TmatsDocument::copy_source(marker).unwrap();assert!(matches!(doc.diagnostic_presence(op,&key),Err(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))));}
}
