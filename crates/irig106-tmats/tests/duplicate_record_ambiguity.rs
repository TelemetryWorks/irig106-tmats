use irig106_tmats::{
    AmbiguityAcceptanceLabel, DefinitionCardinality as C, Group, ManagedBudget, NamePartPattern,
    NamePattern, PresenceAccess as P, PresenceRecordEvidence as R, QualifiedPresenceStatus as Q,
    RecordAmbiguity as A, RecordCompleteness as K, ScalarDuplicateRefusal as E, TmatsDocument,
};
fn record(completeness:K,ambiguity:A,retained_cut:bool)->R {R{completeness,ambiguity,retained_cut}}

/// Interpretations: INT-039, INT-048
#[test]
fn every_prior_facet_combination_keeps_completeness_and_cut_but_forces_ambiguity() {
    // G\PN PROGRAM NAME, 106-24R1 Table 9-2 p.9-10; equal repeats are still ambiguous.
    let parts=[NamePartPattern::new(b"PN",0).unwrap()];
    let pattern=NamePattern::new(Group::G,false,&parts).unwrap();
    let source=b"G\\PN:equal;G\\PN:equal;";
    let mut budget=ManagedBudget::default();
    let doc=TmatsDocument::admit_source(source,&mut budget).unwrap();
    let entries=doc.admit_name_candidates(pattern,&mut budget).unwrap();
    let before=budget.charged();
    let proof=entries.scalar_duplicates(C::SingleEntry).unwrap().next().unwrap();
    for completeness in [K::Complete,K::Incomplete,K::Unavailable] {
        for ambiguity in [A::NonAmbiguous,A::Ambiguous,A::Unavailable] {
            for retained_cut in [false,true] {
                let prior=record(completeness,ambiguity,retained_cut);
                let expected=record(completeness,A::Ambiguous,retained_cut);
                assert_eq!(proof.apply_record_ambiguity(prior),expected);
                let result=entries.record_evidence_with_scalar_duplicates(C::SingleEntry,prior).unwrap();
                assert_eq!(result,expected);
                assert_eq!(proof.apply_record_ambiguity(result),expected); // sticky/idempotent
                assert_eq!(prior,record(completeness,ambiguity,retained_cut));
            }
        }
    }
    assert_eq!(proof.members().map(|m|m.physical_ordinal()).collect::<Vec<_>>(),[0,1]);
    assert_eq!(entries.entries().len(),2);
    assert_eq!(budget.charged(),before);
    let mut replay=Vec::new();doc.write_to(&mut replay).unwrap();assert_eq!(replay,source);
}

/// Interpretations: INT-031, INT-034, INT-039, INT-042, INT-048
#[test]
fn record_ambiguity_blocks_present_and_absent_predicates_and_never_cures_a_cut() {
    let pn_parts=[NamePartPattern::new(b"PN",0).unwrap()];
    let pn=NamePattern::new(Group::G,false,&pn_parts).unwrap();
    let com_parts=[NamePartPattern::new(b"COM",0).unwrap()];
    let com=NamePattern::new(Group::G,false,&com_parts).unwrap();
    let key_source=TmatsDocument::copy_source(b"G\\PN:q;G\\COM:q;").unwrap();
    let pn_key=key_source.raw_items().next().unwrap().match_name(&pn).unwrap().unwrap();
    let com_key=key_source.raw_items().nth(1).unwrap().match_name(&com).unwrap().unwrap();
    let label=AmbiguityAcceptanceLabel::new("caller accepts this record split for this query").unwrap();
    // Literal eligibility row: opt-in works ONLY for a complete uncut body.
    for (source,prior,allow_opt_in) in [
        (&b"G\\PN:equal;G\\PN:equal;"[..],record(K::Complete,A::NonAmbiguous,false),true),
        (&b"G\\PN:equal;G\\PN:equal;"[..],record(K::Complete,A::NonAmbiguous,true),false),
        (&b"G\\PN:equal;G\\PN:equal;"[..],record(K::Incomplete,A::Unavailable,false),false),
        (&b"G\\PN:equal;G\\PN:equal;"[..],record(K::Unavailable,A::Unavailable,false),false),
        (&b"G\\PN:equal;G\\PN:equal;R-1\\"[..],record(K::Complete,A::NonAmbiguous,false),false),
    ] {
        let doc=TmatsDocument::copy_source(source).unwrap();
        let mut budget=ManagedBudget::default();
        let entries=doc.admit_name_candidates(pn,&mut budget).unwrap();
        let updated=entries.record_evidence_with_scalar_duplicates(C::SingleEntry,prior).unwrap();
        assert_eq!(updated,record(prior.completeness,A::Ambiguous,prior.retained_cut));
        for (pattern,key,raw_known) in [(pn,&pn_key,true),(com,&com_key,false)] {
            let query=doc.diagnostic_presence(pattern,key).unwrap();
            assert_eq!(query.summary().unwrap().diagnostic_known_is_specified(),Some(raw_known));
            let strict=query.qualified_summary(updated,P::Strict).unwrap();
            assert_eq!(strict.status(),Q::CannotEvaluate);
            assert_eq!(strict.known_is_specified(),None);
            assert_eq!(strict.known_is_not_specified(),None);
            let opt=query.qualified_summary(updated,P::AcceptAmbiguity(label)).unwrap();
            assert_eq!(opt.known_is_specified(),if allow_opt_in {Some(raw_known)} else {None});
            assert_eq!(opt.accepted_ambiguity_label(),if allow_opt_in {Some(label.as_str())} else {None});
            assert_eq!(opt.record_evidence(),updated);
        }
        assert_eq!(entries.scalar_duplicates(C::SingleEntry).unwrap().next().unwrap().members().count(),2);
        assert_eq!(doc.source_bytes(),source);
    }
}

/// Interpretations: INT-039, INT-048
#[test]
fn no_duplicate_never_certifies_nonambiguous_and_bad_cardinality_still_refuses() {
    let parts=[NamePartPattern::new(b"PN",0).unwrap()];
    let pattern=NamePattern::new(Group::G,false,&parts).unwrap();
    for source in [&b""[..],b"G\\PN:one;",b"G\\P\xffN:bad;",b"G\\P\xffN:bad;G\\PN:one;"] {
        let doc=TmatsDocument::copy_source(source).unwrap();
        let mut budget=ManagedBudget::default();
        let entries=doc.admit_name_candidates(pattern,&mut budget).unwrap();
        let before=budget.charged();
        for completeness in [K::Complete,K::Incomplete,K::Unavailable] {
            for ambiguity in [A::NonAmbiguous,A::Ambiguous,A::Unavailable] {
                for retained_cut in [false,true] {
                    let prior=record(completeness,ambiguity,retained_cut);
                    assert_eq!(entries.record_evidence_with_scalar_duplicates(C::SingleEntry,prior).unwrap(),prior);
                    assert_eq!(entries.record_evidence_with_scalar_duplicates(C::Unreviewed,prior),Err(E::UnreviewedCardinality));
                    assert_eq!(entries.record_evidence_with_scalar_duplicates(C::OrderedCollection,prior),Err(E::OrderedCollection));
                }
            }
        }
        assert_eq!(budget.charged(),before);
        assert_eq!(doc.source_bytes(),source);
    }
}
