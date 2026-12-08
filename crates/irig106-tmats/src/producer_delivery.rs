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
// Closed private endpoint set. Dispatch derives membership inside the dynamic
// producer; an owner index cannot authorise dynamic activation.
mod sealed {
    pub trait Sealed {}
    impl Sealed for crate::setup_sequence::mapped::phase::paged::host::Host<'_> {}
    impl Sealed for super::Bank<'_> {}
    impl Sealed for crate::setup_sequence::mapped::phase::dynamic::Producer<'_> {}
    impl Sealed for crate::setup_sequence::mapped::phase::paged::Producer<'_> {}
}
pub(crate) trait DeliveryTarget<'c>: sealed::Sealed {
    fn check_scope(&self) -> Result<(), PhaseError> {
        Ok(())
    }
    fn attach_scope_after_commit(&mut self) {}
    fn append(
        &mut self,
        index: usize,
        raw: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<SetupStreamEvent, PhaseError>;
    fn observe(
        &mut self,
        raw: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError>;
    fn terminal(
        &mut self,
        o: &Observation<'_, '_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError>;
    fn events(&self) -> impl Iterator<Item = SetupStreamEvent> + '_;
    fn dispatch(
        &mut self,
        _raw: &crate::source_observation::CoreSetupObservation<'_>,
        _b: &mut ManagedBudget,
        _w: &mut Work,
    ) -> Result<Option<SetupStreamEvent>, PhaseError> {
        Err(PhaseError::Inconsistent)
    }
}
impl<'c> DeliveryTarget<'c> for Bank<'c> {
    fn append(
        &mut self,
        i: usize,
        r: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<SetupStreamEvent, PhaseError> {
        Bank::append(self, i, r, b, w)
    }
    fn observe(
        &mut self,
        r: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        Bank::observe(self, r, b, w)
    }
    fn terminal(
        &mut self,
        o: &Observation<'_, '_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        Bank::terminal(self, o, b, w)
    }
    fn events(&self) -> impl Iterator<Item = SetupStreamEvent> + '_ {
        Bank::events(self)
    }
}
impl<'c> DeliveryTarget<'c> for crate::setup_sequence::mapped::phase::dynamic::Producer<'c> {
    fn check_scope(&self) -> Result<(), PhaseError> {
        self.check_delivery_scope()
    }
    fn attach_scope_after_commit(&mut self) {
        self.attach_delivery_scope_after_commit();
    }
    fn append(
        &mut self,
        _i: usize,
        _r: &crate::source_observation::CoreSetupObservation<'_>,
        _b: &mut ManagedBudget,
        _w: &mut Work,
    ) -> Result<SetupStreamEvent, PhaseError> {
        Err(PhaseError::Inconsistent)
    }
    fn observe(
        &mut self,
        r: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        if r.source().packet_facts().data_type() == 1 {
            return Err(PhaseError::UnavailableMembership);
        }
        self.dispatch(r, b, w).map(|_| ())
    }
    fn terminal(
        &mut self,
        o: &Observation<'_, '_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        Self::terminal(self, o, b, w)
    }
    fn events(&self) -> impl Iterator<Item = SetupStreamEvent> + '_ {
        Self::events(self)
    }
    fn dispatch(
        &mut self,
        r: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<Option<SetupStreamEvent>, PhaseError> {
        Self::dispatch(self, r, b, w)
    }
}
impl<'c> DeliveryTarget<'c> for crate::setup_sequence::mapped::phase::paged::Producer<'c> {
    fn check_scope(&self) -> Result<(), PhaseError> {
        self.check_delivery_scope()
    }
    fn attach_scope_after_commit(&mut self) {
        self.attach_delivery_scope_after_commit();
    }
    fn append(
        &mut self,
        _i: usize,
        _r: &crate::source_observation::CoreSetupObservation<'_>,
        _b: &mut ManagedBudget,
        _w: &mut Work,
    ) -> Result<SetupStreamEvent, PhaseError> {
        Err(PhaseError::Inconsistent)
    }
    fn observe(
        &mut self,
        r: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        if r.source().packet_facts().data_type() == 1 {
            return Err(PhaseError::UnavailableMembership);
        }
        self.dispatch(r, b, w).map(|_| ())
    }
    fn terminal(
        &mut self,
        o: &Observation<'_, '_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        Self::terminal(self, o, b, w)
    }
    fn events(&self) -> impl Iterator<Item = SetupStreamEvent> + '_ {
        Self::events(self)
    }
    fn dispatch(
        &mut self,
        r: &crate::source_observation::CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<Option<SetupStreamEvent>, PhaseError> {
        Self::dispatch(self, r, b, w)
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
pub(crate) struct DeliveryScope<'host, 'ctx, R: Read, B: DeliveryTarget<'ctx> = Bank<'ctx>> {
    reader: &'host mut WholePacketReader<R>,
    packet: &'host mut PacketBuf,
    bank: &'host mut B,
    _context: std::marker::PhantomData<&'ctx ()>,
    ingress: TraversalIngress,
    gate: Gate,
}
fn controls(scope: usize, access: usize, pending: usize) -> Option<usize> {
    scope.checked_add(access)?.checked_add(pending)
}
impl<'host, 'ctx, R: Read, B: DeliveryTarget<'ctx>> DeliveryScope<'host, 'ctx, R, B> {
    pub(crate) fn control_bytes() -> Option<usize> {
        controls(
            size_of::<Self>(),
            size_of::<ReadAccess<'_, R>>(),
            size_of::<Pending<'_, 'ctx, R, B>>(),
        )
    }
    pub(crate) fn admit(
        reader: &'host mut WholePacketReader<R>,
        packet: &'host mut PacketBuf,
        bank: &'host mut B,
        labels: (Option<u64>, Option<u64>),
        budget: &mut ManagedBudget,
    ) -> Result<Self, DeliveryError> {
        bank.check_scope()?;
        let charge = Self::control_bytes().ok_or(DeliveryError::SizeOverflow)?;
        let reservation = budget.reserve(charge).map_err(DeliveryError::Budget)?;
        reservation.commit(charge).map_err(DeliveryError::Budget)?;
        Ok(Self::from_prepaid(reader, packet, bank, labels))
    }
    pub(crate) fn admit_prepaid(
        reader: &'host mut WholePacketReader<R>,
        packet: &'host mut PacketBuf,
        bank: &'host mut B,
        labels: (Option<u64>, Option<u64>),
        budget: &mut ManagedBudget,
    ) -> Result<Self, DeliveryError> {
        bank.check_scope()?;
        let reservation = budget.reserve(0).map_err(DeliveryError::Budget)?;
        reservation.commit(0).map_err(DeliveryError::Budget)?;
        Ok(Self::from_prepaid(reader, packet, bank, labels))
    }
    fn from_prepaid(
        reader: &'host mut WholePacketReader<R>,
        packet: &'host mut PacketBuf,
        bank: &'host mut B,
        labels: (Option<u64>, Option<u64>),
    ) -> Self {
        bank.attach_scope_after_commit();
        Self {
            reader,
            packet,
            bank,
            _context: std::marker::PhantomData,
            ingress: TraversalIngress::new(labels.0, labels.1),
            gate: Gate::Ready(ReadKind::Next),
        }
    }
    pub(crate) fn bank(&self) -> &B {
        self.bank
    }
    #[cfg(test)]
    pub(crate) fn ready_bank_mut_for_test(&mut self) -> Result<&mut B, DeliveryError> {
        if !matches!(self.gate, Gate::Ready(_)) {
            return Err(DeliveryError::UnfinishedDelivery);
        }
        Ok(self.bank)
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
    ) -> Result<Pending<'d, 'ctx, R, B>, DeliveryError> {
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
            _context: std::marker::PhantomData,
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
pub(crate) struct Pending<'d, 'ctx, R: Read, B: DeliveryTarget<'ctx> = Bank<'ctx>> {
    _reader: &'d mut WholePacketReader<R>,
    packet: &'d PacketBuf,
    bank: &'d mut B,
    _context: std::marker::PhantomData<&'ctx ()>,
    ingress: &'d mut TraversalIngress,
    gate: &'d mut Gate,
    actual: &'d ActualResult,
    projected: Result<Observation<'d, 'd>, IngressError>,
    read_kind: ReadKind,
}
impl<'ctx, R: Read, B: DeliveryTarget<'ctx>> Pending<'_, 'ctx, R, B> {
    pub(crate) fn actual(&self) -> &ActualResult {
        self.actual
    }
    pub(crate) fn packet(&self) -> &PacketBuf {
        self.packet
    }
    pub(crate) fn observation(&self) -> Result<&Observation<'_, '_>, IngressError> {
        self.projected.as_ref().map_err(|e| *e)
    }
    pub(crate) fn bank(&self) -> &B {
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
    pub(crate) fn try_dispatch(
        &mut self,
        budget: &mut ManagedBudget,
        work: &mut Work,
    ) -> Result<Option<SetupStreamEvent>, DeliveryError> {
        self.check_pending()?;
        let Ok(Observation::Packet(raw)) = &self.projected else {
            return Err(DeliveryError::WrongOutcome);
        };
        let event = self.bank.dispatch(raw, budget, work)?;
        *self.gate = Gate::Ready(ReadKind::Next);
        Ok(event)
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

// The core complete-packet path always has a readable header channel. Exercise
// the existing fully-unavailable sideband seam while retaining the real scope
// fence; this is not a public/production injection or a completed packet claim.
#[cfg(test)]
impl<'ctx, R: Read>
    DeliveryScope<'_, 'ctx, R, crate::setup_sequence::mapped::phase::paged::Producer<'ctx>>
{
    pub(crate) fn unavailable_unknown_for_test(
        &mut self,
        o: crate::SetupPacketObservation,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), DeliveryError> {
        if !matches!(self.gate, Gate::Ready(_)) {
            return Err(DeliveryError::UnfinishedDelivery);
        }
        self.bank
            .observe_unavailable_unknown(o, b, w)
            .map_err(DeliveryError::Phase)
    }
}
