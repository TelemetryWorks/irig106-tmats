//! Complete explicit counter-name slot/query mapping; metadata only.
use crate::{AsciiIndexPosition, NamePattern, counter_indices::declared};
use std::fmt;

/// Invalid or unsupported metadata request, never a TMATS Invalid finding.
/// Order: complete checked arity; all pair position/query checks; lexicographic
/// duplicate-position pairs; complete binding count. Source guards are separate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterOperandBindingError {
    IndexArityOverflow,
    UndeclaredPosition {
        mapping: usize,
        position: AsciiIndexPosition,
    },
    QueryIndexOutOfBounds {
        mapping: usize,
        query_index: usize,
        logical_parent_arity: usize,
    },
    DuplicatePosition {
        first: usize,
        second: usize,
        position: AsciiIndexPosition,
    },
    BindingCountMismatch {
        expected: usize,
        supplied: usize,
    },
}

/// Borrowed complete counter-name mapping to an explicit logical query arity.
/// Each declared syntactic counter slot occurs exactly once. Logical query
/// positions may repeat or remain unused; no semantic role/bijection is inferred.
/// The original NamePattern and mapping slice/order remain intact. Success does
/// not authenticate a reviewed counter/member rule, basis or source, activate a
/// definition, create a field/key or supply a usable count, default or pass.
///
/// No allocation or ledger mutation. Work follows actual parts/mappings, never
/// a represented arity/index value; duplicate checking is quadratic in supplied
/// mappings. Retained control/metadata/backing needs aggregate caller accounting.
/// The next source API must separately guard its document and actual query length.
#[derive(Clone, Copy)]
pub struct CounterOperandBinding<'p, 'b> {
    pattern: NamePattern<'p>,
    logical_parent_arity: usize,
    mappings: &'b [(AsciiIndexPosition, usize)],
}
impl<'p, 'b> CounterOperandBinding<'p, 'b> {
    pub fn new(
        pattern: NamePattern<'p>,
        logical_parent_arity: usize,
        mappings: &'b [(AsciiIndexPosition, usize)],
    ) -> Result<Self, CounterOperandBindingError> {
        use CounterOperandBindingError as E;
        let expected = pattern
            .index_binding_count()
            .and_then(|n| n.checked_add(usize::from(pattern.has_occurrence())))
            .ok_or(E::IndexArityOverflow)?;
        for (mapping, &(position, query_index)) in mappings.iter().enumerate() {
            if !declared(&pattern, position) {
                return Err(E::UndeclaredPosition { mapping, position });
            }
            if query_index >= logical_parent_arity {
                return Err(E::QueryIndexOutOfBounds {
                    mapping,
                    query_index,
                    logical_parent_arity,
                });
            }
        }
        for first in 0..mappings.len() {
            for second in first + 1..mappings.len() {
                if mappings[first].0 == mappings[second].0 {
                    return Err(E::DuplicatePosition {
                        first,
                        second,
                        position: mappings[first].0,
                    });
                }
            }
        }
        // Distinct declared positions + equal cardinality proves full coverage;
        // do not enumerate hypothetical slots up to a metadata arity.
        if mappings.len() != expected {
            return Err(E::BindingCountMismatch {
                expected,
                supplied: mappings.len(),
            });
        }
        Ok(Self {
            pattern,
            logical_parent_arity,
            mappings,
        })
    }
    /// Original explicit pattern, not review or actual counter-role authority.
    pub fn pattern(&self) -> NamePattern<'p> {
        self.pattern
    }
    pub fn logical_parent_arity(&self) -> usize {
        self.logical_parent_arity
    }
    /// Original ordered (counter position, logical query index) pairs.
    pub fn mappings(&self) -> &'b [(AsciiIndexPosition, usize)] {
        self.mappings
    }
}
impl fmt::Debug for CounterOperandBinding<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterOperandBinding")
            .field("group", &self.pattern.group())
            .field("logical_parent_arity", &self.logical_parent_arity)
            .field("mapping_count", &self.mappings.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Group, NamePartPattern};
    #[test]
    fn checked_slot_totals_refuse_overflow_and_max_without_enumerating_slots() {
        let sum = [
            NamePartPattern::new(b"MNF", usize::MAX).unwrap(),
            NamePartPattern::new(b"N", 1).unwrap(),
        ];
        let p = NamePattern::new(Group::D, false, &sum).unwrap();
        assert_eq!(
            CounterOperandBinding::new(p, 0, &[]).unwrap_err(),
            CounterOperandBindingError::IndexArityOverflow
        );
        let single = [NamePartPattern::new(b"MNF", usize::MAX).unwrap()];
        let p = NamePattern::new(Group::D, true, &single).unwrap();
        assert_eq!(
            CounterOperandBinding::new(p, 0, &[(AsciiIndexPosition::Occurrence, usize::MAX)])
                .unwrap_err(),
            CounterOperandBindingError::IndexArityOverflow
        );
        for (occurrence, arity) in [(false, usize::MAX), (true, usize::MAX - 1)] {
            let parts = [NamePartPattern::new(b"N", arity).unwrap()];
            let p = NamePattern::new(Group::D, occurrence, &parts).unwrap();
            assert_eq!(
                CounterOperandBinding::new(p, 0, &[]).unwrap_err(),
                CounterOperandBindingError::BindingCountMismatch {
                    expected: usize::MAX,
                    supplied: 0
                }
            );
        }
        println!(
            "counter operand binding pointer_bits={} representable_slot_max={}",
            usize::BITS,
            usize::MAX
        );
    }
}
