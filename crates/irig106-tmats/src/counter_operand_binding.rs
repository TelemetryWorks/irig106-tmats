#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Group, NamePartPattern};
    #[test]
    fn checked_slot_totals_refuse_overflow_and_max_without_enumerating_slots() {
        let sum=[NamePartPattern::new(b"MNF",usize::MAX).unwrap(),NamePartPattern::new(b"N",1).unwrap()];
        let p=NamePattern::new(Group::D,false,&sum).unwrap();
        assert_eq!(CounterOperandBinding::new(p,0,&[]).unwrap_err(),CounterOperandBindingError::IndexArityOverflow);
        let single=[NamePartPattern::new(b"MNF",usize::MAX).unwrap()];
        let p=NamePattern::new(Group::D,true,&single).unwrap();
        assert_eq!(CounterOperandBinding::new(p,0,&[(AsciiIndexPosition::Occurrence,usize::MAX)]).unwrap_err(),CounterOperandBindingError::IndexArityOverflow);
        for (occurrence,arity) in [(false,usize::MAX),(true,usize::MAX-1)] {
            let parts=[NamePartPattern::new(b"N",arity).unwrap()];let p=NamePattern::new(Group::D,occurrence,&parts).unwrap();
            assert_eq!(CounterOperandBinding::new(p,0,&[]).unwrap_err(),CounterOperandBindingError::BindingCountMismatch{expected:usize::MAX,supplied:0});
        }
        println!("counter operand binding pointer_bits={} representable_slot_max={}",usize::BITS,usize::MAX);
    }
}
