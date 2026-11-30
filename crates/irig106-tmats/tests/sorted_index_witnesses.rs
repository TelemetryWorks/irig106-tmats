use irig106_tmats::{IndexToken, ManagedBudget, SortedIndexWitnesses, Span, TmatsDocument};
fn token(d:&TmatsDocument)->IndexToken<'_> {
    d.index_token(Span::new(0,d.source_bytes().len(),d.source_bytes().len()).unwrap()).unwrap().unwrap()
}

/// Interpretations: INT-038
#[test]
fn canonical_groups_retain_all_supplied_witnesses_and_the_original_reference_slice() {
    let raw:&[&[u8]]=&[b"0",b"000",b"1",b"01",b"\r1\n",b"9",b"09",b"10",b"010",b"18446744073709551616",b"0018446744073709551616"];
    let docs=raw.iter().map(|r|TmatsDocument::copy_source(r).unwrap()).collect::<Vec<_>>();
    let tokens=docs.iter().map(token).collect::<Vec<_>>();
    let refs=tokens.iter().collect::<Vec<_>>();
    let view=SortedIndexWitnesses::new(&refs).unwrap();
    assert_eq!(view.witnesses().as_ptr(),refs.as_ptr());
    assert_eq!(view.witnesses().len(),11);
    assert_eq!(view.distinct_count(),5);
    assert_eq!(format!("{view:?}"),"SortedIndexWitnesses { witness_count: 11, .. }");
    let mut groups=view.groups();
    for (start,end,expected) in [(0,2,&b"0"[..]),(2,5,&b"1"[..]),(5,7,&b"9"[..]),(7,9,&b"10"[..]),(9,11,&b"18446744073709551616"[..])] {
        let g=groups.next().unwrap();
        assert_eq!(g.len(),end-start);
        assert_eq!(g.as_ptr(),refs[start..].as_ptr());
        for (i,t) in g.iter().enumerate() {
            assert!(std::ptr::eq(*t,&tokens[start+i]));
            assert_eq!(t.raw_bytes(),raw[start+i]);
            assert_eq!(t.canonical_digits().collect::<Vec<_>>(),expected);
        }
    }
    assert!(groups.next().is_none());assert!(groups.next().is_none());
    assert_eq!(view.groups().count(),5);
    assert_eq!(view.distinct_count(),5);
}

/// Interpretations: INT-038
#[test]
fn first_numeric_inversion_is_a_request_error_not_a_sorted_or_partial_view() {
    let docs=[b"0".as_slice(),b"1",b"2",b"9",b"10"].map(|r|TmatsDocument::copy_source(r).unwrap());
    let ts=docs.iter().map(token).collect::<Vec<_>>();
    for (order,position) in [(&[2,1][..],1),(&[1,4,2][..],2),(&[0,1,1,0][..],3),(&[4,3][..],1)] {
        let refs=order.iter().map(|&i|&ts[i]).collect::<Vec<_>>();
        let original=refs.clone();
        let e=SortedIndexWitnesses::new(&refs).unwrap_err();
        assert_eq!(e.position(),position);
        assert_eq!(format!("{e:?}"),format!("IndexWitnessOrderError {{ position: {position} }}"));
        assert!(refs.iter().zip(&original).all(|(a,b)|std::ptr::eq(*a,*b)));
    }
    // Numeric 9 < 10 even though raw lexical order says otherwise.
    assert_eq!(SortedIndexWitnesses::new(&[&ts[3],&ts[4]]).unwrap().distinct_count(),2);
}

/// Interpretations: INT-038
#[test]
fn all_six_orders_are_validated_against_literal_numeric_expectations() {
    let docs=[b"1".as_slice(),b"2",b"10"].map(|r|TmatsDocument::copy_source(r).unwrap());
    let ts=docs.iter().map(token).collect::<Vec<_>>();
    for (order,bad) in [([0,1,2],None),([0,2,1],Some(2)),([1,0,2],Some(1)),([1,2,0],Some(2)),([2,0,1],Some(1)),([2,1,0],Some(1))] {
        let refs=order.map(|i|&ts[i]);
        match (SortedIndexWitnesses::new(&refs),bad) {
            (Ok(v),None)=>assert_eq!(v.distinct_count(),3),
            (Err(e),Some(position))=>assert_eq!(e.position(),position),
            other=>panic!("unexpected order result {other:?}"),
        }
    }
}
