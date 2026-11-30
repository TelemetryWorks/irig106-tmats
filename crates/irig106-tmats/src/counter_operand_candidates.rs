#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AsciiIndexPosition as P, CounterIndexSelection, CounterPropertySet, Group, ManagedBudget, NamePartPattern, NamePattern, Span};
    fn fixture(f:impl FnOnce(AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>,CounterOperandBinding<'_, 'static>,&mut ManagedBudget)) {
        let mut budget=ManagedBudget::new(65536);let doc=TmatsDocument::admit_source(b"G\\106:24;G\\106:24;",&mut budget).unwrap();
        let member=[NamePartPattern::new(b"WP",4).unwrap()];let selections=[CounterIndexSelection::new(NamePattern::new(Group::D,true,&member).unwrap(),&[],P::PartIndex{part:0,index:3}).unwrap()];
        let set=CounterPropertySet::new(Group::D,0,&selections).unwrap();let owner=doc.admit_scoped_counter_union(set,&[],&mut budget).unwrap();
        let parts=[NamePartPattern::new(b"106",0).unwrap()];let binding=CounterOperandBinding::new(NamePattern::new(Group::G,false,&parts).unwrap(),0,&[]).unwrap();
        f(owner,binding,&mut budget)
    }
    #[test]
    fn defensive_per_item_errors_keep_original_location_and_do_not_stop_later_items() {
        fixture(|owner,binding,budget| {
            let charge=budget.charged();let mut calls=0;
            let mut cursor=scan(owner.document(),owner.union().physical_items(),owner.requested_parents(),binding,|item| {
                calls+=1;if calls==1 {Err(CounterOperandSourceError::Projection(ProjectionError::OutOfBounds))}else{read_name(item,binding,owner.requested_parents())}
            });
            let first=cursor.next().unwrap();assert_eq!(first.physical_ordinal(),0);assert!(std::ptr::eq(first.physical_item(),&owner.union().physical_items()[0]));
            assert_eq!(first.read().err(),Some(&CounterOperandSourceError::Projection(ProjectionError::OutOfBounds)));
            assert_eq!(first.physical_item().raw_item().region().raw_span(),Span::new(0,9,18).unwrap());
            let second=cursor.next().unwrap();assert_eq!(second.physical_ordinal(),1);
            let CounterOperandNameRead::Aligned(e)=second.read().unwrap() else {panic!()};assert_eq!(e.relation(),CounterOperandNameRelation::Exact);
            assert!(cursor.next().is_none());assert!(cursor.next().is_none());drop(cursor);assert_eq!(calls,2);
            assert_eq!(owner.counter_operand_candidates(binding).unwrap().count(),2);assert_eq!(budget.charged(),charge);
        });
    }
    #[test]
    fn marker_guard_wiring_precedes_query_check_and_empty_iteration() {
        for marker in [b"\xef\xbb\xbf".as_slice(),b"\xff\xfe",b"\xfe\xff",b"\0\0\xfe\xff"] {
            fixture(|owner,binding,budget| {
                let marked=TmatsDocument::copy_source(marker).unwrap();let bad=owner.with_test_document(&marked);
                for arity in [0,1] {
                    let b=CounterOperandBinding::new(binding.pattern(),arity,&[]).unwrap();
                    let e=bad.counter_operand_candidates(b).err().unwrap();
                    let CounterOperandSourceError::Projection(ProjectionError::UnsupportedLeadingMarker(m))=e else {panic!("marker must precede arity")};
                    assert_eq!(m.span(),Span::new(0,marker.len(),marker.len()).unwrap());
                }
                assert!(budget.charged()>0);
            });
        }
    }
    #[test]
    fn short_extra_unmapped_and_error_slots_never_fabricate_an_exact_name() {
        let doc=TmatsDocument::copy_source(b"D-1\\MNF\\N-1-1-1:v;").unwrap();let item=doc.raw_items().next().unwrap();
        let parts=[NamePartPattern::new(b"MNF",0).unwrap(),NamePartPattern::new(b"N",3).unwrap()];let pattern=NamePattern::new(Group::D,true,&parts).unwrap();
        let mappings=[(P::Occurrence,0),(P::PartIndex{part:1,index:0},1),(P::PartIndex{part:1,index:1},2),(P::PartIndex{part:1,index:2},3)];
        let binding=CounterOperandBinding::new(pattern,4,&mappings).unwrap();
        let qdoc=TmatsDocument::copy_source(b"1").unwrap();let q=qdoc.index_token(Span::new(0,1,1).unwrap()).unwrap().unwrap();let requested=[&q;4];
        let slots=|| {let AsciiIndexRead::Aligned(s)=item.aligned_ascii_indices(&pattern).unwrap() else{panic!()};s};
        assert!(matches!(read_slots(binding,&requested,slots().take(3)),Err(CounterOperandSourceError::InconsistentSlots)));
        assert!(matches!(read_slots(binding,&requested,slots().chain(slots().take(1))),Err(CounterOperandSourceError::InconsistentSlots)));
        let other=TmatsDocument::copy_source(b"R-1\\TK1-1-1-1:v;").unwrap();let pp=[NamePartPattern::new(b"TK1",3).unwrap()]; // API-only synthetic shape.
        let p=NamePattern::new(Group::R,true,&pp).unwrap();let AsciiIndexRead::Aligned(unmapped)=other.raw_items().next().unwrap().aligned_ascii_indices(&p).unwrap() else{panic!()};
        assert!(matches!(read_slots(binding,&requested,unmapped),Err(CounterOperandSourceError::InconsistentSlots)));
        let error=ProjectionError::NonAsciiByte(Span::new(5,1,doc.source_bytes().len()).unwrap());
        assert_eq!(read_slots(binding,&requested,std::iter::once(Err(error))).unwrap_err(),CounterOperandSourceError::Projection(error));
    }
}
