//! Owner setup copy A: owned text only, with no source/packet lifetime.
use crate::{AdmissionPhase, BudgetExhausted, Format1Data, ManagedBudget};
use std::{collections::TryReserveError, fmt, mem::size_of};

/// One admitted CSDW-stripped text copy from already routed Format-1 DATA.
///
/// Owner setup copy A (2026-11-29), ADR-0036: keep current-packet borrows only
/// while copying; this result retains no span list, source reference or core
/// block owner. Chapter 11 section 11.2.7.2 / Figure 11-34 p. 11-50 supplies
/// the existing four-byte prefix boundary through Format1Data, not a new reader.
/// This primitive does not join runs, qualify text, interpret CSDW fields or
/// carry packet facts/provenance. The concrete adapter must retain owned source
/// mappings/evidence separately without keeping core blocks alive.
///
/// Drop does not refund. After actual release, explicitly release the reported
/// managed_fragment_bytes from the same ledger. Borrowed input/backing remains
/// caller-owned during this operation. No RSS bound or full Q22 adapter proof.
pub struct OwnedSetupFragment {
    csdw: [u8; 4],
    text: Vec<u8>,
}
impl OwnedSetupFragment {
    /// Reserve before copying, then reconcile actual owned capacity atomically.
    ///
    /// All byte values, including markers/controls, are copied unchanged from
    /// Format1Data::text_spans. Only its one prefix is excluded. A refusal drops
    /// the private buffer and restores prior charge; it buffers no packet and
    /// terminates no run. Explicit retry needs source still available/reacquired.
    /// Hold one external shared-ledger lock for this entire transaction.
    pub fn admit(
        data: &Format1Data<'_>,
        budget: &mut ManagedBudget,
    ) -> Result<Self, SetupFragmentAdmissionError> {
        admit_with_builder(budget, data.csdw_bytes(), data.text_len(), || {
            copy_text(data, data.text_len())
        })
    }
    pub(crate) fn copy_unadmitted(data: &Format1Data<'_>) -> Result<Self, TryReserveError> {
        Ok(Self {
            csdw: data.csdw_bytes(),
            text: copy_text(data, data.text_len())?,
        })
    }
    pub fn text_bytes(&self) -> &[u8] {
        &self.text
    }
    /// Original scalar prefix bytes, not an edition/layout/completeness verdict.
    pub fn csdw_bytes(&self) -> [u8; 4] {
        self.csdw
    }
    pub fn storage_inventory(&self) -> SetupFragmentStorage {
        SetupFragmentStorage {
            text_len: self.text.len(),
            text_capacity: self.text.capacity(),
        }
    }
}
impl fmt::Debug for OwnedSetupFragment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnedSetupFragment")
            .field("text_len", &self.text.len())
            .field("text_capacity", &self.text.capacity())
            .finish_non_exhaustive()
    }
}
/// Actual managed retention; allocator-private overhead remains uncertainty.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupFragmentStorage {
    text_len: usize,
    text_capacity: usize,
}
impl SetupFragmentStorage {
    pub fn text_len(self) -> usize {
        self.text_len
    }
    pub fn text_capacity(self) -> usize {
        self.text_capacity
    }
    pub fn managed_fragment_bytes(self) -> Option<usize> {
        charge(self.text_capacity)
    }
}
/// Operational refusal, never malformed text, EOF, completeness or governance.
#[derive(Debug)]
pub enum SetupFragmentAdmissionError {
    Allocation(TryReserveError),
    BudgetExhausted {
        phase: AdmissionPhase,
        limit: usize,
        charged: usize,
        requested: Option<usize>,
        overflowed: bool,
    },
    InconsistentBuild,
}
fn refusal(error: BudgetExhausted, phase: AdmissionPhase) -> SetupFragmentAdmissionError {
    SetupFragmentAdmissionError::BudgetExhausted {
        phase,
        limit: error.limit(),
        charged: error.charged(),
        requested: Some(error.requested()),
        overflowed: error.overflowed(),
    }
}
fn overflow(
    phase: AdmissionPhase,
    (limit, charged): (usize, usize),
) -> SetupFragmentAdmissionError {
    SetupFragmentAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
fn charge(capacity: usize) -> Option<usize> {
    capacity.checked_add(size_of::<OwnedSetupFragment>())
}
// Private production allocation site; unit tests inject an overflowing request,
// never a fabricated huge source. Production always requests data.text_len().
fn copy_text(data: &Format1Data<'_>, request: usize) -> Result<Vec<u8>, TryReserveError> {
    let mut text = Vec::new();
    text.try_reserve_exact(request)?;
    // Format1Data checked the total length, and its immutable pieces total
    // text_len exactly. No extend can exceed the production reservation.
    for piece in data.text_spans() {
        crate::work_counter::input(piece.len());
        text.extend_from_slice(piece);
    }
    Ok(text)
}
fn admit_with_builder(
    budget: &mut ManagedBudget,
    csdw: [u8; 4],
    text_len: usize,
    build: impl FnOnce() -> Result<Vec<u8>, TryReserveError>,
) -> Result<OwnedSetupFragment, SetupFragmentAdmissionError> {
    let planned = charge(text_len).ok_or_else(|| {
        overflow(
            AdmissionPhase::Preflight,
            (budget.limit(), budget.charged()),
        )
    })?;
    let reservation = budget
        .reserve(planned)
        .map_err(|error| refusal(error, AdmissionPhase::Preflight))?;
    let text = build().map_err(SetupFragmentAdmissionError::Allocation)?;
    if text.len() != text_len {
        return Err(SetupFragmentAdmissionError::InconsistentBuild);
    }
    let actual = charge(text.capacity())
        .ok_or_else(|| overflow(AdmissionPhase::ActualCapacity, reservation.before_state()))?;
    reservation
        .commit(actual)
        .map_err(|error| refusal(error, AdmissionPhase::ActualCapacity))?;
    Ok(OwnedSetupFragment { csdw, text })
}

#[cfg(test)]
mod tests {
    use super::*;
    // Test-only sibling-module seam: spare owned text capacity without changing
    // the production exact-copy path or the public fragment API.
    impl OwnedSetupFragment {
        pub(crate) fn from_test_text(text: Vec<u8>) -> Self {
            Self {
                csdw: [1, 2, 3, 4],
                text,
            }
        }
    }
    #[test]
    fn preflight_overflow_and_limit_refuse_before_copy() {
        let mut budget = ManagedBudget::new(usize::MAX);
        budget.try_add(7).unwrap();
        for len in [usize::MAX, usize::MAX - size_of::<OwnedSetupFragment>() + 1] {
            assert!(matches!(
                admit_with_builder(&mut budget, [0; 4], len, || panic!("copy before preflight")),
                Err(SetupFragmentAdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                })
            ));
            assert_eq!(budget.charged(), 7);
        }
        let needed = charge(1).unwrap();
        budget.try_set_limit(7 + needed - 1).unwrap();
        assert!(
            matches!(admit_with_builder(&mut budget,[0;4],1,||panic!("copy despite limit")),Err(SetupFragmentAdmissionError::BudgetExhausted{charged:7,requested:Some(n),..}) if n==needed)
        );
        assert_eq!(budget.charged(), 7);
        assert_eq!(
            SetupFragmentStorage {
                text_len: 0,
                text_capacity: usize::MAX
            }
            .managed_fragment_bytes(),
            None
        );
        println!(
            "pointer_bits={} owned_fragment_inline={}",
            usize::BITS,
            size_of::<OwnedSetupFragment>()
        );
    }
    #[test]
    fn real_reserve_failure_and_inconsistent_build_restore_prior_charge() {
        let spans: &[&[u8]] = &[b"\0\0\0\0X:;"];
        let data = Format1Data::new(spans).unwrap();
        let mut budget = ManagedBudget::new(usize::MAX);
        budget.try_add(7).unwrap();
        let error = admit_with_builder(&mut budget, data.csdw_bytes(), data.text_len(), || {
            copy_text(&data, usize::MAX)
        })
        .unwrap_err();
        match error {
            SetupFragmentAdmissionError::Allocation(cause) => {
                let expected = Vec::<u8>::new().try_reserve_exact(usize::MAX).unwrap_err();
                assert_eq!(cause.to_string(), expected.to_string());
            }
            other => panic!("unexpected error {other:?}"),
        }
        assert_eq!(budget.charged(), 7);
        assert!(matches!(
            admit_with_builder(&mut budget, [0; 4], 1, || Ok(Vec::new())),
            Err(SetupFragmentAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
        assert_eq!(
            data.text_spans().flatten().copied().collect::<Vec<_>>(),
            b"X:;"
        );
    }
    #[test]
    fn actual_capacity_overshoot_refuses_then_retry_reconciles_once() {
        let build = || {
            let mut text = Vec::new();
            text.try_reserve_exact(8)?;
            text.extend_from_slice(b"X:;");
            Ok(text)
        };
        let actual = charge(8).unwrap();
        let planned = charge(3).unwrap();
        let mut budget = ManagedBudget::new(7 + planned);
        budget.try_add(7).unwrap();
        assert!(
            matches!(admit_with_builder(&mut budget,[1,2,3,4],3,build),Err(SetupFragmentAdmissionError::BudgetExhausted{phase:AdmissionPhase::ActualCapacity,charged:7,requested:Some(n),..}) if n==actual)
        );
        assert_eq!(budget.charged(), 7);
        budget.try_set_limit(7 + actual).unwrap();
        let fragment = admit_with_builder(&mut budget, [1, 2, 3, 4], 3, build).unwrap();
        assert_eq!(fragment.storage_inventory().text_capacity(), 8);
        assert_eq!(
            fragment.storage_inventory().managed_fragment_bytes(),
            Some(actual)
        );
        assert_eq!(budget.charged(), 7 + actual);
        assert_eq!(fragment.text_bytes(), b"X:;");
        drop(fragment);
        assert_eq!(budget.charged(), 7 + actual);
        budget.try_release(actual).unwrap();
        assert_eq!(budget.charged(), 7);
    }
}
