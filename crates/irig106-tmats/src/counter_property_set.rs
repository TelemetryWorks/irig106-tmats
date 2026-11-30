//! Borrowed property metadata restrictions, not a source union or reviewed rule.
use crate::{CounterIndexSelection, Group, NamePattern};
use std::fmt;

/// Unsupported metadata request, never Invalid TMATS or a field/data verdict.
/// Property ordinals identify the original supplied slice, not registry IDs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterPropertySetError {
    EmptyProperties,
    PropertyGroupMismatch {
        property: usize,
        expected: Group,
        actual: Group,
    },
    PropertyParentArityMismatch {
        property: usize,
        expected: usize,
        supplied: usize,
    },
    FamilyOverlap {
        first: usize,
        second: usize,
    },
}

/// A nonempty borrowed property slice with one explicit group/logical arity and
/// pairwise distinct whole literal families. No allocation, sorting or repair.
///
/// These are the reviewed #200 API-support restrictions, not standard validity
/// or proof of semantic role agreement, metadata review/freshness, an exhaustive
/// member rule, same-record/basis binding, usable N, coverage or counter pass.
/// No source items are scanned, associated or grouped. Source/metadata/retained
/// control still need aggregate memory-A accounting; this is not admission.
#[derive(Clone, Copy)]
pub struct CounterPropertySet<'s, 'p, 'm> {
    group: Group,
    parent_arity: usize,
    properties: &'s [CounterIndexSelection<'p, 'm>],
}
impl<'s, 'p, 'm> CounterPropertySet<'s, 'p, 'm> {
    /// Validate metadata independently of source, query tokens or ledger state.
    /// Empty first; then each property's group followed by parent arity in slice
    /// order; only then compare family pairs in lexicographic ordinal order.
    /// Selections already checked syntactic position existence. Roles and parent
    /// ordering are preserved, never inferred from first/last slots/properties.
    /// Work follows actual property/part/literal slices, not numeric slot arities.
    /// No document is present: marker/query guards belong to later source APIs.
    pub fn new(
        group: Group,
        parent_arity: usize,
        properties: &'s [CounterIndexSelection<'p, 'm>],
    ) -> Result<Self, CounterPropertySetError> {
        if properties.is_empty() {
            return Err(CounterPropertySetError::EmptyProperties);
        }
        for (property, selection) in properties.iter().enumerate() {
            let actual = selection.pattern().group();
            if actual != group {
                return Err(CounterPropertySetError::PropertyGroupMismatch {
                    property,
                    expected: group,
                    actual,
                });
            }
            let supplied = selection.parent_positions().len();
            if supplied != parent_arity {
                return Err(CounterPropertySetError::PropertyParentArityMismatch {
                    property,
                    expected: parent_arity,
                    supplied,
                });
            }
        }
        for (first, left) in properties.iter().enumerate() {
            for (second, right) in properties.iter().enumerate().skip(first + 1) {
                if same_literal_path(left.pattern(), right.pattern()) {
                    return Err(CounterPropertySetError::FamilyOverlap { first, second });
                }
            }
        }
        Ok(Self {
            group,
            parent_arity,
            properties,
        })
    }
    pub fn group(&self) -> Group {
        self.group
    }
    pub fn parent_arity(&self) -> usize {
        self.parent_arity
    }
    /// Complete original selection slice with all parent/governed roles intact.
    /// This borrows the caller's metadata and does not authenticate its review.
    pub fn properties(&self) -> &'s [CounterIndexSelection<'p, 'm>] {
        self.properties
    }
}
// Common group was proved for EVERY property before this phase. Families use
// ordered whole literal parts, deliberately ignoring occurrence/slot arities and
// role mappings; no fixed-width index conversion or prefix/flattened comparison.
fn same_literal_path(left: NamePattern<'_>, right: NamePattern<'_>) -> bool {
    let left = left.diagnostic_parts();
    let right = right.diagnostic_parts();
    left.len() == right.len()
        && left.iter().zip(right).all(|(a, b)| {
            a.diagnostic_literal()
                .eq_ignore_ascii_case(b.diagnostic_literal())
        })
}
impl fmt::Debug for CounterPropertySet<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterPropertySet")
            .field("group", &self.group)
            .field("parent_arity", &self.parent_arity)
            .field("property_count", &self.properties.len())
            .finish_non_exhaustive()
    }
}
