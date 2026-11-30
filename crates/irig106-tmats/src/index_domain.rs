//! Mathematical positive-domain observations, not qualified counter validation.
use crate::{DecimalRepresentation, IndexToken, RawDecimalToken, SortedIndexWitnesses};
use std::{cmp::Ordering, fmt, iter::FusedIterator};

/// A malformed positive-domain request, never a field-invalid finding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndexDomainRequestError {
    /// Only DecimalInteger is accepted as the requested mathematical upper bound.
    /// This refuses before cursor construction, including for an empty inventory.
    RepresentationMismatch { actual: DecimalRepresentation },
}

pub(crate) fn require_integer_upper(
    upper: &RawDecimalToken<'_>,
) -> Result<(), IndexDomainRequestError> {
    if upper.representation() != DecimalRepresentation::DecimalInteger {
        return Err(IndexDomainRequestError::RepresentationMismatch {
            actual: upper.representation(),
        });
    }
    Ok(())
}

// 256 < 1000: a b-byte unsigned count fits in at most 3*b decimal digits.
const CARDINALITY_DIGIT_CAPACITY: usize = 3 * std::mem::size_of::<usize>();

fn cardinality_digits(mut count: usize) -> ([u8; CARDINALITY_DIGIT_CAPACITY], usize) {
    let mut buffer = [0; CARDINALITY_DIGIT_CAPACITY];
    let mut start = 0;
    for (position, slot) in buffer.iter_mut().enumerate().rev() {
        // The remainder is 0..=9, so this cast/add cannot narrow or overflow.
        *slot = b'0' + (count % 10) as u8;
        start = position;
        count /= 10;
        if count == 0 {
            break;
        }
    }
    (buffer, start)
}

/// Observed distinct cardinality relative to a supplied mathematical count.
/// Equal is only count equality, never a counter pass, domain/coverage proof,
/// usable operand or qualified record result. Zero/excess identities still count.
/// This Copy metadata owns no sources/witnesses; retain report basis separately.
/// Retained result/control storage remains aggregate caller accounting.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IndexCardinalityComparison {
    observed_count: usize,
    ordering: Ordering,
}
impl IndexCardinalityComparison {
    /// Every observed canonical identity once, including zero and excess.
    pub fn observed_count(self) -> usize {
        self.observed_count
    }
    /// Observed count versus supplied N: Less / Equal / Greater, not pass/fail.
    pub fn ordering(self) -> Ordering {
        self.ordering
    }
    pub(crate) fn from_count(observed_count: usize, upper: &RawDecimalToken<'_>) -> Self {
        let (buffer, start) = cardinality_digits(observed_count);
        let digits = &buffer[start..];
        let ordering = digits
            .len()
            .cmp(&upper.canonical_digits().len())
            .then_with(|| digits.cmp(upper.canonical_digits()));
        Self {
            observed_count,
            ordering,
        }
    }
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

// Shared pure mathematical classification. Callers guard the upper tag first.
pub(crate) fn classify_index_domain(
    index: &IndexToken<'_>,
    upper: &RawDecimalToken<'_>,
) -> IndexDomainRelation {
    if index.canonical_digits().eq(*b"0") {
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
    }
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
    /// Compare every observed canonical identity's distinct count against raw N.
    ///
    /// The DecimalInteger upper-tag guard runs before any counting, even on empty
    /// input. All identities count once, including zero/excess; aliases/repeats
    /// never add identities. Neither largest index nor positive-only count is used.
    /// Equal is not a pass: domain, gaps, usable counter/rule/record/parent scope
    /// and all membership/damage/coverage qualification remain independently required.
    ///
    /// No allocation, ledger mutation, index/upper integer conversion, source sort
    /// or magnitude-sized work. Only the actual source-bounded usize cardinality
    /// is formatted into a fixed stack buffer for canonical digit comparison.
    /// Result metadata borrows no source; caller-retained output/basis still needs
    /// aggregate accounting. INT-055 raw count grammar is not repaired by indices.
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
        require_integer_upper(upper)?;
        Ok(self.groups().filter_map(move |witnesses| {
            // The reviewed chunk_by groups are nonempty and canonically equal.
            let index = witnesses.first()?;
            let relation = classify_index_domain(index, upper);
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
        println!(
            "cardinality pointer_bits={} usize_max_digits={}",
            usize::BITS,
            buffer.len() - start
        );
    }

    #[test]
    fn integer_only_cardinality_comparison_keeps_full_usize_width() {
        for n in [0_u64, 1, 9, 10, 4_294_967_295, 4_294_967_296, 9_999_999_999] {
            let bytes = n.to_string();
            let doc = TmatsDocument::copy_source(bytes.as_bytes()).unwrap();
            let token = doc
                .raw_decimal_token(
                    Span::new(0, bytes.len(), bytes.len()).unwrap(),
                    DecimalRepresentation::DecimalInteger,
                )
                .unwrap()
                .unwrap();
            for count in [0_usize, 1, 9, 10, usize::MAX / 10, usize::MAX] {
                let result = IndexCardinalityComparison::from_count(count, &token);
                assert_eq!(result.observed_count(), count);
                assert_eq!(result.ordering(), (count as u128).cmp(&u128::from(n)));
            }
        }
    }
}
