//! Concrete public boundary over the reviewed private host-mode transaction.
use super::{
    summary::{Counter, HostCandidate, HostPayload, LossClass, OrdinaryClass, Summary},
    *,
};
use irig106_core::PacketInfo;
use std::{fmt, iter::FusedIterator};

/// One channel's owned setup candidate; not a Complete, governing or usable record.
///
/// Observations and scope remain supplied/unqualified. Header/offset and DATA
/// association are checked against the actual core source. Text is copied once;
/// owned evidence holds no core block or packet borrow. Summaries are bounded,
/// labelled and loss-separated, not complete per-packet provenance (ADR-0041).
///
/// Use the SAME ledger for all retained owners; hold its external lock across
/// each operation. Drop does not refund. After actual last-owner release,
/// explicitly release managed_bytes; retries after relief are caller-explicit.
/// No buffered retry, implicit EOF, phase closure, rule activation or usable N.
/// Caller-retained events/views are also in the aggregate accounting domain.
///
/// Views cannot outlive their owner:
/// ```compile_fail
/// use irig106_tmats::{CoreSetupCandidate, ManagedBudget};
/// let mut b = ManagedBudget::default();
/// let summary = {
///     let candidate = CoreSetupCandidate::admit(7, &mut b).unwrap();
///     candidate.pending_summary()
/// };
/// println!("{:?}", summary);
/// ```
/// Live views exclude mutation:
/// ```compile_fail
/// use irig106_tmats::{CoreSetupCandidate, ManagedBudget, SetupPacketObservation};
/// fn example(c: &mut CoreSetupCandidate, b: &mut ManagedBudget, o: SetupPacketObservation) {
///     let view = c.pending_summary();
///     let _ = c.try_observe_without_packet_info(o, b);
///     println!("{:?}", view);
/// }
/// ```
pub struct CoreSetupCandidate {
    inner: HostCandidate,
}
// A single-field wrapper must never silently add uncharged inline storage.
// Evaluated on every target, including the ordinary i686 lib CI.
const _: () = assert!(size_of::<CoreSetupCandidate>() == size_of::<HostCandidate>());
impl CoreSetupCandidate {
    /// Prepay the concrete enclosing owner and its three fixed witness slots.
    pub fn admit(
        channel: u16,
        budget: &mut ManagedBudget,
    ) -> Result<Self, SetupCandidateAdmissionError> {
        HostCandidate::admit_host(channel, budget)
            .map(|inner| Self { inner })
            .map_err(Into::into)
    }
    /// One atomic full-peak transaction including temporary inputs, text/map,
    /// evidence and replacement slots. Every error preserves the prior owner
    /// and ledger; no input is buffered. Successful no-text paths allocate nothing.
    pub fn try_append_packet(
        &mut self,
        packet: CorePacketSource<'_>,
        observation: SetupPacketObservation,
        scope: SetupJoinScope,
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, SetupCandidateAdmissionError> {
        self.inner
            .append_core_packet(packet, observation, scope, budget)
            .map_err(Into::into)
    }
    /// Return the original no-text event, retaining only new transition facets
    /// and bounded summary accounting. Not a substitute for routing setup text.
    pub fn try_observe_packet(
        &mut self,
        packet: CorePacketSource<'_>,
        observation: SetupPacketObservation,
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, SetupCandidateAdmissionError> {
        self.inner
            .observe_packet(packet, observation, budget)
            .map_err(Into::into)
    }
    /// Explicit source-less no-text evidence. Never use as an automatic fallback
    /// after source/association/resource refusal; missing sideband stays unavailable.
    pub fn try_observe_without_packet_info(
        &mut self,
        observation: SetupPacketObservation,
        budget: &mut ManagedBudget,
    ) -> Result<SetupStreamEvent, SetupCandidateAdmissionError> {
        self.inner
            .observe_without_packet_info(observation, budget)
            .map_err(Into::into)
    }
    /// Shared owned-fragment access; no adoption or second full setup copy.
    pub fn sequence(&self) -> &OwnedSetupSequence {
        self.inner.sequence()
    }
    /// Retained text and full transition receipts in original capture order.
    /// Unretained events appear in bounded counters, not fabricated receipts.
    pub fn receipts(&self) -> impl FusedIterator<Item = SetupCandidateReceipt<'_>> {
        self.inner
            .entries()
            .map(|entry| SetupCandidateReceipt { entry })
    }
    /// Receipt intervals, borrowing their original full transition witnesses.
    pub fn text_summaries(&self) -> impl FusedIterator<Item = SetupTextReceiptSummary<'_>> {
        self.inner
            .receipts
            .iter()
            .enumerate()
            .map(|(i, entry)| SetupTextReceiptSummary {
                entry,
                witnesses: &self.inner.witnesses,
                pair_count: i + 1,
                closed: i + 1 < self.inner.receipts.len(),
            })
    }
    /// Pre-first-text summary. Moves into the first successfully committed text
    /// receipt; thereafter this pending area is empty, not a duplicate summary.
    pub fn pending_summary(&self) -> SetupSummary<'_> {
        SetupSummary {
            inner: &self.inner.pending_summary,
        }
    }
    /// Concrete owner inline plus actual retained capacities once. Allocator
    /// overhead is uncertainty, not an RSS bound. Drop does not refund.
    pub fn managed_bytes(&self) -> Option<usize> {
        self.inner.managed_bytes()
    }
}
impl fmt::Debug for CoreSetupCandidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CoreSetupCandidate")
            .field("channel", &self.inner.state.channel())
            .field("text_len", &self.inner.sequence.text_len())
            .field("text_receipts", &self.inner.receipts.len())
            .field(
                "witness_count",
                &self.inner.witnesses.iter().flatten().count(),
            )
            .finish_non_exhaustive()
    }
}
/// Ordinary accounting classes, not joining, validity or completeness verdicts.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SetupSummaryClass {
    OtherChannel,
    UnknownChannel,
    PreStart,
    PostStop,
    OtherUnchanged,
}
/// Possible-loss evidence, independent of ordinary accounting. Never sum these
/// dimensions into a packet total or treat zero as proof of no physical loss.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SetupLossClass {
    SkippedBeforePacket,
    UnconfirmedSize,
    UnreadableChannel,
    UnreadableSequence,
}
/// Read-only checked count and first/last original origins. No public constructor.
#[derive(Clone, Copy)]
pub struct SetupSummaryCounter<'a> {
    inner: &'a Counter,
}
impl SetupSummaryCounter<'_> {
    /// Some(0) means no observed events; None means arithmetic overflow, never
    /// saturated-as-exact. Overflow remains latched while endpoints still update.
    pub fn count(&self) -> Option<u64> {
        self.inner.count()
    }
    pub fn first(&self) -> Option<crate::SetupPacketOrigin> {
        self.inner.first()
    }
    pub fn last(&self) -> Option<crate::SetupPacketOrigin> {
        self.inner.last()
    }
}
impl fmt::Debug for SetupSummaryCounter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}
/// Fixed diagnostic aggregate. It never reconstructs full per-packet history.
#[derive(Clone, Copy)]
pub struct SetupSummary<'a> {
    inner: &'a Summary,
}
impl<'a> SetupSummary<'a> {
    pub(crate) fn borrowed(inner: &'a Summary) -> Self {
        Self { inner }
    }
    pub fn label(&self) -> &'static str {
        "receipt summary; not complete per-packet provenance"
    }
    pub fn ordinary(&self, class: SetupSummaryClass) -> SetupSummaryCounter<'a> {
        let c = match class {
            SetupSummaryClass::OtherChannel => OrdinaryClass::OtherChannel,
            SetupSummaryClass::UnknownChannel => OrdinaryClass::UnknownChannel,
            SetupSummaryClass::PreStart => OrdinaryClass::PreStart,
            SetupSummaryClass::PostStop => OrdinaryClass::PostStop,
            SetupSummaryClass::OtherUnchanged => OrdinaryClass::OtherUnchanged,
        };
        SetupSummaryCounter {
            inner: self.inner.ordinary(c),
        }
    }
    pub fn loss(&self, class: SetupLossClass) -> SetupSummaryCounter<'a> {
        let c = match class {
            SetupLossClass::SkippedBeforePacket => LossClass::SkippedBeforePacket,
            SetupLossClass::UnconfirmedSize => LossClass::UnconfirmedSize,
            SetupLossClass::UnreadableChannel => LossClass::UnreadableChannel,
            SetupLossClass::UnreadableSequence => LossClass::UnreadableSequence,
        };
        SetupSummaryCounter {
            inner: self.inner.loss(c),
        }
    }
    /// Exact summed recovered_bytes, or None on checked overflow.
    pub fn recovered_bytes(&self) -> Option<u64> {
        self.inner.recovered_bytes()
    }
    /// Some events lacked core admission/recovery sideband; not a fabricated zero.
    pub fn sideband_unavailable(&self) -> bool {
        self.inner.sideband_unavailable()
    }
}
impl fmt::Debug for SetupSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupSummary")
            .field("label", &self.label())
            .field("counts", self.inner)
            .finish()
    }
}
/// Original retained event/scope, assembled offsets and its owned source evidence.
#[derive(Clone, Copy)]
pub struct SetupCandidateReceipt<'a> {
    entry: &'a Entry<HostPayload>,
}
impl<'a> SetupCandidateReceipt<'a> {
    pub fn event(&self) -> SetupStreamEvent {
        self.entry.event
    }
    pub fn scope(&self) -> Option<SetupJoinScope> {
        self.entry.scope
    }
    pub fn before(&self) -> usize {
        self.entry.before
    }
    pub fn after(&self) -> usize {
        self.entry.after
    }
    pub fn pair_ordinal(&self) -> Option<usize> {
        self.entry.pair_ordinal
    }
    /// Borrows the owned clone, not the core packet. None is explicit source-less
    /// evidence. All integrity/trust readings stay unchanged. This exposes core's
    /// PacketInfo: changing the exact core pin is a tmats public-API change and
    /// requires compatibility and storage/evidence re-audit.
    pub fn packet_info(&self) -> Option<&'a PacketInfo> {
        self.entry.payload.info().map(|e| e.info())
    }
}
impl fmt::Debug for SetupCandidateReceipt<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupCandidateReceipt")
            .field("receipt", &self.entry.receipt)
            .field("has_packet_info", &self.packet_info().is_some())
            .finish()
    }
}
/// One original no-text event that installed one or more of three monotone facets.
#[derive(Clone, Copy)]
pub struct SetupCandidateWitness<'a> {
    inner: &'a TransitionWitness<HostPayload>,
}
impl<'a> SetupCandidateWitness<'a> {
    pub fn receipt(&self) -> SetupCandidateReceipt<'a> {
        SetupCandidateReceipt {
            entry: &self.inner.receipt,
        }
    }
    pub fn pair_count(&self) -> usize {
        self.inner.pair_count
    }
    pub fn installs_first_stop(&self) -> bool {
        self.inner.changed[0]
    }
    pub fn installs_first_unavailable(&self) -> bool {
        self.inner.changed[1]
    }
    pub fn installs_unavailable_barrier(&self) -> bool {
        self.inner.changed[2]
    }
}
impl fmt::Debug for SetupCandidateWitness<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupCandidateWitness")
            .field("receipt", &self.receipt())
            .field("pair_count", &self.pair_count())
            .field("changed", &self.inner.changed)
            .finish()
    }
}
/// One text receipt and its live/closed diagnostic summary interval.
#[derive(Clone, Copy)]
pub struct SetupTextReceiptSummary<'a> {
    entry: &'a Entry<HostPayload>,
    witnesses: &'a [Option<TransitionWitness<HostPayload>>; 3],
    pair_count: usize,
    closed: bool,
}
impl<'a> SetupTextReceiptSummary<'a> {
    pub fn receipt(&self) -> SetupCandidateReceipt<'a> {
        SetupCandidateReceipt { entry: self.entry }
    }
    pub fn summary(&self) -> SetupSummary<'a> {
        SetupSummary {
            inner: &self.entry.summary,
        }
    }
    pub fn label(&self) -> &'static str {
        self.summary().label()
    }
    /// Only a later successful text commit closes it, never phase/record closure.
    pub fn interval_closed(&self) -> bool {
        self.closed
    }
    pub fn witnesses(&self) -> impl FusedIterator<Item = SetupCandidateWitness<'a>> + 'a {
        let pair_count = self.pair_count;
        self.witnesses
            .iter()
            .flatten()
            .filter(move |w| w.pair_count == pair_count)
            .map(|inner| SetupCandidateWitness { inner })
    }
}
impl fmt::Debug for SetupTextReceiptSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupTextReceiptSummary")
            .field("label", &self.label())
            .field("receipt", &self.receipt())
            .field("summary", &self.summary())
            .field("interval_closed", &self.interval_closed())
            .finish()
    }
}
/// Operational admission refusal, not malformed TMATS, EOF or a record verdict.
#[non_exhaustive]
#[derive(Debug)]
pub enum SetupCandidateAdmissionError {
    Data(crate::Format1DataError),
    Pair(ProvenancedSetupAdmissionError),
    Allocation(TryReserveError),
    BudgetExhausted {
        phase: AdmissionPhase,
        limit: usize,
        charged: usize,
        requested: Option<usize>,
        overflowed: bool,
    },
    RetirementExceedsCharge {
        charged: usize,
        requested: usize,
    },
    InconsistentBuild,
}
impl From<AdmissionError> for SetupCandidateAdmissionError {
    fn from(e: AdmissionError) -> Self {
        match e {
            AdmissionError::Data(e) => Self::Data(e),
            AdmissionError::Pair(e) => Self::Pair(e),
            AdmissionError::Allocation(e) => Self::Allocation(e),
            AdmissionError::BudgetExhausted {
                phase,
                limit,
                charged,
                requested,
                overflowed,
            } => Self::BudgetExhausted {
                phase,
                limit,
                charged,
                requested,
                overflowed,
            },
            AdmissionError::RetirementExceedsCharge { charged, requested } => {
                Self::RetirementExceedsCharge { charged, requested }
            }
            AdmissionError::InconsistentBuild => Self::InconsistentBuild,
        }
    }
}
impl fmt::Display for SetupCandidateAdmissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Data(e) => write!(f, "setup DATA refused: {e}"),
            Self::Pair(e) => write!(f, "setup pair refused: {e}"),
            Self::Allocation(e) => write!(f, "setup candidate allocation refused: {e}"),
            _ => write!(f, "setup candidate admission refused: {self:?}"),
        }
    }
}
impl std::error::Error for SetupCandidateAdmissionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Data(e) => Some(e),
            Self::Pair(e) => Some(e),
            Self::Allocation(e) => Some(e),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concrete_public_inline_and_error_metadata_hold_on_both_widths() {
        assert_eq!(size_of::<CoreSetupCandidate>(), size_of::<HostCandidate>());
        let mut budget = ManagedBudget::new(size_of::<CoreSetupCandidate>());
        let c = CoreSetupCandidate::admit(7, &mut budget).unwrap();
        assert_eq!(c.managed_bytes(), Some(size_of::<CoreSetupCandidate>()));
        assert_eq!(budget.charged(), size_of::<CoreSetupCandidate>());
        let e: SetupCandidateAdmissionError = AdmissionError::BudgetExhausted {
            phase: AdmissionPhase::ActualCapacity,
            limit: 17,
            charged: 7,
            requested: None,
            overflowed: true,
        }
        .into();
        assert!(matches!(
            e,
            SetupCandidateAdmissionError::BudgetExhausted {
                phase: AdmissionPhase::ActualCapacity,
                limit: 17,
                charged: 7,
                requested: None,
                overflowed: true,
            }
        ));
        let e: SetupCandidateAdmissionError = AdmissionError::RetirementExceedsCharge {
            charged: 7,
            requested: 8,
        }
        .into();
        assert!(matches!(
            e,
            SetupCandidateAdmissionError::RetirementExceedsCharge {
                charged: 7,
                requested: 8
            }
        ));
    }
}
