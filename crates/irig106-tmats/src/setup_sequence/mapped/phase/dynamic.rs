//! Private NEW-run activation under #268. Existing-run append/retirement stay gates.
use super::*;
use crate::core_evidence::BoundCoreEvidence;
use crate::setup_sequence::mapped::inputs::{CoreTextPlan, PreparedCoreText, ReadyCoreText};
use crate::{
    active_index::{ActiveIndex, Prepared as IndexReady},
    paged_slots::{PagedSlots, Prepared as PageReady, Work as PageWork},
};

pub(crate) const PREFIX_CONTROLS: usize = 1;
pub(crate) const PREFIX_ROLES: usize = 32;
pub(crate) const RECENT_PER_OWNER: usize = 1;
pub(crate) const ROUTING_FANOUT: usize = 16;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Cause {
    FirstObserved,
    KnownStop {
        owner: usize,
        first_stop: SetupStreamEvent,
    },
    TimeSeal {
        owner: usize,
        boundary: Boundary,
    },
}
struct Owner {
    candidate: Candidate,
    staged: Option<Plan>,
    event: Option<SetupStreamEvent>,
    cause: Cause,
}
fn page_work(w: &PageWork) {
    #[cfg(test)]
    crate::work_counter::pages(w.steps);
    #[cfg(not(test))]
    let _ = w;
}
impl CandidateLookup for PagedSlots<Owner> {
    fn candidate(&self, id: usize) -> Option<&Candidate> {
        let mut w = PageWork::default();
        let out = self.get_counted(id, &mut w).map(|o| &o.candidate);
        page_work(&w);
        out
    }
    fn candidate_mut(&mut self, id: usize) -> Option<&mut Candidate> {
        let mut w = PageWork::default();
        let out = self.get_mut_counted(id, &mut w).map(|o| &mut o.candidate);
        page_work(&w);
        out
    }
}
fn owner<'a>(
    s: &'a PagedSlots<Owner>,
    id: usize,
    w: &mut PageWork,
) -> Result<&'a Owner, PhaseError> {
    s.get_counted(id, w).ok_or(PhaseError::Storage)
}
fn owner_mut<'a>(
    s: &'a mut PagedSlots<Owner>,
    id: usize,
    w: &mut PageWork,
) -> Result<&'a mut Owner, PhaseError> {
    s.get_mut_counted(id, w).ok_or(PhaseError::Storage)
}
fn storage(_: impl std::fmt::Debug) -> PhaseError {
    PhaseError::Storage
}
fn reserve_error(e: crate::BudgetExhausted) -> PhaseError {
    PhaseError::Admission(refusal(e, AdmissionPhase::Preflight))
}
fn actual_error(e: crate::BudgetExhausted) -> PhaseError {
    PhaseError::Admission(refusal(e, AdmissionPhase::ActualCapacity))
}

