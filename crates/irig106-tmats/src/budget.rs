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
        let Some(next) = self.charged.checked_add(requested) else {
            return Err(BudgetExhausted {
                limit: self.limit,
                charged: self.charged,
                requested,
                overflowed: true,
            });
        };
        if next > self.limit {
            return Err(BudgetExhausted {
                limit: self.limit,
                charged: self.charged,
                requested,
                overflowed: false,
            });
        }
        self.charged = next;
        Ok(())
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
