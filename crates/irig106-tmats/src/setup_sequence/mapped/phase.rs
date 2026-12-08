//! R2c private fixed-capacity phase bank. R2d owns dynamic routing/real I/O coupling.
//! Authority: reviewed phase-role-inventory §1–5, INT-045 and ADR-0042.
pub(crate) mod dynamic;
pub(crate) mod paged;
pub(super) mod recipient;
use super::producer_port::{
    Proof as TextProof, Read as ProducerRead, Receipts as ReceiptLookup,
    ReceiptsMut as ReceiptLookupMut,
};
use super::*;
use crate::{
    SetupPacketOrigin,
    core_evidence::capture_bound,
    phase_trust::{BoundMarkerTrust, BoundSetupTrust, FramingTrust, SetupChecksum},
    record_inputs::{
        BoundJoinOperands, ChannelUse, CheckReading, Eligibility, Geometry, InputError,
        MarkerReadings, Revision,
    },
    setup_layout::{
        BoundSetupFields, DecodedSetupFields, LayoutReadError, RawField, SetupLayoutContext,
    },
    source_observation::CoreSetupObservation,
    traversal_ingress::{Observation, Terminal},
};
use irig106_core::DataChecksumState;
use recipient::{ProducerCandidate as HostCandidate, ProducerPayload as HostPayload};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub(crate) enum Role {
    FirstTimeCandidate,
    InitialOrderingViolation,
    SourceInventoryUnavailable,
    LayoutBindingUnavailable,
    InitialFirstCandidateUntrusted,
    FirstSrccDisagreement,
    MarkerUnsupportedProfile,
    MarkerReservedType,
    MarkerUnsupportedRevision,
    MarkerShortCsdw,
    MarkerUnsupportedShape,
    MarkerUnsupportedSelector,
    MarkerSecondaryFailed,
    MarkerSecondaryUnavailable,
    MarkerDataFailed,
    MarkerDataNotChecked,
    MarkerDataUnsupportedFuture,
    FramingStreamOptIn,
    FramingUnsupportedFuture,
    MarkerChannelUseFinding,
    FirstSrccZero,
    FirstSrccUndefined,
    FirstSrccDataFailed,
    FirstSrccDataNotChecked,
    FirstSrccDataUnsupportedFuture,
    FirstSrccFramingWithheld,
    InitialStartUnavailable,
    BindingConflict,
    RecoveryBeforePacket,
    InitialSealBoundary,
    UpdateSealBoundary,
    // Populated only by the actual old/new ready-source association below.
    FirstContinuousFollower,
}
impl Role {
    fn bit(self) -> u32 {
        1u32 << self as u8
    }
}
const _: () = assert!(Role::FirstContinuousFollower as u8 == 31);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
    Initial,
    Update,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spec {
    pub(crate) channel: u16,
    pub(crate) kind: Kind,
}
/// Labelled caller assertion only. None is unavailable, never inferred from offset.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SessionStart<'s> {
    pub(crate) label: Option<&'s str>,
}
#[derive(Debug)]
pub(crate) enum PhaseError {
    Admission(AdmissionError),
    Input(InputError),
    Inconsistent,
    Sealed,
    SourceOrder,
    UnavailableMembership,
    UnavailableSeed,
    ExistingAppendUnavailable,
    Capacity,
    Overflow,
    Storage,
}
impl std::fmt::Display for PhaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Admission(e) => write!(f, "phase admission: {e:?}"),
            Self::Input(e) => write!(f, "phase input: {e:?}"),
            Self::Inconsistent => f.write_str("inconsistent phase source or stage"),
            Self::Sealed => f.write_str("phase already sealed"),
            Self::SourceOrder => f.write_str("phase source order mismatch"),
            Self::UnavailableMembership => {
                f.write_str("unavailable run membership; pending delivery retained")
            }
            Self::UnavailableSeed => {
                f.write_str("unavailable phase seed; pending delivery retained")
            }
            Self::ExistingAppendUnavailable => {
                f.write_str("existing-owner append awaits its integration slice")
            }
            Self::Overflow => f.write_str("phase checked arithmetic overflow"),
            Self::Capacity => f.write_str("active-owner logical capacity exhausted"),
            Self::Storage => f.write_str("inconsistent or unavailable paged storage"),
        }
    }
}
impl From<AdmissionError> for PhaseError {
    fn from(e: AdmissionError) -> Self {
        Self::Admission(e)
    }
}
impl From<InputError> for PhaseError {
    fn from(e: InputError) -> Self {
        Self::Input(e)
    }
}

