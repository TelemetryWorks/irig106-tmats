//! ADR-0043 producer-only summary mode. Ordinary mapped/public modes unchanged.
use super::*;
use crate::setup_sequence::mapped::summary::Summary;

pub(crate) type ProducerCandidate = MappedCandidate<ProducerPayload>;
#[derive(Debug)]
pub(crate) struct ProducerPayload(pub(super) CorePayload);
// This closed mode deliberately has NO automatic per-candidate record_summary
// hook. The enclosing producer chooses and validates exactly ONE destination.
impl Mode for ProducerPayload {
    type Summary = ReceiptSummary;
    type Pending<'p> = payload::PendingCore<'p>;
    fn empty_summary() -> ReceiptSummary {
        ReceiptSummary::new()
    }
    fn preflight(
        p: Option<CorePacketSource<'_>>,
        o: SetupPacketObservation,
        t: bool,
    ) -> Result<(), AdmissionError> {
        CorePayload::preflight(p, o, t)
    }
    fn check_text(
        p: Option<CorePacketSource<'_>>,
        s: Source<'_, '_, '_>,
        o: SetupPacketObservation,
    ) -> Result<(), AdmissionError> {
        CorePayload::check_text(p, s, o)
    }
    fn capture<'p>(
        p: Option<CorePacketSource<'p>>,
        r: &BudgetReservation<'_>,
    ) -> Result<Self::Pending<'p>, AdmissionError> {
        CorePayload::capture(p, r)
    }
    fn validate(
        p: &Self::Pending<'_>,
        s: Option<CorePacketSource<'_>>,
        o: SetupPacketObservation,
        t: bool,
    ) -> Result<(), AdmissionError> {
        CorePayload::validate(p, s, o, t)
    }
    fn finish(p: Self::Pending<'_>) -> Self {
        Self(CorePayload::finish(p))
    }
}
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct ReceiptSummary {
    pub(crate) data: Summary,
    closed_by: Option<ReceiptLink>,
    pub(crate) pretext: Option<(SetupPacketOrigin, SetupPacketOrigin)>,
}
impl ReceiptSummary {
    fn new() -> Self {
        Self {
            data: Summary::new(),
            closed_by: None,
            pretext: None,
        }
    }
    #[cfg(test)]
    pub(super) fn closed_by_for_test(&self) -> Option<ReceiptLink> {
        self.closed_by
    }
    pub(super) fn closed_by(&self) -> Option<ReceiptLink> {
        self.closed_by
    }
    pub(crate) fn interval_closed(&self) -> bool {
        self.closed_by.is_some()
    }
    pub(crate) fn label(&self) -> &'static str {
        "receipt summary; not complete per-packet provenance"
    }
}
impl std::fmt::Debug for ReceiptSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReceiptSummary")
            .field("label", &self.label())
            .field("data", &self.data)
            .field("pretext", &self.pretext)
            .field("closed_by", &self.closed_by)
            .finish()
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Context {
    generation: u64,
    destination: Option<ReceiptLink>,
    pending: Summary,
    pretext: Option<(SetupPacketOrigin, SetupPacketOrigin)>,
}
impl Context {
    pub(super) fn new() -> Self {
        Self {
            generation: 0,
            destination: None,
            pending: Summary::new(),
            pretext: None,
        }
    }
    pub(super) fn pretext(&self) -> Option<(SetupPacketOrigin, SetupPacketOrigin)> {
        self.pretext
    }
    pub(super) fn destination(&self) -> Option<ReceiptLink> {
        self.destination
    }
    pub(super) fn pending(&self) -> Option<&Summary> {
        self.destination.is_none().then_some(&self.pending)
    }
    pub(super) fn validate_destination(
        &self,
        owners: &(impl ReceiptLookup + ?Sized),
    ) -> Result<(), PhaseError> {
        // Called before E3b reservation/build: generation exhaustion is not a
        // late allocation/copy failure, and cannot wrap a stale plan back alive.
        self.generation.checked_add(1).ok_or(PhaseError::Overflow)?;
        if let Some(link) = self.destination {
            if Self::validate_link(owners, link)?
                .summary
                .closed_by
                .is_some()
            {
                return Err(PhaseError::Inconsistent);
            }
        }
        Ok(())
    }
    fn validate_link(
        owners: &(impl ReceiptLookup + ?Sized),
        link: ReceiptLink,
    ) -> Result<&Entry<ProducerPayload>, PhaseError> {
        let entry = owners
            .entry(link.owner, link.ordinal)
            .ok_or(PhaseError::Inconsistent)?;
        if entry.receipt != link.receipt {
            return Err(PhaseError::Inconsistent);
        }
        Ok(entry)
    }
    pub(super) fn text(
        &self,
        owner: usize,
        mapped: &dyn ProducerRead,
        ready: &dyn TextProof,
        packet: CorePacketSource<'_>,
    ) -> Result<Change, PhaseError> {
        if ready.validate(mapped).is_err()
            || !std::ptr::eq(
                packet.info(),
                ready.packet().ok_or(PhaseError::Inconsistent)?.info(),
            )
        {
            return Err(PhaseError::Inconsistent);
        }
        let link = ReceiptLink {
            owner,
            ordinal: ready
                .receipt()
                .pair_ordinal
                .ok_or(PhaseError::Inconsistent)?,
            receipt: ready.receipt(),
        };
        if link.ordinal != mapped.receipt_count() {
            return Err(PhaseError::Inconsistent);
        }
        crate::work_counter::input(1);
        let mut summary = ReceiptSummary::new();
        if self.destination.is_none() {
            summary.data = self.pending;
            summary.pretext = self.pretext;
        }
        summary.data.record(
            mapped.state(),
            ready.after_state(),
            ready.receipt().event,
            Some(packet),
        );
        Ok(Change {
            receiver: self,
            before: *self,
            after: Self {
                generation: self.generation.checked_add(1).ok_or(PhaseError::Overflow)?,
                destination: Some(link),
                pending: Summary::new(),
                pretext: None,
            },
            write: Some((link, summary)),
            close: self.destination,
        })
    }
    pub(super) fn observe(
        &self,
        owners: &impl ReceiptLookup,
        plans: &[Option<Plan>],
        observation: SetupPacketObservation,
        packet: Option<CorePacketSource<'_>>,
    ) -> Result<Change, PhaseError> {
        self.observe_with(
            owners,
            |id| plans.get(id).and_then(Option::as_ref).and_then(|p| p.join),
            observation,
            packet,
        )
    }
    pub(super) fn observe_with(
        &self,
        owners: &(impl ReceiptLookup + ?Sized),
        join: impl Fn(usize) -> Option<NoTextPlan>,
        observation: SetupPacketObservation,
        packet: Option<CorePacketSource<'_>>,
    ) -> Result<Change, PhaseError> {
        crate::work_counter::input(1);
        CorePayload::preflight(packet, observation, false)?;
        let mut next = *self;
        next.generation = next.generation.checked_add(1).ok_or(PhaseError::Overflow)?;
        let write = if let Some(link) = self.destination {
            let entry = Self::validate_link(owners, link)?;
            if entry.summary.closed_by.is_some() {
                return Err(PhaseError::Inconsistent);
            }
            let p = join(link.owner).ok_or(PhaseError::Inconsistent)?;
            let mut s = entry.summary;
            s.data
                .record(p.before, p.preview.state(), p.preview.event(), packet);
            Some((link, s))
        } else {
            next.pending.record_pending(observation, packet);
            next.pretext = Some((
                next.pretext.map_or(observation.origin, |p| p.0),
                observation.origin,
            ));
            None
        };
        Ok(Change {
            receiver: self,
            before: *self,
            after: next,
            write,
            close: None,
        })
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Change {
    receiver: *const Context,
    before: Context,
    after: Context,
    write: Option<(ReceiptLink, ReceiptSummary)>,
    close: Option<ReceiptLink>,
}
impl Change {
    pub(super) fn validate(&self, context: &Context) -> Result<(), PhaseError> {
        crate::work_counter::input(1);
        if !std::ptr::eq(context, self.receiver) || self.before != *context {
            return Err(PhaseError::Inconsistent);
        }
        Ok(())
    }
    // All destination/source/receipt shapes were checked before the ONE enclosing
    // commit. No allocation, user callback, lookup failure or debit follows it.
    pub(super) fn apply(self, context: &mut Context, owners: &mut impl ReceiptLookupMut) {
        crate::work_counter::input(1);
        if let Some(old) = self.close {
            owners
                .entry_mut(old.owner, old.ordinal)
                .expect("validated summary owner")
                .summary
                .closed_by = self.after.destination;
        }
        if let Some((link, summary)) = self.write {
            owners
                .entry_mut(link.owner, link.ordinal)
                .expect("validated summary owner")
                .summary = summary;
        }
        #[cfg(test)]
        audit::record(self.write.map(|(link, _)| link));
        *context = self.after;
    }
}

pub(super) struct Scratch<'a>(pub(super) &'a mut Option<Change>);
impl Drop for Scratch<'_> {
    fn drop(&mut self) {
        *self.0 = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recipient_generation_exhaustion_refuses_before_pending_mutation() {
        let mut context = Context::new();
        context.generation = u64::MAX;
        let before = context;
        assert!(matches!(
            context.validate_destination(&[]),
            Err(PhaseError::Overflow)
        ));
        let obs = SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: None,
                input: None,
                packet_ordinal: None,
                packet_offset: None,
            },
            fields: crate::SetupJoinFields {
                channel: None,
                data_type: None,
                sequence: None,
                format: None,
                rccver: None,
            },
            raw_csdw: None,
            text_span: None,
        };
        assert!(matches!(
            context.observe(&[], &[], obs, None),
            Err(PhaseError::Overflow)
        ));
        assert_eq!(context, before);
    }
}

