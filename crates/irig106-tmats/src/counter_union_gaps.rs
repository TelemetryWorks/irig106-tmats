//! Compact mathematical gaps retaining original physical/property neighbours.
use crate::{
    AdmittedCounterPropertyUnion, CounterUnionGroup, IndexDomainRelation, IndexDomainRequestError,
    RawDecimalToken,
    positive_index_gaps::{Boundary, bounds_are_empty},
};
use std::{fmt, iter::FusedIterator};

/// One inclusive mathematical hole in 1..=N, with every original neighbour witness.
/// None denotes a domain edge, never an invented field. Endpoints are synthetic
/// canonical digits, not observed tokens or source spans. This view does not
/// establish usable N, same-record/rule/basis/scope binding, coverage or pass.
/// Fixed borrowed controls only; collected output/backing needs aggregate charging.
pub struct CounterUnionGap<'q, 'd, 'm> {
    before: Option<CounterUnionGroup<'q, 'd, 'm>>,
    after: Option<CounterUnionGroup<'q, 'd, 'm>>,
    lower: Boundary<'q, 'd>,
    upper: Boundary<'q, 'd>,
}
impl<'q, 'd, 'm> CounterUnionGap<'q, 'd, 'm> {
    /// Complete preceding Within group; None at the mathematical lower edge.
    pub fn before_group(&self) -> Option<&CounterUnionGroup<'q, 'd, 'm>> {
        self.before.as_ref()
    }
    /// Complete following Within group; None at the mathematical upper edge.
    pub fn after_group(&self) -> Option<&CounterUnionGroup<'q, 'd, 'm>> {
        self.after.as_ref()
    }
    /// Fresh canonical inclusive lower digits, never a new source token.
    pub fn lower_digits(&self) -> impl FusedIterator<Item = u8> + '_ {
        self.lower.digits()
    }
    /// Fresh canonical inclusive upper digits, never a fabricated source span.
    pub fn upper_digits(&self) -> impl FusedIterator<Item = u8> + '_ {
        self.upper.digits()
    }
}
impl fmt::Debug for CounterUnionGap<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterUnionGap").finish_non_exhaustive()
    }
}
impl<'d, 'm> AdmittedCounterPropertyUnion<'d, '_, '_, 'm> {
    /// Fresh compact inclusive missing intervals within mathematical 1..=N.
    /// Only Within groups act as neighbours; zero/excess remain independently
    /// visible. All physical/property contributors of each neighbour survive.
    /// No Within group yields `[1,N]` for positive N; N=0 yields no intervals.
    ///
    /// Uses the DecimalInteger guard before cursor construction, even empty/N=0.
    /// Raw N (including foreign-source N) stays only a mathematical operand; this
    /// grants no effective-counter, record/rule/basis/scope authority. Empty output
    /// is not pass, semantic absence or coverage; cardinality/domain and retained
    /// unknown/unassigned/unfinished/error evidence remain independent.
    ///
    /// Fused borrowed controls only: no allocation, extra reference array/index,
    /// payload copy, sorting, integer conversion or ledger mutation. Work follows
    /// supplied witnesses/digits and compact intervals, never missing magnitude.
    /// Retained output/control and borrowed backing stay in the aggregate budget.
    pub fn positive_domain_gaps<'q>(
        &'q self,
        upper: &'q RawDecimalToken<'_>,
    ) -> Result<impl FusedIterator<Item = CounterUnionGap<'q, 'd, 'm>> + 'q, IndexDomainRequestError>
    {
        let left = self.positive_domain_groups(upper)?;
        let right = self.positive_domain_groups(upper)?;
        let before = std::iter::once(None).chain(
            left.filter(|g| g.relation() == IndexDomainRelation::Within)
                .map(|g| Some(g.into_group())),
        );
        let after = right
            .filter(|g| g.relation() == IndexDomainRelation::Within)
            .map(|g| Some(g.into_group()))
            .chain(std::iter::once(None));
        Ok(before.zip(after).filter_map(move |(before, after)| {
            let lower = match before.as_ref() {
                Some(group) => Boundary::Successor(group.identity()),
                None => Boundary::Fixed(b"1"),
            };
            let upper = match after.as_ref() {
                Some(group) => Boundary::Predecessor(group.identity()),
                None => Boundary::Fixed(upper.canonical_digits()),
            };
            (!bounds_are_empty(lower, upper)).then_some(CounterUnionGap {
                before,
                after,
                lower,
                upper,
            })
        }))
    }
}