// Concrete semantic-independent counters, incremented INSIDE the actual loops.
#[derive(Default, Debug)]
pub(crate) struct Work {
    #[cfg(test)]
    pub(crate) targets: usize,
    #[cfg(test)]
    pub(crate) roles: usize,
    #[cfg(test)]
    pub(crate) validations: usize,
    #[cfg(test)]
    pub(crate) captures: usize,
    #[cfg(test)]
    pub(crate) publications: usize,
    #[cfg(test)]
    pub(crate) inputs: usize,
}
impl Work {
    fn target(&mut self) {
        #[cfg(test)]
        {
            self.targets += 1;
        }
    }
    fn role(&mut self) {
        #[cfg(test)]
        {
            self.roles += 1;
        }
    }
    fn validate(&mut self) {
        #[cfg(test)]
        {
            self.validations += 1;
        }
    }
    fn capture(&mut self) {
        #[cfg(test)]
        {
            self.captures += 1;
        }
    }
    fn publish(&mut self) {
        #[cfg(test)]
        {
            self.publications += 1;
        }
    }
    fn inputs_since(&mut self, _before: usize) {
        #[cfg(test)]
        {
            self.inputs += crate::work_counter::input_count() - _before;
        }
    }
    #[cfg(test)]
    pub(crate) fn total(&self) -> usize {
        self.targets
            + self.roles
            + self.validations
            + self.captures
            + self.publications
            + self.inputs
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Readings {
    framing: FramingTrust,
    setup: Option<Result<DecodedSetupFields, LayoutReadError>>,
    checksum: SetupChecksum,
    marker: Result<MarkerReadings, InputError>,
}
struct Packet<'r, 'p, 'c> {
    raw: &'r CoreSetupObservation<'p>,
    context: &'c SetupLayoutContext<'c>,
    readings: Readings,
    observation: SetupPacketObservation,
    marker: Result<BoundMarkerTrust<'p, 'c>, InputError>,
}
impl<'r, 'p, 'c> Packet<'r, 'p, 'c> {
    fn read(
        raw: &'r CoreSetupObservation<'p>,
        context: &'c SetupLayoutContext<'c>,
    ) -> Result<Self, PhaseError> {
        raw.validate_receiver(raw.source())
            .map_err(|_| PhaseError::Inconsistent)?;
        let source = raw.source();
        let binding = (source.packet_facts().data_type() == 1)
            .then(|| BoundSetupFields::bind(raw, source, Some(context)));
        let setup = binding
            .as_ref()
            .map(|r| r.as_ref().map(|b| b.fields()).map_err(|e| *e));
        // Project once per packet, not once per pending relation/owner. The
        // final Packet validation freshly re-projects this cache before commit.
        let observation = match &binding {
            Some(Ok(b)) => BoundJoinOperands::project(b, source, context)?.observation(),
            _ => raw.observation(),
        };
        let marker = BoundMarkerTrust::read(source, context);
        let marker_readings = marker.as_ref().map(|v| v.readings()).map_err(|e| *e);
        Ok(Self {
            raw,
            context,
            observation,
            readings: Readings {
                framing: FramingTrust::read(source),
                setup,
                checksum: SetupChecksum::read(source),
                marker: marker_readings,
            },
            marker,
        })
    }
    fn validate(
        &self,
        receiver: CorePacketSource<'_>,
        context: &SetupLayoutContext<'_>,
    ) -> Result<(), PhaseError> {
        if !std::ptr::eq(self.context, context) {
            return Err(PhaseError::Inconsistent);
        }
        self.raw
            .validate_receiver(receiver)
            .map_err(|_| PhaseError::Inconsistent)?;
        let fresh = Self::read(self.raw, self.context)?;
        if fresh.readings != self.readings || fresh.observation != self.observation {
            return Err(PhaseError::Inconsistent);
        }
        Ok(())
    }
    fn marker_supported(&self) -> bool {
        self.marker.as_ref().is_ok_and(|view| view.supports_seal())
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ReceiptLink {
    owner: usize,
    ordinal: usize,
    receipt: Receipt,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct First {
    link: ReceiptLink,
    readings: Readings,
    supports_srcc: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Boundary {
    pub(crate) origin: SetupPacketOrigin,
    pub(crate) packet_end: u64,
    pub(crate) kind: Kind,
}
impl Boundary {
    pub(crate) fn label(&self) -> &'static str {
        "time-boundary seal (owner policy)"
    }
}
#[derive(Debug)]
enum WitnessSource {
    Packet(crate::core_evidence::OwnedCoreEvidence),
    Receipt(ReceiptLink),
    Ingress(Terminal),
    Unavailable(SetupPacketObservation),
    Prefix(usize),
}
#[derive(Debug)]
pub(crate) struct Witness {
    mask: u32,
    origin: Option<SetupPacketOrigin>,
    readings: Option<Readings>,
    source: WitnessSource,
}
impl Witness {
    pub(crate) fn marker(&self) -> Option<Result<MarkerReadings, InputError>> {
        self.readings.map(|r| r.marker)
    }
    pub(crate) fn framing(&self) -> Option<FramingTrust> {
        self.readings.map(|r| r.framing)
    }
    pub(crate) fn unavailable(&self) -> Option<SetupPacketObservation> {
        match self.source {
            WitnessSource::Unavailable(o) => Some(o),
            _ => None,
        }
    }
    pub(crate) fn ingress(&self) -> Option<Terminal> {
        match self.source {
            WitnessSource::Ingress(t) => Some(t),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Recent {
    last: ReceiptLink,
    seal: Boundary,
    join: JoinState,
    context: usize,
    binding_known: bool,
    resolution: Option<Resolution>,
}
// Both alternatives are prepaid in the enclosing phase. Boxing the packet
// alternative would allocate on the first no-text resolution.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Resolution {
    Packet {
        event: SetupStreamEvent,
        text: Option<ReceiptLink>,
    },
    Terminal(Terminal),
}
#[derive(Debug)]
pub(crate) struct State {
    kind: Kind,
    mask: u32,
    len: usize,
    witnesses: [Option<Witness>; 32],
    first: Option<First>,
    first_time: Option<SetupPacketOrigin>,
    seal: Option<Boundary>,
    terminal: Option<Terminal>,
    recent: Option<Recent>,
    late_source: Option<WitnessSource>,
}
impl State {
    fn empty(kind: Kind) -> Self {
        Self {
            kind,
            mask: 0,
            len: 0,
            witnesses: std::array::from_fn(|_| None),
            first: None,
            first_time: None,
            seal: None,
            terminal: None,
            recent: None,
            late_source: None,
        }
    }
    pub(crate) fn has(&self, role: Role) -> bool {
        self.mask & role.bit() != 0
    }
    pub(crate) fn witness_count(&self) -> usize {
        self.len
    }
    pub(crate) fn boundary(&self) -> Option<Boundary> {
        self.seal
    }
    pub(crate) fn first_srcc(&self) -> Option<RawField<bool>> {
        self.first
            .and_then(|f| f.readings.setup.and_then(Result::ok))
            .map(|f| f.srcc())
    }
    /// Stored guard/eligibility reasons, never a Complete/governing/adoption
    /// status. Zero alone supplies no first-source or boundary authority.
    pub(crate) fn blocking_roles(&self) -> u32 {
        let common = Role::SourceInventoryUnavailable.bit()
            | Role::LayoutBindingUnavailable.bit()
            | Role::BindingConflict.bit()
            | (((1u32 << 19) - 1) & !((1u32 << 6) - 1));
        let initial = Role::InitialOrderingViolation.bit()
            | Role::InitialFirstCandidateUntrusted.bit()
            | Role::InitialStartUnavailable.bit();
        let update = ((1u32 << 26) - 1) & !((1u32 << 20) - 1);
        self.mask
            & (common
                | if self.kind == Kind::Initial {
                    initial
                } else {
                    update
                })
    }
    pub(crate) fn witnesses(&self) -> impl Iterator<Item = &Witness> {
        self.witnesses[..self.len].iter().flatten()
    }
    fn validate(&self, p: &Plan) -> Result<(), PhaseError> {
        if std::ptr::from_ref(self).addr() != p.receiver
            || self.mask != p.before_mask
            || self.len != p.before_len
            || self.first != p.before_first
            || self.seal != p.before_seal
            || self.terminal != p.before_terminal
            || self.first_time != p.before_time
            || self.recent != p.before_recent
            || p.new_roles & self.mask != 0
            || self.len > 32
            || (p.new_roles != 0 && self.len == 32)
        {
            return Err(PhaseError::Inconsistent);
        }
        Ok(())
    }
    fn publish(
        &mut self,
        p: Plan,
        source: Option<WitnessSource>,
        late: Option<WitnessSource>,
        w: &mut Work,
    ) {
        if p.new_roles != 0 {
            self.witnesses[self.len] = Some(Witness {
                mask: p.new_roles,
                origin: p.origin,
                readings: p.readings,
                source: source.expect("validated prepaid source"),
            });
            self.len += 1;
            self.mask |= p.new_roles;
        }
        w.publish();
        self.first = p.first;
        self.first_time = p.first_time;
        self.seal = p.seal;
        self.terminal = p.terminal;
        self.recent = p.recent;
        if p.new_resolution {
            self.late_source = Some(late.expect("validated recent-seal source"));
        }
    }
}
#[derive(Clone, Copy)]
struct Plan {
    receiver: usize,
    before_mask: u32,
    before_len: usize,
    before_first: Option<First>,
    before_seal: Option<Boundary>,
    before_terminal: Option<Terminal>,
    before_time: Option<SetupPacketOrigin>,
    before_recent: Option<Recent>,
    recent: Option<Recent>,
    new_resolution: bool,
    new_roles: u32,
    first: Option<First>,
    first_time: Option<SetupPacketOrigin>,
    seal: Option<Boundary>,
    terminal: Option<Terminal>,
    origin: Option<SetupPacketOrigin>,
    readings: Option<Readings>,
    join: Option<NoTextPlan>,
    link: Option<ReceiptLink>,
    ingress: Option<Terminal>,
}
impl Plan {
    fn new(state: &State) -> Self {
        Self {
            receiver: std::ptr::from_ref(state).addr(),
            before_mask: state.mask,
            before_len: state.len,
            before_first: state.first,
            before_seal: state.seal,
            before_terminal: state.terminal,
            before_time: state.first_time,
            before_recent: state.recent,
            recent: state.recent,
            new_resolution: false,
            new_roles: 0,
            first: state.first,
            first_time: state.first_time,
            seal: state.seal,
            terminal: state.terminal,
            origin: None,
            readings: None,
            join: None,
            link: None,
            ingress: None,
        }
    }
    fn add(&mut self, role: Role) {
        self.new_roles |= role.bit() & !self.before_mask;
    }
    fn source_qualifiers(&mut self, packet: &Packet<'_, '_, '_>) {
        if packet.raw.source().info().recovered_bytes != 0 {
            self.add(Role::RecoveryBeforePacket);
            self.add(Role::SourceInventoryUnavailable);
        }
        if let Err(InputError::Layout(e)) = packet.readings.marker {
            self.add(Role::LayoutBindingUnavailable);
            if matches!(e, LayoutReadError::Conflicting { .. }) {
                self.add(Role::BindingConflict);
            }
        }
    }
    fn packet(
        state: &State,
        packet: &Packet<'_, '_, '_>,
        asserted_start: bool,
        w: &mut Work,
    ) -> Result<Self, PhaseError> {
        let mut p = Self::new(state);
        let r = packet.readings;
        let source = packet.raw.source();
        let origin = packet.raw.observation().origin;
        let ty = source.packet_facts().data_type();
        p.origin = Some(origin);
        p.readings = Some(r);
        if state.seal.is_some() || (state.kind == Kind::Update && state.first.is_none()) {
            return Ok(p);
        }
        if state.kind == Kind::Initial && !asserted_start {
            p.add(Role::InitialStartUnavailable);
        }
        p.source_qualifiers(packet);
        let time = matches!(ty, 0x11 | 0x12);
        let recognized = matches!(
            r.marker,
            Ok(MarkerReadings {
                eligibility: Eligibility::Recognized(_),
                ..
            })
        );
        // The boundary packet is not itself part of the preceding prefix.
        if state.kind == Kind::Initial && state.first_time.is_none() && !recognized && ty != 1 {
            p.add(Role::InitialOrderingViolation);
        }
        if recognized && state.first_time.is_none() {
            p.first_time = Some(origin);
            p.add(Role::FirstTimeCandidate);
            if state.kind == Kind::Initial && !packet.marker_supported() {
                p.add(Role::InitialFirstCandidateUntrusted);
            }
        }
        if time || state.kind == Kind::Initial {
            match r.framing {
                FramingTrust::WithheldStreamOptIn => p.add(Role::FramingStreamOptIn),
                FramingTrust::UnavailableFuture => p.add(Role::FramingUnsupportedFuture),
                _ => (),
            }
        }
        if time {
            if let Ok(m) = r.marker {
                let roles = [
                    (
                        Role::MarkerUnsupportedProfile,
                        m.eligibility == Eligibility::UnsupportedProfile,
                    ),
                    (
                        Role::MarkerReservedType,
                        m.eligibility == Eligibility::ReservedType,
                    ),
                    (
                        Role::MarkerUnsupportedRevision,
                        matches!(m.revision, Revision::Unsupported { .. }),
                    ),
                    (
                        Role::MarkerShortCsdw,
                        matches!(m.geometry, Geometry::ShortCsdw { .. }),
                    ),
                    (
                        Role::MarkerUnsupportedShape,
                        matches!(m.geometry, Geometry::UnsupportedShape { .. }),
                    ),
                    (
                        Role::MarkerUnsupportedSelector,
                        matches!(m.geometry, Geometry::UnsupportedSelector { .. }),
                    ),
                    (
                        Role::MarkerSecondaryFailed,
                        m.secondary == CheckReading::Failed,
                    ),
                    (
                        Role::MarkerSecondaryUnavailable,
                        m.secondary == CheckReading::Unavailable,
                    ),
                    (
                        Role::MarkerDataFailed,
                        m.data_checksum == CheckReading::Failed,
                    ),
                    (
                        Role::MarkerDataNotChecked,
                        m.data_checksum == CheckReading::Unavailable
                            && matches!(
                                source.info().ranges.data_checksum,
                                DataChecksumState::NotChecked
                            ),
                    ),
                    (
                        Role::MarkerDataUnsupportedFuture,
                        m.data_checksum == CheckReading::Unavailable
                            && !matches!(
                                source.info().ranges.data_checksum,
                                DataChecksumState::NotChecked
                            ),
                    ),
                    (
                        Role::MarkerChannelUseFinding,
                        matches!(m.channel_use, ChannelUse::Finding { .. }),
                    ),
                ];
                for (role, condition) in roles {
                    w.role();
                    if condition {
                        p.add(role);
                    }
                }
            }
        }
        let initial_blockers = Role::InitialOrderingViolation.bit()
            | Role::SourceInventoryUnavailable.bit()
            | Role::LayoutBindingUnavailable.bit()
            | Role::InitialFirstCandidateUntrusted.bit()
            | Role::InitialStartUnavailable.bit()
            | Role::BindingConflict.bit()
            | Role::FramingStreamOptIn.bit()
            | Role::FramingUnsupportedFuture.bit();
        let phase_supported = match state.kind {
            Kind::Initial => {
                asserted_start
                    && p.first_time == Some(origin)
                    && (state.mask | p.new_roles) & initial_blockers == 0
            }
            Kind::Update => state.first.is_some_and(|f| f.supports_srcc),
        };
        if state.first.is_some() && packet.marker_supported() && phase_supported {
            let end = source
                .info()
                .offset
                .checked_add(u64::from(source.info().header.packet_length()))
                .ok_or(PhaseError::Inconsistent)?;
            p.seal = Some(Boundary {
                origin,
                packet_end: end,
                kind: state.kind,
            });
            p.add(if state.kind == Kind::Initial {
                Role::InitialSealBoundary
            } else {
                Role::UpdateSealBoundary
            });
        }
        Ok(p)
    }
    fn follow(
        &mut self,
        index: usize,
        mapped: &dyn ProducerRead,
        packet: &Packet<'_, '_, '_>,
        incoming: Option<ReceiptLink>,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        let Some(mut recent) = self.recent else {
            return Ok(());
        };
        if recent.resolution.is_some() {
            return Ok(());
        }
        let old = mapped
            .entry(recent.last.ordinal)
            .ok_or(PhaseError::Inconsistent)?;
        if recent.last.owner != index
            || old.receipt != recent.last.receipt
            || recent.join.last() != Some(old.receipt.event.observation())
        {
            return Err(PhaseError::Inconsistent);
        }
        let raw = packet.raw;
        if raw.observation().fields.channel != Some(recent.join.channel()) {
            return Ok(());
        }
        let obs = packet.observation;
        // Counterfactual INT-045 continuation comparison, NEVER an append into
        // sealed text or a caller assertion that two candidates share a phase.
        let scope = SetupJoinScope {
            same_reviewed_binding: (recent.binding_known
                && recent.context == std::ptr::from_ref(packet.context).addr())
            .then_some(packet.readings.setup.is_some_and(|r| r.is_ok()))
            .filter(|v| *v),
            same_candidate_phase: Some(true),
        };
        let preview = recent.join.preview_fragment(obs, scope);
        if let Some(link) = incoming {
            if link.receipt.event.observation() != obs {
                return Err(PhaseError::Inconsistent);
            }
            if preview.event().kind() == SetupStreamEventKind::Joined {
                self.add(Role::FirstContinuousFollower);
            }
        }
        recent.resolution = Some(Resolution::Packet {
            event: preview.event(),
            text: incoming,
        });
        self.recent = Some(recent);
        self.new_resolution = true;
        w.validate();
        Ok(())
    }
    fn retain_seal(
        &mut self,
        index: usize,
        mapped: &dyn ProducerRead,
        context: &SetupLayoutContext<'_>,
    ) -> Result<(), PhaseError> {
        if self.before_seal.is_none() {
            if let Some(seal) = self.seal {
                let ordinal = mapped
                    .receipt_count()
                    .checked_sub(1)
                    .ok_or(PhaseError::Inconsistent)?;
                let receipt = mapped
                    .entry(ordinal)
                    .ok_or(PhaseError::Inconsistent)?
                    .receipt;
                let join = self.join.map_or(mapped.state(), |j| j.preview.state());
                self.recent = Some(Recent {
                    last: ReceiptLink {
                        owner: index,
                        ordinal,
                        receipt,
                    },
                    seal,
                    join,
                    context: std::ptr::from_ref(context).addr(),
                    binding_known: receipt
                        .scope
                        .is_some_and(|s| s.same_reviewed_binding == Some(true)),
                    resolution: None,
                });
            }
        }
        Ok(())
    }
    fn text(
        &mut self,
        index: usize,
        mapped: &dyn ProducerRead,
        ready: &dyn TextProof,
        packet: &Packet<'_, '_, '_>,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        let receipt = ready.receipt();
        let source = packet.raw.source();
        if self.seal.is_some()
            || ready.validate(mapped).is_err()
            || !std::ptr::eq(
                source.info(),
                ready.packet().ok_or(PhaseError::Inconsistent)?.info(),
            )
            || receipt.event.observation().origin != packet.raw.observation().origin
        {
            return Err(PhaseError::Inconsistent);
        }
        let expected = match BoundSetupFields::bind(packet.raw, source, Some(packet.context)) {
            Ok(binding) => {
                BoundJoinOperands::project(&binding, source, packet.context)?.observation()
            }
            Err(_) => packet.raw.observation(),
        };
        if receipt.event.observation() != expected {
            return Err(PhaseError::Inconsistent);
        }
        let ordinal = receipt.pair_ordinal.ok_or(PhaseError::Inconsistent)?;
        if ordinal != mapped.pair_count() {
            return Err(PhaseError::Inconsistent);
        }
        self.link = Some(ReceiptLink {
            owner: index,
            ordinal,
            receipt,
        });
        if self.first.is_none() {
            if ordinal != 0
                || receipt.event.kind() != SetupStreamEventKind::Started
                || receipt.before != 0
            {
                return Err(PhaseError::Inconsistent);
            }
            self.source_qualifiers(packet);
            let supports_srcc =
                match BoundSetupFields::bind(packet.raw, source, Some(packet.context)) {
                    Ok(binding) => {
                        BoundSetupTrust::read(&binding, source, packet.context)?.supports_srcc()
                    }
                    Err(_) => false,
                };
            self.first = Some(First {
                link: self.link.expect("set above"),
                readings: packet.readings,
                supports_srcc,
            });
            if let Some(Ok(fields)) = packet.readings.setup {
                match fields.srcc() {
                    RawField::Present(false) => self.add(Role::FirstSrccZero),
                    RawField::NotDefinedByLayout => self.add(Role::FirstSrccUndefined),
                    _ => (),
                }
            }
            match packet.readings.checksum {
                SetupChecksum::Failed => self.add(Role::FirstSrccDataFailed),
                SetupChecksum::NotChecked => self.add(Role::FirstSrccDataNotChecked),
                SetupChecksum::UnavailableFuture => self.add(Role::FirstSrccDataUnsupportedFuture),
                _ => (),
            }
            if !packet.readings.framing.supports() {
                self.add(Role::FirstSrccFramingWithheld);
            }
        } else {
            if receipt.event.kind() != SetupStreamEventKind::Joined {
                return Err(PhaseError::Inconsistent);
            }
            let first = self
                .first
                .and_then(|f| f.readings.setup)
                .and_then(Result::ok)
                .map(|f| f.srcc());
            let later = packet.readings.setup.and_then(Result::ok).map(|f| f.srcc());
            if matches!((first,later),(Some(RawField::Present(a)),Some(RawField::Present(b))) if a!=b)
            {
                self.add(Role::FirstSrccDisagreement);
            }
        }
        w.validate();
        Ok(())
    }
}
// Shared unavailable/terminal policy reducers used by both configured and
// paged producers. Neither helper captures or publishes evidence.
fn unavailable_plan(
    state: &State,
    observation: SetupPacketObservation,
    asserted_start: bool,
) -> Plan {
    let mut p = Plan::new(state);
    p.origin = Some(observation.origin);
    if state.kind == Kind::Initial && !asserted_start {
        p.add(Role::InitialStartUnavailable);
    }
    if state.seal.is_none() && (state.kind == Kind::Initial || state.first.is_some()) {
        p.add(Role::SourceInventoryUnavailable);
    }
    if let Some(mut recent) = p.recent {
        if recent.resolution.is_none() {
            recent.join = recent.join.preview_intervening(observation).state();
            p.recent = Some(recent);
        }
    }
    p
}
fn terminal_plan(state: &State, terminal: Terminal) -> Plan {
    let mut p = Plan::new(state);
    p.terminal = Some(terminal);
    p.ingress = Some(terminal);
    if !matches!(terminal, Terminal::Clean { .. })
        && state.seal.is_none()
        && (state.kind == Kind::Initial || state.first.is_some())
    {
        p.add(Role::SourceInventoryUnavailable);
    }
    if let Some(mut recent) = p.recent {
        if recent.resolution.is_none() {
            recent.resolution = Some(Resolution::Terminal(terminal));
            p.recent = Some(recent);
            p.new_resolution = true;
        }
    }
    p
}
struct Candidate {
    mapped: HostCandidate,
    phase: State,
}
impl Candidate {
    fn empty(spec: Spec) -> Self {
        Self {
            mapped: MappedCandidate {
                state: JoinState::new(spec.channel),
                pending_summary: HostPayload::empty_summary(),
                sequence: OwnedSetupSequence {
                    pairs: Vec::new(),
                    text_len: 0,
                },
                receipts: Vec::new(),
                witnesses: std::array::from_fn(|_| None),
            },
            phase: State::empty(spec.kind),
        }
    }
}
// Private resolver only: no public owner construction/adoption or extension API.
trait CandidateLookup {
    fn candidate(&self, owner: usize) -> Option<&Candidate>;
    fn candidate_mut(&mut self, owner: usize) -> Option<&mut Candidate>;
}
impl<T: CandidateLookup + ?Sized> ReceiptLookup for T {
    fn entry(&self, owner: usize, ordinal: usize) -> Option<&Entry<HostPayload>> {
        self.candidate(owner)?.mapped.receipts.get(ordinal)
    }
}
impl<T: CandidateLookup + ?Sized> ReceiptLookupMut for T {
    fn entry_mut(&mut self, owner: usize, ordinal: usize) -> Option<&mut Entry<HostPayload>> {
        self.candidate_mut(owner)?.mapped.receipts.get_mut(ordinal)
    }
}
impl CandidateLookup for Vec<Candidate> {
    fn candidate(&self, owner: usize) -> Option<&Candidate> {
        self.get(owner)
    }
    fn candidate_mut(&mut self, owner: usize) -> Option<&mut Candidate> {
        self.get_mut(owner)
    }
}
#[cfg(test)]
impl<const N: usize> CandidateLookup for [Candidate; N] {
    fn candidate(&self, owner: usize) -> Option<&Candidate> {
        self.get(owner)
    }
    fn candidate_mut(&mut self, owner: usize) -> Option<&mut Candidate> {
        self.get_mut(owner)
    }
}
/// Scratch is prepaid in the owner. Every exit, including unwind, restores None.
struct Scratch<'a>(&'a mut [Option<Plan>]);
impl Drop for Scratch<'_> {
    fn drop(&mut self) {
        for slot in &mut *self.0 {
            crate::work_counter::input(1);
            *slot = None;
        }
    }
}
/// Configured private bank, not the dynamic R2d recording/archival producer.
/// Borrowed context/label backing remains caller-owned and needs host accounting.
/// No archive is scanned; all N current targets are prepaid at initialization.
pub(crate) struct Bank<'c> {
    owners: Vec<Candidate>,
    scratch: Vec<Option<Plan>>,
    events: Vec<Option<SetupStreamEvent>>,
    context: &'c SetupLayoutContext<'c>,
    start: SessionStart<'c>,
    next_ordinal: u64,
    last_end: u64,
    terminal: Option<Terminal>,
    order: Vec<Option<usize>>,
    text_owners: usize,
    recipient: recipient::Context,
    recipient_scratch: Option<recipient::Change>,
}
struct Controls {
    owners: Vec<Candidate>,
    scratch: Vec<Option<Plan>>,
    events: Vec<Option<SetupStreamEvent>>,
    order: Vec<Option<usize>>,
}
impl Controls {
    fn build(count: usize) -> Result<Self, PhaseError> {
        Ok(Self {
            owners: slots(Some(count))?,
            scratch: slots(Some(count))?,
            events: slots(Some(count))?,
            order: slots(Some(count))?,
        })
    }
    fn charge(&self) -> Option<usize> {
        control_charge(
            self.owners.capacity(),
            self.scratch.capacity(),
            self.events.capacity(),
            self.order.capacity(),
        )
    }
    fn valid(&self, count: usize) -> bool {
        self.owners.is_empty()
            && self.scratch.is_empty()
            && self.events.is_empty()
            && self.order.is_empty()
            && [
                self.owners.capacity(),
                self.scratch.capacity(),
                self.events.capacity(),
                self.order.capacity(),
            ]
            .into_iter()
            .all(|c| c >= count)
    }
}
fn control_charge(owners: usize, scratch: usize, events: usize, order: usize) -> Option<usize> {
    size_of::<Bank<'_>>()
        .checked_add(bytes::<Candidate>(owners)?)?
        .checked_add(bytes::<Option<Plan>>(scratch)?)?
        .checked_add(bytes::<Option<SetupStreamEvent>>(events)?)?
        .checked_add(bytes::<Option<usize>>(order)?)
}
impl<'c> Bank<'c> {
    pub(crate) fn admit(
        specs: &[Spec],
        context: &'c SetupLayoutContext<'c>,
        start: SessionStart<'c>,
        budget: &mut ManagedBudget,
    ) -> Result<Self, PhaseError> {
        Self::admit_with(specs, context, start, budget, Controls::build)
    }
    fn admit_with(
        specs: &[Spec],
        context: &'c SetupLayoutContext<'c>,
        start: SessionStart<'c>,
        budget: &mut ManagedBudget,
        build: impl FnOnce(usize) -> Result<Controls, PhaseError>,
    ) -> Result<Self, PhaseError> {
        // No input-dependent stack bank: all four backing buffers are counted
        // before allocation. The target set stays fixed for this bank's lifetime.
        let n = specs.len();
        let planned = control_charge(n, n, n, n).ok_or_else(|| {
            PhaseError::Admission(overflow(
                AdmissionPhase::Preflight,
                (budget.limit(), budget.charged()),
            ))
        })?;
        let r = budget
            .reserve(planned)
            .map_err(|e| PhaseError::Admission(refusal(e, AdmissionPhase::Preflight)))?;
        let mut buffers = build(n)?;
        if !buffers.valid(n) {
            return Err(PhaseError::Inconsistent);
        }
        let actual = buffers.charge().ok_or_else(|| {
            PhaseError::Admission(overflow(AdmissionPhase::ActualCapacity, r.before_state()))
        })?;
        r.check_actual(actual)
            .map_err(|e| PhaseError::Admission(refusal(e, AdmissionPhase::ActualCapacity)))?;
        for spec in specs {
            // Every push is into already reconciled capacity, never growth.
            buffers.owners.push(Candidate::empty(*spec));
            buffers.scratch.push(None);
            buffers.events.push(None);
            buffers.order.push(None);
        }
        let bank = Self {
            owners: buffers.owners,
            scratch: buffers.scratch,
            events: buffers.events,
            order: buffers.order,
            context,
            start,
            next_ordinal: 0,
            last_end: 0,
            terminal: None,
            text_owners: 0,
            recipient: recipient::Context::new(),
            recipient_scratch: None,
        };
        r.commit(actual)
            .map_err(|e| PhaseError::Admission(refusal(e, AdmissionPhase::ActualCapacity)))?;
        Ok(bank)
    }
    pub(crate) fn pending_summary(&self) -> Option<&super::summary::Summary> {
        self.recipient.pending()
    }
    pub(crate) fn receipt_summary(
        &self,
        owner: usize,
        ordinal: usize,
    ) -> Option<&recipient::ReceiptSummary> {
        self.owners
            .get(owner)?
            .mapped
            .receipts
            .get(ordinal)
            .map(|e| &e.summary)
    }
    pub(crate) fn state(&self, index: usize) -> Option<&State> {
        self.owners.get(index).map(|c| &c.phase)
    }
    pub(crate) fn sequence(&self, index: usize) -> Option<&OwnedSetupSequence> {
        self.owners.get(index).map(|c| &c.mapped.sequence)
    }
    pub(crate) fn events(&self) -> impl Iterator<Item = SetupStreamEvent> + '_ {
        self.events.iter().flatten().copied()
    }
    /// Resolves a private checked receipt coordinate; never promotes a scalar ID
    /// into source identity. All owners remain inside this immutable bank borrow.
    pub(crate) fn witness_packet_info(
        &self,
        index: usize,
        witness: usize,
    ) -> Option<&irig106_core::PacketInfo> {
        let w = self
            .owners
            .get(index)?
            .phase
            .witnesses
            .get(witness)?
            .as_ref()?;
        self.resolve_source(&w.source)
    }
    pub(crate) fn continuity_packet_info(&self, index: usize) -> Option<&irig106_core::PacketInfo> {
        self.resolve_source(self.owners.get(index)?.phase.late_source.as_ref()?)
    }
    fn resolve_source<'a>(
        &'a self,
        source: &'a WitnessSource,
    ) -> Option<&'a irig106_core::PacketInfo> {
        match source {
            WitnessSource::Packet(p) => Some(p.info()),
            WitnessSource::Receipt(link) => {
                let entry = self
                    .owners
                    .get(link.owner)?
                    .mapped
                    .receipts
                    .get(link.ordinal)?;
                if entry.receipt != link.receipt {
                    return None;
                }
                match &entry.payload.0 {
                    CorePayload::Packet(p) => Some(p.info()),
                    CorePayload::NoPacketInfo => None,
                }
            }
            WitnessSource::Ingress(_)
            | WitnessSource::Unavailable(_)
            | WitnessSource::Prefix(_) => None,
        }
    }
    pub(crate) fn managed_bytes(&self) -> Option<usize> {
        let controls = control_charge(
            self.owners.capacity(),
            self.scratch.capacity(),
            self.events.capacity(),
            self.order.capacity(),
        )?;
        self.owners.iter().try_fold(controls, |n, c| {
            n.checked_add(
                c.mapped
                    .managed_bytes()?
                    .checked_sub(size_of::<HostCandidate>())?,
            )
        })
    }
    fn check_source(&self, raw: &CoreSetupObservation<'_>) -> Result<(u64, u64), PhaseError> {
        if self.terminal.is_some()
            || raw.observation().origin.packet_ordinal != Some(self.next_ordinal)
            || raw.source().info().offset < self.last_end
        {
            return Err(PhaseError::SourceOrder);
        }
        let next = self
            .next_ordinal
            .checked_add(1)
            .ok_or(PhaseError::SourceOrder)?;
        let end = raw
            .source()
            .info()
            .offset
            .checked_add(u64::from(raw.source().info().header.packet_length()))
            .ok_or(PhaseError::SourceOrder)?;
        Ok((next, end))
    }
    pub(crate) fn append(
        &mut self,
        index: usize,
        raw: &CoreSetupObservation<'_>,
        budget: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<SetupStreamEvent, PhaseError> {
        let before = crate::work_counter::input_count();
        let result = self.append_checked(index, raw, budget, w, |_, _| Ok(()));
        w.inputs_since(before);
        result
    }
    fn append_checked(
        &mut self,
        index: usize,
        raw: &CoreSetupObservation<'_>,
        budget: &mut ManagedBudget,
        w: &mut Work,
        validate: impl Fn(usize, &Plan) -> Result<(), PhaseError>,
    ) -> Result<SetupStreamEvent, PhaseError> {
        let (next, end) = self.check_source(raw)?;
        let packet = Packet::read(raw, self.context)?;
        let target = self.owners.get(index).ok_or(PhaseError::Inconsistent)?;
        if target.phase.seal.is_some() {
            return Err(PhaseError::Sealed);
        }
        if raw.observation().fields.channel != Some(target.mapped.state.channel())
            || raw.source().packet_facts().data_type() != 1
        {
            return Err(PhaseError::Inconsistent);
        }
        let binding = BoundSetupFields::bind(raw, raw.source(), Some(self.context));
        let obs = match &binding {
            Ok(b) => BoundJoinOperands::project(b, raw.source(), self.context)?.observation(),
            Err(_) => raw.observation(),
        };
        let scope = SetupJoinScope {
            same_reviewed_binding: binding.as_ref().ok().map(|_| true),
            same_candidate_phase: Some(true),
        };
        if !target
            .mapped
            .state
            .preview_fragment(obs, scope)
            .appends_text()
        {
            self.observe_routed(raw, Some((index, obs, scope)), budget, w, |_, _| Ok(()))?;
            return Ok(self.events[index].expect("routed event"));
        }
        self.recipient.validate_destination(&self.owners)?;
        let had_first = target.phase.first.is_some();
        let recipient = &self.recipient;
        let recipient_scratch = recipient::Scratch(&mut self.recipient_scratch);
        let start = self.start.label.is_some();
        let scratch = Scratch(&mut self.scratch);
        let (left, tail) = self.owners.split_at_mut(index);
        let (target, right) = tail.split_first_mut().ok_or(PhaseError::Inconsistent)?;
        let target_phase = &target.phase;
        let mut capture = None;
        let event = target.mapped.append_core_staged(
            raw.source(),
            obs,
            scope,
            budget,
            inputs::TemporaryInputs::build,
            inputs::default_buffers,
            |mapped, ready, reserved| {
                let link = ReceiptLink {
                    owner: index,
                    ordinal: ready
                        .receipt
                        .pair_ordinal
                        .ok_or(AdmissionError::InconsistentBuild)?,
                    receipt: ready.receipt,
                };
                for (i, (phase, inner)) in left
                    .iter()
                    .map(|c| (&c.phase, &c.mapped))
                    .chain(std::iter::once((target_phase, mapped)))
                    .chain(right.iter().map(|c| (&c.phase, &c.mapped)))
                    .enumerate()
                {
                    w.target();
                    let mut p = Plan::packet(phase, &packet, start, w)
                        .map_err(|_| AdmissionError::InconsistentBuild)?;
                    p.link = Some(link);
                    if i == index {
                        p.text(i, mapped, ready, &packet, w)
                            .map_err(|_| AdmissionError::InconsistentBuild)?;
                    } else {
                        p.join =
                            Some(inner.prepare_no_text(
                                inner.state.preview_intervening(raw.observation()),
                            )?);
                    }
                    p.follow(i, inner, &packet, Some(link), w)
                        .map_err(|_| AdmissionError::InconsistentBuild)?;
                    phase
                        .validate(&p)
                        .map_err(|_| AdmissionError::InconsistentBuild)?;
                    if let Some(join) = p.join {
                        inner.validate_no_text(join)?;
                    }
                    validate(i, &p).map_err(|_| AdmissionError::InconsistentBuild)?;
                    w.validate();
                    scratch.0[i] = Some(p);
                }
                if scratch
                    .0
                    .iter()
                    .inspect(|_| crate::work_counter::input(1))
                    .flatten()
                    .any(|p| p.new_resolution || p.join.is_some_and(|j| j.witness.is_some()))
                {
                    w.capture();
                    let bound = capture_bound(raw.source(), reserved)
                        .map_err(|_| AdmissionError::InconsistentBuild)?;
                    bound
                        .validate_receiver(raw.source(), raw.observation())
                        .map_err(|_| AdmissionError::InconsistentBuild)?;
                    capture = Some(bound);
                }
                let change = recipient
                    .text(index, mapped, ready, raw.source())
                    .map_err(|_| AdmissionError::InconsistentBuild)?;
                change
                    .validate(recipient)
                    .map_err(|_| AdmissionError::InconsistentBuild)?;
                *recipient_scratch.0 = Some(change);
                packet
                    .validate(raw.source(), packet.context)
                    .map_err(|_| AdmissionError::InconsistentBuild)?;
                Ok(())
            },
        )?;
        for (i, c) in self.owners.iter_mut().enumerate() {
            let p = scratch.0[i].take().expect("all targets staged");
            if let Some(join) = p.join {
                let payload = join.witness.map(|_| {
                    HostPayload(CorePayload::Packet(
                        capture
                            .as_ref()
                            .expect("prepaid receipt witness capture")
                            .copy_for_prepaid_slot_after_commit(),
                    ))
                });
                self.events[i] =
                    Some(
                        c.mapped
                            .apply_no_text(join, payload, Some(raw.source()), None),
                    );
            } else {
                self.events[i] = Some(event);
            }
            let source = (p.new_roles != 0)
                .then(|| WitnessSource::Receipt(p.link.expect("validated ready link")));
            let late = p
                .new_resolution
                .then(|| WitnessSource::Receipt(p.link.expect("validated ready resolution")));
            c.phase.publish(p, source, late, w);
        }
        recipient_scratch
            .0
            .take()
            .expect("validated recipient")
            .apply(&mut self.recipient, &mut self.owners);
        if !had_first {
            self.order[self.text_owners] = Some(index);
            self.text_owners += 1;
        }
        self.next_ordinal = next;
        self.last_end = end;
        Ok(event)
    }
    /// Explicit unavailable-channel evidence in THIS admitted context; not a
    /// completed reader packet, no fabricated source/offset/ordinal or cursor
    /// advance. A future host must supply its actual unavailable-evidence path.
    pub(crate) fn observe_unavailable_unknown(
        &mut self,
        observation: SetupPacketObservation,
        budget: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        let before = crate::work_counter::input_count();
        let result = self.observe_unavailable_checked(observation, budget, w);
        w.inputs_since(before);
        result
    }
    fn observe_unavailable_checked(
        &mut self,
        observation: SetupPacketObservation,
        budget: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        if self.terminal.is_some()
            || observation.fields
                != (crate::SetupJoinFields {
                    channel: None,
                    data_type: None,
                    sequence: None,
                    format: None,
                    rccver: None,
                })
            || observation.origin.packet_offset.is_some()
            || observation.origin.packet_ordinal.is_some()
            || observation.raw_csdw.is_some()
            || observation.text_span.is_some()
        {
            return Err(PhaseError::Inconsistent);
        }
        let scratch = Scratch(&mut self.scratch);
        let recipient_scratch = recipient::Scratch(&mut self.recipient_scratch);
        let mut changes = false;
        for (i, c) in self.owners.iter().enumerate() {
            w.target();
            let mut p = unavailable_plan(&c.phase, observation, self.start.label.is_some());
            p.join = Some(
                c.mapped
                    .prepare_no_text(c.mapped.state.preview_intervening(observation))?,
            );
            changes |= p.new_roles != 0 || p.join.is_some_and(|j| j.witness.is_some());
            c.phase.validate(&p)?;
            c.mapped
                .validate_no_text(p.join.ok_or(PhaseError::Inconsistent)?)?;
            scratch.0[i] = Some(p);
        }
        let change = self
            .recipient
            .observe(&self.owners, scratch.0, observation, None)?;
        self.recipient.validate_destination(&self.owners)?;
        change.validate(&self.recipient)?;
        *recipient_scratch.0 = Some(change);
        if changes {
            budget
                .reserve(0)
                .map_err(|e| PhaseError::Admission(refusal(e, AdmissionPhase::Preflight)))?
                .commit(0)
                .map_err(|e| PhaseError::Admission(refusal(e, AdmissionPhase::ActualCapacity)))?;
        }
        for (i, c) in self.owners.iter_mut().enumerate() {
            let p = scratch.0[i].take().expect("validated unavailable targets");
            let join = p.join.expect("validated unavailable join");
            let payload = join.witness.map(|_| HostPayload(CorePayload::NoPacketInfo));
            self.events[i] = Some(c.mapped.apply_no_text(join, payload, None, None));
            let source = (p.new_roles != 0).then_some(WitnessSource::Unavailable(observation));
            c.phase.publish(p, source, None, w);
        }
        recipient_scratch
            .0
            .take()
            .expect("validated unavailable recipient")
            .apply(&mut self.recipient, &mut self.owners);
        Ok(())
    }
    pub(crate) fn observe(
        &mut self,
        raw: &CoreSetupObservation<'_>,
        budget: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        let before = crate::work_counter::input_count();
        let result = self.observe_routed(raw, None, budget, w, |_, _| Ok(()));
        w.inputs_since(before);
        result
    }
    // The seam can refuse the LAST target; it never publishes a partial prefix.
    fn observe_routed(
        &mut self,
        raw: &CoreSetupObservation<'_>,
        routed: Option<(usize, SetupPacketObservation, SetupJoinScope)>,
        budget: &mut ManagedBudget,
        w: &mut Work,
        validate: impl Fn(usize, &Plan) -> Result<(), PhaseError>,
    ) -> Result<(), PhaseError> {
        let (next, end) = self.check_source(raw)?;
        let packet = Packet::read(raw, self.context)?;
        let scratch = Scratch(&mut self.scratch);
        let mut capture_needed = false;
        for (i, c) in self.owners.iter().enumerate() {
            w.target();
            let mut p = Plan::packet(&c.phase, &packet, self.start.label.is_some(), w)?;
            let preview = match routed {
                Some((index, obs, scope)) if i == index => {
                    c.mapped.state.preview_fragment(obs, scope)
                }
                _ => c.mapped.state.preview_intervening(raw.observation()),
            };
            p.join = Some(c.mapped.prepare_no_text(preview)?);
            p.follow(i, &c.mapped, &packet, None, w)?;
            p.retain_seal(i, &c.mapped, self.context)?;
            capture_needed |=
                p.new_resolution || p.new_roles != 0 || p.join.is_some_and(|j| j.witness.is_some());
            scratch.0[i] = Some(p);
        }
        let recipient_scratch = recipient::Scratch(&mut self.recipient_scratch);
        *recipient_scratch.0 = Some(self.recipient.observe(
            &self.owners,
            scratch.0,
            raw.observation(),
            Some(raw.source()),
        )?);
        let reservation = if capture_needed {
            Some(
                budget
                    .reserve(0)
                    .map_err(|e| PhaseError::Admission(refusal(e, AdmissionPhase::Preflight)))?,
            )
        } else {
            None
        };
        let capture = if let Some(r) = &reservation {
            w.capture();
            Some(capture_bound(raw.source(), r).map_err(|_| PhaseError::Inconsistent)?)
        } else {
            None
        };
        packet.validate(raw.source(), self.context)?;
        if let Some(c) = &capture {
            c.validate_receiver(raw.source(), raw.observation())
                .map_err(|_| PhaseError::Inconsistent)?;
        }
        for (i, c) in self.owners.iter().enumerate() {
            let p = scratch.0[i].as_ref().ok_or(PhaseError::Inconsistent)?;
            c.phase.validate(p)?;
            c.mapped
                .validate_no_text(p.join.ok_or(PhaseError::Inconsistent)?)?;
            validate(i, p)?;
            w.validate();
        }
        self.recipient.validate_destination(&self.owners)?;
        recipient_scratch
            .0
            .as_ref()
            .ok_or(PhaseError::Inconsistent)?
            .validate(&self.recipient)?;
        if let Some(r) = reservation {
            r.commit(0)
                .map_err(|e| PhaseError::Admission(refusal(e, AdmissionPhase::ActualCapacity)))?;
        }
        for (i, c) in self.owners.iter_mut().enumerate() {
            let p = scratch.0[i].take().expect("all targets validated");
            let join = p.join.expect("no-text plan");
            let payload = join.witness.map(|_| {
                HostPayload(CorePayload::Packet(
                    capture
                        .as_ref()
                        .expect("capture planned")
                        .copy_for_prepaid_slot_after_commit(),
                ))
            });
            let scope = match routed {
                Some((index, _, scope)) if i == index => Some(scope),
                _ => None,
            };
            self.events[i] = Some(
                c.mapped
                    .apply_no_text(join, payload, Some(raw.source()), scope),
            );
            let source = (p.new_roles != 0).then(|| {
                WitnessSource::Packet(
                    capture
                        .as_ref()
                        .expect("capture planned")
                        .copy_for_prepaid_slot_after_commit(),
                )
            });
            let late = p.new_resolution.then(|| {
                WitnessSource::Packet(
                    capture
                        .as_ref()
                        .expect("resolution capture")
                        .copy_for_prepaid_slot_after_commit(),
                )
            });
            c.phase.publish(p, source, late, w);
        }
        recipient_scratch
            .0
            .take()
            .expect("validated recipient")
            .apply(&mut self.recipient, &mut self.owners);
        self.next_ordinal = next;
        self.last_end = end;
        Ok(())
    }
    pub(crate) fn terminal(
        &mut self,
        actual: &Observation<'_, '_>,
        budget: &mut ManagedBudget,
        w: &mut Work,
    ) -> Result<(), PhaseError> {
        let terminal = match actual {
            Observation::Refused { .. } => return Ok(()),
            Observation::Fused(t) if self.terminal == Some(*t) => return Ok(()),
            Observation::Terminal { evidence, .. } => *evidence,
            _ => return Err(PhaseError::Inconsistent),
        };
        let position = match terminal {
            Terminal::Clean { position } | Terminal::Tail { position, .. } => position,
            Terminal::Error(e) => e.position,
        };
        if self.terminal.is_some() || position < self.last_end {
            return Err(PhaseError::SourceOrder);
        }
        let scratch = Scratch(&mut self.scratch);
        let mut changes = false;
        for (i, c) in self.owners.iter().enumerate() {
            w.target();
            let p = terminal_plan(&c.phase, terminal);
            changes |= p.new_roles != 0 || p.new_resolution;
            c.phase.validate(&p)?;
            w.validate();
            scratch.0[i] = Some(p);
        }
        let r = if changes {
            Some(
                budget
                    .reserve(0)
                    .map_err(|e| PhaseError::Admission(refusal(e, AdmissionPhase::Preflight)))?,
            )
        } else {
            None
        };
        if let Some(r) = r {
            r.commit(0)
                .map_err(|e| PhaseError::Admission(refusal(e, AdmissionPhase::ActualCapacity)))?;
        }
        for (i, c) in self.owners.iter_mut().enumerate() {
            let p = scratch.0[i].take().expect("validated ingress plan");
            let source = (p.new_roles != 0).then_some(WitnessSource::Ingress(terminal));
            let late = p.new_resolution.then_some(WitnessSource::Ingress(terminal));
            c.phase.publish(p, source, late, w);
        }
        self.terminal = Some(terminal);
        Ok(())
    }
}
#[cfg(test)]
mod tests;
