//! Slice 4b: completed prefix components constrain scopes without a scoped verdict.
use irig106_tmats::{
    AsciiIndexPosition as P, DiagnosticParentPrefixError as E,
    DiagnosticParentPrefixRelation as R, Group, NamePartPattern, NamePattern,
    ProjectionError, Span, TmatsDocument,
};
fn wp()->[NamePartPattern<'static>;1] { // 106-24R1 Table 9-7 p.9-117.
    [NamePartPattern::new(b"WP",4).unwrap()]
}
const PARENTS:[P;4]=[P::Occurrence,P::PartIndex{part:0,index:0},P::PartIndex{part:0,index:1},P::PartIndex{part:0,index:2}];

/// Interpretations: INT-035, INT-038, INT-040, INT-042
#[test]
fn complete_name_keeps_bad_parent_in_position_and_never_borrows_governed_suffix() {
    let parts=wp();let pattern=NamePattern::new(Group::D,true,&parts).unwrap();
    let queries=TmatsDocument::copy_source(b"D-1\\WP-1-1-1-1:v;D-2\\WP-2-2-2-2:v;").unwrap();
    let keys=queries.raw_items().map(|i|i.match_name(&pattern).unwrap().unwrap()).collect::<Vec<_>>();
    let one=keys[0].occurrence().unwrap();let two=keys[1].occurrence().unwrap();
    for source in [b"D-1\\WP-1-1-x-2:v;".as_slice(), b"D-1\\WP-1-1-x-2:v"] {
        let doc=TmatsDocument::copy_source(source).unwrap();let item=doc.raw_items().next().unwrap();
        for m in [one,two] {assert_eq!(item.diagnostic_parent_prefix(&pattern,&PARENTS,&[one,one,one,m]),Ok(Some(R::NoContradiction)));}
        assert_eq!(item.diagnostic_parent_prefix(&pattern,&PARENTS,&[one,two,one,one]),Ok(Some(R::ExcludedParent{parent:1,source_span:Span::new(7,1,source.len()).unwrap()})));
        // Reordered caller selection, not source order/flat tuple guessing.
        assert_eq!(item.diagnostic_parent_prefix(&pattern,&[PARENTS[3],PARENTS[2],PARENTS[0]],&[one,two,two]),Ok(Some(R::ExcludedParent{parent:1,source_span:Span::new(9,1,source.len()).unwrap()})));
        assert_eq!(doc.source_bytes(),source);
        if !source.ends_with(b";"){assert!(item.raw_code_name().is_none());}
    }
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn earlier_completed_components_exclude_before_later_unknowns_without_resynchronising() {
    // API-only explicit parts, no added Chapter 9 definition.
    let parts=[NamePartPattern::new(b"A",1).unwrap(),NamePartPattern::new(b"B",1).unwrap(),NamePartPattern::new(b"C",1).unwrap()];
    let pattern=NamePattern::new(Group::D,true,&parts).unwrap();
    let queries=TmatsDocument::copy_source(b"D-1\\A-1\\B-1\\C-1:v;D-2\\A-2\\B-2\\C-2:v;").unwrap();
    let keys=queries.raw_items().map(|i|i.match_name(&pattern).unwrap().unwrap()).collect::<Vec<_>>();let one=keys[0].occurrence().unwrap();let two=keys[1].occurrence().unwrap();
    let positions=[P::Occurrence,P::PartIndex{part:0,index:0},P::PartIndex{part:1,index:0},P::PartIndex{part:2,index:0}];
    for source in [b"D-1\\A-1\\B-1-2\\C-2:v;".as_slice(),b"D-1\\A-1\\B-\xff\\C-2:v;",b"D-1\\A-1\\WRONG-2\\C-2:v;",b"D-1\\A-1\\B-2",b"D-1\\A-1\\B-2\\C-2"] {
        let doc=TmatsDocument::copy_source(source).unwrap();let item=doc.raw_items().next().unwrap();
        assert_eq!(item.diagnostic_parent_prefix(&pattern,&positions,&[one,two,one,one]),Ok(Some(R::ExcludedParent{parent:1,source_span:Span::new(6,1,source.len()).unwrap()})));
        // C cannot be taken from a later apparent suffix after B's failed proof.
        if source!=b"D-1\\A-1\\B-2\\C-2" {
            assert_eq!(item.diagnostic_parent_prefix(&pattern,&positions[2..],&[one,one]),Ok(Some(R::NoContradiction)));
        } else {
            // B was closed by '\', but C at EOF remains unclosed.
            assert_eq!(item.diagnostic_parent_prefix(&pattern,&positions[2..],&[one,one]),Ok(Some(R::ExcludedParent{parent:0,source_span:Span::new(10,1,source.len()).unwrap()})));
            assert_eq!(item.diagnostic_parent_prefix(&pattern,&positions[3..],&[one]),Ok(Some(R::NoContradiction)));
        }
    }
    // Wrong header arity must not be skipped just because later parts look exact.
    let doc=TmatsDocument::copy_source(b"D--1\\A-2\\B-2\\C-2:v;").unwrap();
    assert_eq!(doc.raw_items().next().unwrap().diagnostic_parent_prefix(&pattern,&positions[1..],&[one,one,one]),Ok(Some(R::NoContradiction)));
}

/// Interpretations: INT-036, INT-038, INT-040, INT-042
#[test]
fn exact_prior_arity_is_required_even_when_extra_token_looks_like_the_parent() {
    let parts=wp();let pattern=NamePattern::new(Group::D,true,&parts).unwrap();
    let query=TmatsDocument::copy_source(b"D-2\\WP-2-2-2-2:v;").unwrap();let key=query.raw_items().next().unwrap().match_name(&pattern).unwrap().unwrap();let two=key.occurrence().unwrap();
    for source in [b"D-1\\WP-1-1-2:v;".as_slice(),b"D-1\\WP-1-1-x-2-3:v;",b"D-1\\WP-1-1-2-3",b"D-1\\WP-1-1-2\xff-3:v;"] {
        let doc=TmatsDocument::copy_source(source).unwrap();let item=doc.raw_items().next().unwrap();
        assert_eq!(item.diagnostic_parent_prefix(&pattern,&PARENTS,&[two,two,two,two]),Ok(Some(R::ExcludedParent{parent:0,source_span:Span::new(2,1,source.len()).unwrap()})));
        assert_eq!(item.diagnostic_parent_prefix(&pattern,&PARENTS[1..],&[two,two,two]),Ok(Some(R::NoContradiction)));
    }
}

/// Interpretations: INT-037, INT-040, INT-042
#[test]
fn all_request_positions_are_validated_before_any_exclusion_and_unproved_is_not_undeclared() {
    let parts=wp();let pattern=NamePattern::new(Group::D,true,&parts).unwrap();
    let query=TmatsDocument::copy_source(b"D-2\\WP-2-2-2-2:v;").unwrap();let key=query.raw_items().next().unwrap().match_name(&pattern).unwrap().unwrap();let two=key.occurrence().unwrap();
    let doc=TmatsDocument::copy_source(b"D-1\\WP-1-1-2:v;").unwrap();let item=doc.raw_items().next().unwrap();
    assert_eq!(item.diagnostic_parent_prefix(&pattern,&PARENTS,&[two]),Err(E::ArityMismatch{expected:4,supplied:1}));
    assert_eq!(item.diagnostic_parent_prefix(&pattern,&[],&[two]),Err(E::ArityMismatch{expected:0,supplied:1}));
    for position in [P::PartIndex{part:9,index:0},P::PartIndex{part:0,index:4}] {
        assert_eq!(item.diagnostic_parent_prefix(&pattern,&[P::Occurrence,position],&[two,two]),Err(E::UndeclaredPosition{parent:1,position}));
    }
    let gp=[NamePartPattern::new(b"106",0).unwrap()];let gp=NamePattern::new(Group::G,false,&gp).unwrap();
    assert_eq!(item.diagnostic_parent_prefix(&gp,&[P::Occurrence],&[two]),Err(E::UndeclaredPosition{parent:0,position:P::Occurrence}));
    let hp=[NamePartPattern::new(b"WP",usize::MAX).unwrap()];let hp=NamePattern::new(Group::D,true,&hp).unwrap();
    assert_eq!(item.diagnostic_parent_prefix(&hp,&[P::PartIndex{part:0,index:usize::MAX-1}],&[two]),Ok(Some(R::NoContradiction)));
    for source in [b"BROKEN;".as_slice(),b"\r\n\x00\x1a"] {let doc=TmatsDocument::copy_source(source).unwrap();assert_eq!(doc.raw_items().next().unwrap().diagnostic_parent_prefix(&pattern,&[],&[]),Ok(None));}
    let doc=TmatsDocument::copy_source(b"R-\xff\\N:v;").unwrap();assert_eq!(doc.raw_items().next().unwrap().diagnostic_parent_prefix(&pattern,&PARENTS,&[two,two,two,two]),Ok(Some(R::ExcludedGroup)));
    let doc=TmatsDocument::copy_source(b"\xffD-1\\WP-1-1-1-1:v;").unwrap();assert_eq!(doc.raw_items().next().unwrap().diagnostic_parent_prefix(&pattern,&PARENTS,&[two,two,two,two]),Ok(Some(R::NoContradiction)));
    let doc=TmatsDocument::copy_source(b"\xef\xbb\xbf;D-1\\WP-1-1-1-1:v;").unwrap();for item in doc.raw_items(){assert!(matches!(item.diagnostic_parent_prefix(&pattern,&[],&[two]),Err(E::Projection(ProjectionError::UnsupportedLeadingMarker(_)))));}
}
