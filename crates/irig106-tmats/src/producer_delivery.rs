//! R2d-a private delivery fence. Authority: record-producer-coupling-contract §2.
//! No I/O is performed here; actual host sequencing remains a separate gate.
use crate::{
    BudgetExhausted, ManagedBudget, SetupStreamEvent,
    setup_sequence::mapped::phase::{Bank, PhaseError, Work},
    traversal_ingress::{IngressError, Observation, TraversalIngress},
};
use irig106_core::{Error as CoreError, PacketBuf, WholeEvent, WholePacketReader};
use std::{io::Read, mem::size_of};

type ActualResult = Result<Option<WholeEvent>, CoreError>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ReadKind {
    Next,
    ExplicitCoreRetry,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Gate {
    Ready(ReadKind),
    AwaitingProjection(ReadKind),
    Pending,
}
#[derive(Debug)]
pub(crate) enum DeliveryError {
    Budget(BudgetExhausted),
    SizeOverflow,
    ReadRequired,
    ProjectionOutstanding,
    UnfinishedDelivery,
    AlreadyAccepted,
    WrongOutcome,
    CoreRetryRequired,
    Ingress(IngressError),
    Phase(PhaseError),
}
impl std::fmt::Display for DeliveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Budget(e) => write!(f, "delivery control budget: {e:?}"),
            Self::Ingress(e) => write!(f, "delivery ingress: {e:?}"),
            Self::Phase(e) => write!(f, "delivery reduction: {e}"),
            other => write!(f, "delivery protocol: {other:?}"),
        }
    }
}
impl From<PhaseError> for DeliveryError {
    fn from(e: PhaseError) -> Self {
        Self::Phase(e)
    }
}
/// Borrowed access to the SAME caller-owned objects; no read or clear occurs here.
/// The host performs exactly one actual core call, then supplies its Result.
/// This private access is not authentication against fabricated caller I/O.
pub(crate) struct ReadAccess<'a, R: Read> {
    pub(crate) reader: &'a mut WholePacketReader<R>,
    pub(crate) packet: &'a mut PacketBuf,
    pub(crate) kind: ReadKind,
}
/// Fixed private controls plus prepaid read/pending-operation capacity.
/// The bank is already admitted and borrowed, never adopted or recharged.
/// A fresh scope is an explicit input boundary, not proof of continuity with an
/// abandoned scope. Dynamic source lifecycle belongs to R2d-b/c.
pub(crate) struct DeliveryScope<'host, 'ctx, R: Read> {
    reader: &'host mut WholePacketReader<R>,
    packet: &'host mut PacketBuf,
    bank: &'host mut Bank<'ctx>,
    ingress: TraversalIngress,
    gate: Gate,
}
fn controls(scope: usize, access: usize, pending: usize) -> Option<usize> {
    scope.checked_add(access)?.checked_add(pending)
}
impl<'host, 'ctx, R: Read> DeliveryScope<'host, 'ctx, R> {
    pub(crate) fn control_bytes() -> Option<usize> {
        controls(
            size_of::<Self>(),
            size_of::<ReadAccess<'_, R>>(),
            size_of::<Pending<'_, 'ctx, R>>(),
        )
    }
    pub(crate) fn admit(
        reader: &'host mut WholePacketReader<R>,
        packet: &'host mut PacketBuf,
        bank: &'host mut Bank<'ctx>,
        labels: (Option<u64>, Option<u64>),
        budget: &mut ManagedBudget,
    ) -> Result<Self, DeliveryError> {
        let charge = Self::control_bytes().ok_or(DeliveryError::SizeOverflow)?;
        let reservation = budget.reserve(charge).map_err(DeliveryError::Budget)?;
        // No input-dependent stack owner, allocation, read, capture or bank edit.
        let scope = Self {
            reader,
            packet,
            bank,
            ingress: TraversalIngress::new(labels.0, labels.1),
            gate: Gate::Ready(ReadKind::Next),
        };
        reservation.commit(charge).map_err(DeliveryError::Budget)?;
        Ok(scope)
    }
    pub(crate) fn bank(&self) -> &Bank<'ctx> {
        self.bank
    }
    pub(crate) fn read_access(&mut self) -> Result<ReadAccess<'_, R>, DeliveryError> {
        crate::work_counter::input(1);
        let kind = match self.gate {
            Gate::Ready(kind) => kind,
            Gate::AwaitingProjection(_) => return Err(DeliveryError::ProjectionOutstanding),
            Gate::Pending => return Err(DeliveryError::UnfinishedDelivery),
        };
        self.gate = Gate::AwaitingProjection(kind);
        Ok(ReadAccess {
            reader: self.reader,
            packet: self.packet,
            kind,
        })
    }
    pub(crate) fn project<'d>(
        &'d mut self,
        actual: &'d ActualResult,
    ) -> Result<Pending<'d, 'ctx, R>, DeliveryError> {
        crate::work_counter::input(1);
        let read_kind = match self.gate {
            Gate::AwaitingProjection(kind) => kind,
            Gate::Ready(_) => return Err(DeliveryError::ReadRequired),
            Gate::Pending => return Err(DeliveryError::UnfinishedDelivery),
        };
        let projected = self.ingress.observe(self.reader, self.packet, actual);
        // Even failed projection preserves a borrowed delivery and blocks reads.
        // Successful ingress is NEVER repeated during a tmats admission retry.
        self.gate = Gate::Pending;
        Ok(Pending {
            _reader: self.reader,
            packet: self.packet,
            bank: self.bank,
            ingress: &mut self.ingress,
            gate: &mut self.gate,
            actual,
            projected,
            read_kind,
        })
    }
}
/// One projected delivery, tied to the same reader/packet/bank loans. No Clone,
/// constructor, owned block/history or ManagedBudget reservation. Dropping an
/// unaccepted guard leaves Gate::Pending, never silently permits a fresh read.
pub(crate) struct Pending<'d, 'ctx, R: Read> {
    _reader: &'d mut WholePacketReader<R>,
    packet: &'d PacketBuf,
    bank: &'d mut Bank<'ctx>,
    ingress: &'d mut TraversalIngress,
    gate: &'d mut Gate,
    actual: &'d ActualResult,
    projected: Result<Observation<'d, 'd>, IngressError>,
    read_kind: ReadKind,
}
impl<'ctx, R: Read> Pending<'_, 'ctx, R> {
    pub(crate) fn actual(&self) -> &ActualResult {
        self.actual
    }
    pub(crate) fn packet(&self) -> &PacketBuf {
        self.packet
    }
    pub(crate) fn observation(&self) -> Result<&Observation<'_, '_>, IngressError> {
        self.projected.as_ref().map_err(|e| *e)
    }
    pub(crate) fn bank(&self) -> &Bank<'ctx> {
        self.bank
    }
    pub(crate) fn read_kind(&self) -> ReadKind {
        self.read_kind
    }
    pub(crate) fn events(&self) -> Option<impl Iterator<Item = SetupStreamEvent> + '_> {
        // Do not relabel the previous packet's slots as this pending/terminal
        // outcome. Original terminal/error evidence remains in observation().
        (matches!(*self.gate, Gate::Ready(_))
            && matches!(self.projected, Ok(Observation::Packet(_))))
        .then(|| self.bank.events())
    }
    fn check_pending(&self) -> Result<(), DeliveryError> {
        if *self.gate != Gate::Pending {
            return Err(DeliveryError::AlreadyAccepted);
        }
        self.projected
            .as_ref()
            .map(|_| ())
            .map_err(|e| DeliveryError::Ingress(*e))
    }
    pub(crate) fn try_append(
        &mut self,
        index: usize,
        budget: &mut ManagedBudget,
        work: &mut Work,
    ) -> Result<SetupStreamEvent, DeliveryError> {
        crate::work_counter::input(1);
        self.check_pending()?;
        let Ok(Observation::Packet(raw)) = &self.projected else {
            return Err(DeliveryError::WrongOutcome);
        };
        let event = self.bank.append(index, raw, budget, work)?;
        *self.gate = Gate::Ready(ReadKind::Next);
        Ok(event)
    }
    pub(crate) fn try_observe(
        &mut self,
        budget: &mut ManagedBudget,
        work: &mut Work,
    ) -> Result<(), DeliveryError> {
        crate::work_counter::input(1);
        self.check_pending()?;
        let Ok(Observation::Packet(raw)) = &self.projected else {
            return Err(DeliveryError::WrongOutcome);
        };
        self.bank.observe(raw, budget, work)?;
        *self.gate = Gate::Ready(ReadKind::Next);
        Ok(())
    }
    pub(crate) fn try_terminal(
        &mut self,
        budget: &mut ManagedBudget,
        work: &mut Work,
    ) -> Result<(), DeliveryError> {
        crate::work_counter::input(1);
        self.check_pending()?;
        let projected = self.projected.as_ref().expect("checked projection");
        match projected {
            Observation::Refused { .. } => return Err(DeliveryError::CoreRetryRequired),
            Observation::Packet(_) => return Err(DeliveryError::WrongOutcome),
            Observation::Terminal { .. } | Observation::Fused(_) => (),
        }
        self.bank.terminal(projected, budget, work)?;
        *self.gate = Gate::Ready(ReadKind::Next);
        Ok(())
    }
    /// Authorizes ONLY an explicit subsequent core call; it does not perform one.
    /// No producer acceptance/ordinal is published for a refused header.
    pub(crate) fn permit_core_retry(&mut self) -> Result<(), DeliveryError> {
        crate::work_counter::input(1);
        self.check_pending()?;
        if !matches!(self.projected, Ok(Observation::Refused { .. })) {
            return Err(DeliveryError::WrongOutcome);
        }
        self.ingress
            .permit_retry()
            .map_err(DeliveryError::Ingress)?;
        *self.gate = Gate::Ready(ReadKind::ExplicitCoreRetry);
        Ok(())
    }
}

#[cfg(test)]
// Crate-private test fixture sharing keeps ledger fault injection in budget tests.
pub(crate) mod tests;
