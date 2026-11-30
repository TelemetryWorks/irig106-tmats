#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AsciiIndexPosition as P, CounterIndexSelection, CounterPropertySet, Group, NamePartPattern, NamePattern, ProjectionError};
    fn fixture(f:impl FnOnce(AdmittedScopedCounterUnion<'_,'_,'_,'_,'_>,CounterOperandBinding<'_,'static>)) {
        let mut source_budget=ManagedBudget::new(65536);
        let document=TmatsDocument::admit_source(b"G\\106:24;G\\106:24;",&mut source_budget).unwrap();
        let parts=[NamePartPattern::new(b"WP",4).unwrap()];
        let selections=[CounterIndexSelection::new(NamePattern::new(Group::D,true,&parts).unwrap(),&[],P::PartIndex{part:0,index:3}).unwrap()];
        let set=CounterPropertySet::new(Group::D,0,&selections).unwrap();
        let scoped=document.admit_scoped_counter_union(set,&[],&mut source_budget).unwrap();
        let target=[NamePartPattern::new(b"106",0).unwrap()];
        let binding=CounterOperandBinding::new(NamePattern::new(Group::G,false,&target).unwrap(),0,&[]).unwrap();
        f(scoped,binding)
    }
    // Builder tests isolate a synthetic prior ledger debit of seven bytes.
    // Public integration tests charge source, tuple, scope and output together.
    fn ledger(limit:usize)->ManagedBudget {let mut b=ManagedBudget::new(limit);b.try_add(7).unwrap();b}
    #[test]
    fn preflight_requires_each_component_and_checked_layout_before_building() {
        fixture(|scoped,binding|{
            let inline=size_of::<AdmittedCounterOperandCandidates<'_,'_,'_,'_>>();
            let slots=2*size_of::<CounterOperandCandidate<'_,'_,'_,'_>>();
            for allowance in [inline,slots] {
                let mut budget=ledger(7+allowance);
                assert!(matches!(admit_with_builder(&scoped,binding,2,&mut budget,|_|panic!("unfunded builder")),Err(CounterOperandAdmissionError::BudgetExhausted{phase:AdmissionPhase::Preflight,charged:7,requested:Some(n),overflowed:false,..})if n==inline+slots));
                assert_eq!(budget.charged(),7);
            }
            let mut budget=ledger(usize::MAX);
            let count=usize::MAX/size_of::<CounterOperandCandidate<'_,'_,'_,'_>>()+1;
            assert!(matches!(admit_with_builder(&scoped,binding,count,&mut budget,|_|panic!("overflow builder")),Err(CounterOperandAdmissionError::BudgetExhausted{phase:AdmissionPhase::Preflight,charged:7,requested:None,overflowed:true,..})));
            assert_eq!(budget.charged(),7);
            assert_eq!(charge_parts(usize::MAX,2,0),None);
            assert_eq!(charge_parts(1,usize::MAX,1),None);
            assert_eq!(charge_parts(1,usize::MAX-1,1),Some(usize::MAX));
            assert_eq!(charge_parts(0,usize::MAX,inline),Some(inline));
            println!("operand retention pointer_bits={} overflow_cases=2",usize::BITS);
        });
    }
    #[test]
    fn private_allocation_short_excess_short_capacity_and_request_errors_roll_back() {
        fixture(|scoped,binding|{
            let mut budget=ledger(65536);
            let e=admit_with_builder(&scoped,binding,2,&mut budget,|n|build_entries(n,scoped.counter_operand_candidates(binding).unwrap(),usize::MAX)).unwrap_err();
            let CounterOperandAdmissionError::Allocation(e)=e else{panic!("reserve error")};
            let reference=Vec::<CounterOperandCandidate<'_,'_,'_,'_>>::new().try_reserve_exact(usize::MAX).unwrap_err();assert_eq!(e.to_string(),reference.to_string());assert_eq!(budget.charged(),7);
            for count in [0,1]{
                assert!(matches!(admit_with_builder(&scoped,binding,count,&mut budget,|n|{
                    let scan=scoped.counter_operand_candidates(binding).unwrap().take(n+1).chain(std::iter::from_fn(||panic!("past first excess")));
                    build_entries(n,scan,n)
                }),Err(CounterOperandAdmissionError::InconsistentBuild)));assert_eq!(budget.charged(),7);
            }
            for reserve in [0,1]{
                assert!(matches!(admit_with_builder(&scoped,binding,2,&mut budget,|n|build_entries(n,scoped.counter_operand_candidates(binding).unwrap(),reserve)),Err(CounterOperandAdmissionError::InconsistentBuild)));assert_eq!(budget.charged(),7);
            }
            assert!(matches!(admit_with_builder(&scoped,binding,2,&mut budget,|n|build_entries(n,scoped.counter_operand_candidates(binding).unwrap().take(1),n)),Err(CounterOperandAdmissionError::InconsistentBuild)));assert_eq!(budget.charged(),7);
            let error=CounterOperandSourceError::Projection(ProjectionError::OutOfBounds);
            assert!(matches!(admit_with_builder(&scoped,binding,2,&mut budget,|_|Err(CounterOperandAdmissionError::Request(error))),Err(CounterOperandAdmissionError::Request(e))if e==error));assert_eq!(budget.charged(),7);
        });
    }
    #[test]
    fn spare_slot_capacity_refuses_then_retry_reconciles_and_release_is_explicit() {
        fixture(|scoped,binding|{
            let mut budget=ledger(7+charge(2).unwrap());
            assert!(matches!(admit_with_builder(&scoped,binding,2,&mut budget,|n|build_entries(n,scoped.counter_operand_candidates(binding).unwrap(),9)),Err(CounterOperandAdmissionError::BudgetExhausted{phase:AdmissionPhase::ActualCapacity,charged:7,requested:Some(n),overflowed:false,..})if n==charge(9).unwrap()));assert_eq!(budget.charged(),7);
            budget.try_set_limit(7+charge(9).unwrap()).unwrap();
            let owner=admit_with_builder(&scoped,binding,2,&mut budget,|n|build_entries(n,scoped.counter_operand_candidates(binding).unwrap(),9)).unwrap();
            assert_eq!(owner.entries().len(),2);assert_eq!(owner.entry_capacity(),9);assert_eq!(owner.managed_bytes(),charge(9));assert_eq!(budget.charged(),7+charge(9).unwrap());
            let bytes=owner.managed_bytes().unwrap();drop(owner);assert_eq!(budget.charged(),7+bytes);budget.try_release(bytes).unwrap();assert_eq!(budget.charged(),7);
        });
    }
    #[test]
    fn equal_bytes_foreign_owner_and_foreign_binding_backing_refuse_before_publication() {
        fixture(|scoped,binding|{
            let mut budget=ledger(65536);
            let other=TmatsDocument::copy_source(scoped.document().source_bytes()).unwrap();let mut other_budget=ManagedBudget::new(65536);
            let foreign=other.admit_scoped_counter_union(scoped.union().property_set(),scoped.requested_parents(),&mut other_budget).unwrap();
            assert!(matches!(admit_with_builder(&scoped,binding,2,&mut budget,|n|build_entries(n,foreign.counter_operand_candidates(binding).unwrap(),n)),Err(CounterOperandAdmissionError::InconsistentBuild)));assert_eq!(budget.charged(),7);
            let parts=[NamePartPattern::new(b"106",0).unwrap()];let other_binding=CounterOperandBinding::new(NamePattern::new(Group::G,false,&parts).unwrap(),0,&[]).unwrap();
            assert!(matches!(admit_with_builder(&scoped,binding,2,&mut budget,|n|build_entries(n,scoped.counter_operand_candidates(other_binding).unwrap(),n)),Err(CounterOperandAdmissionError::InconsistentBuild)));assert_eq!(budget.charged(),7);
        });
    }
    #[test]
    fn defensive_error_entries_remain_located_and_do_not_hide_later_candidates() {
        fixture(|scoped,binding|{
            let mut budget=ledger(65536);let error=CounterOperandSourceError::Projection(ProjectionError::OutOfBounds);
            let owner=admit_with_builder(&scoped,binding,2,&mut budget,|n|{
                let scan=scoped.counter_operand_candidates(binding).unwrap().enumerate().map(|(i,entry)|if i==0{entry.with_test_read_error(error)}else{entry});build_entries(n,scan,n)
            }).unwrap();
            assert_eq!(owner.entries()[0].read().err(),Some(&error));assert_eq!(owner.entries()[0].physical_ordinal(),0);
            assert!(std::ptr::eq(owner.entries()[0].physical_item(),&scoped.union().physical_items()[0]));
            assert!(matches!(owner.entries()[1].read(),Ok(crate::CounterOperandNameRead::Aligned(e))if e.relation()==crate::CounterOperandNameRelation::Exact));
            assert_eq!(budget.charged(),7+owner.managed_bytes().unwrap());
        });
    }
    #[test]
    fn defensive_marked_owner_is_refused_before_arity_and_budget_debit() {
        fixture(|scoped,binding|{
            let marked=TmatsDocument::copy_source(b"\xef\xbb\xbf").unwrap();let bad=scoped.with_test_document(&marked);
            let mut budget=ledger(7);
            let wrong_arity=CounterOperandBinding::new(binding.pattern(),1,&[]).unwrap();
            assert!(matches!(bad.admit_counter_operand_candidates(wrong_arity,&mut budget),Err(CounterOperandAdmissionError::Request(CounterOperandSourceError::Projection(ProjectionError::UnsupportedLeadingMarker(_))))));assert_eq!(budget.charged(),7);
        });
    }
}
