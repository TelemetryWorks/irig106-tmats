//! Private R4/R5 structural layer. Authority: merged paged-structural-assessment
//! contract, INT-034/035/037/045/048/051; 106-24R1 Ch9 §9.4.1–2 p.9-2,
//! Ch11 §11.2.7.2 pp.11-50–51 and §11.2.1.1 f p.11-8.
//! No registry, semantic vocabulary, Complete, checksum or governing capability.
use super::*;
use crate::setup_sequence::mapped::{framed::StructuralFacts, strict::revision::Descriptor};
use std::fmt;

pub(super) const CAPACITY: usize = 38;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Reason {
    PendingReviewedRegistry,
    BytesNotFrozen,
    XmlFormat,
    UnsupportedFormat,
    FormatUnavailable,
    UnsupportedEncodingMarker,
    LeadingProofUnavailable,
    RequiredSourceUnavailable,
    ShaPrerequisitesUnavailable,
    QiPrerequisitesUnavailable,
    GoverningPrerequisitesUnavailable,
}
impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::PendingReviewedRegistry => "Unavailable — pending reviewed registry",
            Self::BytesNotFrozen => "Unavailable — bytes not frozen",
            Self::XmlFormat => "Unknown — XML completeness not assessed",
            Self::UnsupportedFormat => "Unavailable — unsupported setup format",
            Self::FormatUnavailable => "Unavailable — setup format unavailable",
            Self::UnsupportedEncodingMarker => "Unavailable — unsupported leading encoding marker",
            Self::LeadingProofUnavailable => "Unavailable — leading-loss proof unavailable",
            Self::RequiredSourceUnavailable => {
                "Unavailable — required source bytes or bounds unavailable"
            }
            Self::ShaPrerequisitesUnavailable => {
                "Unavailable — sealed-domain SHA prerequisites unavailable"
            }
            Self::QiPrerequisitesUnavailable => {
                "Unavailable — byte-identity exception prerequisites unavailable"
            }
            Self::GoverningPrerequisitesUnavailable => {
                "Unavailable — governing target or adoption proof unavailable"
            }
        })
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RegistryBasis {
    NonePending,
}
impl fmt::Display for RegistryBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonePending => f.write_str("none/pending"),
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Capability {
    Definition,
    Identity,
    Cardinality,
    RequiredPresence,
    Value,
    Edition,
    LinkedScope,
    SemanticCounters,
    UsableOperands,
}
// Pending is attached to a PHYSICAL item request and one capability. No name
// discovery, default cardinality or global-ready bool is smuggled into it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PendingDefinition {
    pub(super) item: usize,
    pub(super) capability: Capability,
    pub(super) reason: Reason,
    pub(super) basis: RegistryBasis,
}
// Missing prerequisites are typed independently of outcome/reason. No digest,
// algorithm, target, definition or adoption assertion is guessed here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Prerequisite {
    ReviewedDefinition,
    RequiredAlgorithm,
    SealedDomain,
    QiRule,
    ByteIdentity,
    GoverningTarget,
    AdoptionProof,
    LeadingLossProof,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Missing {
    pub(super) owner: usize,
    pub(super) reason: Reason,
    pub(super) prerequisites: &'static [Prerequisite],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Format {
    Ascii,
    Unavailable(Reason),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Closure {
    TimeSeal,
    Terminal,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Structure {
    NoSubstantiveAttributes,
    Cut,
    ClosedTerminated,
    Unavailable(Reason),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Aggregate {
    Ambiguous,
    Unavailable(Reason),
}
// Exactly the monotone reducer inputs. Source facts live at the retained first
// witness/receipt locations; a snapshot never points to a current generic event.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Key {
    roles: u32,
    joins: u8,
    recent: u8,
}
impl Key {
    fn after(p: &Plan, before_join: JoinState) -> Self {
        let j = p.join.map_or(before_join, |j| j.preview.state());
        Self {
            roles: p.before_mask | p.new_roles,
            joins: u8::from(j.first_stop().is_some())
                | (u8::from(j.first_unavailable().is_some()) << 1)
                | (u8::from(j.unavailable_join()) << 2),
            recent: p.recent.map_or(0, |r| {
                u8::from(r.join.first_unavailable().is_some())
                    | (u8::from(r.resolution.is_some()) << 1)
            }),
        }
    }
    fn contains(self, old: Self) -> bool {
        self.roles & old.roles == old.roles
            && self.joins & old.joins == old.joins
            && self.recent & old.recent == old.recent
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Snapshot {
    owner: usize,
    extent: usize,
    pairs: usize,
    key: Key,
    pub(super) basis: RegistryBasis,
    pub(super) bytes: StructuralFacts,
    pub(super) closure: Closure,
    pub(super) structure: Structure,
    pub(super) cut: Option<Span>,
    pub(super) structural_split: bool,
    pub(super) possible_premature_seal: bool,
}
impl Snapshot {
    pub(super) fn aggregate(&self) -> Aggregate {
        if self.structural_split {
            Aggregate::Ambiguous
        } else {
            Aggregate::Unavailable(Reason::PendingReviewedRegistry)
        }
    }
    pub(super) fn field(&self, item: usize, capability: Capability) -> PendingDefinition {
        PendingDefinition {
            item,
            capability,
            reason: Reason::PendingReviewedRegistry,
            basis: self.basis,
        }
    }
    pub(super) fn missing(&self) -> impl Iterator<Item = Missing> {
        use Prerequisite::*;
        [
            Missing {
                owner: self.owner,
                reason: Reason::LeadingProofUnavailable,
                prerequisites: &[LeadingLossProof],
            },
            Missing {
                owner: self.owner,
                reason: Reason::ShaPrerequisitesUnavailable,
                prerequisites: &[ReviewedDefinition, RequiredAlgorithm, SealedDomain],
            },
            Missing {
                owner: self.owner,
                reason: Reason::QiPrerequisitesUnavailable,
                prerequisites: &[QiRule, ByteIdentity],
            },
            Missing {
                owner: self.owner,
                reason: Reason::GoverningPrerequisitesUnavailable,
                prerequisites: &[GoverningTarget, AdoptionProof],
            },
        ]
        .into_iter()
    }
    pub(super) fn reasons(&self) -> impl Iterator<Item = Reason> {
        [
            Some(Reason::PendingReviewedRegistry),
            Some(Reason::LeadingProofUnavailable),
            Some(Reason::ShaPrerequisitesUnavailable),
            Some(Reason::QiPrerequisitesUnavailable),
            Some(Reason::GoverningPrerequisitesUnavailable),
            match self.structure {
                Structure::Unavailable(r) => Some(r),
                _ => None,
            },
        ]
        .into_iter()
        .flatten()
    }
    // This private renderer labels snapshots, basis and live envelopes separately.
    // All output work is explicit; delivery never formats/allocates a report.
    fn render(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Registry basis: {}; library: {}\nStructure: ",
            self.basis,
            env!("CARGO_PKG_VERSION")
        )?;
        match self.structure {
            Structure::NoSubstantiveAttributes => {
                f.write_str("Incomplete: no substantive attributes")?
            }
            Structure::Cut => f.write_str("Structural Incomplete")?,
            Structure::ClosedTerminated => f.write_str("closed and semicolon-terminated")?,
            Structure::Unavailable(r) => write!(f, "{r}")?,
        }
        write!(
            f,
            "; basis: {}",
            match self.closure {
                Closure::TimeSeal => "time-boundary seal (owner policy)",
                Closure::Terminal => "qualified actual terminal (see retained source)",
            }
        )?;
        if let Some(c) = self.cut {
            write!(
                f,
                "\nStructural Incomplete; blocking cut at {}..{}; full blocking force",
                c.start(),
                c.start() + c.len()
            )?;
        }
        write!(
            f,
            "\nField assessment: {}\nRecord classification: {}; semantic use: blocked",
            Reason::PendingReviewedRegistry,
            match self.aggregate() {
                Aggregate::Ambiguous => "Ambiguous — structural split",
                Aggregate::Unavailable(_) => "Unavailable",
            }
        )?;
        if self.possible_premature_seal {
            f.write_str("\nPossible premature seal; both seal readings retained; otherwise-Complete/SHA/QI prerequisites unavailable")?;
        }
        for r in self.reasons().skip(1) {
            write!(f, "\n{r}")?;
        }
        for missing in self.missing() {
            write!(
                f,
                "\nMissing prerequisites for owner {} ({:?}): {:?}",
                missing.owner, missing.reason, missing.prerequisites
            )?;
        }
        Ok(())
    }
}
#[derive(Debug)]
pub(super) struct History {
    // ALL slots physically exist in the incoming owner AND retained owner page.
    slots: [Option<Snapshot>; CAPACITY],
    count: usize,
}
impl History {
    pub(super) fn empty() -> Self {
        Self {
            slots: [None; CAPACITY],
            count: 0,
        }
    }
    pub(super) fn capacity(&self) -> usize {
        CAPACITY
    }
    pub(super) fn len(&self) -> usize {
        self.count
    }
    fn current(&self) -> Result<Option<Snapshot>, PhaseError> {
        if self.count > CAPACITY {
            return Err(PhaseError::Inconsistent);
        }
        match self.count.checked_sub(1) {
            Some(i) => self.slots[i].map(Some).ok_or(PhaseError::Inconsistent),
            None => Ok(None),
        }
    }
    fn next(&self) -> Result<usize, PhaseError> {
        if self.count >= CAPACITY || self.slots[self.count].is_some() {
            return Err(PhaseError::Inconsistent);
        }
        Ok(self.count)
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Prepared {
    receiver: usize,
    count: usize,
    before: Option<Snapshot>,
    after: Snapshot,
}
fn format(p: &Plan) -> Format {
    match p
        .first
        .and_then(|f| f.readings.setup)
        .and_then(Result::ok)
        .map(|v| v.frmt())
    {
        Some(RawField::Present(false)) => Format::Ascii,
        Some(RawField::Present(true)) => Format::Unavailable(Reason::XmlFormat),
        Some(RawField::NotDefinedByLayout) => Format::Unavailable(Reason::UnsupportedFormat),
        None => Format::Unavailable(Reason::FormatUnavailable),
    }
}
fn build(id: usize, d: Descriptor, p: &Plan, join: JoinState) -> Snapshot {
    let bytes = d.frames.structural();
    // INT-034 ASCII attribute cuts require the actual supported interpretation.
    // XML/unsupported formats and encoding markers retain the RAW suffix via
    // R3c; a missing ASCII delimiter there is not independently proved damage.
    let ascii = format(p) == Format::Ascii && d.frames.marker().is_none();
    let cut = ascii
        .then_some(bytes.last_non_layout)
        .flatten()
        .filter(|(_, b)| *b != b';')
        .and_then(|_| d.frames.suffix().map(|r| r.raw_span()));
    let structure = match format(p) {
        Format::Unavailable(r) => Structure::Unavailable(r),
        Format::Ascii if d.frames.marker().is_some() => {
            Structure::Unavailable(Reason::UnsupportedEncodingMarker)
        }
        Format::Ascii if !bytes.substantive => Structure::NoSubstantiveAttributes,
        Format::Ascii if cut.is_some() => Structure::Cut,
        Format::Ascii => Structure::ClosedTerminated,
    };
    Snapshot {
        owner: id,
        extent: d.frames.extent(),
        pairs: d.pairs,
        key: Key::after(p, join),
        basis: RegistryBasis::NonePending,
        bytes,
        closure: if p.seal.is_some() {
            Closure::TimeSeal
        } else {
            Closure::Terminal
        },
        structure,
        cut,
        structural_split: false,
        possible_premature_seal: false,
    }
}
fn revised(id: usize, d: Descriptor, p: &Plan, join: JoinState) -> Snapshot {
    let key = Key::after(p, join);
    // Re-project the actual fixed cache/first evidence, NOT an older snapshot.
    // This is O(1) metadata, never a byte/frame/history rescan.
    let mut after = build(id, d, p, join);
    after.key = key;
    // INT-034/048: actual sequence/CSDW disagreement at substantive ';'
    // is a structural split, not an invented cut. Never search past first stop.
    let j = p.join.map_or(join, |j| j.preview.state());
    // The FIRST actual same-channel stop decides this boundary. Ordinary
    // packets have no SetupJoinCheck, but their readable channel sequence still
    // proves an INT-034 gap. Never skip a continuous ordinary stop to search a
    // later relation for a more favorable/different split reading.
    let resolution = match p.recent.and_then(|r| r.resolution) {
        Some(Resolution::Packet { event, .. }) => Some(event),
        _ => None,
    };
    let stop = match (j.first_stop(), resolution) {
        // After a seal the intervening preview retains header-only fields.
        // INT-045/034 still use this FIRST packet's fully read CSDW, when the
        // late resolution proves it is the same source, never a later packet.
        (Some(first), Some(full))
            if first.observation().origin.packet_ordinal.is_some()
                && first.observation().origin == full.observation().origin =>
        {
            Some(full)
        }
        (Some(first), _) => Some(first),
        (None, full) => full,
    };
    // Cut is unreachable with the semicolon condition below because build()
    // derives both from the same bytes; retain that arm as defence in depth.
    after.structural_split = matches!(
        after.structure,
        Structure::ClosedTerminated | Structure::Cut
    ) && after.bytes.substantive
        && after.bytes.last_non_layout.is_some_and(|(_, b)| b == b';')
        && j.last().zip(stop).is_some_and(|(before, event)| {
            let after = event.observation();
            if before.fields.channel.is_none() || before.fields.channel != after.fields.channel {
                return false;
            }
            let gap = before
                .fields
                .sequence
                .zip(after.fields.sequence)
                .is_some_and(|(a, b)| a.wrapping_add(1) != b);
            let csdw = before.fields.data_type == Some(1)
                && after.fields.data_type == Some(1)
                && (before
                    .fields
                    .format
                    .zip(after.fields.format)
                    .is_some_and(|(a, b)| a != b)
                    || before
                        .fields
                        .rccver
                        .zip(after.fields.rccver)
                        .is_some_and(|(a, b)| a != b));
            gap || csdw
        });
    after.possible_premature_seal = key.roles & Role::FirstContinuousFollower.bit() != 0
        && after.structure == Structure::ClosedTerminated;
    after
}
impl Prepared {
    pub(super) fn prepare(
        o: &Owner,
        id: usize,
        p: &Plan,
        freeze: Option<strict::revision::FreezePlan>,
    ) -> Result<Option<Self>, PhaseError> {
        #[cfg(test)]
        let check = crate::work_counter::AssessmentCheckLookup::new();
        // Fixed comparison ledger: count/current slot, frozen projection,
        // roles, three join facets, two recent facets, three key equalities.
        crate::work_counter::assessment_check(12);
        let before = o.assessments.current()?;
        let d = freeze
            .map(|f| f.prospective())
            .or_else(|| o.mapped.frozen().copied());
        let Some(d) = d else {
            return if before.is_none() {
                Ok(None)
            } else {
                Err(PhaseError::Inconsistent)
            };
        };
        let key = Key::after(p, o.mapped.state());
        if before.is_some_and(|s| s.key == key) {
            return Ok(None);
        }
        #[cfg(test)]
        drop(check);
        #[cfg(test)]
        let _work = crate::work_counter::AssessmentLookup::new();
        crate::work_counter::assessment_steps(1);
        if d.owner != id || !key.contains(before.map_or(Key::default(), |s| s.key)) {
            return Err(PhaseError::Inconsistent);
        }
        let count = o.assessments.next()?;
        let after = revised(id, d, p, o.mapped.state());
        Ok(Some(Self {
            receiver: std::ptr::from_ref(&o.assessments).addr(),
            count,
            before,
            after,
        }))
    }
    pub(super) fn validate(
        &self,
        o: &Owner,
        id: usize,
        p: &Plan,
        freeze: Option<strict::revision::FreezePlan>,
    ) -> Result<(), PhaseError> {
        #[cfg(test)]
        let _work = crate::work_counter::AssessmentLookup::new();
        crate::work_counter::assessment_steps(1);
        if self.receiver != std::ptr::from_ref(&o.assessments).addr()
            || self.count != o.assessments.next()?
            || self.before != o.assessments.current()?
            || self.after.owner != id
            || self.after.key != Key::after(p, o.mapped.state())
            || freeze
                .map(|f| f.prospective())
                .or_else(|| o.mapped.frozen().copied())
                .is_none_or(|d| d.owner != id || self.after != revised(id, d, p, o.mapped.state()))
        {
            return Err(PhaseError::Inconsistent);
        }
        Ok(())
    }
    pub(super) fn publish(self, o: &mut Owner) {
        #[cfg(test)]
        let _work = crate::work_counter::AssessmentLookup::new();
        crate::work_counter::assessment_steps(1);
        o.assessments.slots[self.count] = Some(self.after);
        o.assessments.count = self.count + 1;
        #[cfg(test)]
        crate::work_counter::assessment_written();
    }
}
// Live revision borrow enforces actual producer/owner identity. Never a reusable
// active coordinate, cloned certificate, detached status or pointer persisted in
// a snapshot. A move before borrowing requires no fixup.
pub(super) struct Assessment<'a, 'c> {
    revision: revision::Revision<'a, 'c>,
    owner: &'a Owner,
    ordinal: usize,
}
impl Producer<'_> {
    pub(super) fn assessment(
        &self,
        id: usize,
        ordinal: Option<usize>,
    ) -> Result<Assessment<'_, '_>, Reason> {
        let r = self
            .revision(id)
            .map_err(|_| Reason::RequiredSourceUnavailable)?
            .ok_or(Reason::BytesNotFrozen)?;
        let owner = get(&self.owners, id).map_err(|_| Reason::RequiredSourceUnavailable)?;
        let h = &owner.assessments;
        let current = h
            .current()
            .map_err(|_| Reason::RequiredSourceUnavailable)?
            .ok_or(Reason::RequiredSourceUnavailable)?;
        let ordinal = ordinal.unwrap_or(h.count - 1);
        if ordinal >= h.count || h.slots[ordinal].is_none() || current.owner != id {
            return Err(Reason::RequiredSourceUnavailable);
        }
        Ok(Assessment {
            revision: r,
            owner,
            ordinal,
        })
    }
}
impl Assessment<'_, '_> {
    pub(super) fn snapshot(&self) -> &Snapshot {
        self.owner.assessments.slots[self.ordinal].as_ref().unwrap()
    }
    pub(super) fn raw_suffix(&self) -> Option<Span> {
        self.owner
            .mapped
            .frozen()
            .unwrap()
            .frames
            .suffix()
            .map(|r| r.raw_span())
    }
    pub(super) fn ordinal(&self) -> usize {
        self.ordinal
    }
    pub(super) fn superseded_by(&self) -> Option<usize> {
        (self.ordinal + 1 < self.owner.assessments.count).then_some(self.ordinal + 1)
    }
    pub(super) fn join_fact(&self, facet: usize) -> Option<SetupStreamEvent> {
        let key = self.snapshot().key;
        match facet {
            0 if key.joins & 1 != 0 => self.owner.mapped.state().first_stop(),
            1 if key.joins & 2 != 0 => self.owner.mapped.state().first_unavailable(),
            _ => None,
        }
    }
    pub(super) fn uncertainty(&self) -> Option<SetupStreamEvent> {
        (self.snapshot().key.recent & 1 != 0)
            .then(|| self.owner.phase.recent?.join.first_unavailable())
            .flatten()
    }
    pub(super) fn resolution(&self) -> Option<Resolution> {
        (self.snapshot().key.recent & 2 != 0)
            .then(|| self.owner.phase.recent?.resolution)
            .flatten()
    }
    pub(super) fn closure_terminal(&self) -> Option<Terminal> {
        (self.snapshot().closure == Closure::Terminal)
            .then_some(self.owner.phase.terminal)
            .flatten()
    }
    pub(super) fn live_envelope(&self) -> (Option<ReceiptLink>, Option<Terminal>) {
        self.revision.live_envelope()
    }
    pub(super) fn same_revision(&self, other: &Assessment<'_, '_>) -> bool {
        self.revision.same_revision(&other.revision)
    }
}
impl fmt::Display for Assessment<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Historical structural snapshot {} (superseded by {:?}); live S/T envelope separate",
            self.ordinal,
            self.superseded_by()
        )?;
        self.snapshot().render(f)?;
        if matches!(self.snapshot().structure, Structure::Unavailable(_)) {
            if let Some(span) = self.raw_suffix() {
                write!(
                    f,
                    "\nPhysical raw suffix: {}..{}; interpretation unavailable",
                    span.start(),
                    span.start() + span.len()
                )?;
            }
        }
        if let Some(t) = self.closure_terminal() {
            write!(f, "\nHistorical closure qualification: {t:?}")?;
        }
        if let Some(e) = self.uncertainty() {
            write!(
                f,
                "\nHistorical first uncertainty: {:?}",
                e.observation().origin
            )?;
        }
        if let Some(r) = self.resolution() {
            write!(f, "\nHistorical first resolution: {r:?}")?;
        }
        let (s, t) = self.live_envelope();
        write!(
            f,
            "\nLive envelope (not snapshot facts): S={:?}; T={t:?}",
            s.map(|l| (l.owner, l.ordinal))
        )
    }
}
pub(super) fn query_controls() -> usize {
    size_of::<Assessment<'_, '_>>()
        + size_of::<PendingDefinition>()
        + size_of::<std::iter::Flatten<std::array::IntoIter<Option<Reason>, 6>>>()
        + size_of::<Missing>()
        + size_of::<std::array::IntoIter<Missing, 4>>()
}
#[cfg(test)]
pub(super) mod tests;

#[cfg(test)]
pub(super) mod fault {
    use super::*;
    thread_local! {static MODE:std::cell::Cell<(u8,usize)>=const{std::cell::Cell::new((0,0))};}
    pub(super) struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            MODE.with(|c| c.set((0, 0)));
        }
    }
    pub(super) fn arm(mode: u8, id: usize) -> Reset {
        MODE.with(|c| c.set((mode, id)));
        Reset
    }
    pub(in crate::setup_sequence::mapped::phase::paged) fn active() -> bool {
        MODE.with(|c| c.get().0 != 0)
    }
    pub(in crate::setup_sequence::mapped::phase::paged) fn before_validate(
        id: usize,
        o: &mut Owner,
    ) {
        let (mode, target) = MODE.with(std::cell::Cell::get);
        if mode == 0 || id != target {
            return;
        }
        let Some(a) = o.staged.as_mut().and_then(|s| s.assessment.as_mut()) else {
            return;
        };
        match mode {
            1 => a.count += 1,
            2 => a.receiver ^= 1,
            3 => a.after.owner += 1,
            4 => a.after.bytes.substantive = !a.after.bytes.substantive,
            5 => a.after.key.roles ^= 1,
            7 => panic!("assessment last-target unwind"),
            8 => a.after.structure = Structure::Unavailable(Reason::FormatUnavailable),
            _ => unreachable!(),
        }
    }
}