// Committed-destination instrumentation ONLY. No field/layout/public API change;
// the integration-test library build contains neither this module nor its call.
#[cfg(test)]
pub(super) mod audit {
    use super::*;
    use std::{cell::RefCell, marker::PhantomData, rc::Rc};
    #[derive(Clone, Copy, Debug)]
    pub(in super::super) struct Dispatch {
        pub(in super::super) id: usize,
        pub(in super::super) origin: SetupPacketOrigin,
        pub(in super::super) destination: Option<ReceiptLink>,
    }
    struct Window {
        current: Option<(usize, SetupPacketOrigin)>,
        entries: Vec<Dispatch>,
    }
    thread_local! { static WINDOW: RefCell<Option<Window>> = const { RefCell::new(None) }; }
    pub(in super::super) struct Guard(PhantomData<Rc<()>>);
    impl Guard {
        pub(in super::super) fn start(capacity: usize) -> Self {
            WINDOW.with(|slot| {
                let mut slot = slot.borrow_mut();
                assert!(slot.is_none());
                *slot = Some(Window {
                    current: None,
                    entries: Vec::with_capacity(capacity),
                });
            });
            Self(PhantomData)
        }
        pub(in super::super) fn event(&self, id: usize, origin: SetupPacketOrigin) {
            WINDOW.with(|w| w.borrow_mut().as_mut().unwrap().current = Some((id, origin)));
        }
        pub(in super::super) fn entries(&self) -> Vec<Dispatch> {
            WINDOW.with(|w| w.borrow().as_ref().unwrap().entries.clone())
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            WINDOW.with(|w| *w.borrow_mut() = None);
        }
    }
    pub(super) fn record(destination: Option<ReceiptLink>) {
        WINDOW.with(|w| {
            if let Some(w) = w.borrow_mut().as_mut() {
                let (id, origin) = w
                    .current
                    .expect("test event origin installed before reduction");
                assert!(
                    w.entries.len() < w.entries.capacity(),
                    "audit must be prepaid outside the call"
                );
                w.entries.push(Dispatch {
                    id,
                    origin,
                    destination,
                });
            }
        });
    }
}
