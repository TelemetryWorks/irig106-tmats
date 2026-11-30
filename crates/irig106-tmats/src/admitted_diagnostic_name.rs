//! Fixed-size retention of one actual diagnostic raw item, not family discovery.
use crate::{BudgetExhausted, ManagedBudget, ProjectionError, RawItem, TmatsDocument};
use std::{fmt, mem::size_of};

/// Standalone inline-charged evidence. All source bytes remain borrowed; no
/// pattern, nested heap, slot list or payload copy is retained. Fresh queries
/// use raw_item's diagnostics. Retention establishes no rule relevance/member,
/// key, presence/absence or record qualification. EOF remains raw-only.
/// Charge backing source separately to the SAME aggregate ledger. Drop does
/// not refund: explicitly release managed_bytes after actual release. Container
/// adoption/replacement must account embedded headers; it is not supplied here.
pub struct AdmittedDiagnosticName<'a> {
    physical_ordinal: usize,
    item: RawItem<'a>,
}
impl<'a> AdmittedDiagnosticName<'a> {
    pub fn physical_ordinal(&self) -> usize {
        self.physical_ordinal
    }
    pub fn raw_item(&self) -> &RawItem<'a> {
        &self.item
    }
    /// Exact fixed inline storage, with no capacity estimate or nested allocation.
    pub fn managed_bytes(&self) -> usize {
        size_of::<Self>()
    }
}
impl fmt::Debug for AdmittedDiagnosticName<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdmittedDiagnosticName")
            .field("physical_ordinal", &self.physical_ordinal)
            .field("raw_span", &self.item.region().raw_span())
            .finish_non_exhaustive()
    }
}
#[derive(Debug)]
pub enum DiagnosticNameAdmissionError {
    MissingPhysicalItem { physical_ordinal: usize },
    Projection(ProjectionError),
    BudgetExhausted(BudgetExhausted),
}
impl TmatsDocument {
    /// Retain ONE physical diagnostic name/EOF source under the shared ledger.
    /// Marker/source checks and no-name None precede charging. Inline construction
    /// is infallible after the checked exact debit: no private allocation or
    /// reconciliation stage is necessary. Refusal leaves prior evidence, source
    /// and ledger unchanged; retry/release are explicit, never buffered. Hold any
    /// external shared-ledger lock for the entire operation. Ordinals count ALL
    /// regions. No-name None supplies no absence/coverage result. Patterns
    /// are supplied only to fresh queries, not borrowed or stored by this owner.
    pub fn admit_diagnostic_name(
        &self,
        physical_ordinal: usize,
        budget: &mut ManagedBudget,
    ) -> Result<Option<AdmittedDiagnosticName<'_>>, DiagnosticNameAdmissionError> {
        let item = self
            .raw_items()
            .nth(physical_ordinal)
            .ok_or(DiagnosticNameAdmissionError::MissingPhysicalItem { physical_ordinal })?;
        let framed = item
            .diagnostic_code_name_projection()
            .map_err(DiagnosticNameAdmissionError::Projection)?;
        if framed.is_none()
            && item
                .diagnostic_eof_name()
                .map_err(DiagnosticNameAdmissionError::Projection)?
                .is_none()
        {
            return Ok(None);
        }
        budget
            .try_add(size_of::<AdmittedDiagnosticName<'_>>())
            .map_err(DiagnosticNameAdmissionError::BudgetExhausted)?;
        // No fallible work after debit; all retained control fits the inline charge.
        Ok(Some(AdmittedDiagnosticName {
            physical_ordinal,
            item,
        }))
    }
}
