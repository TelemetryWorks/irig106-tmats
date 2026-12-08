//! Managed-capacity ledger: owner policy 2026-11-28, L2-ROB-003/L3-ROB-004.

/// Configurable aggregate default chosen by the owner; not a TMATS size limit.
pub const DEFAULT_MANAGED_CAPACITY: usize = 512 * 1024 * 1024;

/// Typed refused add; no charge, prefix, buffering, retry or termination occurs.
/// These are Rust diagnostics, not report wire codes or malformed-data findings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BudgetExhausted {
    limit: usize,
    charged: usize,
    requested: usize,
    overflowed: bool,
}
impl BudgetExhausted {
    // Reconstruct only the scalar fields retained by an actual admission refusal.
    pub(crate) fn from_refusal(
        limit: usize,
        charged: usize,
        requested: usize,
        overflowed: bool,
    ) -> Self {
        Self {
            limit,
            charged,
            requested,
            overflowed,
        }
    }

    pub fn limit(self) -> usize {
        self.limit
    }
    pub fn charged(self) -> usize {
        self.charged
    }
    pub fn requested(self) -> usize {
        self.requested
    }
    /// Whether charged + requested could not be represented, rather than merely exceeding the limit.
    pub fn overflowed(self) -> bool {
        self.overflowed
    }
}

/// Invalid ledger edit, leaving both limit and charge exactly unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BudgetEditError {
    ReleaseExceedsCharge {
        charged: usize,
        requested: usize,
    },
    LimitBelowCharge {
        charged: usize,
        requested_limit: usize,
    },
}

/// Allocation-free aggregate charging mechanism, NOT a production inventory.
///
/// Use one ledger across the whole declared retention domain, not a fresh
/// limit per channel. The owning component must supply verified capacity/owner
/// charges for text, metadata, control/provenance, snapshots and error state,
/// including the ledger's own control state where in-domain. Unknown quantities
/// cannot be passed as zero; this counter does not discover them or track
/// shared-owner identity. Allocator-private overhead is outside memory A,
/// reported as uncertainty; no heap/RSS bound follows from this counter.
///
/// No source/run state is owned here. Its owner's admission must also be
/// all-or-nothing; ledger tests alone do not prove source/run atomicity,
/// actual document charging or Q22's retained-core-credit progress cap.
/// Shared-thread use requires external synchronization (e.g. Mutex). Hold the
/// same guard across an entire admission transaction; this ledger supplies
/// no lock or poison-recovery policy and is not a concurrent allocator.
#[derive(Debug)]
pub struct ManagedBudget {
    limit: usize,
    charged: usize,
}
impl Default for ManagedBudget {
    fn default() -> Self {
        Self::new(DEFAULT_MANAGED_CAPACITY)
    }
}
impl ManagedBudget {
    /// Start a finite explicitly configured ledger. Zero admits zero charge only.
    /// No memory proportional to the limit is allocated.
    pub fn new(limit: usize) -> Self {
        Self { limit, charged: 0 }
    }
    pub fn limit(&self) -> usize {
        self.limit
    }
    pub fn charged(&self) -> usize {
        self.charged
    }

    /// Accept the entire additional charge or leave all ledger state unchanged.
    /// Checked overflow is a typed budget refusal; no failed request is stored.
    pub fn try_add(&mut self, requested: usize) -> Result<(), BudgetExhausted> {
        self.charged = checked_total(self.limit, self.charged, requested)?;
        Ok(())
    }

    pub(crate) fn reserve(
        &mut self,
        requested: usize,
    ) -> Result<BudgetReservation<'_>, BudgetExhausted> {
        let before = self.charged;
        self.try_add(requested)?;
        Ok(BudgetReservation {
            budget: self,
            before,
            committed: false,
        })
    }

    /// Record relief only AFTER the corresponding in-domain retention is released.
    /// This does not free memory. Moving ownership within the aggregate domain,
    /// or dropping one reference to a still-retained shared owner, is not relief.
    /// Refused operations are never automatically retried after release.
    pub fn try_release(&mut self, requested: usize) -> Result<(), BudgetEditError> {
        let Some(next) = self.charged.checked_sub(requested) else {
            return Err(BudgetEditError::ReleaseExceedsCharge {
                charged: self.charged,
                requested,
            });
        };
        self.charged = next;
        Ok(())
    }

    /// Reconfigure without eviction or retry. A limit below live charge refuses.
    pub fn try_set_limit(&mut self, requested_limit: usize) -> Result<(), BudgetEditError> {
        if requested_limit < self.charged {
            return Err(BudgetEditError::LimitBelowCharge {
                charged: self.charged,
                requested_limit,
            });
        }
        self.limit = requested_limit;
        Ok(())
    }
}

