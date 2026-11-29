//! Complete ASCII shape only, never usable index tokens, parents or semantic keys.
use irig106_tmats::{AsciiNameShape as S, Group, NamePartPattern, NamePattern,
    ProjectionError, Span, TmatsDocument};
fn tk1_parts()->[NamePartPattern<'static>;1] {
    // 106-24R1 Ch9 Table 9-4 TK1 p.9-48, R-x\TK1-n.
    [NamePartPattern::new(b"TK1",1).unwrap()]
}

/// Interpretations: INT-036, INT-038, INT-040
#[test]
fn exact_shape_keeps_bad_empty_and_out_of_domain_slots_without_creating_keys() {
    let parts=tk1_parts();let pattern=NamePattern::new(Group::R,true,&parts).unwrap();
    let cases: &[(&[u8],bool)] = &[
        (b"R-1\\TK1-3:v;",true),(b"r-01\\tk1-003:v;",true),
        (b"R-0\\TK1-0:v;",true),(b"R-x\\TK1-3:v;",false),
        (b"R-1\\TK1-x:v;",false),(b"R-\\TK1-:v;",false),
        (b"R-1\\TK1-+2:v;",false),(b"R-1 \\TK1-2:v;",false),
        (b" \tr\r-1\\T\0K1-3\r :\xff;",true),
    ];
    for &(source,usable_shape) in cases {
        let document=TmatsDocument::copy_source(source).unwrap();let item=document.raw_items().next().unwrap();
        let probe=item.probe_ascii_name_shape(&pattern).unwrap();
        assert_eq!(probe.shape(),S::ExactShape,"{source:?}");
        assert_eq!(probe.raw_span(),item.region().raw_span());
        assert_eq!(probe.name_span(),item.region().code_name_span());
        assert_eq!(item.match_name(&pattern).unwrap().is_some(),usable_shape,"{source:?}");
        assert_eq!(document.source_bytes(),source);
    }
}

/// Interpretations: INT-036, INT-040
#[test]
fn readable_literals_and_declared_delimiter_counts_are_whole_and_positioned() {
    let parts=tk1_parts();let pattern=NamePattern::new(Group::R,true,&parts).unwrap();
    let cases: &[(&[u8],S)] = &[
        (b"T-1\\TK1-3:v;",S::LiteralMismatch),
        (b"RR-1\\TK1-3:v;",S::LiteralMismatch),
        (b"R -1\\TK1-3:v;",S::LiteralMismatch),
        (b"R-1\\TK1X-3:v;",S::LiteralMismatch),
        (b"R-1\\TK-3:v;",S::LiteralMismatch),
        (b"R-1\\T K1-3:v;",S::LiteralMismatch),
        (b"R-1\\TK1 -3:v;",S::LiteralMismatch),
        (b"R-1\\OTHER-2-3:v;",S::LiteralMismatch),
        (b"R\\TK1-3:v;",S::WrongShape),
        (b"R--1\\TK1-3:v;",S::WrongShape),
        (b"R-1\\TK1:v;",S::WrongShape),
        (b"R-1\\TK1-3-4:v;",S::WrongShape),
        (b"R-1/TK1-3:v;",S::WrongShape),
        (b"R-1XTK1-3:v;",S::WrongShape),
        (b"R-1\\TK1-3\\X:v;",S::WrongShape),
        (b"COMMENT:R-1\\TK1-3;",S::LiteralMismatch),
    ];
    for &(source,expected) in cases {
        let document=TmatsDocument::copy_source(source).unwrap();let item=document.raw_items().next().unwrap();
        assert_eq!(item.probe_ascii_name_shape(&pattern).unwrap().shape(),expected,"{source:?}");
        let mut replay=Vec::new();document.write_to(&mut replay).unwrap();assert_eq!(replay,source);
    }
}

