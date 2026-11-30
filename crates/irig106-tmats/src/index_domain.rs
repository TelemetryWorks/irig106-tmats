//! Mathematical positive-domain observations, not qualified counter validation.
use crate::{DecimalRepresentation, IndexToken, RawDecimalToken, SortedIndexWitnesses};
use std::{fmt, iter::FusedIterator};

/// A malformed positive-domain request, never a field-invalid finding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndexDomainRequestError {
    /// Only DecimalInteger is accepted as the requested mathematical upper bound.
    /// This refuses before cursor construction, including for an empty inventory.
    RepresentationMismatch { actual: DecimalRepresentation },
}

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
    /// coverage. The host must establish those independently. A non-DecimalInteger
    /// tag is a typed request refusal before cursor construction, regardless of
    /// inventory contents; no token is retagged or enum field made Invalid.
    /// Zero/Above groups remain visible; no pass, missing-field or field-Invalid
    /// verdict is produced. Cardinality and gaps stay separate.
    ///
    /// Fresh fused traversal with no allocation, ledger mutation or source
    /// sorting. Work follows supplied witness/token bytes, never numeric
    /// magnitude. Collected results/backing require aggregate host accounting.
    pub fn positive_domain_groups<'q>(
        &self,
        upper: &'q RawDecimalToken<'_>,
    ) -> Result<impl FusedIterator<Item = IndexDomainGroup<'a, 't, 's>> + 'q, IndexDomainRequestError>
    where
        'a: 'q,
    {
        if upper.representation() != DecimalRepresentation::DecimalInteger {
            return Err(IndexDomainRequestError::RepresentationMismatch {
                actual: upper.representation(),
            });
        }
        Ok(self.groups().filter_map(move |witnesses| {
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
        }))
    }
}

#[cfg(test)]
mod cardinality_tests {
    use super::*;
    use crate::{Span, TmatsDocument};

    #[test]
    fn integer_only_cardinality_digits_match_standard_formatting() {
        for count in (0..=10_000_usize).chain([usize::MAX / 10, usize::MAX / 10 + 1, usize::MAX]) {
            let (buffer, start) = cardinality_digits(count);
            assert_eq!(&buffer[start..], count.to_string().as_bytes());
        }
        let (buffer, start) = cardinality_digits(usize::MAX);
        println!("cardinality pointer_bits={} usize_max_digits={}", usize::BITS, buffer.len() - start);
    }

    #[test]
    fn integer_only_cardinality_comparison_keeps_full_usize_width() {
        for n in [0_u64, 1, 9, 10, 4_294_967_295, 4_294_967_296, 9_999_999_999] {
            let bytes = n.to_string();
            let doc = TmatsDocument::copy_source(bytes.as_bytes()).unwrap();
            let token = doc.raw_decimal_token(Span::new(0, bytes.len(), bytes.len()).unwrap(), DecimalRepresentation::DecimalInteger).unwrap().unwrap();
            for count in [0_usize, 1, 9, 10, usize::MAX / 10, usize::MAX] {
                let result = IndexCardinalityComparison::from_count(count, &token);
                assert_eq!(result.observed_count(), count);
                assert_eq!(result.ordering(), (count as u128).cmp(&u128::from(n)));
            }
        }
    }
}
