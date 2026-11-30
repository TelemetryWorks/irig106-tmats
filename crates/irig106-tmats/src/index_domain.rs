//! Mathematical positive-domain observations, not qualified counter validation.
use crate::{IndexToken, RawDecimalToken, SortedIndexWitnesses};
use std::{fmt, iter::FusedIterator};

/// Relation to the supplied mathematical positive domain 1..=N only.
/// No variant certifies a usable counter, reviewed membership or coverage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndexDomainRelation {
    /// Canonical zero remains observed evidence, outside every positive domain.
    Zero,
    /// Positive identity at or below the supplied numeric upper bound.
    Within,
    /// Positive identity above the supplied numeric upper bound.
    Above,
}

/// Every supplied occurrence of one identity, with its mathematical relation.
/// This is not a field finding or counter result. It borrows the witness array
/// only; the scalar relation retains neither the upper token nor its source.
/// Collecting these fixed-size views remains aggregate caller retention.
pub struct IndexDomainGroup<'a, 't, 's> {
    witnesses: &'a [&'t IndexToken<'s>],
    relation: IndexDomainRelation,
}
impl<'a, 't, 's> IndexDomainGroup<'a, 't, 's> {
    /// Every original supplied occurrence, alias and repeated pointer in order.
    pub fn witnesses(&self) -> &'a [&'t IndexToken<'s>] {
        self.witnesses
    }
    /// Mathematical relation only, never a qualified field/counter verdict.
    pub fn relation(&self) -> IndexDomainRelation {
        self.relation
    }
}
impl fmt::Debug for IndexDomainGroup<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IndexDomainGroup")
            .field("relation", &self.relation)
            .field("witness_count", &self.witnesses.len())
            .finish()
    }
}
impl<'a, 't, 's> SortedIndexWitnesses<'a, 't, 's> {
    /// Classify every observed identity against a supplied mathematical 1..=N.
    ///
    /// INT-038 indices remain arbitrary-length projected canonical digits; the
    /// upper token retains INT-055 raw-field grammar. No INDEX is converted to
    /// an integer or used to repair a counter's bytes. Compare digit length then
    /// lexical digits. Zero is always outside, including for N=0.
    ///
    /// Neither the token/tag nor this relation proves a usable counter, valid N,
    /// applicability, reviewed definition/record/parent binding or membership
    /// coverage. The host must establish those independently. This reads digits
    /// only; it does not infer/change the representation tag or interpret an enum
    /// code as a counter. Zero/Above groups remain visible; no pass, missing-field
    /// or field-Invalid verdict is produced. Cardinality and gaps stay separate.
    ///
    /// Fresh fused traversal with no allocation, ledger mutation or source
    /// sorting. Work follows supplied witness/token bytes, never numeric
    /// magnitude. Collected results/backing require aggregate host accounting.
    pub fn positive_domain_groups<'q>(
        &'q self,
        upper: &'q RawDecimalToken<'_>,
    ) -> impl FusedIterator<Item = IndexDomainGroup<'a, 't, 's>> + 'q {
        self.groups().filter_map(move |witnesses| {
            // The reviewed chunk_by groups are nonempty and canonically equal.
            let index = witnesses.first()?;
            let relation = if index.canonical_digits().eq(*b"0") {
                IndexDomainRelation::Zero
            } else if index
                .canonical_digits()
                .count()
                .cmp(&upper.canonical_digits().len())
                .then_with(|| {
                    index
                        .canonical_digits()
                        .cmp(upper.canonical_digits().iter().copied())
                })
                .is_gt()
            {
                IndexDomainRelation::Above
            } else {
                IndexDomainRelation::Within
            };
            Some(IndexDomainGroup {
                witnesses,
                relation,
            })
        })
    }
}
