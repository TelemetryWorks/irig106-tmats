//! Explicit fragment retention, not channel dispatch or an IRIG join decision.
use crate::{AdmissionPhase, BudgetExhausted, Format1Data, ManagedBudget, OwnedSetupFragment};
use std::{collections::TryReserveError, fmt, mem::size_of};

/// Ordered owned setup copies, admitted through one caller-shared ledger.
///
/// ADR-0036 setup copy A (2026-11-29): each append copies only the current
/// Format1Data text, retaining no packet/source lifetime or core owner. Existing
/// text buffers are moved, never copied or coalesced. The caller must separately
/// apply approved INT-011/045/048 joining and retain owned provenance/evidence;
/// this collection does not choose channels, boundaries, completeness or governance.
/// There is no packet-facts/provenance support yet.
///
/// Use the SAME aggregate ledger for every operation and other retained channels.
/// Hold one external shared-ledger lock for the whole call. Drop does not refund:
/// after actual release, explicitly release managed_bytes() from that ledger.
/// Allocator-private overhead stays uncertainty outside memory A, not RSS.
pub struct OwnedSetupFragments {
    fragments: Vec<OwnedSetupFragment>,
    text_len: usize,
}
impl OwnedSetupFragments {
    // For an enclosing owner that has already charged its COMPLETE inline size.
    // The embedded collection header is counted there; no backing allocation.
    pub(crate) fn empty_embedded() -> Self {
        Self {
            fragments: Vec::new(),
            text_len: 0,
        }
    }
    /// Charge inline control state; an empty vector has no backing allocation.
    pub fn admit_empty(budget: &mut ManagedBudget) -> Result<Self, SetupFragmentsAdmissionError> {
        budget
            .try_add(size_of::<Self>())
            .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
        Ok(Self {
            fragments: Vec::new(),
            text_len: 0,
        })
    }
    /// Append atomically; refusal leaves bytes, pointers, capacities and ledger unchanged.
    ///
    /// Growth allocates a private replacement slot vector before moving old
    /// headers. Both old and new slot capacities are charged while simultaneously
    /// live; the old backing is retired only after successful reconciliation.
    /// Text capacity is charged once; embedded fragment headers belong to slots.
    /// No refused packet is buffered. Retry is explicit with source still available.
    /// Exact slot growth is deliberately unoptimized; no throughput claim.
    pub fn try_append(
        &mut self,
        data: &Format1Data<'_>,
        budget: &mut ManagedBudget,
    ) -> Result<(), SetupFragmentsAdmissionError> {
        self.append_with(data.text_len(), budget, |requested_slots| {
            let mut slots = Vec::new();
            if let Some(n) = requested_slots {
                slots.try_reserve_exact(n)?;
            }
            let fragment = OwnedSetupFragment::copy_unadmitted(data)?;
            Ok((slots, fragment))
        })
    }
    pub fn fragments(&self) -> &[OwnedSetupFragment] {
        &self.fragments
    }
    pub fn fragment_capacity(&self) -> usize {
        self.fragments.capacity()
    }
    pub fn text_len(&self) -> usize {
        self.text_len
    }
    /// Logical text pieces in append order, including present-empty fragments.
    pub fn text_spans(&self) -> impl Iterator<Item = &[u8]> {
        self.fragments.iter().map(OwnedSetupFragment::text_bytes)
    }
    /// Inline collection + slot CAPACITY + text CAPACITIES, not double-counted headers.
    pub fn managed_bytes(&self) -> Option<usize> {
        let mut total = size_of::<Self>().checked_add(slot_bytes(self.fragments.capacity())?)?;
        for fragment in &self.fragments {
            total = total.checked_add(fragment.storage_inventory().text_capacity())?;
        }
        Some(total)
    }
    fn append_with(
        &mut self,
        text_len: usize,
        budget: &mut ManagedBudget,
        build: impl FnOnce(
            Option<usize>,
        )
            -> Result<(Vec<OwnedSetupFragment>, OwnedSetupFragment), TryReserveError>,
    ) -> Result<(), SetupFragmentsAdmissionError> {
        let before = (budget.limit(), budget.charged());
        let new_len = self
            .text_len
            .checked_add(text_len)
            .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
        let count = self
            .fragments
            .len()
            .checked_add(1)
            .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
        let grow = count > self.fragments.capacity();
        let requested_slots = if grow {
            Some(count.max(self.fragments.capacity()))
        } else {
            None
        };
        let planned = append_charge(text_len, requested_slots.unwrap_or(0))
            .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
        let reservation = budget
            .reserve(planned)
            .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
        let (mut slots, fragment) =
            build(requested_slots).map_err(SetupFragmentsAdmissionError::Allocation)?;
        if !slots.is_empty()
            || fragment.text_bytes().len() != text_len
            || (grow && slots.capacity() < count)
            || (!grow && slots.capacity() != 0)
        {
            return Err(SetupFragmentsAdmissionError::InconsistentBuild);
        }
        let actual_peak = append_charge(
            fragment.storage_inventory().text_capacity(),
            slots.capacity(),
        )
        .ok_or_else(|| overflow(before, AdmissionPhase::ActualCapacity))?;
        // Check overlap BEFORE subtracting retired old slots: final-fit alone is insufficient.
        reservation
            .check_actual(actual_peak)
            .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
        let retired = if grow {
            slot_bytes(self.fragments.capacity())
                .ok_or_else(|| overflow(before, AdmissionPhase::ActualCapacity))?
        } else {
            0
        };
        let final_add = actual_peak
            .checked_sub(retired)
            .ok_or(SetupFragmentsAdmissionError::InconsistentBuild)?;
        reservation
            .commit(final_add)
            .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
        // No fallible operation remains. Capacity proves these moves/pushes cannot grow.
        if grow {
            slots.append(&mut self.fragments);
            slots.push(fragment);
            self.fragments = slots; // retire old backing, never the moved text buffers
        } else {
            self.fragments.push(fragment);
        }
        self.text_len = new_len;
        Ok(())
    }
}
impl fmt::Debug for OwnedSetupFragments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnedSetupFragments")
            .field("fragment_count", &self.fragments.len())
            .field("text_len", &self.text_len)
            .field("managed_bytes", &self.managed_bytes())
            .finish_non_exhaustive()
    }
}
#[derive(Debug)]
pub enum SetupFragmentsAdmissionError {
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
fn slot_bytes(capacity: usize) -> Option<usize> {
    capacity.checked_mul(size_of::<OwnedSetupFragment>())
}
fn append_charge(text: usize, slots: usize) -> Option<usize> {
    text.checked_add(slot_bytes(slots)?)
}
fn refusal(e: BudgetExhausted, phase: AdmissionPhase) -> SetupFragmentsAdmissionError {
    SetupFragmentsAdmissionError::BudgetExhausted {
        phase,
        limit: e.limit(),
        charged: e.charged(),
        requested: Some(e.requested()),
        overflowed: e.overflowed(),
    }
}
fn overflow(
    (limit, charged): (usize, usize),
    phase: AdmissionPhase,
) -> SetupFragmentsAdmissionError {
    SetupFragmentsAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> Format1Data<'static> {
        static SPANS: &[&[u8]] = &[b"1234X:a;"];
        Format1Data::new(SPANS).unwrap()
    }
    #[test]
    fn preflight_refuses_before_any_builder_and_length_overflow_is_atomic() {
        let mut budget = ManagedBudget::new(size_of::<OwnedSetupFragments>());
        let mut retained = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
        let before = budget.charged();
        assert!(matches!(
            retained.append_with(4, &mut budget, |_| panic!("build before admission")),
            Err(SetupFragmentsAdmissionError::BudgetExhausted {
                phase: AdmissionPhase::Preflight,
                ..
            })
        ));
        assert_eq!(budget.charged(), before);
        assert_eq!(retained.fragments.capacity(), 0);
        retained.text_len = usize::MAX; // integer-only total-length seam, no huge allocation
        assert!(matches!(
            retained.append_with(1, &mut budget, |_| panic!("overflow reached builder")),
            Err(SetupFragmentsAdmissionError::BudgetExhausted {
                requested: None,
                overflowed: true,
                ..
            })
        ));
        assert_eq!(retained.text_len, usize::MAX);
        assert_eq!(budget.charged(), before);
        assert_eq!(
            append_charge(0, usize::MAX / size_of::<OwnedSetupFragment>() + 1),
            None
        );
        assert_eq!(append_charge(usize::MAX, 1), None);
        println!(
            "pointer_bits={} fragment_slot_bytes={}",
            usize::BITS,
            size_of::<OwnedSetupFragment>()
        );
    }
    #[test]
    fn allocation_and_inconsistent_builds_restore_exact_prior_state() {
        let mut budget = ManagedBudget::new(4096);
        budget.try_add(7).unwrap();
        let mut retained = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
        retained.try_append(&data(), &mut budget).unwrap();
        let before = budget.charged();
        let pointer = retained.fragments[0].text_bytes().as_ptr();
        let capacity = retained.fragments.capacity();
        let error = retained
            .append_with(4, &mut budget, |_| {
                let mut slots = Vec::new();
                slots.try_reserve_exact(usize::MAX)?;
                Ok((slots, OwnedSetupFragment::copy_unadmitted(&data())?))
            })
            .unwrap_err();
        assert!(matches!(error, SetupFragmentsAdmissionError::Allocation(_)));
        assert_eq!(budget.charged(), before);
        for wrong_text in [false, true] {
            assert!(matches!(
                retained.append_with(4, &mut budget, |request| {
                    let mut slots = Vec::new();
                    slots.try_reserve_exact(request.unwrap())?;
                    if wrong_text {
                        let spans: &[&[u8]] = &[b"1234"];
                        let empty = Format1Data::new(spans).unwrap();
                        Ok((slots, OwnedSetupFragment::copy_unadmitted(&empty)?))
                    } else {
                        slots.push(OwnedSetupFragment::copy_unadmitted(&data())?);
                        Ok((slots, OwnedSetupFragment::copy_unadmitted(&data())?))
                    }
                }),
                Err(SetupFragmentsAdmissionError::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), before);
            assert_eq!(retained.fragments.capacity(), capacity);
            assert_eq!(retained.fragments.len(), 1);
            assert_eq!(retained.fragments[0].text_bytes().as_ptr(), pointer);
            assert_eq!(retained.text_len, 4);
        }
        retained.try_append(&data(), &mut budget).unwrap();
        assert_eq!(budget.charged(), 7 + retained.managed_bytes().unwrap());
    }
    #[test]
    fn actual_peak_overlap_refuses_even_when_final_state_would_fit_then_retry() {
        let mut budget = ManagedBudget::new(4096);
        let mut retained = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
        retained.try_append(&data(), &mut budget).unwrap();
        let before = budget.charged();
        let old_slots = retained.fragments.capacity() * size_of::<OwnedSetupFragment>();
        let planned = 4 + (retained.fragments.len() + 1) * size_of::<OwnedSetupFragment>();
        let build = |_: Option<usize>| {
            let mut slots = Vec::new();
            slots.try_reserve_exact(3)?;
            Ok((slots, OwnedSetupFragment::copy_unadmitted(&data())?))
        };
        let actual_peak = 4 + 3 * size_of::<OwnedSetupFragment>();
        assert!(before + actual_peak - old_slots <= before + planned);
        budget.try_set_limit(before + planned).unwrap();
        assert!(matches!(
            retained.append_with(4, &mut budget, build),
            Err(SetupFragmentsAdmissionError::BudgetExhausted {
                phase: AdmissionPhase::ActualCapacity,
                ..
            })
        ));
        assert_eq!(budget.charged(), before);
        assert_eq!(retained.fragments.len(), 1);
        budget.try_set_limit(before + actual_peak).unwrap();
        retained.append_with(4, &mut budget, build).unwrap();
        assert_eq!(retained.fragments.capacity(), 3);
        assert_eq!(budget.charged(), before + actual_peak - old_slots);
        assert_eq!(budget.charged(), retained.managed_bytes().unwrap());
        // Spare capacity: no replacement slots, only the new text is charged.
        budget.try_set_limit(budget.charged() + 4).unwrap();
        retained.try_append(&data(), &mut budget).unwrap();
        assert_eq!(retained.fragments.capacity(), 3);
        assert_eq!(retained.fragments.len(), 3);
        assert_eq!(retained.text_len, 12);
        assert_eq!(budget.charged(), retained.managed_bytes().unwrap());
    }
    #[test]
    fn preflight_charges_text_and_growth_independently_before_building() {
        let mut budget = ManagedBudget::new(4096);
        let mut retained = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
        retained.try_append(&data(), &mut budget).unwrap();
        let before = budget.charged();
        let capacity = retained.fragments.capacity();
        let slot_pointer = retained.fragments.as_ptr();
        let text_pointer = retained.fragments[0].text_bytes().as_ptr();
        let new_slot_bytes = 2 * size_of::<OwnedSetupFragment>();
        // First limit pays only for text; second pays only for replacement slots.
        // Either missing preflight component reaches the tripwire builder.
        for allowance in [4, new_slot_bytes] {
            budget.try_set_limit(before + allowance).unwrap();
            assert!(matches!(
                retained.append_with(4, &mut budget, |_| panic!("unfunded builder")),
                Err(SetupFragmentsAdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged,
                    limit,
                    requested: Some(requested),
                    overflowed: false,
                }) if charged == before && limit == before + allowance
                    && requested == 4 + new_slot_bytes
            ));
            assert_eq!(budget.charged(), before);
            assert_eq!(retained.fragments.capacity(), capacity);
            assert_eq!(retained.fragments.as_ptr(), slot_pointer);
            assert_eq!(retained.fragments.len(), 1);
            assert_eq!(retained.text_len, 4);
            assert_eq!(retained.fragments[0].text_bytes().as_ptr(), text_pointer);
            assert_eq!(retained.fragments[0].text_bytes(), b"X:a;");
            assert_eq!(retained.fragments[0].csdw_bytes(), *b"1234");
        }
    }
    #[test]
    fn undersized_replacement_slots_refuse_before_an_infallible_push() {
        let mut budget = ManagedBudget::new(4096);
        let mut retained = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
        retained.try_append(&data(), &mut budget).unwrap();
        let before = budget.charged();
        let capacity = retained.fragments.capacity();
        let slot_pointer = retained.fragments.as_ptr();
        let text_pointer = retained.fragments[0].text_bytes().as_ptr();
        let error = retained
            .append_with(4, &mut budget, |request| {
                assert_eq!(request, Some(2));
                let mut slots = Vec::new();
                slots.try_reserve_exact(request.unwrap() - 1)?;
                assert_eq!(slots.capacity(), 1);
                Ok((slots, OwnedSetupFragment::copy_unadmitted(&data())?))
            })
            .unwrap_err();
        assert!(matches!(
            error,
            SetupFragmentsAdmissionError::InconsistentBuild
        ));
        assert_eq!(budget.charged(), before);
        assert_eq!(retained.fragments.capacity(), capacity);
        assert_eq!(retained.fragments.as_ptr(), slot_pointer);
        assert_eq!(retained.fragments.len(), 1);
        assert_eq!(retained.text_len, 4);
        assert_eq!(retained.fragments[0].text_bytes().as_ptr(), text_pointer);
        assert_eq!(retained.fragments[0].text_bytes(), b"X:a;");
        assert_eq!(retained.fragments[0].csdw_bytes(), *b"1234");
    }
    #[test]
    fn spare_text_capacity_refuses_at_actual_capacity_then_reconciles_on_retry() {
        let mut budget = ManagedBudget::new(4096);
        let mut retained = OwnedSetupFragments::admit_empty(&mut budget).unwrap();
        retained.try_append(&data(), &mut budget).unwrap();
        let before = budget.charged();
        let capacity = retained.fragments.capacity();
        let slot_pointer = retained.fragments.as_ptr();
        let text_pointer = retained.fragments[0].text_bytes().as_ptr();
        let new_slot_bytes = 2 * size_of::<OwnedSetupFragment>();
        let build = |request: Option<usize>| {
            let mut slots = Vec::new();
            slots.try_reserve_exact(request.unwrap())?;
            let mut text = Vec::new();
            text.try_reserve_exact(12)?;
            text.extend_from_slice(b"X:a;");
            assert_eq!(text.capacity(), 12);
            Ok((slots, OwnedSetupFragment::from_test_text(text)))
        };
        budget.try_set_limit(before + new_slot_bytes + 4).unwrap();
        assert!(matches!(
            retained.append_with(4, &mut budget, build),
            Err(SetupFragmentsAdmissionError::BudgetExhausted {
                phase: AdmissionPhase::ActualCapacity,
                charged,
                limit,
                requested: Some(requested),
                overflowed: false,
            }) if charged == before && limit == before + new_slot_bytes + 4
                && requested == new_slot_bytes + 12
        ));
        assert_eq!(budget.charged(), before);
        assert_eq!(retained.fragments.capacity(), capacity);
        assert_eq!(retained.fragments.as_ptr(), slot_pointer);
        assert_eq!(retained.fragments.len(), 1);
        assert_eq!(retained.text_len, 4);
        assert_eq!(retained.fragments[0].text_bytes().as_ptr(), text_pointer);
        assert_eq!(retained.fragments[0].text_bytes(), b"X:a;");
        budget.try_set_limit(before + new_slot_bytes + 12).unwrap();
        retained.append_with(4, &mut budget, build).unwrap();
        assert_eq!(retained.fragments.len(), 2);
        assert_eq!(retained.text_len, 8);
        assert_eq!(retained.fragments[0].text_bytes().as_ptr(), text_pointer);
        assert_eq!(retained.fragments[1].text_bytes(), b"X:a;");
        assert_eq!(
            retained.fragments[1].storage_inventory().text_capacity(),
            12
        );
        let expected = size_of::<OwnedSetupFragments>() + new_slot_bytes + 4 + 12;
        assert_eq!(retained.managed_bytes(), Some(expected));
        assert_eq!(budget.charged(), expected);
    }
}
