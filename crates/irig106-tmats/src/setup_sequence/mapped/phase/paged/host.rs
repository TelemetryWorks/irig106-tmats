//! Public core-host facade over the reviewed strict producer. No I/O or authority overrides.
use super::super::{PhaseError, SessionStart, Work};
use super::{Producer, get};
use crate::producer_delivery::{self as delivery, DeliveryError, DeliveryTarget};
use crate::traversal_ingress::{IngressError, Observation};
use crate::{AdmissionPhase, BudgetExhausted, ManagedBudget, SetupStreamEvent};
use irig106_core::{PacketBuf, WholeEvent, WholePacketReader};
use std::{
    fmt,
    io::Read,
    iter::FusedIterator,
    mem::{size_of, size_of_val},
};
mod readings;
mod views;
pub use crate::setup_layout::{
    ExactSetupLayout as PacketLayout, LayoutPremise as Premise, SetupLayoutContext as Context,
};
pub use readings::*;
pub use views::*;

/// An observed multi-channel source context, never a Complete/governing record.
///
/// One input per Host (ADR-0044). No cross-file continuity is inferred. Setup
/// text copies once; original packet evidence stays scalar-owned, with zero core
/// credits. Use the SAME aggregate ledger for every operation; drop never refunds.
/// `changes` follows ADR-0043's retired reporting cutoff, not an archive replay.
/// See the [trust-C guide](https://github.com/TelemetryWorks/irig106-tmats/blob/main/docs/guide/time-seal-trust.md).
pub struct Host<'ctx> {
    inner: Producer<'ctx>,
    extra: usize,
}
impl<'ctx> Host<'ctx> {
    /// Reserve all fixed public/private controls once, and resolve immutable
    /// premises once. Labels/asserted start are provenance, not discovered truth.
    /// `active_limit` has no default: count simultaneous unsealed phases, not
    /// channels. Zero is valid but cannot admit a new owner. Capacity exhaustion
    /// requires abandoning and rescanning with a larger initial limit.
    pub fn admit(
        context: &'ctx Context<'ctx>,
        asserted_start: Option<&'ctx str>,
        active_limit: usize,
        budget: &mut ManagedBudget,
    ) -> Result<Self, Error> {
        let extra = extra_controls().ok_or_else(|| Error::kind_only(ErrorKind::SizeOverflow))?;
        context.resolve_once();
        Producer::admit_with_extra(
            context,
            SessionStart {
                label: asserted_start,
            },
            active_limit,
            budget,
            extra,
        )
        .map(|inner| Self { inner, extra })
        .map_err(Error::phase)
    }
    /// Attach exactly once, including after abandonment. This borrows the sole
    /// reader/buffer and performs no I/O. Successful attachment needs no credit
    /// beyond the already-paid controls (zero-byte reserve/commit).
    pub fn try_scope<'h, R: Read>(
        &'h mut self,
        reader: &'h mut WholePacketReader<R>,
        packet: &'h mut PacketBuf,
        recording: Option<u64>,
        input: Option<u64>,
        budget: &mut ManagedBudget,
    ) -> Result<Scope<'h, 'ctx, R>, Error> {
        self.inner
            .check_delivery_scope()
            .map_err(|_| Error::kind_only(ErrorKind::ScopeAlreadyAttached))?;
        delivery::DeliveryScope::admit_prepaid(reader, packet, self, (recording, input), budget)
            .map(|inner| Scope { inner })
            .map_err(Error::delivery)
    }
    /// Retained logical owner count; IDs never recycle.
    pub fn record_count(&self) -> usize {
        self.inner.owner_count()
    }
    /// Current phase-active memberships, excluding archived owners.
    pub fn active_count(&self) -> usize {
        self.inner.active_count()
    }
    /// Borrow a logical record, including an archived one.
    pub fn record(&self, ordinal: usize) -> Option<Record<'_>> {
        get(&self.inner.owners, ordinal).ok().map(|_| Record {
            host: self,
            id: ordinal,
        })
    }
    /// Explicit archive traversal, output-sensitive; never used by dispatch.
    pub fn records(&self) -> impl FusedIterator<Item = Record<'_>> + '_ {
        (0..self.record_count()).map(|id| Record { host: self, id })
    }
    /// The last committed A/changed-Q/S union in logical order; no archive scan.
    pub fn changes(&self) -> impl FusedIterator<Item = Change<'_>> + '_ {
        self.inner
            .output
            .iter(&self.inner.owners)
            .map(|(id, event, late)| Change {
                record: Record { host: self, id },
                event,
                late,
                terminal: self.inner.terminal.is_some(),
            })
            .fuse()
    }
    /// Retained first-occurrence prefix evidence.
    pub fn prefix_evidence(&self) -> impl FusedIterator<Item = Evidence<'_>> + '_ {
        (0..self.inner.prefix.len)
            .map(|n| Evidence {
                host: self,
                id: None,
                index: n,
            })
            .fuse()
    }
    /// Pre-first-receipt P, or None after transfer (intentionally unlike #241's empty view).
    pub fn pending_summary(&self) -> Option<crate::SetupSummary<'_>> {
        self.inner
            .pending_summary()
            .map(crate::SetupSummary::borrowed)
    }
    /// Original first/last P packet origins, if present.
    pub fn pending_range(&self) -> Option<(crate::SetupPacketOrigin, crate::SetupPacketOrigin)> {
        self.inner.recipient.pretext()
    }
    /// Qualified context terminal, not one fabricated EOF per archive.
    pub fn terminal(&self) -> Option<Terminal<'_>> {
        self.inner.terminal.map(Terminal::new)
    }
    /// Explicit O(retained inventory) query; allocator overhead/RSS/core pool are excluded.
    pub fn managed_bytes(&self) -> Option<usize> {
        self.inner.managed_bytes()?.checked_add(self.extra)
    }
}
impl fmt::Debug for Host<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Host")
            .field("records", &self.record_count())
            .field("active", &self.active_count())
            .finish_non_exhaustive()
    }
}
fn extra_controls() -> Option<usize> {
    // Reader type is borrowed only, so these generic controls do not contain R.
    size_of::<Host<'_>>()
        .checked_sub(size_of::<Producer<'_>>())?
        .checked_add(size_of::<Scope<'_, '_, std::io::Cursor<&[u8]>>>())?
        .checked_add(size_of::<Pending<'_, '_, std::io::Cursor<&[u8]>>>())?
        .checked_add(size_of::<ReadAccess<'_, std::io::Cursor<&[u8]>>>())?
        .checked_add(size_of::<Record<'_>>())?
        .checked_add(size_of::<Receipt<'_>>())?
        .checked_add(size_of::<Change<'_>>())?
        .checked_add(size_of::<Seal<'_>>())?
        .checked_add(size_of::<Continuity<'_>>())?
        .checked_add(size_of::<Evidence<'_>>())?
        .checked_add(size_of::<Terminal<'_>>())?
        .checked_add(size_of::<Error>())?
        .checked_add(size_of::<[Option<Reading<'_>>; 32]>())?
        .checked_add(query_controls()?)
}
fn opaque_bytes<T>(_: Option<T>) -> usize {
    size_of::<T>()
}
fn query_controls() -> Option<usize> {
    // None never invokes a view/factory. Infer each opaque iterator's REAL
    // enclosing layout, including adapters/inline front/back items. Operation
    // controls prepay one query of each kind; additional caller-held collections
    // or repeated retained views remain in the caller's declared domain.
    let shapes = [
        opaque_bytes(None::<&Host<'_>>.map(|h| h.records())),
        // The catalog output iterator header is already paid by Producer;
        // add only this public map's enclosing delta, never that header twice.
        opaque_bytes(None::<&Host<'_>>.map(|h| h.changes()))
            .checked_sub(size_of::<super::targeting::Changes<'_>>())?,
        opaque_bytes(None::<&Host<'_>>.map(|h| h.prefix_evidence())),
        opaque_bytes(None::<Record<'_>>.map(|r| r.fragments())),
        opaque_bytes(None::<Record<'_>>.map(|r| r.text_spans())),
        opaque_bytes(
            None::<Record<'_>>.map(|r| r.text_range(crate::Span::new(0, 0, 0).unwrap()).unwrap()),
        ),
        opaque_bytes(
            None::<Record<'_>>.map(|r| r.map_range(crate::Span::new(0, 0, 0).unwrap()).unwrap()),
        ),
        opaque_bytes(None::<Record<'_>>.map(|r| r.frames())),
        opaque_bytes(None::<Record<'_>>.map(|r| r.receipts())),
        opaque_bytes(None::<Record<'_>>.map(|r| r.join_witnesses())),
        opaque_bytes(None::<Record<'_>>.map(|r| r.evidence())),
        opaque_bytes(None::<Evidence<'_>>.map(|e| e.findings())),
        opaque_bytes(None::<Evidence<'_>>.map(|e| e.readings())),
    ];
    shapes
        .into_iter()
        .try_fold(size_of_val(&shapes), usize::checked_add)
}
impl<'ctx> DeliveryTarget<'ctx> for Host<'ctx> {
    fn check_scope(&self) -> Result<(), PhaseError> {
        self.inner.check_delivery_scope()
    }
    fn attach_scope_after_commit(&mut self) {
        self.inner.attach_delivery_scope_after_commit()
    }
    fn append(
        &mut self,
        _: usize,
        _: &crate::source_observation::CoreSetupObservation<'_>,
        _: &mut ManagedBudget,
        _: &mut Work,
    ) -> Result<SetupStreamEvent, PhaseError> {
        Err(PhaseError::Inconsistent)
    }
    fn observe(
        &mut self,
        r: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        self.inner.dispatch(r, b, w).map(|_| ())
    }
    fn terminal(
        &mut self,
        o: &Observation<'_, '_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        self.inner.terminal(o, b, w)
    }
    fn events(&self) -> impl Iterator<Item = SetupStreamEvent> + '_ {
        self.inner.events()
    }
    fn dispatch(
        &mut self,
        r: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<Option<SetupStreamEvent>, PhaseError> {
        self.inner.dispatch(r, b, w)
    }
}
/// Whether the next actual core call follows explicit core-refusal permission.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadKind {
    Next,
    ExplicitCoreRetry,
}
impl ReadKind {
    fn projected(k: delivery::ReadKind) -> Self {
        match k {
            delivery::ReadKind::Next => Self::Next,
            delivery::ReadKind::ExplicitCoreRetry => Self::ExplicitCoreRetry,
        }
    }
}
/// Actual projected outcome, separate from tmats acceptance.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Packet,
    CoreRefusal,
    Terminal,
    Fused,
}
/// One borrowed input attachment. Dropping it neither drains nor creates EOF.
pub struct Scope<'h, 'ctx, R: Read> {
    inner: delivery::DeliveryScope<'h, 'ctx, R, Host<'ctx>>,
}
impl<'ctx, R: Read> Scope<'_, 'ctx, R> {
    /// Shared retained results; live views exclude mutation.
    pub fn host(&self) -> &Host<'ctx> {
        self.inner.bank()
    }
    /// Lend the same reader/buffer for exactly one caller-issued core call.
    pub fn read_access(&mut self) -> Result<ReadAccess<'_, R>, Error> {
        self.inner
            .read_access()
            .map(|inner| ReadAccess { inner })
            .map_err(Error::delivery)
    }
    /// Project the original Result exactly once, retaining it even on projection error.
    pub fn project<'d>(
        &'d mut self,
        actual: &'d Result<Option<WholeEvent>, irig106_core::Error>,
    ) -> Result<Pending<'d, 'ctx, R>, Error> {
        self.inner
            .project(actual)
            .map(|inner| Pending {
                inner,
                accepted: false,
            })
            .map_err(Error::delivery)
    }
}
/// Exclusive loan; the caller, not tmats, performs I/O.
pub struct ReadAccess<'a, R: Read> {
    inner: delivery::ReadAccess<'a, R>,
}
impl<'a, R: Read> ReadAccess<'a, R> {
    pub fn into_parts(self) -> (&'a mut WholePacketReader<R>, &'a mut PacketBuf, ReadKind) {
        (
            self.inner.reader,
            self.inner.packet,
            ReadKind::projected(self.inner.kind),
        )
    }
}
/// Same actual delivery retained across explicit resource relief/retry. No ledger borrow.
pub struct Pending<'d, 'ctx, R: Read> {
    inner: delivery::Pending<'d, 'ctx, R, Host<'ctx>>,
    accepted: bool,
}
impl<'ctx, R: Read> Pending<'_, 'ctx, R> {
    pub fn actual(&self) -> &Result<Option<WholeEvent>, irig106_core::Error> {
        self.inner.actual()
    }
    pub fn packet(&self) -> &PacketBuf {
        self.inner.packet()
    }
    pub fn host(&self) -> &Host<'ctx> {
        self.inner.bank()
    }
    pub fn read_kind(&self) -> ReadKind {
        ReadKind::projected(self.inner.read_kind())
    }
    pub fn outcome(&self) -> Result<Outcome, Error> {
        self.inner
            .observation()
            .map(|o| match o {
                Observation::Packet(_) => Outcome::Packet,
                Observation::Refused { .. } => Outcome::CoreRefusal,
                Observation::Terminal { .. } => Outcome::Terminal,
                Observation::Fused(_) => Outcome::Fused,
            })
            .map_err(Error::ingress)
    }
    /// Accept once; resource errors preserve this Pending and all producer/ledger state.
    /// ActiveCapacityExceeded is permanent: abandon and rescan with a larger ceiling.
    pub fn try_apply(
        &mut self,
        budget: &mut ManagedBudget,
    ) -> Result<Option<SetupStreamEvent>, Error> {
        if self.accepted {
            return Err(Error::kind_only(ErrorKind::AlreadyAccepted));
        }
        let result = match self.outcome()? {
            Outcome::Packet => self.inner.try_dispatch(budget, &mut Work::default()),
            Outcome::CoreRefusal => return Err(Error::kind_only(ErrorKind::CoreRetryRequired)),
            Outcome::Terminal | Outcome::Fused => self
                .inner
                .try_terminal(budget, &mut Work::default())
                .map(|_| None),
        };
        match result {
            Ok(e) => {
                self.accepted = true;
                Ok(e)
            }
            Err(DeliveryError::Phase(e)) => Err(Error::phase(e)),
            Err(e) => Err(Error::delivery(e)),
        }
    }
    /// Only for an actual core refusal; never substitutes for tmats retry.
    pub fn permit_core_retry(&mut self) -> Result<(), Error> {
        if self.accepted {
            return Err(Error::kind_only(ErrorKind::AlreadyAccepted));
        }
        self.inner.permit_core_retry().map_err(Error::delivery)?;
        self.accepted = true;
        Ok(())
    }
    /// None before acceptance/after retry permission; otherwise last accepted changes.
    pub fn changes(&self) -> Option<impl FusedIterator<Item = Change<'_>> + '_> {
        (self.accepted
            && matches!(
                self.outcome(),
                Ok(Outcome::Packet | Outcome::Terminal | Outcome::Fused)
            ))
        .then(|| self.host().changes())
    }
}
macro_rules! debug_protocol {($($t:ident),*)=>{$(impl<R:Read> fmt::Debug for $t<'_,R>{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.debug_struct(stringify!($t)).finish_non_exhaustive()}})*};}
debug_protocol!(ReadAccess);
impl<R: Read> fmt::Debug for Scope<'_, '_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scope").finish_non_exhaustive()
    }
}
impl<R: Read> fmt::Debug for Pending<'_, '_, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pending")
            .field("accepted", &self.accepted)
            .finish_non_exhaustive()
    }
}
/// Stable refusal categories. Resource refusal never means malformed TMATS.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    BudgetExhausted,
    AllocationFailed,
    SizeOverflow,
    ActiveCapacityExceeded,
    ScopeAlreadyAttached,
    ReadRequired,
    ProjectionOutstanding,
    UnfinishedDelivery,
    AlreadyAccepted,
    WrongOutcome,
    CoreRetryRequired,
    SourceOrder,
    ProjectionUnavailable,
    UnavailableMembership,
    UnavailableSeed,
    InconsistentEvidence,
}
/// Bounded error; no retained core block or original Result. Not Clone/Copy/Eq.
#[derive(Debug)]
pub struct Error {
    kind: ErrorKind,
    budget: Option<BudgetExhausted>,
    phase: Option<AdmissionPhase>,
}
impl Error {
    fn kind_only(kind: ErrorKind) -> Self {
        Self {
            kind,
            budget: None,
            phase: None,
        }
    }
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }
    pub fn budget(&self) -> Option<BudgetExhausted> {
        self.budget
    }
    pub fn admission_phase(&self) -> Option<AdmissionPhase> {
        self.phase
    }
    pub fn requested_additional(&self) -> Option<usize> {
        self.budget.map(|b| b.requested())
    }
    fn ingress(e: IngressError) -> Self {
        Self::kind_only(match e {
            IngressError::OrdinalExhausted => ErrorKind::SizeOverflow,
            IngressError::InconsistentSource
            | IngressError::Projection(
                crate::source_observation::ProjectionError::InconsistentSource,
            ) => ErrorKind::InconsistentEvidence,
            IngressError::Projection(crate::source_observation::ProjectionError::Data(_)) => {
                ErrorKind::ProjectionUnavailable
            }
            _ => ErrorKind::ProjectionUnavailable,
        })
    }
    fn phase(e: PhaseError) -> Self {
        use super::super::super::AdmissionError as A;
        match e {
            PhaseError::Admission(A::BudgetExhausted {
                phase,
                limit,
                charged,
                requested,
                overflowed,
            }) => Self {
                kind: if overflowed {
                    ErrorKind::SizeOverflow
                } else {
                    ErrorKind::BudgetExhausted
                },
                budget: requested.map(|requested| {
                    BudgetExhausted::from_refusal(limit, charged, requested, overflowed)
                }),
                phase: Some(phase),
            },
            PhaseError::Admission(A::Pair(e)) => Self::pair(e),
            PhaseError::Admission(A::Allocation(_)) => Self::kind_only(ErrorKind::AllocationFailed),
            PhaseError::Capacity => Self::kind_only(ErrorKind::ActiveCapacityExceeded),
            PhaseError::Overflow => Self::kind_only(ErrorKind::SizeOverflow),
            PhaseError::SourceOrder => Self::kind_only(ErrorKind::SourceOrder),
            PhaseError::UnavailableMembership | PhaseError::ExistingAppendUnavailable => {
                Self::kind_only(ErrorKind::UnavailableMembership)
            }
            PhaseError::UnavailableSeed => Self::kind_only(ErrorKind::UnavailableSeed),
            _ => Self::kind_only(ErrorKind::InconsistentEvidence),
        }
    }
    fn pair(e: crate::ProvenancedSetupAdmissionError) -> Self {
        use crate::{ProvenancedSetupAdmissionError as P, SetupProvenanceAdmissionError as M};
        match e {
            P::PayloadAllocation(_) | P::Provenance(M::Allocation(_)) => {
                Self::kind_only(ErrorKind::AllocationFailed)
            }
            P::BudgetExhausted {
                phase,
                limit,
                charged,
                requested,
                overflowed,
            }
            | P::Provenance(M::BudgetExhausted {
                phase,
                limit,
                charged,
                requested,
                overflowed,
            }) => Self::phase(PhaseError::Admission(
                super::super::super::AdmissionError::BudgetExhausted {
                    phase,
                    limit,
                    charged,
                    requested,
                    overflowed,
                },
            )),
            P::Provenance(M::LengthOverflow { .. }) => Self::kind_only(ErrorKind::SizeOverflow),
            _ => Self::kind_only(ErrorKind::InconsistentEvidence),
        }
    }
    fn delivery(e: DeliveryError) -> Self {
        match e {
            DeliveryError::Budget(b) => Self {
                kind: ErrorKind::BudgetExhausted,
                budget: Some(b),
                phase: Some(AdmissionPhase::Preflight),
            },
            DeliveryError::SizeOverflow => Self::kind_only(ErrorKind::SizeOverflow),
            DeliveryError::ReadRequired => Self::kind_only(ErrorKind::ReadRequired),
            DeliveryError::ProjectionOutstanding => {
                Self::kind_only(ErrorKind::ProjectionOutstanding)
            }
            DeliveryError::UnfinishedDelivery => Self::kind_only(ErrorKind::UnfinishedDelivery),
            DeliveryError::AlreadyAccepted => Self::kind_only(ErrorKind::AlreadyAccepted),
            DeliveryError::WrongOutcome => Self::kind_only(ErrorKind::WrongOutcome),
            DeliveryError::CoreRetryRequired => Self::kind_only(ErrorKind::CoreRetryRequired),
            DeliveryError::Ingress(e) => Self::ingress(e),
            DeliveryError::Phase(e) => Self::phase(e),
        }
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "core host refusal: {:?}", self.kind)
    }
}
impl std::error::Error for Error {}
#[cfg(test)]
mod tests;

// Target pins are accounting evidence, not a public ABI/layout guarantee.
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<Host<'_>>() == 56056);
    assert!(size_of::<Scope<'_, '_, std::io::Cursor<&[u8]>>>() == 168);
    assert!(size_of::<Pending<'_, '_, std::io::Cursor<&[u8]>>>() == 192);
};
#[cfg(all(target_pointer_width = "32", not(target_arch = "wasm32")))]
const _: () = {
    assert!(size_of::<Host<'_>>() == 37884);
    assert!(size_of::<Scope<'_, '_, std::io::Cursor<&[u8]>>>() == 136);
    assert!(size_of::<Pending<'_, '_, std::io::Cursor<&[u8]>>>() == 120);
};
// wasm32 has a different aggregate layout from i686; keep its pins separate.
#[cfg(target_arch = "wasm32")]
const _: () = {
    assert!(size_of::<Host<'_>>() == 44808);
    assert!(size_of::<Scope<'_, '_, std::io::Cursor<&[u8]>>>() == 152);
    assert!(size_of::<Pending<'_, '_, std::io::Cursor<&[u8]>>>() == 144);
};