fn checked_total(limit: usize, charged: usize, requested: usize) -> Result<usize, BudgetExhausted> {
    let Some(next) = charged.checked_add(requested) else {
        return Err(BudgetExhausted {
            limit,
            charged,
            requested,
            overflowed: true,
        });
    };
    if next > limit {
        return Err(BudgetExhausted {
            limit,
            charged,
            requested,
            overflowed: false,
        });
    }
    Ok(next)
}

// Explicit enclosing-owner transfer; private so existing add/release APIs are unchanged.
#[derive(Debug)]
pub(crate) enum BudgetReplacementError {
    Budget(BudgetExhausted),
    RetirementExceedsCharge { charged: usize, requested: usize },
}

// Exclusive borrow prevents other ledger operations during private construction.
// Dropping any unsuccessful transaction restores the exact prior charge.
pub(crate) struct BudgetReservation<'a> {
    budget: &'a mut ManagedBudget,
    before: usize,
    committed: bool,
}
impl BudgetReservation<'_> {
    pub(crate) fn before_state(&self) -> (usize, usize) {
        (self.budget.limit, self.before)
    }
    // Validate simultaneous live allocations before retiring replaced storage.
    pub(crate) fn check_actual(&self, actual: usize) -> Result<(), BudgetExhausted> {
        checked_total(self.budget.limit, self.before, actual).map(|_| ())
    }
    // Commit only RETAINED additions, never already dropped temporary capacity.
    // If temporaries coexist, callers first check_actual(retained + temporary)
    // while they are live, then drop them before this commit. Recheck the
    // retained overlap against BEFORE before retiring old charged storage;
    // final charge is before - retired + retained_additions.
    // No fallible operation may remain before moving/freeing old owners.
    pub(crate) fn commit_replacing(
        mut self,
        retained_additions: usize,
        retired: usize,
    ) -> Result<(), BudgetReplacementError> {
        checked_total(self.budget.limit, self.before, retained_additions)
            .map_err(BudgetReplacementError::Budget)?;
        let remaining = self.before.checked_sub(retired).ok_or(
            BudgetReplacementError::RetirementExceedsCharge {
                charged: self.before,
                requested: retired,
            },
        )?;
        let next = checked_total(self.budget.limit, remaining, retained_additions)
            .map_err(BudgetReplacementError::Budget)?;
        self.budget.charged = next;
        self.committed = true;
        #[cfg(test)]
        crate::work_counter::committed();
        Ok(())
    }
    pub(crate) fn commit(mut self, actual: usize) -> Result<(), BudgetExhausted> {
        let next = checked_total(self.budget.limit, self.before, actual)?;
        self.budget.charged = next;
        self.committed = true;
        #[cfg(test)]
        crate::work_counter::committed();
        Ok(())
    }
}
impl Drop for BudgetReservation<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.budget.charged = self.before;
        }
    }
}