pub(super) fn joining_scope(
    mapped: &dyn ProducerRead,
    packet: &Packet<'_, '_, '_>,
) -> SetupJoinScope {
    let bound = packet.readings.setup.is_some_and(|r| r.is_ok());
    let old = mapped
        .entry(0)
        .and_then(|e| e.receipt.scope)
        .is_some_and(|s| s.same_reviewed_binding == Some(true));
    SetupJoinScope {
        same_reviewed_binding: (bound && old).then_some(true),
        same_candidate_phase: Some(true),
    }
}
type DerivedRun = (Kind, Cause, Option<(usize, SetupJoinScope)>);
pub(super) fn run_seed(
    prefix: &State,
    current: Option<(usize, &State, &dyn ProducerRead)>,
    packet: &Packet<'_, '_, '_>,
) -> Result<DerivedRun, PhaseError> {
    let mut routed = None;
    let cause = if let Some((id, phase, mapped)) = current {
        if let Some(seal) = phase.seal {
            Cause::TimeSeal {
                owner: id,
                boundary: seal,
            }
        } else {
            // An unsealed initial run past its first candidate has no
            // reviewed new-phase proof. Never relabel it as Update.
            if phase.kind == Kind::Initial && prefix.first_time.is_some() {
                return Err(PhaseError::UnavailableSeed);
            }
            let scope = joining_scope(mapped, packet);
            let preview = mapped.state().preview_fragment(packet.observation, scope);
            if preview.appends_text() {
                return Err(PhaseError::ExistingAppendUnavailable);
            }
            if preview.state().first_stop().is_none() {
                return Err(PhaseError::UnavailableMembership);
            }
            routed = Some((id, scope));
            Cause::KnownStop {
                owner: id,
                first_stop: preview
                    .state()
                    .first_stop()
                    .ok_or(PhaseError::UnavailableMembership)?,
            }
        }
    } else {
        Cause::FirstObserved
    };
    let kind = if prefix.first_time.is_none() {
        Kind::Initial
    } else if prefix.has(Role::InitialFirstCandidateUntrusted) {
        return Err(PhaseError::UnavailableSeed);
    } else {
        Kind::Update
    };
    Ok((kind, cause, routed))
}
// Immutable P sources never move semantically: coordinates are first-occurrence
// slot ordinals, and adding new roles never overwrites an earlier source.
pub(super) fn inherit(prefix: &State, kind: Kind) -> State {
    let mut seed = State::empty(kind);
    if kind == Kind::Initial {
        seed.mask = prefix.mask;
        seed.len = prefix.len;
        seed.first_time = prefix.first_time;
        for (i, item) in prefix.witnesses[..prefix.len].iter().enumerate() {
            crate::work_counter::input(1);
            let old = item.as_ref().expect("validated prefix source");
            seed.witnesses[i] = Some(Witness {
                mask: old.mask,
                origin: old.origin,
                readings: old.readings,
                source: WitnessSource::Prefix(i),
            });
        }
    }
    seed
}
// Derived only from a fresh source/routing reduction. No Spec/Kind/owner-ID
// constructor is exposed to a caller. Borrow the PRE-current prefix and source.
struct Seed<'a, 'r, 'p, 'c> {
    prefix: &'a State,
    raw: &'r CoreSetupObservation<'p>,
    context: &'c SetupLayoutContext<'c>,
    kind: Kind,
    cause: Cause,
    routed: Option<(usize, SetupJoinScope)>,
    cursor: (u64, u64),
}
impl Seed<'_, '_, '_, '_> {
    fn derive<'a, 'r, 'p, 'c>(
        prefix: &'a State,
        owners: &PagedSlots<Owner>,
        index: &ActiveIndex,
        raw: &'r CoreSetupObservation<'p>,
        packet: &Packet<'_, 'p, 'c>,
        cursor: (u64, u64),
        w: &mut PageWork,
    ) -> Result<Seed<'a, 'r, 'p, 'c>, PhaseError> {
        if raw.source().packet_facts().data_type() != 1 {
            return Err(PhaseError::Inconsistent);
        }
        let mut current = None;
        let channel = raw.source().packet_facts().channel_id();
        for key in index.iter(w) {
            let key = key.map_err(storage)?;
            let mut access = PageWork::default();
            let o = owner(owners, key.owner(), &mut access)?;
            page_work(&access);
            if o.candidate.mapped.state.channel() == channel {
                current = Some(key.owner());
            }
        }
        let selected = match current {
            Some(id) => {
                let c = &owner(owners, id, w)?.candidate;
                Some((id, &c.phase, &c.mapped as &dyn ProducerRead))
            }
            None => None,
        };
        let (kind, cause, routed) = run_seed(prefix, selected, packet)?;
        Ok(Seed {
            prefix,
            raw,
            context: packet.context,
            kind,
            cause,
            routed,
            cursor,
        })
    }
    fn validate(
        &self,
        prefix: &State,
        packet: &Packet<'_, '_, '_>,
        cursor: (u64, u64),
    ) -> Result<(), PhaseError> {
        if !std::ptr::eq(self.prefix, prefix)
            || !std::ptr::eq(self.raw, packet.raw)
            || !std::ptr::eq(self.context, packet.context)
            || self.cursor != cursor
        {
            return Err(PhaseError::Inconsistent);
        }
        packet.validate(self.raw.source(), self.context)
    }
}
#[derive(Default)]
struct Incoming {
    candidate: Option<Candidate>,
    seed: Option<State>,
}
struct IncomingGuard<'a>(&'a mut Incoming);
impl Drop for IncomingGuard<'_> {
    fn drop(&mut self) {
        self.0.candidate = None;
        self.0.seed = None;
    }
}
struct Stage<'a> {
    owners: &'a mut PagedSlots<Owner>,
    index: &'a ActiveIndex,
}
impl Drop for Stage<'_> {
    fn drop(&mut self) {
        let mut w = PageWork::default();
        for key in self.index.iter(&mut w).flatten() {
            let mut access = PageWork::default();
            if let Some(o) = self.owners.get_mut_counted(key.owner(), &mut access) {
                o.staged = None;
            }
            page_work(&access);
        }
        page_work(&w);
    }
}
struct ActivationReady<'s, 'p> {
    text: PreparedCoreText<'s, 'p, HostPayload>,
    pages: PageReady<Owner>,
    index: IndexReady,
    phase: Plan,
    prefix: Plan,
    recipient: recipient::Change,
    capture: BoundCoreEvidence<'p>,
}
struct ObserveReady<'p> {
    prefix: Plan,
    change: Option<recipient::Change>,
    capture: Option<BoundCoreEvidence<'p>>,
}
/// Root owns exactly one delivery/routing context. No owner is retired here;
/// all admitted owners remain live obligations, bounded by the admitted A.
pub(crate) struct Producer<'c> {
    owners: PagedSlots<Owner>,
    index: ActiveIndex,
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
        // Incoming, P and recipient are embedded in Self, counted once. The
        // operation borrow guarantees one use of these prepaid operation slots.
        size_of::<Self>()
            .checked_add(ActiveIndex::control_bytes()?.checked_sub(size_of::<ActiveIndex>())?)?
            .checked_add(size_of::<ActivationReady<'_, '_>>())?
            .checked_add(size_of::<CoreTextPlan<'_, '_, HostPayload>>())?
            .checked_add(size_of::<ReadyCoreText<'_, '_, HostPayload>>())?
            .checked_add(size_of::<Seed<'_, '_, '_, '_>>())?
            .checked_add(size_of::<Stage<'_>>())?
            .checked_add(size_of::<IncomingGuard<'_>>())?
            .checked_add(size_of::<Input<'_, '_, '_>>())?
            .checked_add(size_of::<ObserveReady<'_>>())?
            .checked_add(size_of::<crate::paged_slots::Plan>())?
            .checked_add(size_of::<crate::active_index::Plan>())
    }
    pub(crate) fn admit(
        maximum: usize,
        context: &'c SetupLayoutContext<'c>,
        start: SessionStart<'c>,
        b: &mut ManagedBudget,
    ) -> Result<Self, PhaseError> {
        // Context premise count is immutable for this root. Make its finite
        // contribution to the fixed work coefficient explicit, never per-file.
        maximum
            .checked_mul(2)
            .and_then(|n| n.checked_add(PREFIX_CONTROLS + 1))
            .and_then(|n| n.checked_mul(usize::BITS as usize / 4 + 1))
            .and_then(|n| n.checked_mul(context.premises().len().checked_add(1)?))
            .and_then(|n| n.checked_mul(64))
            .ok_or(PhaseError::Capacity)?;
        let n = Self::control_bytes().ok_or(PhaseError::Capacity)?;
        let r = b.reserve(n).map_err(reserve_error)?;
        let out = Self {
            owners: PagedSlots::new(),
            index: ActiveIndex::new(&r, maximum),
            prefix: State::empty(Kind::Initial),
            recipient: recipient::Context::new(),
            incoming: Incoming::default(),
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
            return Err(PhaseError::SourceOrder);
        }
        Ok(())
    }
    pub(crate) fn attach_delivery_scope_after_commit(&mut self) {
        self.delivery_attached = true;
    }
    pub(crate) fn owner_count(&self) -> usize {
        self.owners.len()
    }
    pub(crate) fn prefix_state(&self) -> &State {
        &self.prefix
    }
    pub(crate) fn prefix_packet_info(&self, ordinal: usize) -> Option<&irig106_core::PacketInfo> {
        self.resolve(&self.prefix.witnesses.get(ordinal)?.as_ref()?.source)
    }
    pub(crate) fn state(&self, id: usize) -> Option<&State> {
        self.owners.candidate(id).map(|c| &c.phase)
    }
    pub(crate) fn sequence(&self, id: usize) -> Option<&OwnedSetupSequence> {
        self.owners.candidate(id).map(|c| &c.mapped.sequence)
    }
    pub(crate) fn summary(&self, id: usize, receipt: usize) -> Option<&recipient::ReceiptSummary> {
        self.owners
            .candidate(id)?
            .mapped
            .receipts
            .get(receipt)
            .map(|e| &e.summary)
    }
    pub(crate) fn pending_summary(&self) -> Option<&super::super::summary::Summary> {
        self.recipient.pending()
    }
    pub(crate) fn events(&self) -> impl Iterator<Item = SetupStreamEvent> + '_ {
        // No retirement is enabled; inventory validation proves len <= A and
        // active_count == owner_count. Count actual return-path radix reads too.
        (0..self.owners.len()).filter_map(move |id| {
            let mut w = Tracked(PageWork::default());
            self.owners.get_counted(id, &mut w).and_then(|o| o.event)
        })
    }
    pub(crate) fn managed_bytes(&self) -> Option<usize> {
        let mut n = Self::control_bytes()?
            .checked_add(self.owners.heap_bytes())?
            .checked_add(
                self.index
                    .managed_bytes()?
                    .checked_sub(ActiveIndex::control_bytes()?)?,
            )?;
        let mut w = PageWork::default();
        // Explicit inventory/reporting only; NEVER used in the per-packet path.
        for id in 0..self.owners.len() {
            n = n.checked_add(
                self.owners
                    .get_counted(id, &mut w)?
                    .candidate
                    .mapped
                    .managed_bytes()?
                    .checked_sub(size_of::<HostCandidate>())?,
            )?;
        }
        Some(n)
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
    fn validate_inventory(&self, w: &mut PageWork) -> Result<(), PhaseError> {
        if self.owners.len() != self.index.next_owner()
            || self.index.active_count() > self.maximum
            || self.index.active_count() != self.owners.len()
            || self.incoming.candidate.is_some()
            || self.incoming.seed.is_some()
        {
            return Err(PhaseError::Storage);
        }
        for key in self.index.iter(w) {
            let key = key.map_err(storage)?;
            let mut access = PageWork::default();
            let o = owner(&self.owners, key.owner(), &mut access)?;
            page_work(&access);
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
        let result = if raw.source().packet_facts().data_type() == 1 {
            self.activate(raw, b, w, |_, _| Ok(())).map(Some)
        } else {
            self.observe(raw, b, w).map(|_| None)
        };
        w.inputs_since(before);
        result
    }
    fn activate(
        &mut self,
        raw: &CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
        validate: impl Fn(usize, &Plan) -> Result<(), PhaseError>,
    ) -> Result<SetupStreamEvent, PhaseError> {
        self.activate_with(raw, b, w, Factories::default(), validate)
    }
    fn activate_with(
        &mut self,
        raw: &CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
        f: Factories,
        validate: impl Fn(usize, &Plan) -> Result<(), PhaseError>,
    ) -> Result<SetupStreamEvent, PhaseError> {
        let mut pw = Tracked(PageWork::default());
        let cursor = self.check_source(raw)?;
        self.validate_inventory(&mut pw)?;
        let packet = Packet::read(raw, self.context)?;
        let seed = Seed::derive(
            &self.prefix,
            &self.owners,
            &self.index,
            raw,
            &packet,
            cursor,
            &mut pw,
        )?;
        let op = self.owners.plan_append(&mut pw).map_err(storage)?;
        let ip = self.index.plan_append(&mut pw).map_err(|e| {
            if matches!(e, crate::active_index::Error::Full) {
                PhaseError::Capacity
            } else {
                storage(e)
            }
        })?;
        let id = ip.coordinate().owner();
        if id != self.owners.len() || ip.owner_count_before() != self.owners.len() {
            return Err(PhaseError::Storage);
        }
        let counts =
            inputs::InputCounts::count(raw.source(), packet.observation, (b.limit(), b.charged()))?;
        let text_peak = counts
            .new_owner_peak::<HostPayload>()
            .and_then(|n| n.checked_sub(size_of::<inputs::TemporaryInputs<'_>>()))
            .ok_or(PhaseError::Capacity)?;
        let planned = self
            .owners
            .planned_backing(op, &mut pw)
            .map_err(storage)?
            .checked_add(ip.planned_backing().map_err(storage)?)
            .and_then(|n| n.checked_add(text_peak))
            .ok_or(PhaseError::Capacity)?;
        // ONE reserve, before even the incoming owner/seed factory. Singleton
        // incoming/ready controls are already included in root admission.
        let r = b.reserve(planned).map_err(reserve_error)?;
        f.before_factory();
        let slot = IncomingGuard(&mut self.incoming);
        slot.0.candidate = Some(Candidate::empty(Spec {
            channel: raw.source().packet_facts().channel_id(),
            kind: seed.kind,
        }));
        slot.0.seed = Some(inherit(seed.prefix, seed.kind));
        let candidate = slot.0.candidate.as_mut().expect("private incoming owner");
        let initial = slot.0.seed.as_mut().expect("private prefix preview");
        let scope = SetupJoinScope {
            same_reviewed_binding: packet
                .readings
                .setup
                .is_some_and(|r| r.is_ok())
                .then_some(true),
            same_candidate_phase: Some(true),
        };
        let text_plan = candidate.mapped.plan_core_text(
            raw.source(),
            packet.observation,
            scope,
            r.before_state(),
        )?;
        if text_plan
            .planned_peak()
            .checked_sub(size_of::<inputs::TemporaryInputs<'_>>())
            != Some(text_peak)
        {
            return Err(PhaseError::Inconsistent);
        }
        let stage = Stage {
            owners: &mut self.owners,
            index: &self.index,
        };
        let pages = f.owners(stage.owners, op, &r, &mut pw)?;
        let index = f.index(&self.index, ip, &r, &mut pw)?;
        let text = text_plan.prepare_with(&r, |p, c, r| f.inputs(p, c, r), |p| f.buffers(p))?;
        let (mapped, ready) = text.views();
        let mut phase = Plan::packet(initial, &packet, self.start.label.is_some(), w)?;
        phase.text(id, mapped, ready, &packet, w)?;
        let link = phase.link.ok_or(PhaseError::Inconsistent)?;
        let prefix = Plan::packet(&self.prefix, &packet, self.start.label.is_some(), w)?;
        let recipient = self.recipient.text(id, mapped, ready, raw.source())?;
        let capture = capture_bound(raw.source(), &r).map_err(|_| PhaseError::Inconsistent)?;
        for key in self.index.iter(&mut pw) {
            let key = key.map_err(storage)?;
            let mut access = Tracked(PageWork::default());
            let o = owner_mut(stage.owners, key.owner(), &mut access)?;
            w.target();
            let mut p = Plan::packet(&o.candidate.phase, &packet, self.start.label.is_some(), w)?;
            let preview = match seed.routed {
                Some((target, scope)) if target == key.owner() => o
                    .candidate
                    .mapped
                    .state
                    .preview_fragment(packet.observation, scope),
                _ => o
                    .candidate
                    .mapped
                    .state
                    .preview_intervening(raw.observation()),
            };
            p.join = Some(o.candidate.mapped.prepare_no_text(preview)?);
            p.link = Some(link);
            p.follow(key.owner(), &o.candidate.mapped, &packet, Some(link), w)?;
            o.staged = Some(p);
        }
        let staged = ActivationReady {
            text,
            pages,
            index,
            phase,
            prefix,
            recipient,
            capture,
        };
        // ALL staged backings, including input slack, still coexist here.
        staged.text.check_peak_prepaid_inputs(
            &r,
            staged
                .pages
                .retained_bytes()
                .checked_add(staged.index.retained_bytes())
                .ok_or(PhaseError::Capacity)?,
        )?;
        staged
            .pages
            .validate_receiver(stage.owners, &mut pw)
            .map_err(storage)?;
        staged
            .index
            .validate_receiver(&self.index, &mut pw)
            .map_err(storage)?;
        if stage.owners.len() != self.index.next_owner() {
            return Err(PhaseError::Storage);
        }
        for key in self.index.iter(&mut pw) {
            let key = key.map_err(storage)?;
            let mut access = Tracked(PageWork::default());
            let o = owner(stage.owners, key.owner(), &mut access)?;
            let p = o.staged.as_ref().ok_or(PhaseError::Inconsistent)?;
            o.candidate.phase.validate(p)?;
            o.candidate
                .mapped
                .validate_no_text(p.join.ok_or(PhaseError::Inconsistent)?)?;
            validate(key.owner(), p)?;
        }
        initial.validate(&staged.phase)?;
        self.prefix.validate(&staged.prefix)?;
        self.recipient.validate_destination(stage.owners)?;
        staged.recipient.validate(&self.recipient)?;
        staged
            .capture
            .validate_receiver(raw.source(), raw.observation())
            .map_err(|_| PhaseError::Inconsistent)?;
        seed.validate(&self.prefix, &packet, cursor)?;
        let ActivationReady {
            text,
            pages,
            index,
            phase,
            prefix,
            recipient,
            capture,
        } = staged;
        let text = text.finish()?; // Z8: final ready/pending check is load-bearing
        let retained = text
            .retained_bytes()
            .checked_add(pages.retained_bytes())
            .and_then(|n| n.checked_add(index.retained_bytes()))
            .ok_or(PhaseError::Capacity)?;
        if text.retired_bytes() != 0 {
            return Err(PhaseError::Inconsistent);
        }
        r.commit_replacing(retained, 0).map_err(|e| match e {
            BudgetReplacementError::Budget(e) => actual_error(e),
            _ => PhaseError::Inconsistent,
        })?;
        // No callback, lookup error, source scan or allocation after this point.
        let event = text.apply();
        initial.publish(
            phase,
            (phase.new_roles != 0).then_some(WitnessSource::Receipt(link)),
            None,
            w,
        );
        candidate.phase = slot.0.seed.take().expect("validated private phase output");
        for key in self
            .index
            .iter(&mut pw)
            .map(|r| r.expect("validated active chain"))
        {
            let mut access = Tracked(PageWork::default());
            let o = stage
                .owners
                .get_mut_counted(key.owner(), &mut access)
                .expect("validated owner");
            let p = o.staged.take().expect("validated old target");
            let join = p.join.expect("validated join");
            let payload = join.witness.map(|_| {
                HostPayload(CorePayload::Packet(
                    capture.copy_for_prepaid_slot_after_commit(),
                ))
            });
            o.event = Some(
                o.candidate.mapped.apply_no_text(
                    join,
                    payload,
                    Some(raw.source()),
                    seed.routed
                        .filter(|(id, _)| *id == key.owner())
                        .map(|(_, s)| s),
                ),
            );
            o.candidate.phase.publish(
                p,
                (p.new_roles != 0).then_some(WitnessSource::Receipt(link)),
                p.new_resolution.then_some(WitnessSource::Receipt(link)),
                w,
            );
        }
        let cause = seed.cause;
        // No Seed/Plan receiver points into the completed by-value Owner.
        let completed = slot.0.candidate.take().expect("completed incoming owner");
        pages.apply(
            stage.owners,
            Owner {
                candidate: completed,
                staged: None,
                event: Some(event),
                cause,
            },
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
        let key = index.apply(&mut self.index, &mut pw);
        debug_assert_eq!(key.owner(), id);
        self.next_ordinal = cursor.0;
        self.last_end = cursor.1;
        Ok(event)
    }
    fn observe(
        &mut self,
        raw: &CoreSetupObservation<'_>,
        b: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        let cursor = self.check_source(raw)?;
        let packet = Packet::read(raw, self.context)?;
        if raw.source().packet_facts().data_type() == 1 {
            return Err(PhaseError::UnavailableMembership);
        }
        self.no_text(Input::Packet(packet), Some(cursor), b, w, |_, _| Ok(()))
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
        let before = crate::work_counter::input_count();
        let result = self.terminal_checked(actual, b, w);
        w.inputs_since(before);
        result
    }
    fn terminal_checked(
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
        self.no_text(Input::Terminal(t), None, b, w, |_, _| Ok(()))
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
        self.validate_inventory(&mut pw)?;
        if self.terminal.is_some() {
            return Err(PhaseError::SourceOrder);
        }
        let stage = Stage {
            owners: &mut self.owners,
            index: &self.index,
        };
        let prefix = input.plan(&self.prefix, self.start.label.is_some(), w)?;
        let mut capture_needed = prefix.new_roles != 0;
        for key in self.index.iter(&mut pw) {
            let key = key.map_err(storage)?;
            let mut access = Tracked(PageWork::default());
            let o = owner_mut(stage.owners, key.owner(), &mut access)?;
            w.target();
            let mut p = input.plan(&o.candidate.phase, self.start.label.is_some(), w)?;
            if let Some(obs) = input.observation() {
                p.join = Some(
                    o.candidate
                        .mapped
                        .prepare_no_text(o.candidate.mapped.state.preview_intervening(obs))?,
                );
            }
            if let Input::Packet(packet) = &input {
                p.follow(key.owner(), &o.candidate.mapped, packet, None, w)?;
                p.retain_seal(key.owner(), &o.candidate.mapped, self.context)?;
            }
            capture_needed |=
                p.new_roles != 0 || p.new_resolution || p.join.is_some_and(|p| p.witness.is_some());
            o.staged = Some(p);
        }
        let change = if let Some(obs) = input.observation() {
            Some(self.recipient.observe_with(
                stage.owners,
                |id| {
                    let mut access = Tracked(PageWork::default());
                    stage
                        .owners
                        .get_counted(id, &mut access)
                        .and_then(|o| o.staged)
                        .and_then(|p| p.join)
                },
                obs,
                input.source(),
            )?)
        } else {
            None
        };
        let token = capture_needed
            .then(|| b.reserve(0).map_err(reserve_error))
            .transpose()?;
        let capture = match (&input, &token) {
            (Input::Packet(p), Some(r)) => {
                Some(capture_bound(p.raw.source(), r).map_err(|_| PhaseError::Inconsistent)?)
            }
            _ => None,
        };
        let ready = ObserveReady {
            prefix,
            change,
            capture,
        };
        for key in self.index.iter(&mut pw) {
            let key = key.map_err(storage)?;
            let mut access = Tracked(PageWork::default());
            let o = owner(stage.owners, key.owner(), &mut access)?;
            let p = o.staged.as_ref().ok_or(PhaseError::Inconsistent)?;
            o.candidate.phase.validate(p)?;
            if let Some(j) = p.join {
                o.candidate.mapped.validate_no_text(j)?;
            }
            validate(key.owner(), p)?;
        }
        self.prefix.validate(&ready.prefix)?;
        if let Some(c) = &ready.change {
            c.validate(&self.recipient)?;
        }
        if let Input::Packet(packet) = &input {
            packet.validate(packet.raw.source(), self.context)?;
            if let Some(c) = &ready.capture {
                c.validate_receiver(packet.raw.source(), packet.raw.observation())
                    .map_err(|_| PhaseError::Inconsistent)?;
            }
        }
        if let Some(r) = token {
            r.commit(0).map_err(actual_error)?;
        }
        for key in self
            .index
            .iter(&mut pw)
            .map(|r| r.expect("validated active chain"))
        {
            let mut access = Tracked(PageWork::default());
            let o = stage
                .owners
                .get_mut_counted(key.owner(), &mut access)
                .expect("validated owner");
            let p = o.staged.take().expect("validated no-text plan");
            o.event = p.join.map(|j| {
                o.candidate.mapped.apply_no_text(
                    j,
                    j.witness.map(|_| {
                        HostPayload(match &ready.capture {
                            Some(c) => CorePayload::Packet(c.copy_for_prepaid_slot_after_commit()),
                            None => CorePayload::NoPacketInfo,
                        })
                    }),
                    input.source(),
                    None,
                )
            });
            let source = (p.new_roles != 0).then(|| input.owned_source(ready.capture.as_ref()));
            let late = p
                .new_resolution
                .then(|| input.owned_source(ready.capture.as_ref()));
            o.candidate.phase.publish(p, source, late, w);
        }
        if let Some(change) = ready.change {
            change.apply(&mut self.recipient, stage.owners);
        }
        self.prefix.publish(
            ready.prefix,
            (ready.prefix.new_roles != 0).then(|| input.owned_source(ready.capture.as_ref())),
            None,
            w,
        );
        if let Some((next, end)) = cursor {
            self.next_ordinal = next;
            self.last_end = end;
        }
        if let Input::Terminal(t) = input {
            self.terminal = Some(t);
        }
        Ok(())
    }
    pub(crate) fn witness_packet_info(
        &self,
        id: usize,
        ordinal: usize,
    ) -> Option<&irig106_core::PacketInfo> {
        self.resolve(
            &self
                .owners
                .candidate(id)?
                .phase
                .witnesses
                .get(ordinal)?
                .as_ref()?
                .source,
        )
    }
    pub(crate) fn continuity_packet_info(&self, id: usize) -> Option<&irig106_core::PacketInfo> {
        self.resolve(self.owners.candidate(id)?.phase.late_source.as_ref()?)
    }
    fn resolve<'a>(&'a self, source: &'a WitnessSource) -> Option<&'a irig106_core::PacketInfo> {
        match source {
            WitnessSource::Packet(p) => Some(p.info()),
            WitnessSource::Receipt(link) => {
                let entry = self
                    .owners
                    .candidate(link.owner)?
                    .mapped
                    .receipts
                    .get(link.ordinal)?;
                if entry.receipt != link.receipt {
                    return None;
                }
                match &entry.payload.0 {
                    CorePayload::Packet(p) => Some(p.info()),
                    _ => None,
                }
            }
            WitnessSource::Prefix(i) => {
                // Prefix sources are never receipt/self links: fixed depth one.
                match &self.prefix.witnesses.get(*i)?.as_ref()?.source {
                    WitnessSource::Packet(p) => Some(p.info()),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}
pub(super) struct Tracked(pub(super) PageWork);
impl std::ops::Deref for Tracked {
    type Target = PageWork;
    fn deref(&self) -> &PageWork {
        &self.0
    }
}
impl std::ops::DerefMut for Tracked {
    fn deref_mut(&mut self) -> &mut PageWork {
        &mut self.0
    }
}
impl Drop for Tracked {
    fn drop(&mut self) {
        page_work(&self.0);
    }
}
// This source is prepaid inline. Boxing would allocate on a no-text packet.
#[allow(clippy::large_enum_variant)]
pub(super) enum Input<'r, 'p, 'c> {
    Packet(Packet<'r, 'p, 'c>),
    Unknown(SetupPacketObservation),
    Terminal(Terminal),
}
impl Input<'_, '_, '_> {
    pub(super) fn observation(&self) -> Option<SetupPacketObservation> {
        match self {
            Self::Packet(p) => Some(p.raw.observation()),
            Self::Unknown(o) => Some(*o),
            _ => None,
        }
    }
    pub(super) fn source(&self) -> Option<CorePacketSource<'_>> {
        match self {
            Self::Packet(p) => Some(p.raw.source()),
            _ => None,
        }
    }
    pub(super) fn plan(&self, s: &State, start: bool, w: &mut Work) -> Result<Plan, PhaseError> {
        match self {
            Self::Packet(p) => Plan::packet(s, p, start, w),
            Self::Unknown(o) => Ok(unavailable_plan(s, *o, start)),
            Self::Terminal(t) => Ok(terminal_plan(s, *t)),
        }
    }
    pub(super) fn owned_source(&self, c: Option<&BoundCoreEvidence<'_>>) -> WitnessSource {
        match self {
            Self::Packet(_) => WitnessSource::Packet(
                c.expect("validated capture")
                    .copy_for_prepaid_slot_after_commit(),
            ),
            Self::Unknown(o) => WitnessSource::Unavailable(*o),
            Self::Terminal(t) => WitnessSource::Ingress(*t),
        }
    }
}
#[derive(Default)]
struct Factories {
    #[cfg(test)]
    panic: bool,
    #[cfg(test)]
    owner_leaf: usize,
    #[cfg(test)]
    owner_branch: usize,
    #[cfg(test)]
    index_leaf: usize,
    #[cfg(test)]
    index_branch: usize,
    #[cfg(test)]
    input_extra: usize,
    #[cfg(test)]
    pair_extra: usize,
    #[cfg(test)]
    receipt_extra: usize,
}
impl Factories {
    fn before_factory(&self) {
        #[cfg(test)]
        assert!(!self.panic, "preflight must refuse before ALL factories");
    }
    fn owners(
        &self,
        s: &PagedSlots<Owner>,
        p: crate::paged_slots::Plan,
        r: &BudgetReservation<'_>,
        w: &mut PageWork,
    ) -> Result<PageReady<Owner>, PhaseError> {
        self.before_factory();
        #[cfg(test)]
        if self.owner_leaf != 0 || self.owner_branch != 0 {
            return s
                .prepare_with_capacities_for_test(
                    p,
                    r,
                    w,
                    self.owner_leaf.max(16),
                    self.owner_branch.max(16),
                )
                .map_err(storage);
        }
        s.prepare(p, r, w).map_err(storage)
    }
    fn index(
        &self,
        s: &ActiveIndex,
        p: crate::active_index::Plan,
        r: &BudgetReservation<'_>,
        w: &mut PageWork,
    ) -> Result<IndexReady, PhaseError> {
        self.before_factory();
        #[cfg(test)]
        if self.index_leaf != 0 || self.index_branch != 0 {
            return s
                .prepare_with_capacities_for_test(
                    p,
                    r,
                    w,
                    self.index_leaf.max(16),
                    self.index_branch.max(16),
                )
                .map_err(storage);
        }
        s.prepare(p, r, w).map_err(storage)
    }
    fn inputs<'p>(
        &self,
        p: CorePacketSource<'p>,
        c: inputs::InputCounts,
        r: &BudgetReservation<'_>,
    ) -> Result<inputs::TemporaryInputs<'p>, AdmissionError> {
        self.before_factory();
        #[allow(unused_mut)]
        let mut out = inputs::TemporaryInputs::build(p, c, r)?;
        #[cfg(test)]
        out.pieces
            .try_reserve_exact(self.input_extra)
            .map_err(AdmissionError::Allocation)?;
        Ok(out)
    }
    fn buffers(
        &self,
        p: super::super::Plan,
    ) -> Result<inputs::Buffers<HostPayload>, AdmissionError> {
        self.before_factory();
        #[allow(unused_mut)]
        let mut out = inputs::default_buffers::<HostPayload>(p)?;
        #[cfg(test)]
        {
            out.0
                .try_reserve_exact(self.pair_extra)
                .map_err(AdmissionError::Allocation)?;
            out.1
                .try_reserve_exact(self.receipt_extra)
                .map_err(AdmissionError::Allocation)?;
        }
        Ok(out)
    }
}
#[cfg(test)]
pub(crate) mod tests;
