//! Atomic document capacity admission; no assembler/core-owner inventory here.

use crate::{BudgetExhausted, FramedRegion, FramedRegions, ManagedBudget, TmatsDocument};
use std::collections::TryReserveError;
use std::mem::size_of;

/// Whether a budget refusal occurred before construction or on actual capacity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdmissionPhase {
    Preflight,
    ActualCapacity,
}

/// Operational failure; no partial document, source mutation or finality claim.
#[derive(Debug)]
pub enum DocumentAdmissionError {
    BudgetExhausted {
        phase: AdmissionPhase,
        limit: usize,
        charged: usize,
        /// None means the charge could not be represented, never zero charge.
        requested: Option<usize>,
        source_len: usize,
        region_count: usize,
        overflowed: bool,
    },
    Allocation(TryReserveError),
}

fn refusal(
    error: BudgetExhausted,
    phase: AdmissionPhase,
    source_len: usize,
    region_count: usize,
) -> DocumentAdmissionError {
    DocumentAdmissionError::BudgetExhausted {
        phase,
        limit: error.limit(),
        charged: error.charged(),
        requested: Some(error.requested()),
        source_len,
        region_count,
        overflowed: error.overflowed(),
    }
}

fn planned_charge(source_len: usize, region_count: usize) -> Option<usize> {
    source_len
        .checked_add(region_count.checked_mul(size_of::<FramedRegion>())?)?
        .checked_add(size_of::<TmatsDocument>())
}

impl TmatsDocument {
    /// Admit one entire raw document against the shared managed-capacity ledger.
    ///
    /// Count regions and reserve source/metadata/inline charges before building.
    /// Reconcile actual Vec capacities before publishing; any failure drops the
    /// private build and restores the ledger exactly. Input remains caller-owned
    /// and unchanged for explicit retry; no prefix, buffering or retry occurs.
    /// This does not validate TMATS, terminate runs or implement Q22 by itself.
    ///
    /// Hold one external synchronization guard for this entire call when threads
    /// share a ledger. A document stays charged after return: only after actual
    /// release may the owner call try_release with storage_inventory().managed_document_bytes().
    /// Dropping one Arc reference or transferring channels is not proof of relief.
    /// No automatic refund is attached; copy_source remains an unbudgeted API.
    /// Allocator overhead/temporary capacity uncertainty is not an RSS bound.
    pub fn admit_source(
        source: &[u8],
        budget: &mut ManagedBudget,
    ) -> Result<Self, DocumentAdmissionError> {
        admit_with_builder(source, budget, Self::copy_source_counted)
    }
}

pub(crate) fn admit_with_builder(
    source: &[u8],
    budget: &mut ManagedBudget,
    build: impl FnOnce(&[u8], usize) -> Result<TmatsDocument, TryReserveError>,
) -> Result<TmatsDocument, DocumentAdmissionError> {
    let region_count = FramedRegions::new(source).count();
    admit_counted_with_builder(source, budget, region_count, build)
}

// Module-private factoring, not an API for caller-supplied cardinalities.
// Production always supplies the measured count above; only cfg(test) calls
// this helper with synthetic counts to exercise the real refusal wiring.
fn admit_counted_with_builder(
    source: &[u8],
    budget: &mut ManagedBudget,
    region_count: usize,
    build: impl FnOnce(&[u8], usize) -> Result<TmatsDocument, TryReserveError>,
) -> Result<TmatsDocument, DocumentAdmissionError> {
    let source_len = source.len();
    let overflow = |phase, (limit, charged)| DocumentAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        source_len,
        region_count,
        overflowed: true,
    };
    let planned = planned_charge(source_len, region_count).ok_or_else(|| {
        overflow(
            AdmissionPhase::Preflight,
            (budget.limit(), budget.charged()),
        )
    })?;
    let reservation = budget
        .reserve(planned)
        .map_err(|error| refusal(error, AdmissionPhase::Preflight, source_len, region_count))?;
    let document = build(source, region_count).map_err(DocumentAdmissionError::Allocation)?;
    let actual = document
        .storage_inventory()
        .managed_document_bytes()
        .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    reservation.commit(actual).map_err(|error| {
        refusal(
            error,
            AdmissionPhase::ActualCapacity,
            source_len,
            region_count,
        )
    })?;
    Ok(document)
}

#[cfg(test)]
mod tests {
    use super::{
        AdmissionPhase, DocumentAdmissionError, admit_counted_with_builder, planned_charge,
    };
    use crate::{FramedRegion, ManagedBudget, TmatsDocument};
    use std::cell::Cell;
    use std::mem::size_of;
    #[test]
    fn planned_charge_overflow_is_explicit_without_large_allocations() {
        assert_eq!(planned_charge(usize::MAX, 0), None);
        assert_eq!(planned_charge(0, usize::MAX), None);
    }

    #[test]
    fn planned_overflow_wiring_refuses_before_build() {
        // Synthetic cardinality only. The callback deliberately ignores it and
        // would build ONLY the tiny real source if the preflight guard broke.
        let near_max = usize::MAX / size_of::<FramedRegion>();
        let tiny = [b';'; size_of::<FramedRegion>() + 1];
        for (source, count) in [
            (&b";"[..], near_max + 1), // metadata multiplication overflow
            (&tiny[..], near_max),     // source plus metadata overflow
            (&b";"[..], near_max),     // inline-header addition overflow
        ] {
            let called = Cell::new(false);
            let mut budget = ManagedBudget::new(4096);
            budget.try_add(7).unwrap();
            let result = admit_counted_with_builder(source, &mut budget, count, |source, _| {
                called.set(true);
                TmatsDocument::copy_source(source)
            });
            match result.unwrap_err() {
                DocumentAdmissionError::BudgetExhausted {
                    phase,
                    limit,
                    charged,
                    requested,
                    source_len,
                    region_count,
                    overflowed,
                } => {
                    assert_eq!(phase, AdmissionPhase::Preflight);
                    assert_eq!(
                        (limit, charged, requested, overflowed),
                        (4096, 7, None, true)
                    );
                    assert_eq!((source_len, region_count), (source.len(), count));
                }
                other => panic!("unexpected refusal: {other:?}"),
            }
            assert!(!called.get());
            assert_eq!((budget.limit(), budget.charged()), (4096, 7));
            assert!(source.iter().all(|&byte| byte == b';'));
        }
        println!(
            "pointer_bits={} region_bytes={} injected_cases=3",
            usize::BITS,
            size_of::<FramedRegion>()
        );
    }
}