#[cfg(test)]
mod replacement_tests {
    use super::*;
    #[test]
    fn public_host_zero_reservation_refusal_uses_only_a_private_overdrawn_fixture() {
        use crate::core_host::{Context, ErrorKind, Host};
        use irig106_core::{BLOCK_BYTES, BlockPool, PacketBuf, WholePacketReader, WholePolicy};
        let context = Context::explicit(&[]);
        let mut budget = ManagedBudget::new(16 << 20);
        let mut host = Host::admit(&context, None, 1, &mut budget).unwrap();
        let charged = budget.charged();
        assert!(matches!(
            budget.try_set_limit(charged - 1),
            Err(BudgetEditError::LimitBelowCharge { .. })
        ));
        let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
        let mut buf = PacketBuf::new(pool.clone()).unwrap();
        let mut reader = WholePacketReader::stream(
            std::io::Cursor::new(Vec::<u8>::new()),
            WholePolicy::new(),
            pool,
        )
        .unwrap();
        budget.limit = charged - 1; // confined to budget's existing private cfg(test) module
        for _ in 0..2 {
            let error = host
                .try_scope(&mut reader, &mut buf, None, None, &mut budget)
                .unwrap_err();
            assert_eq!(error.kind(), ErrorKind::BudgetExhausted);
            assert_eq!(error.budget().unwrap().requested(), 0);
            assert_eq!((budget.limit(), budget.charged()), (charged - 1, charged));
            assert_eq!(host.record_count(), 0);
        }
        budget.try_set_limit(charged).unwrap();
        {
            let _attached = host
                .try_scope(&mut reader, &mut buf, None, None, &mut budget)
                .unwrap();
        }
        assert_eq!(
            host.try_scope(&mut reader, &mut buf, None, None, &mut budget)
                .unwrap_err()
                .kind(),
            ErrorKind::ScopeAlreadyAttached
        );
        assert_eq!(host.managed_bytes(), Some(budget.charged()));
    }
    #[test]
    fn replacement_checks_peak_before_retirement_and_rolls_back_all_failures() {
        let mut budget = ManagedBudget::new(10);
        budget.try_add(8).unwrap();
        // Final charge 8 - 8 + 4 would fit, but simultaneous peak 8 + 4 does not.
        assert!(matches!(
            budget.reserve(2).unwrap().commit_replacing(4, 8),
            Err(BudgetReplacementError::Budget(_))
        ));
        assert_eq!(budget.charged(), 8);
        budget.reserve(2).unwrap().commit_replacing(2, 5).unwrap();
        assert_eq!(budget.charged(), 5);
        assert!(matches!(
            budget.reserve(0).unwrap().commit_replacing(0, 6),
            Err(BudgetReplacementError::RetirementExceedsCharge {
                charged: 5,
                requested: 6
            })
        ));
        assert_eq!(budget.charged(), 5);
        budget.reserve(0).unwrap().commit_replacing(0, 5).unwrap();
        assert_eq!(budget.charged(), 0);
    }
    #[test]
    fn replacement_addition_overflow_is_typed_and_never_spends_new_credit() {
        let mut budget = ManagedBudget::new(usize::MAX);
        budget.try_add(7).unwrap();
        assert!(matches!(
            budget.reserve(0).unwrap().commit_replacing(usize::MAX, 7),
            Err(BudgetReplacementError::Budget(BudgetExhausted {
                overflowed: true,
                ..
            }))
        ));
        assert_eq!(budget.charged(), 7);
        println!("pointer_bits={} replacement_before=7", usize::BITS);
    }

    // The public edit API forbids overdraw. Keep this defensive fault injection
    // local to budget's unit tests; no production setter/constructor is added.
    /// Interpretations: INT-045
    #[test]
    fn observe_refusal_preserves_pending_delivery_and_retries_the_same_ordinal() {
        crate::producer_delivery::tests::observe_refusal_fixture(|budget, limit| {
            budget.limit = limit;
        });
    }

    #[test]
    fn dynamic_observe_refusal_keeps_the_same_pending_delivery() {
        crate::setup_sequence::mapped::phase::dynamic::tests::overdrawn_observe_fixture(
            |budget, limit| budget.limit = limit,
        );
    }

    #[test]
    fn replacement_commits_retained_additions_after_separate_temporary_peak_check() {
        for retired in [0, 11, 37] {
            let before = 37;
            let retained_additions = 19;
            let temporary = 23;
            let mut budget = ManagedBudget::new(100);
            budget.try_add(before).unwrap();
            let reservation = budget.reserve(retained_additions + temporary).unwrap();
            reservation
                .check_actual(retained_additions + temporary)
                .unwrap();
            reservation
                .commit_replacing(retained_additions, retired)
                .unwrap();
            assert_eq!(budget.charged(), before - retired + retained_additions);
            assert_ne!(
                budget.charged(),
                before - retired + retained_additions + temporary
            );
        }
    }
}
