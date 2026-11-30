//! Mathematical count/domain views borrowing the admitted structural union.
use crate::{
    AdmittedCounterPropertyUnion, CounterUnionGroup, IndexCardinalityComparison,
    IndexDomainRelation, IndexDomainRequestError, RawDecimalToken,
    index_domain::{classify_index_domain, require_integer_upper},
};
use std::{fmt, iter::FusedIterator};

/// One mathematical domain relation with EVERY original physical/property witness.
/// Not a field finding, usable counter, reviewed member rule or coverage verdict.
/// Borrows only the immutable union; it need not retain the supplied upper token.
/// Retained views/control and backing still require aggregate managed accounting.
pub struct CounterUnionDomainGroup<'i, 'd, 'm> {
    group: CounterUnionGroup<'i, 'd, 'm>,
    relation: IndexDomainRelation,
}
impl<'i, 'd, 'm> CounterUnionDomainGroup<'i, 'd, 'm> {
    /// Complete original group: no representative replaces its contributors.
    pub fn group(&self) -> &CounterUnionGroup<'i, 'd, 'm> {
        &self.group
    }
    pub(crate) fn into_group(self) -> CounterUnionGroup<'i, 'd, 'm> {
        self.group
    }
    /// Mathematical 1..=N relation only. Zero is outside even when N=0.
    pub fn relation(&self) -> IndexDomainRelation {
        self.relation
    }
}
impl fmt::Debug for CounterUnionDomainGroup<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterUnionDomainGroup")
            .field("relation", &self.relation)
            .field("group", &self.group)
            .finish()
    }
}
impl<'d, 'm> AdmittedCounterPropertyUnion<'d, '_, '_, 'm> {
    /// Count every structural canonical governed identity once across properties,
    /// including zero/excess. Aliases/repeats retain every witness but add no count.
    /// No membership completeness, usable counter, record eligibility or pass.
    /// Fresh traversal only: no allocation, source sorting or ledger mutation.
    pub fn distinct_count(&self) -> usize {
        self.identity_groups().count()
    }

    /// Compare the distinct structural count with supplied mathematical raw N.
    /// Refuse non-DecimalInteger BEFORE counting, including for an empty union.
    /// Only the actual usize count is formatted in the shared full-width stack
    /// buffer; no index or upper conversion, allocation or magnitude-sized work.
    /// Equal never substitutes for domain/gaps or damage/coverage qualification.
    ///
    /// A foreign or equal token supplies a mathematical operand only; no original
    /// tuple, same-record/rule/basis/effective-counter authority is established.
    /// Source values/warnings/coordinates and every unindexed assessment remain
    /// unchanged. This Copy metadata is not a bound validation report. Retained
    /// output, source and metadata remain in the aggregate managed domain.
    pub fn compare_distinct_count(
        &self,
        upper: &RawDecimalToken<'_>,
    ) -> Result<IndexCardinalityComparison, IndexDomainRequestError> {
        require_integer_upper(upper)?;
        Ok(IndexCardinalityComparison::from_count(
            self.distinct_count(),
            upper,
        ))
    }

    /// Classify ALL structural identity groups against mathematical 1..=N, keeping
    /// every physical/property witness, zero/excess and original source order
    /// within each group. No value, duplicate or unindexed uncertainty is erased.
    /// Refuse non-DecimalInteger before cursor construction, even for empty/N=0.
    /// The upper is raw INT-055 data, never repaired using projected index syntax.
    ///
    /// Fresh fused borrowed traversal with no allocation, ledger change, second
    /// token array or source sort. Work follows supplied members/digits, never N's
    /// magnitude. Results borrow only the immutable union; the cursor borrows N.
    /// N's locations refer to its own source, never authenticated counter origins
    /// in this union. This supplies no effective operand, record/basis/rule/scope
    /// binding, coverage, semantic absent/false or pass. Gaps remain independent.
    /// Retained views/control and borrowed backing need aggregate accounting.
    pub fn positive_domain_groups<'i, 'q>(
        &'i self,
        upper: &'q RawDecimalToken<'_>,
    ) -> Result<
        impl FusedIterator<Item = CounterUnionDomainGroup<'i, 'd, 'm>> + 'q,
        IndexDomainRequestError,
    >
    where
        'i: 'q,
    {
        require_integer_upper(upper)?;
        Ok(self.identity_groups().map(move |group| {
            let relation = classify_index_domain(group.identity(), upper);
            CounterUnionDomainGroup { group, relation }
        }))
    }
}
