#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AdmittedScopedCounterUnion, AsciiIndexPosition as P, CounterIndexSelection,
        CounterOperandBinding, CounterPropertySet, Group, ManagedBudget, NamePartPattern,
        NamePattern, ProjectionError, TmatsDocument};
    #[test]
    fn every_counter_overflow_preserves_the_entire_prior_state_on_both_widths(){
        for (field,category) in [(0,Category::Layout),(1,Category::Exact(LocalCategory::Accepted)),(2,Category::Compatible),(3,Category::Analysis),(4,Category::Excluded),(5,Category::Layout),(6,Category::Exact(LocalCategory::Accepted)),(7,Category::Exact(LocalCategory::Unavailable)),(8,Category::Exact(LocalCategory::Invalid))]{
            let mut counts=CounterOperandDiagnosticCounts::zero();
            *match field{0=>&mut counts.scanned,1=>&mut counts.exact,2=>&mut counts.compatible,3=>&mut counts.analysis,4=>&mut counts.excluded,5=>&mut counts.layout,6=>&mut counts.accepted,7=>&mut counts.unavailable,8=>&mut counts.invalid,_=>unreachable!()}=usize::MAX;
            let before=counts;assert_eq!(counts.record(category),Err(CounterOperandSummaryError::CountOverflow));assert_eq!(counts,before,"counter {field}");
        }
        let mut counts=CounterOperandDiagnosticCounts::zero();counts.scanned=usize::MAX-1;counts.record(Category::Layout).unwrap();assert_eq!(counts.scanned,usize::MAX);assert_eq!(counts.layout,1);
        println!("operand summary pointer_bits={} overflow_fields=9",usize::BITS);
    }
    #[test]
    fn synthetic_status_combinations_keep_residual_uncertainty_and_every_local_category(){
        for exact in 0..=3{for compatible in 0..=2{for analysis in 0..=2{for excluded in 0..=1{for layout in 0..=1{
            let mut c=CounterOperandDiagnosticCounts::zero();for i in 0..exact{c.record(Category::Exact(match i{0=>LocalCategory::Accepted,1=>LocalCategory::Unavailable,_=>LocalCategory::Invalid})).unwrap();}
            for _ in 0..compatible{c.record(Category::Compatible).unwrap();}for _ in 0..analysis{c.record(Category::Analysis).unwrap();}for _ in 0..excluded{c.record(Category::Excluded).unwrap();}for _ in 0..layout{c.record(Category::Layout).unwrap();}
            let expected=if exact>0{DiagnosticPresenceStatus::Present}else if compatible>0{DiagnosticPresenceStatus::CannotEvaluate}else if analysis>0{DiagnosticPresenceStatus::AnalysisRequired}else{DiagnosticPresenceStatus::Absent};
            assert_eq!(c.status(),expected);assert_eq!(c.scanned,exact+compatible+analysis+excluded+layout);assert_eq!((c.compatible,c.analysis),(compatible,analysis));assert_eq!(c.accepted+c.unavailable+c.invalid,c.exact);
        }}}}}
    }
    fn fixture(f:impl FnOnce(&AdmittedCounterOperandCandidates<'_,'_,'_,'_>)){
        let mut budget=ManagedBudget::new(65536);let document=TmatsDocument::admit_source(b"G\\106:24;BROKEN;G\\106:24;",&mut budget).unwrap();
        let members=[NamePartPattern::new(b"WP",4).unwrap()];let selections=[CounterIndexSelection::new(NamePattern::new(Group::D,true,&members).unwrap(),&[],P::PartIndex{part:0,index:3}).unwrap()];
        let set=CounterPropertySet::new(Group::D,0,&selections).unwrap();let scoped=document.admit_scoped_counter_union(set,&[],&mut budget).unwrap();
        // G106 local-range API shape only: 106-24R1 Table 9-2 p.9-10.
        let parts=[NamePartPattern::new(b"106",0).unwrap()];let binding=CounterOperandBinding::new(NamePattern::new(Group::G,false,&parts).unwrap(),0,&[]).unwrap();let inventory=scoped.admit_counter_operand_candidates(binding,&mut budget).unwrap();f(&inventory)
    }
    #[test]
    fn late_errors_and_local_gate_disagreement_withhold_the_whole_summary(){
        let error=CounterOperandSummaryError::Presence{physical_ordinal:2,error:crate::CounterOperandPresenceError::Name(CounterOperandSourceError::Projection(ProjectionError::OutOfBounds))};
        for prefix in [vec![Category::Exact(LocalCategory::Accepted)],vec![Category::Exact(LocalCategory::Accepted),Category::Exact(LocalCategory::Accepted)],vec![Category::Exact(LocalCategory::Invalid)]]{
            assert_eq!(reduce(prefix.into_iter().map(Ok).chain(std::iter::once(Err(error)))).unwrap_err(),error);
        }
        fixture(|inventory|{
            let range=DecimalRange::new(0,99).unwrap();let mut items=inventory.diagnostic_presence_items().unwrap();
            let first=items.next().unwrap();let candidate=first.candidate();let first=observe_with(first,range,||candidate.read_decimal_local(range));assert_eq!(classify(&first).unwrap(),Category::Exact(LocalCategory::Accepted));
            let raw=items.next().unwrap();let raw=observe_with(raw,range,||panic!("local read on non-exact"));assert!(raw.local_read().is_none());assert_eq!(classify(&raw).unwrap(),Category::Analysis);
            let last=observe_with(items.next().unwrap(),range,||Err(CounterOperandLocalError::MissingValueSpan));
            let expected=CounterOperandSummaryError::Local{physical_ordinal:2,error:CounterOperandLocalError::MissingValueSpan};assert_eq!(reduce([classify(&first),classify(&raw),classify(&last)].into_iter()).unwrap_err(),expected);
            let p=inventory.diagnostic_presence_items().unwrap().next().unwrap();let name=*p.candidate().read().unwrap();let mismatch=observe_with(p,range,||Ok(CounterOperandLocalRead::NotExact(name)));
            assert_eq!(classify(&mismatch),Err(CounterOperandSummaryError::ProofMismatch{physical_ordinal:0}));
            let p=inventory.diagnostic_presence_items().unwrap().next().unwrap();let candidate=p.candidate();let mut missing=observe_with(p,range,||candidate.read_decimal_local(range));missing.local=None;
            assert_eq!(classify(&missing),Err(CounterOperandSummaryError::ProofMismatch{physical_ordinal:0}));
        });
    }
}
