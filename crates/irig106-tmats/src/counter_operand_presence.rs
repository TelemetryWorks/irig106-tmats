#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AdmittedScopedCounterUnion, AsciiIndexPosition as P, CounterIndexSelection,
        CounterOperandBinding, CounterPropertySet, Group, ManagedBudget, NamePartPattern,
        NamePattern, ProjectionError, TmatsDocument};
    fn fixture(f:impl FnOnce(&AdmittedScopedCounterUnion<'_,'_,'_,'_,'_>,CounterOperandBinding<'_,'static>)){
        let mut budget=ManagedBudget::new(65536);let document=TmatsDocument::admit_source(b"G\\106:24;BROKEN;G\\106:24;",&mut budget).unwrap();
        let members=[NamePartPattern::new(b"WP",4).unwrap()];
        let selection=[CounterIndexSelection::new(NamePattern::new(Group::D,true,&members).unwrap(),&[],P::PartIndex{part:0,index:3}).unwrap()];
        let set=CounterPropertySet::new(Group::D,0,&selection).unwrap();let scoped=document.admit_scoped_counter_union(set,&[],&mut budget).unwrap();
        // G106 API shape only: 106-24R1 Table 9-2 p.9-10, not a counter rule.
        let parts=[NamePartPattern::new(b"106",0).unwrap()];let binding=CounterOperandBinding::new(NamePattern::new(Group::G,false,&parts).unwrap(),0,&[]).unwrap();f(&scoped,binding)
    }
    #[test]
    fn retained_name_refusal_does_not_invoke_the_fresh_reader_or_hide_later_items(){
        fixture(|scoped,binding|{
            let target=ScopedTarget::new(scoped,binding).unwrap();let error=CounterOperandSourceError::Projection(ProjectionError::OutOfBounds);
            let first=scoped.counter_operand_candidates(binding).unwrap().next().unwrap().with_test_read_error(error);
            assert_eq!(assess_with(&first,&target,||panic!("re-read retained error")).unwrap_err(),CounterOperandPresenceError::Name(error));
            assert_eq!(first.physical_ordinal(),0);assert_eq!(first.read().err(),Some(&error));
            let later=scoped.counter_operand_candidates(binding).unwrap().nth(2).unwrap();
            assert_eq!(assess(&later,&target).unwrap(),DiagnosticPresenceEvidence::Exact);
        });
    }
    #[test]
    fn fresh_read_errors_and_disagreement_with_retained_proof_are_typed_not_evidence(){
        fixture(|scoped,binding|{
            let target=ScopedTarget::new(scoped,binding).unwrap();let first=scoped.counter_operand_candidates(binding).unwrap().next().unwrap();
            let error=CounterOperandSourceError::Projection(ProjectionError::OutOfBounds);let mut calls=0;
            assert_eq!(assess_with(&first,&target,||{calls+=1;Err(error)}).unwrap_err(),CounterOperandPresenceError::Name(error));assert_eq!(calls,1);
            let raw=scoped.counter_operand_candidates(binding).unwrap().nth(1).unwrap();
            assert_eq!(assess_with(&first,&target,||Ok(*raw.read().unwrap())).unwrap_err(),CounterOperandPresenceError::Diagnostic(DiagnosticPresenceError::ProofMismatch));
            assert!(matches!(first.read(),Ok(CounterOperandNameRead::Aligned(e))if e.relation()==CounterOperandNameRelation::Exact));
            assert_eq!(assess(&first,&target).unwrap(),DiagnosticPresenceEvidence::Exact);
        });
    }
}
