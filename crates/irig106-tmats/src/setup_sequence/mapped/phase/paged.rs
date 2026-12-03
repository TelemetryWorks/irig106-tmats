//! Private strict paged producer. No retirement or public host surface.
#[cfg(test)]
#[allow(dead_code)] // Frozen pre-catalog reference retains the reviewed API verbatim.
mod reference;
mod retirement;

use super::super::strict::{self, Candidate as Payload};
use super::dynamic::{Cause, Input, Tracked, inherit, joining_scope, run_seed};
use super::*;
use crate::{
    active_index::{ActiveIndex, Prepared as IndexReady},
    core_evidence::BoundCoreEvidence,
    paged_slots::{PagedSlots, Prepared as PageReady, Work as PageWork, split::Rest},
};
struct Owner {
    mapped: Payload,
    phase: State,
    staged: Option<Plan>,
    event: Option<SetupStreamEvent>,
    cause: Cause,
    links: retirement::Links,
}
fn get(s: &PagedSlots<Owner>, i: usize) -> Result<&Owner, PhaseError> {
    let mut w = Tracked(PageWork::default());
    s.get_counted(i, &mut w).ok_or(PhaseError::Storage)
}
fn get_mut(s: &mut PagedSlots<Owner>, i: usize) -> Result<&mut Owner, PhaseError> {
    let mut w = Tracked(PageWork::default());
    s.get_mut_counted(i, &mut w).ok_or(PhaseError::Storage)
}
fn storage(_: impl std::fmt::Debug) -> PhaseError {
    PhaseError::Storage
}
fn reserve_error(e: BudgetExhausted) -> PhaseError {
    PhaseError::Admission(refusal(e, AdmissionPhase::Preflight))
}
fn actual_error(e: BudgetExhausted) -> PhaseError {
    PhaseError::Admission(refusal(e, AdmissionPhase::ActualCapacity))
}
impl ReceiptLookup for PagedSlots<Owner> {
    fn entry(&self, id: usize, n: usize) -> Option<&Entry<HostPayload>> {
        get(self, id).ok()?.mapped.entry(n)
    }
}
impl ReceiptLookupMut for PagedSlots<Owner> {
    fn entry_mut(&mut self, id: usize, n: usize) -> Option<&mut Entry<HostPayload>> {
        get_mut(self, id).ok()?.mapped.entry_mut(n)
    }
}
impl retirement::Store for PagedSlots<Owner> {
    fn links(&self, id: usize) -> Result<retirement::Links, crate::paged_slots::Error> {
        #[cfg(test)]
        let _catalog_lookup = crate::work_counter::CatalogLookup::new();
        get(self, id)
            .map(|o| o.links)
            .map_err(|_| crate::paged_slots::Error::Inconsistent)
    }
    fn write(&mut self, id: usize, links: retirement::Links, _permit: retirement::Publication) {
        #[cfg(test)]
        let _catalog_lookup = crate::work_counter::CatalogLookup::new();
        get_mut(self, id).expect("validated topology owner").links = links;
    }
}
struct SplitLinks<'a, 'b> {
    current: usize,
    links: &'a mut retirement::Links,
    rest: &'a mut Rest<'b, Owner>,
    identity: *const (),
}
impl retirement::Store for SplitLinks<'_, '_> {
    fn links(&self, id: usize) -> Result<retirement::Links, crate::paged_slots::Error> {
        #[cfg(test)]
        let _catalog_lookup = crate::work_counter::CatalogLookup::new();
        if id == self.current {
            Ok(*self.links)
        } else {
            let mut w = Tracked(PageWork::default());
            self.rest
                .get(id, &mut w)
                .map(|o| o.links)
                .ok_or(crate::paged_slots::Error::Inconsistent)
        }
    }
    fn write(&mut self, id: usize, links: retirement::Links, _permit: retirement::Publication) {
        #[cfg(test)]
        let _catalog_lookup = crate::work_counter::CatalogLookup::new();
        if id == self.current {
            *self.links = links;
        } else {
            let mut w = Tracked(PageWork::default());
            self.rest
                .get_mut(id, &mut w)
                .expect("validated rest topology owner")
                .links = links;
        }
    }
}
struct Before<'a, 'b> {
    current: usize,
    view: &'a dyn ProducerRead,
    rest: &'a Rest<'b, Owner>,
}
impl ReceiptLookup for Before<'_, '_> {
    fn entry(&self, id: usize, n: usize) -> Option<&Entry<HostPayload>> {
        if id == self.current {
            self.view.entry(n)
        } else {
            let mut w = Tracked(PageWork::default());
            self.rest.get(id, &mut w)?.mapped.entry(n)
        }
    }
}
struct After<'a, 'b> {
    current: usize,
    target: &'a mut Owner,
    rest: &'a mut Rest<'b, Owner>,
}
impl ReceiptLookup for After<'_, '_> {
    fn entry(&self, id: usize, n: usize) -> Option<&Entry<HostPayload>> {
        if id == self.current {
            self.target.mapped.entry(n)
        } else {
            let mut w = Tracked(PageWork::default());
            self.rest.get(id, &mut w)?.mapped.entry(n)
        }
    }
}
impl ReceiptLookupMut for After<'_, '_> {
    fn entry_mut(&mut self, id: usize, n: usize) -> Option<&mut Entry<HostPayload>> {
        if id == self.current {
            self.target.mapped.entry_mut(n)
        } else {
            let mut w = Tracked(PageWork::default());
            self.rest.get_mut(id, &mut w)?.mapped.entry_mut(n)
        }
    }
}
struct Stage<'a> {
    owners: &'a mut PagedSlots<Owner>,
    index: &'a ActiveIndex,
}
impl Drop for Stage<'_> {
    fn drop(&mut self) {
        let mut w = Tracked(PageWork::default());
        for key in self.index.iter(&mut w).flatten() {
            if let Ok(o) = get_mut(self.owners, key.owner()) {
                o.staged = None
            }
        }
    }
}
struct RestStage<'a, 'b> {
    rest: &'a mut Rest<'b, Owner>,
    index: &'a ActiveIndex,
    skip: usize,
}
impl Drop for RestStage<'_, '_> {
    fn drop(&mut self) {
        let mut w = Tracked(PageWork::default());
        for key in self.index.iter(&mut w).flatten() {
            if key.owner() != self.skip {
                let mut p = Tracked(PageWork::default());
                if let Some(o) = self.rest.get_mut(key.owner(), &mut p) {
                    o.staged = None
                }
            }
        }
    }
}
struct Incoming(Option<Owner>);
struct IncomingGuard<'a>(&'a mut Incoming);
impl Drop for IncomingGuard<'_> {
    fn drop(&mut self) {
        self.0.0 = None
    }
}
#[allow(dead_code)] // Prepaid simultaneous enclosing layout, used for admission/inventory.
struct Activation<'s, 'p> {
    text: strict::Ready<'s, 'p>,
    pages: PageReady<Owner>,
    index: IndexReady,
    phase: Plan,
    prefix: Plan,
    recipient: recipient::Change,
    capture: BoundCoreEvidence<'p>,
    topology: retirement::Ready<'s, PagedSlots<Owner>>,
}
pub(crate) struct Producer<'c> {
    owners: PagedSlots<Owner>,
    index: ActiveIndex,
    catalog: retirement::Catalog,
    prefix: State,
    recipient: recipient::Context,
    incoming: Incoming,
    context: &'c SetupLayoutContext<'c>,
    start: SessionStart<'c>,
    next_ordinal: u64,
    last_end: u64,
    terminal: Option<Terminal>,
    maximum: usize,
    delivery_attached: bool,
}
impl<'c> Producer<'c> {
    pub(crate) fn control_bytes() -> Option<usize> {
        size_of::<Self>()
            .checked_add(ActiveIndex::control_bytes()?.checked_sub(size_of::<ActiveIndex>())?)?
            .checked_add(size_of::<Activation<'_, '_>>())?
            .checked_add(size_of::<retirement::LocatorPlan>())?
            .checked_add(size_of::<retirement::Transaction<'_, PagedSlots<Owner>>>())?
            .checked_add(size_of::<SplitLinks<'_, '_>>())?
            .checked_add(size_of::<strict::Plan<'_, '_>>())?
            .checked_add(size_of::<super::super::framed::FramePlan<'_, '_, '_, '_>>())?
            .checked_add(size_of::<Plan>() * 3)?
            .checked_add(size_of::<recipient::Change>())?
            .checked_add(size_of::<Input<'_, '_, '_>>())?
            .checked_add(size_of::<IncomingGuard<'_>>())?
            .checked_add(size_of::<Stage<'_>>())?
            .checked_add(size_of::<RestStage<'_, '_>>())?
            .checked_add(size_of::<crate::paged_slots::split::Split<'_, Owner>>())?
            .checked_add(size_of::<Before<'_, '_>>())?
            .checked_add(size_of::<After<'_, '_>>())?
            .checked_add(size_of::<strict::View<'_>>())?
            .checked_add(size_of::<BoundCoreEvidence<'_>>())
    }
    pub(crate) fn admit(
        context: &'c SetupLayoutContext<'c>,
        start: SessionStart<'c>,
        maximum: usize,
        b: &mut ManagedBudget,
    ) -> Result<Self, PhaseError> {
        maximum
            .checked_add(1)
            .and_then(|n| n.checked_mul(64 * (usize::BITS as usize / 4 + 1)))
            .ok_or(PhaseError::Capacity)?;
        let n = Self::control_bytes().ok_or(PhaseError::Capacity)?;
        let r = b.reserve(n).map_err(reserve_error)?;
        let out = Self {
            owners: PagedSlots::new(),
            index: ActiveIndex::new(&r, maximum),
            catalog: retirement::Catalog::new(),
            prefix: State::empty(Kind::Initial),
            recipient: recipient::Context::new(),
            incoming: Incoming(None),
            context,
            start,
            next_ordinal: 0,
            last_end: 0,
            terminal: None,
            maximum,
            delivery_attached: false,
        };
        r.commit(n).map_err(actual_error)?;
        Ok(out)
    }
    pub(crate) fn check_delivery_scope(&self) -> Result<(), PhaseError> {
        if self.delivery_attached
            || self.next_ordinal != 0
            || self.last_end != 0
            || self.terminal.is_some()
        {
            Err(PhaseError::SourceOrder)
        } else {
            Ok(())
        }
    }
    pub(crate) fn attach_delivery_scope_after_commit(&mut self) {
        self.delivery_attached = true
    }
    fn check_source(&self, raw: &CoreSetupObservation<'_>) -> Result<(u64, u64), PhaseError> {
        raw.validate_receiver(raw.source())
            .map_err(|_| PhaseError::Inconsistent)?;
        if self.terminal.is_some()
            || raw.observation().origin.packet_ordinal != Some(self.next_ordinal)
            || raw.source().info().offset < self.last_end
        {
            return Err(PhaseError::SourceOrder);
        }
        Ok((
            self.next_ordinal
                .checked_add(1)
                .ok_or(PhaseError::SourceOrder)?,
            raw.source()
                .info()
                .offset
                .checked_add(u64::from(raw.source().info().header.packet_length()))
                .ok_or(PhaseError::SourceOrder)?,
        ))
    }
    fn inventory(&self, w: &mut PageWork) -> Result<(), PhaseError> {
        if self.owners.len() != self.index.next_owner()
            || self.index.active_count() != self.owners.len()
            || self.owners.len() > self.maximum
            || self.incoming.0.is_some()
        {
            return Err(PhaseError::Storage);
        }
        for key in self.index.iter(w) {
            let o = get(&self.owners, key.map_err(storage)?.owner())?;
            if o.staged.is_some() {
                return Err(PhaseError::Storage);
            }
        }
        self.recipient.validate_destination(&self.owners)
    }
    pub(crate) fn dispatch(
        &mut self,
        raw: &CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<Option<SetupStreamEvent>, PhaseError> {
        let before = crate::work_counter::input_count();
        let result = self.dispatch_checked(raw, b, w);
        w.inputs_since(before);
        result
    }
    fn dispatch_checked(
        &mut self,
        raw: &CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<Option<SetupStreamEvent>, PhaseError> {
        let mut pw = Tracked(PageWork::default());
        let cursor = self.check_source(raw)?;
        self.inventory(&mut pw)?;
        let packet = Packet::read(raw, self.context)?;
        if raw.source().packet_facts().data_type() != 1 {
            return self
                .no_text(Input::Packet(packet), Some(cursor), b, w, |_, _| Ok(()))
                .map(|_| None);
        }
        let current = self
            .catalog
            .newest(raw.source().packet_facts().channel_id())
            .map_err(storage)?;
        if let Some(id) = current {
            if get(&self.owners, id)?.mapped.state().channel()
                != raw.source().packet_facts().channel_id()
            {
                return Err(PhaseError::Inconsistent);
            }
        }
        if let Some(id) = current {
            let o = get(&self.owners, id)?;
            let scope = joining_scope(&o.mapped, &packet);
            if o.phase.seal.is_none()
                && o.mapped
                    .state()
                    .preview_fragment(packet.observation, scope)
                    .appends_text()
            {
                return self
                    .append(id, scope, &packet, cursor, b, w, |_, _| Ok(()))
                    .map(Some);
            }
        }
        self.activate(current, &packet, cursor, b, w, |_, _| Ok(()))
            .map(Some)
    }
    #[allow(clippy::too_many_arguments)] // Actual source/split and enclosing transaction inputs.
    fn append(
        &mut self,
        id: usize,
        scope: SetupJoinScope,
        packet: &Packet<'_, '_, 'c>,
        cursor: (u64, u64),
        b: &mut ManagedBudget,
        w: &mut Work,
        validate: impl Fn(usize, &Plan) -> Result<(), PhaseError>,
    ) -> Result<SetupStreamEvent, PhaseError> {
        let mut pw = Tracked(PageWork::default());
        let run = self
            .catalog
            .select(
                &self.owners,
                retirement::Selection::Channel(packet.raw.source().packet_facts().channel_id()),
            )
            .map_err(storage)?;
        let identity = std::ptr::from_ref(&self.owners).cast();
        let split = self.owners.split(id, &mut pw).map_err(storage)?;
        let target = split.target;
        let mut rest = split.rest;
        let stage = RestStage {
            rest: &mut rest,
            index: &self.index,
            skip: id,
        };
        let plan = target.mapped.plan_core(
            packet.raw.source(),
            packet.observation,
            scope,
            (b.limit(), b.charged()),
            &mut pw,
        )?;
        let r = b.reserve(plan.planned_peak()).map_err(reserve_error)?;
        let ready = plan.prepare(&r, 0, &mut pw)?;
        let view = ready.view();
        let mut phase = Plan::packet(&target.phase, packet, self.start.label.is_some(), w)?;
        phase.text(id, &view, &ready, packet, w)?;
        let link = phase.link.ok_or(PhaseError::Inconsistent)?;
        let prefix = Plan::packet(&self.prefix, packet, self.start.label.is_some(), w)?;
        let recipient = self
            .recipient
            .text(id, &view, &ready, packet.raw.source())?;
        let capture =
            capture_bound(packet.raw.source(), &r).map_err(|_| PhaseError::Inconsistent)?;
        for key in self.index.iter(&mut pw) {
            let key = key.map_err(storage)?;
            if key.owner() == id {
                continue;
            }
            let mut access = Tracked(PageWork::default());
            let o = stage
                .rest
                .get_mut(key.owner(), &mut access)
                .ok_or(PhaseError::Storage)?;
            let mut p = Plan::packet(&o.phase, packet, self.start.label.is_some(), w)?;
            p.join = Some(
                o.mapped.no_text(
                    o.mapped
                        .state()
                        .preview_intervening(packet.raw.observation()),
                )?,
            );
            p.link = Some(link);
            p.follow(key.owner(), &o.mapped, packet, Some(link), w)?;
            o.staged = Some(p);
            w.target();
        }
        // Inject only AFTER reducer/recipient proof checks, so the final
        // aggregate receiver/pending check is independently load-bearing.
        #[cfg(test)]
        let ready = strict::fault::before_validate(ready);
        #[cfg(test)]
        let view = ready.view();
        ready.validate(&mut pw)?;
        target.phase.validate(&phase)?;
        validate(id, &phase)?;
        self.prefix.validate(&prefix)?;
        for key in self.index.iter(&mut pw) {
            let key = key.map_err(storage)?;
            if key.owner() == id {
                continue;
            }
            let mut access = Tracked(PageWork::default());
            let o = stage
                .rest
                .get(key.owner(), &mut access)
                .ok_or(PhaseError::Storage)?;
            let p = o.staged.as_ref().ok_or(PhaseError::Inconsistent)?;
            o.phase.validate(p)?;
            o.mapped
                .validate_no_text(p.join.ok_or(PhaseError::Inconsistent)?)?;
            validate(key.owner(), p)?;
        }
        let before = Before {
            current: id,
            view: &view,
            rest: stage.rest,
        };
        self.recipient.validate_destination(&before)?;
        recipient.validate(&self.recipient)?;
        packet.validate(packet.raw.source(), self.context)?;
        capture
            .validate_receiver(packet.raw.source(), packet.raw.observation())
            .map_err(|_| PhaseError::Inconsistent)?;
        let mut links = SplitLinks {
            current: id,
            links: &mut target.links,
            rest: stage.rest,
            identity,
        };
        let topology = self
            .catalog
            .transaction(&mut links, Some(run), None)
            .seal()
            .map_err(storage)?;
        r.commit_replacing(ready.retained_bytes(), 0)
            .map_err(|e| match e {
                BudgetReplacementError::Budget(e) => actual_error(e),
                _ => PhaseError::Inconsistent,
            })?;
        topology.apply();
        let event = ready.apply(&mut pw);
        target.event = Some(event);
        target.phase.publish(
            phase,
            (phase.new_roles != 0).then_some(WitnessSource::Receipt(link)),
            None,
            w,
        );
        for key in self
            .index
            .iter(&mut pw)
            .map(|k| k.expect("validated index"))
        {
            if key.owner() == id {
                continue;
            }
            let mut access = Tracked(PageWork::default());
            let o = stage
                .rest
                .get_mut(key.owner(), &mut access)
                .expect("validated owner");
            publish_old(o, key.owner(), Some(link), &capture, None, w);
        }
        recipient.apply(
            &mut self.recipient,
            &mut After {
                current: id,
                target,
                rest: stage.rest,
            },
        );
        self.prefix.publish(
            prefix,
            (prefix.new_roles != 0)
                .then(|| WitnessSource::Packet(capture.copy_for_prepaid_slot_after_commit())),
            None,
            w,
        );
        self.next_ordinal = cursor.0;
        self.last_end = cursor.1;
        Ok(event)
    }
    fn activate(
        &mut self,
        current: Option<usize>,
        packet: &Packet<'_, '_, 'c>,
        cursor: (u64, u64),
        b: &mut ManagedBudget,
        w: &mut Work,
        validate: impl Fn(usize, &Plan) -> Result<(), PhaseError>,
    ) -> Result<SetupStreamEvent, PhaseError> {
        let mut pw = Tracked(PageWork::default());
        let selected = match current {
            Some(id) => {
                let o = get(&self.owners, id)?;
                Some((id, &o.phase, &o.mapped as &dyn ProducerRead))
            }
            None => None,
        };
        let (kind, cause, routed) = run_seed(&self.prefix, selected, packet)?;
        let channel = packet.raw.source().packet_facts().channel_id();
        let run = self
            .catalog
            .select(&self.owners, retirement::Selection::Channel(channel))
            .map_err(storage)?;
        let lp = self.catalog.plan(channel).map_err(storage)?;
        let op = self.owners.plan_append(&mut pw).map_err(storage)?;
        let ip = self.index.plan_append(&mut pw).map_err(|e| {
            if matches!(e, crate::active_index::Error::Full) {
                PhaseError::Capacity
            } else {
                storage(e)
            }
        })?;
        let id = ip.coordinate().owner();
        if id != self.owners.len() || ip.owner_count_before() != id {
            return Err(PhaseError::Storage);
        }
        // The empty incoming slot is prepaid. Initialise it only AFTER the full
        // source/text/page plan is reserved; use a scalar/source-only empty plan
        // on the existing reusable slot, never a by-value self-referential ready.
        // Empty payload construction allocates nothing; no seed/owner publication.
        let scope = SetupJoinScope {
            same_reviewed_binding: packet
                .readings
                .setup
                .is_some_and(|r| r.is_ok())
                .then_some(true),
            same_candidate_phase: Some(true),
        };
        let text_peak = Payload::new_peak(
            packet.raw.source(),
            packet.observation,
            (b.limit(), b.charged()),
            &mut pw,
        )?;
        let planned = self
            .owners
            .planned_backing(op, &mut pw)
            .map_err(storage)?
            .checked_add(ip.planned_backing().map_err(storage)?)
            .and_then(|n| n.checked_add(text_peak))
            .and_then(|n| n.checked_add(lp.backing()))
            .ok_or(PhaseError::Capacity)?;
        let r = b.reserve(planned).map_err(reserve_error)?;
        #[cfg(test)]
        strict::fault::factory();
        let slot = IncomingGuard(&mut self.incoming);
        slot.0.0 = Some(Owner {
            mapped: Payload::empty(
                packet
                    .observation
                    .fields
                    .channel
                    .ok_or(PhaseError::Inconsistent)?,
            ),
            phase: inherit(&self.prefix, kind),
            staged: None,
            event: None,
            cause,
            links: retirement::Links::empty(channel),
        });
        let incoming = slot.0.0.as_mut().expect("private incoming owner");
        let stage = Stage {
            owners: &mut self.owners,
            index: &self.index,
        };
        #[cfg(test)]
        strict::fault::factory();
        let pages = stage.owners.prepare(op, &r, &mut pw).map_err(storage)?;
        #[cfg(test)]
        strict::fault::factory();
        let index = self.index.prepare(ip, &r, &mut pw).map_err(storage)?;
        #[cfg(test)]
        strict::fault::factory();
        let locator = self.catalog.prepare(lp, &r).map_err(storage)?;
        let locator_actual = locator.retained();
        let plan = incoming.mapped.plan_core(
            packet.raw.source(),
            packet.observation,
            scope,
            r.before_state(),
            &mut pw,
        )?;
        if plan.planned_peak() != text_peak {
            return Err(PhaseError::Inconsistent);
        }
        let ready = plan.prepare(
            &r,
            pages
                .retained_bytes()
                .checked_add(index.retained_bytes())
                .and_then(|n| n.checked_add(locator_actual))
                .ok_or(PhaseError::Capacity)?,
            &mut pw,
        )?;
        let view = ready.view();
        let mut phase = Plan::packet(&incoming.phase, packet, self.start.label.is_some(), w)?;
        phase.text(id, &view, &ready, packet, w)?;
        let link = phase.link.ok_or(PhaseError::Inconsistent)?;
        let prefix = Plan::packet(&self.prefix, packet, self.start.label.is_some(), w)?;
        let recipient = self
            .recipient
            .text(id, &view, &ready, packet.raw.source())?;
        let capture =
            capture_bound(packet.raw.source(), &r).map_err(|_| PhaseError::Inconsistent)?;
        for key in self.index.iter(&mut pw) {
            let id = key.map_err(storage)?.owner();
            let o = get_mut(stage.owners, id)?;
            w.target();
            let mut p = Plan::packet(&o.phase, packet, self.start.label.is_some(), w)?;
            let preview = match routed {
                Some((target, scope)) if target == id => {
                    o.mapped.state().preview_fragment(packet.observation, scope)
                }
                _ => o
                    .mapped
                    .state()
                    .preview_intervening(packet.raw.observation()),
            };
            p.join = Some(o.mapped.no_text(preview)?);
            p.link = Some(link);
            p.follow(id, &o.mapped, packet, Some(link), w)?;
            o.staged = Some(p);
        }
        pages
            .validate_receiver(stage.owners, &mut pw)
            .map_err(storage)?;
        index
            .validate_receiver(&self.index, &mut pw)
            .map_err(storage)?;
        #[cfg(test)]
        let ready = strict::fault::before_validate(ready);
        ready.validate(&mut pw)?;
        incoming.phase.validate(&phase)?;
        validate(id, &phase)?;
        self.prefix.validate(&prefix)?;
        for key in self.index.iter(&mut pw) {
            let id = key.map_err(storage)?.owner();
            let o = get(stage.owners, id)?;
            let p = o.staged.as_ref().ok_or(PhaseError::Inconsistent)?;
            o.phase.validate(p)?;
            o.mapped
                .validate_no_text(p.join.ok_or(PhaseError::Inconsistent)?)?;
            validate(id, p)?;
        }
        self.recipient.validate_destination(stage.owners)?;
        recipient.validate(&self.recipient)?;
        packet.validate(packet.raw.source(), self.context)?;
        capture
            .validate_receiver(packet.raw.source(), packet.raw.observation())
            .map_err(|_| PhaseError::Inconsistent)?;
        let retained = ready
            .retained_bytes()
            .checked_add(pages.retained_bytes())
            .and_then(|n| n.checked_add(index.retained_bytes()))
            .and_then(|n| n.checked_add(locator_actual))
            .ok_or(PhaseError::Capacity)?;
        let topology = self
            .catalog
            .transaction(stage.owners, Some(run), Some((locator, id)))
            .seal()
            .map_err(storage)?;
        r.commit_replacing(retained, 0).map_err(|e| match e {
            BudgetReplacementError::Budget(e) => actual_error(e),
            _ => PhaseError::Inconsistent,
        })?;
        topology.apply();
        let event = ready.apply(&mut pw);
        incoming.event = Some(event);
        incoming.phase.publish(
            phase,
            (phase.new_roles != 0).then_some(WitnessSource::Receipt(link)),
            None,
            w,
        );
        for key in self
            .index
            .iter(&mut pw)
            .map(|k| k.expect("validated index"))
        {
            let o = get_mut(stage.owners, key.owner()).expect("validated owner");
            publish_old(o, key.owner(), Some(link), &capture, routed, w);
        }
        pages.apply(
            stage.owners,
            slot.0.0.take().expect("completed private owner"),
            &mut pw,
        );
        recipient.apply(&mut self.recipient, stage.owners);
        self.prefix.publish(
            prefix,
            (prefix.new_roles != 0)
                .then(|| WitnessSource::Packet(capture.copy_for_prepaid_slot_after_commit())),
            None,
            w,
        );
        drop(stage);
        index.apply(&mut self.index, &mut pw);
        self.next_ordinal = cursor.0;
        self.last_end = cursor.1;
        Ok(event)
    }
    fn no_text(
        &mut self,
        input: Input<'_, '_, '_>,
        cursor: Option<(u64, u64)>,
        b: &mut ManagedBudget,
        w: &mut Work,
        validate: impl Fn(usize, &Plan) -> Result<(), PhaseError>,
    ) -> Result<(), PhaseError> {
        let mut pw = Tracked(PageWork::default());
        self.inventory(&mut pw)?;
        if self.terminal.is_some() {
            return Err(PhaseError::SourceOrder);
        }
        let selection = match &input {
            Input::Packet(p) => {
                retirement::Selection::Channel(p.raw.source().packet_facts().channel_id())
            }
            Input::Unknown(_) => retirement::Selection::Unknown,
            Input::Terminal(_) => retirement::Selection::Terminal,
        };
        let run = self
            .catalog
            .select(&self.owners, selection)
            .map_err(storage)?;
        let stage = Stage {
            owners: &mut self.owners,
            index: &self.index,
        };
        let prefix = input.plan(&self.prefix, self.start.label.is_some(), w)?;
        let mut capture_needed = prefix.new_roles != 0;
        for key in self.index.iter(&mut pw) {
            let id = key.map_err(storage)?.owner();
            let o = get_mut(stage.owners, id)?;
            w.target();
            let mut p = input.plan(&o.phase, self.start.label.is_some(), w)?;
            if let Some(obs) = input.observation() {
                p.join = Some(
                    o.mapped
                        .no_text(o.mapped.state().preview_intervening(obs))?,
                )
            }
            if let Input::Packet(packet) = &input {
                p.follow(id, &o.mapped, packet, None, w)?;
                p.retain_seal(id, &o.mapped, self.context)?
            }
            capture_needed |=
                p.new_roles != 0 || p.new_resolution || p.join.is_some_and(|j| j.witness.is_some());
            o.staged = Some(p);
        }
        let change = if let Some(obs) = input.observation() {
            Some(self.recipient.observe_with(
                stage.owners,
                |id| get(stage.owners, id).ok()?.staged?.join,
                obs,
                input.source(),
            )?)
        } else {
            None
        };
        capture_needed |= run.len() != 0;
        let token = capture_needed
            .then(|| b.reserve(0).map_err(reserve_error))
            .transpose()?;
        let capture = match (&input, &token) {
            (Input::Packet(packet), Some(r)) => {
                Some(capture_bound(packet.raw.source(), r).map_err(|_| PhaseError::Inconsistent)?)
            }
            _ => None,
        };
        for key in self.index.iter(&mut pw) {
            let id = key.map_err(storage)?.owner();
            let o = get(stage.owners, id)?;
            let p = o.staged.as_ref().ok_or(PhaseError::Inconsistent)?;
            o.phase.validate(p)?;
            if let Some(j) = p.join {
                o.mapped.validate_no_text(j)?
            }
            validate(id, p)?;
        }
        self.prefix.validate(&prefix)?;
        if let Some(c) = change {
            c.validate(&self.recipient)?
        }
        if let Input::Packet(packet) = &input {
            packet.validate(packet.raw.source(), self.context)?;
            if let Some(c) = &capture {
                c.validate_receiver(packet.raw.source(), packet.raw.observation())
                    .map_err(|_| PhaseError::Inconsistent)?
            }
        }
        let mut topology = self.catalog.transaction(stage.owners, Some(run), None);
        for key in self.index.iter(&mut pw) {
            let id = key.map_err(storage)?.owner();
            let p = get(topology.source(), id)?
                .staged
                .ok_or(PhaseError::Inconsistent)?;
            if p.before_seal.is_none() && p.seal.is_some() {
                let fresh = p
                    .recent
                    .ok_or(PhaseError::Inconsistent)?
                    .join
                    .first_unavailable()
                    .is_none();
                topology.arm(id, fresh).map_err(storage)?;
            }
        }
        let topology = topology.seal().map_err(storage)?;
        if let Some(r) = token {
            r.commit_replacing(0, 0).map_err(|e| match e {
                BudgetReplacementError::Budget(e) => actual_error(e),
                _ => PhaseError::Inconsistent,
            })?;
        }
        topology.apply();
        for key in self
            .index
            .iter(&mut pw)
            .map(|k| k.expect("validated index"))
        {
            let o = get_mut(stage.owners, key.owner()).expect("validated owner");
            let p = o.staged.take().expect("validated no-text plan");
            o.event = p.join.map(|j| {
                o.mapped.apply_no_text(
                    j,
                    j.witness.map(|_| {
                        HostPayload(match &capture {
                            Some(c) => CorePayload::Packet(c.copy_for_prepaid_slot_after_commit()),
                            None => CorePayload::NoPacketInfo,
                        })
                    }),
                    None,
                )
            });
            o.phase.publish(
                p,
                (p.new_roles != 0).then(|| input.owned_source(capture.as_ref())),
                p.new_resolution
                    .then(|| input.owned_source(capture.as_ref())),
                w,
            );
        }
        if let Some(c) = change {
            c.apply(&mut self.recipient, stage.owners)
        }
        self.prefix.publish(
            prefix,
            (prefix.new_roles != 0).then(|| input.owned_source(capture.as_ref())),
            None,
            w,
        );
        if let Some((next, end)) = cursor {
            self.next_ordinal = next;
            self.last_end = end
        }
        if let Input::Terminal(t) = input {
            self.terminal = Some(t)
        }
        Ok(())
    }
    pub(crate) fn observe_unavailable_unknown(
        &mut self,
        o: SetupPacketObservation,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        if o.fields
            != (crate::SetupJoinFields {
                channel: None,
                data_type: None,
                sequence: None,
                format: None,
                rccver: None,
            })
            || o.origin.packet_offset.is_some()
            || o.origin.packet_ordinal.is_some()
            || o.raw_csdw.is_some()
            || o.text_span.is_some()
        {
            return Err(PhaseError::Inconsistent);
        }
        let before = crate::work_counter::input_count();
        let result = self.no_text(Input::Unknown(o), None, b, w, |_, _| Ok(()));
        w.inputs_since(before);
        result
    }
    pub(crate) fn terminal(
        &mut self,
        actual: &Observation<'_, '_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        let t = match actual {
            Observation::Refused { .. } => return Ok(()),
            Observation::Fused(t) if self.terminal == Some(*t) => return Ok(()),
            Observation::Terminal { evidence, .. } => *evidence,
            _ => return Err(PhaseError::Inconsistent),
        };
        let position = match t {
            Terminal::Clean { position } | Terminal::Tail { position, .. } => position,
            Terminal::Error(e) => e.position,
        };
        if self.terminal.is_some() || position < self.last_end {
            return Err(PhaseError::SourceOrder);
        }
        let before = crate::work_counter::input_count();
        let result = self.no_text(Input::Terminal(t), None, b, w, |_, _| Ok(()));
        w.inputs_since(before);
        result
    }
    pub(crate) fn owner_count(&self) -> usize {
        self.owners.len()
    }
    pub(crate) fn state(&self, id: usize) -> Option<&State> {
        Some(&get(&self.owners, id).ok()?.phase)
    }
    pub(crate) fn summary(&self, id: usize, n: usize) -> Option<&recipient::ReceiptSummary> {
        Some(&self.owners.entry(id, n)?.summary)
    }
    pub(crate) fn pending_summary(&self) -> Option<&super::super::summary::Summary> {
        self.recipient.pending()
    }
    pub(crate) fn events(&self) -> impl Iterator<Item = SetupStreamEvent> + '_ {
        // Retirement is disabled: checked owners.len == active_count <= A.
        // No archive scan or per-event allocation; every lookup is counted.
        (0..self.owners.len()).filter_map(move |i| get(&self.owners, i).ok()?.event)
    }
    pub(crate) fn managed_bytes(&self) -> Option<usize> {
        let mut n = Self::control_bytes()?
            .checked_add(self.catalog.heap_bytes())?
            .checked_add(self.owners.heap_bytes())?
            .checked_add(
                self.index
                    .managed_bytes()?
                    .checked_sub(ActiveIndex::control_bytes()?)?,
            )?;
        for i in 0..self.owners.len() {
            n = n.checked_add(
                get(&self.owners, i)
                    .ok()?
                    .mapped
                    .managed_bytes()?
                    .checked_sub(size_of::<Payload>())?,
            )?
        }
        Some(n)
    }
    pub(crate) fn witness_packet_info(
        &self,
        id: usize,
        n: usize,
    ) -> Option<&irig106_core::PacketInfo> {
        self.resolve(
            &get(&self.owners, id)
                .ok()?
                .phase
                .witnesses
                .get(n)?
                .as_ref()?
                .source,
        )
    }
    pub(crate) fn continuity_packet_info(&self, id: usize) -> Option<&irig106_core::PacketInfo> {
        self.resolve(get(&self.owners, id).ok()?.phase.late_source.as_ref()?)
    }
    fn resolve<'a>(&'a self, s: &'a WitnessSource) -> Option<&'a irig106_core::PacketInfo> {
        match s {
            WitnessSource::Packet(p) => Some(p.info()),
            WitnessSource::Receipt(link) => {
                let e = self.owners.entry(link.owner, link.ordinal)?;
                if e.receipt != link.receipt {
                    return None;
                }
                match &e.payload.0 {
                    CorePayload::Packet(p) => Some(p.info()),
                    _ => None,
                }
            }
            WitnessSource::Prefix(i) => match &self.prefix.witnesses.get(*i)?.as_ref()?.source {
                WitnessSource::Packet(p) => Some(p.info()),
                _ => None,
            },
            _ => None,
        }
    }
}
fn publish_old(
    o: &mut Owner,
    id: usize,
    link: Option<ReceiptLink>,
    capture: &BoundCoreEvidence<'_>,
    routed: Option<(usize, SetupJoinScope)>,
    w: &mut Work,
) {
    let p = o.staged.take().expect("validated old target");
    let join = p.join.expect("validated join");
    o.event = Some(
        o.mapped.apply_no_text(
            join,
            join.witness.map(|_| {
                HostPayload(CorePayload::Packet(
                    capture.copy_for_prepaid_slot_after_commit(),
                ))
            }),
            routed
                .filter(|(target, _)| *target == id)
                .map(|(_, scope)| scope),
        ),
    );
    let source = (p.new_roles != 0).then(|| {
        link.map(WitnessSource::Receipt)
            .unwrap_or_else(|| WitnessSource::Packet(capture.copy_for_prepaid_slot_after_commit()))
    });
    o.phase.publish(
        p,
        source,
        p.new_resolution.then(|| {
            link.map(WitnessSource::Receipt).unwrap_or_else(|| {
                WitnessSource::Packet(capture.copy_for_prepaid_slot_after_commit())
            })
        }),
        w,
    );
}
#[cfg(test)]
mod tests;

/// Closed-form component ledger from the actual loops, not a timing factor.
/// New-owner preflight adds one extra incoming scan (no retained source term).
#[cfg(test)]
fn raw_bound(
    m: usize,
    data_spans: usize,
    pieces: usize,
    owners: usize,
    premises: usize,
    new_owner: bool,
) -> usize {
    (8 + usize::from(new_owner)) * m
        + 40 * data_spans
        + 12 * pieces
        + 40 * (premises + 1)
        + 4 * owners
        + 64
}
/// Two single-item stores: 28L+24; frame forest + fresh lookup:
/// 84L+80+t(2L+8); routing/split/validation/publication/cleanup: at most
/// 32L+48 per active owner+root; activation adds outer owner/index/preflight.
#[cfg(test)]
fn page_bound(t: usize, owners: usize, text: bool, new_owner: bool) -> usize {
    let l = usize::BITS as usize / 4 + 1;
    (32 * l + 48) * (owners + 1)
        + usize::from(text) * (112 * l + 104 + t * (2 * l + 8))
        + usize::from(new_owner) * (60 * l + 64)
}

#[cfg(test)]
impl Producer<'_> {
    fn canonical(&self) -> String {
        format!(
            "{:?} {:?} {:?} {} {} {:?}",
            self.prefix,
            self.recipient,
            self.terminal,
            self.next_ordinal,
            self.last_end,
            (0..self.owners.len())
                .map(|i| {
                    let o = get(&self.owners, i).unwrap();
                    format!(
                        "{} {:?} {:?} {:?}",
                        o.mapped.canonical_snapshot(),
                        o.phase,
                        o.event,
                        o.cause
                    )
                })
                .collect::<Vec<_>>()
        )
    }
}