/// Interpretations: INT-038, INT-040
#[test]
fn signed_and_nested_families_keep_literal_digits_and_raw_spans() {
    // INT-040/#86 signed example; D/MNF/N Table 9-7 p.9-117; G106 Table 9-2 p.9-10.
    let wp=[NamePartPattern::new(b"WP",4).unwrap()];let wp=NamePattern::new(Group::D,true,&wp).unwrap();
    let nested=[NamePartPattern::new(b"MNF",0).unwrap(),NamePartPattern::new(b"N",3).unwrap()];let nested=NamePattern::new(Group::D,true,&nested).unwrap();
    let g=[NamePartPattern::new(b"106",0).unwrap()];let g=NamePattern::new(Group::G,false,&g).unwrap();
    for (source,pattern,expected) in [
        (b"D-1\\WP-1-1-x-2:v;".as_slice(),wp,S::ExactShape),
        (b"D-1\\WP-1-1-2:v;",wp,S::WrongShape),
        (b"D-01\\MNF\\N-002-3-0004:v;",nested,S::ExactShape),
        (b"D-1\\MNF\\N--3-4:v;",nested,S::ExactShape),
        (b"D-1\\MNF-1\\N-2-3-4:v;",nested,S::WrongShape),
        (b"D-1\\MNF-2-3-4:v;",nested,S::WrongShape),
        (b"G\\106:24;",g,S::ExactShape),
        (b"G\\00106:24;",g,S::LiteralMismatch),
        (b"G-1\\106:24;",g,S::WrongShape),
    ] {
        let document=TmatsDocument::copy_source(source).unwrap();let item=document.raw_items().next().unwrap();
        assert_eq!(item.probe_ascii_name_shape(&pattern).unwrap().shape(),expected,"{source:?}");
    }
    let document=TmatsDocument::copy_source(b"COMMENT:x;D-1\\WP-1-1-x-2:v;").unwrap();
    let item=document.raw_items().nth(1).unwrap();let probe=item.probe_ascii_name_shape(&wp).unwrap();
    assert_eq!(probe.raw_span(),Span::new(10,17,27).unwrap());
    assert_eq!(probe.name_span(),Some(Span::new(10,14,27).unwrap()));
    assert_eq!(format!("{probe:?}"),"AsciiNameShapeProbe { raw_span: Span { start: 10, len: 17 }, name_span: Some(Span { start: 10, len: 14 }), shape: ExactShape }");
}

/// Interpretations: INT-035, INT-037, INT-040, INT-042
#[test]
fn damage_is_explicit_and_raw_only_regions_do_not_acquire_fields() {
    let parts=tk1_parts();let pattern=NamePattern::new(Group::R,true,&parts).unwrap();
    for source in [b"R-1\\T\xffK1-3:v;".as_slice(),b"T-1\\T\xffK1-3:v;"] {
        let document=TmatsDocument::copy_source(source).unwrap();let item=document.raw_items().next().unwrap();
        assert_eq!(item.probe_ascii_name_shape(&pattern).unwrap().shape(),S::NeedsDamageAnalysis {first_high_byte:Span::new(5,1,source.len()).unwrap()});
    }
    for source in [b"BROKEN;".as_slice(),b";;",b"R-1\\TK1-3:v",b"R-1\\T\xff"] {
        let document=TmatsDocument::copy_source(source).unwrap();
        for item in document.raw_items() {
            let probe=item.probe_ascii_name_shape(&pattern).unwrap();
            assert_eq!(probe.shape(),S::NoFramedName);assert_eq!(probe.name_span(),None);
        }
    }
    for marker in [b"\xef\xbb\xbf".as_slice(),b"\xfe\xff",b"\xff\xfe",b"\0\0\xfe\xff"] {
        for suffix in [b"".as_slice(),b"X:v;R-1\\TK1-3:v;"] {
            let source=[marker,suffix].concat();let document=TmatsDocument::copy_source(&source).unwrap();
            for item in document.raw_items() {assert!(matches!(item.probe_ascii_name_shape(&pattern),Err(ProjectionError::UnsupportedLeadingMarker(_))));}
        }
    }
}

#[test]
fn hostile_metadata_and_large_indices_never_drive_capture_allocation_or_iteration() {
    let parts=[NamePartPattern::new(b"TK1",usize::MAX).unwrap()];let pattern=NamePattern::new(Group::R,true,&parts).unwrap();
    let document=TmatsDocument::copy_source(b"R-1\\TK1-3:v;").unwrap();let item=document.raw_items().next().unwrap();
    assert_eq!(item.probe_ascii_name_shape(&pattern).unwrap().shape(),S::WrongShape);
    let literal=vec![b'A';1_048_576];let parts=[NamePartPattern::new(&literal,1).unwrap()];let pattern=NamePattern::new(Group::R,true,&parts).unwrap();
    assert_eq!(item.probe_ascii_name_shape(&pattern).unwrap().shape(),S::LiteralMismatch);
    let parts=tk1_parts();let pattern=NamePattern::new(Group::R,true,&parts).unwrap();
    let source=b"R-1844674407370955161600000000000000000000\\TK1-0:v;";
    let document=TmatsDocument::copy_source(source).unwrap();let item=document.raw_items().next().unwrap();
    assert_eq!(item.probe_ascii_name_shape(&pattern).unwrap().shape(),S::ExactShape);
}
