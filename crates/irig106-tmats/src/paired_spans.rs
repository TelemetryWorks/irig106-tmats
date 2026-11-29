//! Metadata admission only: borrowed backing owners and Q22 are not accounted here.
use crate::{BudgetExhausted, Format1Data, Format1DataError, ManagedBudget};
use std::{collections::TryReserveError, fmt, mem::size_of};

/// Operational list-admission failure; no prefix is published or buffered.
#[derive(Debug)]
pub enum SpanListAdmissionError {
    BudgetExhausted(BudgetExhausted),
    CapacityOverflow,
    Allocation(TryReserveError),
    /// The factory did not repeat the measured span count.
    SpanCountChanged,
}

/// An owned span-reference list paired with borrowed host evidence/source identity.
///
/// ADR-0036 / L3-CLI-006: the host supplies correctly associated DATA and opaque
/// core evidence (including facts/PacketInfo) alongside source identity. Nothing
/// is cloned, reinterpreted or added to core's types. This generic primitive does
/// not prove that the host supplied the correct association or implement a core
/// adapter, routing, joining, backing-owner retention or Q22 progress accounting.
///
/// Only owned vector capacity and inline metadata are charged. Borrowed DATA,
/// evidence and identity remain externally owned and need separate verified
/// accounting in the aggregate retention domain. No RSS bound follows.
pub struct PairedDataSpans<'a, E: ?Sized, S: ?Sized> {
    spans: Vec<&'a [u8]>,
    evidence: &'a E,
    source_identity: &'a S,
}

impl<'a, E: ?Sized, S: ?Sized> PairedDataSpans<'a, E, S> {
    /// Count, reserve, privately collect and reconcile actual list capacity.
    ///
    /// `data` must repeat the same slices in the same order (e.g.
    /// `|| packet.data_spans()`). Count mismatch refuses; byte/source identity is
    /// the host's contract, not authenticated here. Allocation and all refusals
    /// restore the prior ledger charge. Hold an external shared-ledger lock for
    /// this entire call. There is no automatic buffering/retry or run termination.
    ///
    /// After actual release, explicitly release `metadata_bytes()` from the
    /// ledger; Drop does not refund. Borrowed-owner release is a separate matter.
    pub fn admit<I: Iterator<Item = &'a [u8]>>(
        data: impl Fn() -> I,
        evidence: &'a E,
        source_identity: &'a S,
        budget: &mut ManagedBudget,
    ) -> Result<Self, SpanListAdmissionError> {
        let count = data()
            .try_fold(0usize, |n, _| n.checked_add(1))
            .ok_or(SpanListAdmissionError::CapacityOverflow)?;
        Self::admit_with_builder(count, evidence, source_identity, budget, |count| {
            let mut spans = Vec::new();
            spans
                .try_reserve_exact(count)
                .map_err(SpanListAdmissionError::Allocation)?;
            for span in data() {
                if spans.len() == count {
                    return Err(SpanListAdmissionError::SpanCountChanged);
                }
                spans.push(span);
            }
            Ok(spans)
        })
    }

    fn admit_with_builder(
        count: usize,
        evidence: &'a E,
        source_identity: &'a S,
        budget: &mut ManagedBudget,
        build: impl FnOnce(usize) -> Result<Vec<&'a [u8]>, SpanListAdmissionError>,
    ) -> Result<Self, SpanListAdmissionError> {
        let planned = Self::charge(count).ok_or(SpanListAdmissionError::CapacityOverflow)?;
        let reservation = budget
            .reserve(planned)
            .map_err(SpanListAdmissionError::BudgetExhausted)?;
        let spans = build(count)?;
        if spans.len() != count {
            return Err(SpanListAdmissionError::SpanCountChanged);
        }
        let actual =
            Self::charge(spans.capacity()).ok_or(SpanListAdmissionError::CapacityOverflow)?;
        reservation
            .commit(actual)
            .map_err(SpanListAdmissionError::BudgetExhausted)?;
        Ok(Self {
            spans,
            evidence,
            source_identity,
        })
    }

    fn charge(capacity: usize) -> Option<usize> {
        capacity
            .checked_mul(size_of::<&[u8]>())?
            .checked_add(size_of::<Self>())
    }

    /// Original span order/multiplicity, including empty spans; no payload copy.
    pub fn spans(&self) -> &[&'a [u8]] {
        &self.spans
    }
    /// The same host-supplied facts/integrity bundle, never upgraded or decoded.
    pub fn evidence(&self) -> &'a E {
        self.evidence
    }
    /// The same host-supplied recording/source identity, never inferred.
    pub fn source_identity(&self) -> &'a S {
        self.source_identity
    }
    pub fn span_capacity(&self) -> usize {
        self.spans.capacity()
    }
    /// Owned metadata charge only; excludes externally owned payload/evidence.
    pub fn metadata_bytes(&self) -> usize {
        // Admission checked this exact immutable capacity; no mutating API exists.
        Self::charge(self.spans.capacity()).expect("admitted metadata capacity")
    }
    /// Slice only already routed Format-1 DATA; no type/trust/completeness claim.
    pub fn format1_data(&self) -> Result<Format1Data<'_>, Format1DataError> {
        Format1Data::new(&self.spans)
    }
}

impl<E: ?Sized, S: ?Sized> fmt::Debug for PairedDataSpans<'_, E, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PairedDataSpans")
            .field("span_count", &self.spans.len())
            .field("span_capacity", &self.spans.capacity())
            .field("metadata_bytes", &self.metadata_bytes())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn allocation_and_actual_capacity_failures_roll_back() {
        let mut budget = ManagedBudget::default();
        budget.try_add(7).unwrap();
        let allocation_error = Vec::<u8>::new().try_reserve(usize::MAX).unwrap_err();
        assert!(matches!(
            PairedDataSpans::admit_with_builder(1, &(), &(), &mut budget, |_| Err(
                SpanListAdmissionError::Allocation(allocation_error)
            )),
            Err(SpanListAdmissionError::Allocation(_))
        ));
        assert_eq!(budget.charged(), 7);
        let planned = PairedDataSpans::<(), ()>::charge(1).unwrap();
        budget.try_set_limit(7 + planned).unwrap();
        let build = |_| {
            let mut spans: Vec<&[u8]> = Vec::new();
            spans.try_reserve_exact(8).unwrap();
            spans.push(b"x");
            Ok(spans)
        };
        let error =
            PairedDataSpans::admit_with_builder(1, &(), &(), &mut budget, build).unwrap_err();
        assert!(matches!(error, SpanListAdmissionError::BudgetExhausted(_)));
        assert_eq!(budget.charged(), 7);
        budget.try_set_limit(1024).unwrap();
        let list = PairedDataSpans::admit_with_builder(1, &(), &(), &mut budget, build).unwrap();
        assert_eq!(budget.charged(), 7 + list.metadata_bytes());
        assert!(list.span_capacity() >= 8);
    }
    #[test]
    fn capacity_overflow_refuses_before_builder() {
        let called = Cell::new(false);
        let mut budget = ManagedBudget::default();
        budget.try_add(7).unwrap();
        assert!(matches!(
            PairedDataSpans::admit_with_builder(usize::MAX, &(), &(), &mut budget, |_| {
                called.set(true);
                Ok(Vec::new())
            }),
            Err(SpanListAdmissionError::CapacityOverflow)
        ));
        assert!(!called.get());
        assert_eq!(budget.charged(), 7);
    }
}
