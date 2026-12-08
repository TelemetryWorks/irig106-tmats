use super::super::super::{Kind, Resolution, Witness, WitnessSource};
use super::*;
use crate::setup_sequence::mapped::phase::recipient::ProducerPayload;
use crate::setup_sequence::mapped::{Entry, producer_port::Read as _};
use crate::traversal_ingress::{ErrorClass, Terminal as RawTerminal};
use crate::{
    FramedRegion, ProvenancedSetupFragment, SetupJoinScope, SetupMappedRange,
    SetupPacketObservation, SetupPacketOrigin, SetupProvenanceRangeError, SetupSummary,
    SetupTextRangeError, Span,
};
/// Phase kind is source-derived, never a caller routing override.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Initial,
    Update,
}
/// Borrowed observed candidate. Mutation is excluded while a view is live.
pub struct Record<'a> {
    pub(super) host: &'a Host<'a>,
    pub(super) id: usize,
}
impl<'a> Record<'a> {
    fn owner(&self) -> &'a super::super::Owner {
        get(&self.host.inner.owners, self.id).expect("retained logical owner")
    }
    pub fn ordinal(&self) -> usize {
        self.id
    }
    pub fn channel(&self) -> u16 {
        self.owner().mapped.state().channel()
    }
    pub fn phase(&self) -> Phase {
        match self.owner().phase.kind {
            Kind::Initial => Phase::Initial,
            Kind::Update => Phase::Update,
        }
    }
    pub fn is_active(&self) -> bool {
        self.owner().membership.is_some()
    }
    pub fn text_len(&self) -> usize {
        self.owner().mapped.text_len()
    }
    pub fn fragments(
        &self,
    ) -> impl FusedIterator<Item = &'a ProvenancedSetupFragment> + 'a + use<'a> {
        let c = &self.owner().mapped;
        (0..c.pair_count()).map(move |i| c.pair(i).expect("retained pair"))
    }
    pub fn text_spans(&self) -> impl FusedIterator<Item = &'a [u8]> + 'a + use<'a> {
        self.fragments().map(|p| p.fragment().text_bytes())
    }
    pub fn text_range(
        &self,
        span: Span,
    ) -> Result<impl FusedIterator<Item = &'a [u8]> + 'a + use<'a>, SetupTextRangeError> {
        Span::new(span.start(), span.len(), self.text_len()).ok_or(SetupTextRangeError {
            requested: span,
            text_len: self.text_len(),
        })?;
        let mut base = 0;
        Ok(self
            .text_spans()
            .filter_map(move |b| {
                let old = base;
                base += b.len();
                let lo = old.max(span.start());
                let hi = base.min(span.start() + span.len());
                (lo < hi).then(|| &b[lo - old..hi - old])
            })
            .fuse())
    }
    pub fn map_range(
        &self,
        span: Span,
    ) -> Result<
        impl FusedIterator<Item = SetupMappedRange<'a>> + 'a + use<'a>,
        SetupProvenanceRangeError,
    > {
        Span::new(span.start(), span.len(), self.text_len()).ok_or(SetupProvenanceRangeError {
            requested: span,
            text_len: self.text_len(),
        })?;
        let total = self.text_len();
        let mut base = 0;
        Ok(self
            .fragments()
            .enumerate()
            .flat_map(move |(ordinal, p)| {
                let old = base;
                let n = p.fragment().text_bytes().len();
                base += n;
                let lo = span.start().saturating_sub(old).min(n);
                let hi = (span.start() + span.len()).saturating_sub(old).min(n);
                p.provenance()
                    .map_range(Span::new(lo, hi.saturating_sub(lo), n).expect("intersection"))
                    .expect("paired geometry")
                    .map(move |mut r| {
                        r.fragment_ordinal = ordinal;
                        r.assembled =
                            Span::new(old + r.assembled.start(), r.assembled.len(), total)
                                .expect("global map bounds");
                        r
                    })
            })
            .fuse())
    }
    pub fn frames(&self) -> impl FusedIterator<Item = FramedRegion> + 'a + use<'a> {
        let frames = self.owner().mapped.frames();
        (0..frames.frame_count())
            .map(move |i| {
                let mut w = crate::paged_slots::Work::default();
                *frames.frame(i, &mut w).expect("retained frame")
            })
            .chain(frames.suffix())
            .fuse()
    }
    pub fn receipt(&self, n: usize) -> Option<Receipt<'a>> {
        self.owner().mapped.entry(n).map(|entry| Receipt {
            host: self.host,
            id: self.id,
            n: Some(n),
            entry,
            changed: [false; 3],
        })
    }
    pub fn receipts(&self) -> impl FusedIterator<Item = Receipt<'a>> + 'a + use<'a> {
        let host = self.host;
        let id = self.id;
        let c = &self.owner().mapped;
        (0..c.receipt_count()).map(move |n| Receipt {
            host,
            id,
            n: Some(n),
            entry: c.entry(n).expect("retained receipt"),
            changed: [false; 3],
        })
    }
    pub fn join_witnesses(&self) -> impl FusedIterator<Item = Receipt<'a>> + 'a + use<'a> {
        let host = self.host;
        let id = self.id;
        self.owner()
            .mapped
            .join_witnesses()
            .map(move |w| Receipt {
                host,
                id,
                n: None,
                entry: &w.receipt,
                changed: w.changed,
            })
            .fuse()
    }
    pub fn evidence(&self) -> impl FusedIterator<Item = Evidence<'a>> + 'a + use<'a> {
        let host = self.host;
        let id = self.id;
        (0..self.owner().phase.len).map(move |index| Evidence {
            host,
            id: Some(id),
            index,
        })
    }
    pub fn has_finding(&self, finding: Finding) -> bool {
        self.owner().phase.mask & (1u32 << finding.bit()) != 0
    }
    pub fn seal(&self) -> Option<Seal<'a>> {
        let boundary = self.owner().phase.seal?;
        Some(Seal {
            host: self.host,
            id: self.id,
            boundary,
        })
    }
    pub fn continuity(&self) -> Option<Continuity<'a>> {
        self.owner().phase.recent.map(|_| Continuity {
            record: Record {
                host: self.host,
                id: self.id,
            },
        })
    }
}
/// Original text receipt or bounded no-text join-facet witness.
pub struct Receipt<'a> {
    host: &'a Host<'a>,
    id: usize,
    n: Option<usize>,
    entry: &'a Entry<ProducerPayload>,
    changed: [bool; 3],
}
impl<'a> Receipt<'a> {
    pub fn record_ordinal(&self) -> usize {
        self.id
    }
    pub fn ordinal(&self) -> Option<usize> {
        self.n
    }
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
    pub fn packet_info(&self) -> Option<&'a irig106_core::PacketInfo> {
        match &self.entry.payload.0 {
            crate::setup_sequence::mapped::CorePayload::Packet(p) => Some(p.info()),
            _ => None,
        }
    }
    pub fn installs_first_stop(&self) -> bool {
        self.changed[0]
    }
    pub fn installs_first_unavailable(&self) -> bool {
        self.changed[1]
    }
    pub fn installs_unavailable_barrier(&self) -> bool {
        self.changed[2]
    }
    pub fn summary(&self) -> Option<SetupSummary<'a>> {
        self.n
            .map(|_| SetupSummary::borrowed(&self.entry.summary.data))
    }
    pub fn closed_by(&self) -> Option<Receipt<'a>> {
        let link = self.n.and_then(|_| self.entry.summary.closed_by())?;
        Record {
            host: self.host,
            id: link.owner,
        }
        .receipt(link.ordinal)
    }
    pub fn pretext(&self) -> Option<(SetupPacketOrigin, SetupPacketOrigin)> {
        self.n.and(self.entry.summary.pretext)
    }
}
/// Current changed owner, deduplicated by logical ID; no archived generic replay.
pub struct Change<'a> {
    pub(super) record: Record<'a>,
    pub(super) event: Option<SetupStreamEvent>,
    pub(super) late: bool,
    pub(super) terminal: bool,
}
impl<'a> Change<'a> {
    pub fn record(&self) -> Record<'a> {
        Record {
            host: self.record.host,
            id: self.record.id,
        }
    }
    pub fn event(&self) -> Option<SetupStreamEvent> {
        self.event
    }
    pub fn late_evidence_changed(&self) -> bool {
        self.late
    }
    pub fn terminal_applied(&self) -> bool {
        self.terminal
    }
    pub fn label(&self) -> &'static str {
        "producer context / current A, changed-Q and summary recipient"
    }
}
/// Time-boundary seal (owner policy), not a completeness or clock-validity verdict.
pub struct Seal<'a> {
    host: &'a Host<'a>,
    id: usize,
    boundary: super::super::super::Boundary,
}
impl<'a> Seal<'a> {
    pub fn origin(&self) -> SetupPacketOrigin {
        self.boundary.origin
    }
    pub fn packet_end(&self) -> u64 {
        self.boundary.packet_end
    }
    pub fn packet_info(&self) -> Option<&'a irig106_core::PacketInfo> {
        let state = self.host.inner.state(self.id)?;
        let n = state
            .witnesses()
            .position(|w| w.mask & ((1 << 29) | (1 << 30)) != 0)?;
        self.host.inner.witness_packet_info(self.id, n)
    }
}
/// A link resolves once; Packet includes positive, negative and unavailable outcomes.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContinuityStatus {
    Pending,
    Packet,
    Terminal,
}
pub struct Continuity<'a> {
    record: Record<'a>,
}
impl<'a> Continuity<'a> {
    fn recent(&self) -> &'a super::super::super::Recent {
        self.record
            .owner()
            .phase
            .recent
            .as_ref()
            .expect("retained relation")
    }
    pub fn status(&self) -> ContinuityStatus {
        match self.recent().resolution {
            None => ContinuityStatus::Pending,
            Some(Resolution::Packet { .. }) => ContinuityStatus::Packet,
            Some(Resolution::Terminal(_)) => ContinuityStatus::Terminal,
        }
    }
    pub fn first_uncertainty(&self) -> Option<SetupPacketObservation> {
        self.recent()
            .join
            .first_unavailable()
            .map(|e| e.observation())
    }
    pub fn event(&self) -> Option<SetupStreamEvent> {
        match self.recent().resolution {
            Some(Resolution::Packet { event, .. }) => Some(event),
            _ => None,
        }
    }
    pub fn text_receipt(&self) -> Option<Receipt<'a>> {
        match self.recent().resolution {
            Some(Resolution::Packet {
                text: Some(link), ..
            }) => Record {
                host: self.record.host,
                id: link.owner,
            }
            .receipt(link.ordinal),
            _ => None,
        }
    }
    pub fn packet_info(&self) -> Option<&'a irig106_core::PacketInfo> {
        self.record
            .host
            .inner
            .continuity_packet_info(self.record.id)
    }
    pub fn terminal(&self) -> Option<Terminal<'a>> {
        match self.recent().resolution {
            Some(Resolution::Terminal(t)) => Some(Terminal::new(t)),
            _ => None,
        }
    }
}
/// A retained first-occurrence witness, including its original source qualifiers.
pub struct Evidence<'a> {
    pub(super) host: &'a Host<'a>,
    pub(super) id: Option<usize>,
    pub(super) index: usize,
}
impl<'a> Evidence<'a> {
    pub(super) fn witness(&self) -> &'a Witness {
        let state = match self.id {
            Some(id) => self.host.inner.state(id).expect("retained phase"),
            None => &self.host.inner.prefix,
        };
        state.witnesses[self.index]
            .as_ref()
            .expect("retained witness")
    }
    pub fn findings(&self) -> impl FusedIterator<Item = Finding> + 'a + use<'a> {
        let mask = self.witness().mask;
        Finding::ALL.into_iter().filter(move |f| {
            crate::work_counter::input(1);
            mask & (1 << f.bit()) != 0
        })
    }
    pub fn origin(&self) -> Option<SetupPacketOrigin> {
        self.witness().origin
    }
    pub fn observation(&self) -> Option<SetupPacketObservation> {
        match &self.witness().source {
            WitnessSource::Unavailable(o) => Some(*o),
            _ => self.receipt().map(|r| r.event().observation()),
        }
    }
    pub fn packet_info(&self) -> Option<&'a irig106_core::PacketInfo> {
        self.host.inner.resolve(&self.witness().source)
    }
    pub fn receipt(&self) -> Option<Receipt<'a>> {
        match self.witness().source {
            WitnessSource::Receipt(link) => Record {
                host: self.host,
                id: link.owner,
            }
            .receipt(link.ordinal),
            _ => None,
        }
    }
    pub fn terminal(&self) -> Option<Terminal<'a>> {
        match self.witness().source {
            WitnessSource::Ingress(t) => Some(Terminal::new(t)),
            _ => None,
        }
    }
    pub fn raw_prefix(&self) -> Option<[u8; 4]> {
        self.observation().and_then(|o| o.raw_csdw).or_else(|| {
            self.witness()
                .readings
                .and_then(|r| r.marker.ok().and_then(|m| m.prefix))
        })
    }
    pub fn readings(&self) -> impl FusedIterator<Item = Reading<'a>> + 'a + use<'a> {
        super::readings::project(
            self.witness().readings,
            self.host.inner.context.select(),
            self.packet_info(),
        )
        .into_iter()
        .flatten()
    }
}
/// Context terminal class, separate from original core Result ownership.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerminalKind {
    Clean,
    Tail,
    Error,
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerminalError {
    NoCompletePacket,
    Io(std::io::ErrorKind),
    Admission,
    Pool,
    Header,
    RecoveryLimit { limit: u64 },
    Unsupported,
}
pub struct Terminal<'a> {
    raw: RawTerminal,
    _lifetime: std::marker::PhantomData<&'a ()>,
}
impl Terminal<'_> {
    pub(super) fn new(raw: RawTerminal) -> Self {
        Self {
            raw,
            _lifetime: std::marker::PhantomData,
        }
    }
    pub fn kind(&self) -> TerminalKind {
        match self.raw {
            RawTerminal::Clean { .. } => TerminalKind::Clean,
            RawTerminal::Tail { .. } => TerminalKind::Tail,
            RawTerminal::Error(_) => TerminalKind::Error,
        }
    }
    pub fn position(&self) -> u64 {
        match self.raw {
            RawTerminal::Clean { position } | RawTerminal::Tail { position, .. } => position,
            RawTerminal::Error(e) => e.position,
        }
    }
    pub fn tail(&self) -> Option<irig106_core::Tail> {
        match self.raw {
            RawTerminal::Tail { tail, .. } => Some(tail),
            RawTerminal::Error(e) => match e.class {
                ErrorClass::NoCompletePacket(t) => t,
                _ => None,
            },
            _ => None,
        }
    }
    pub fn recovery(&self) -> Option<irig106_core::Recovery> {
        match self.raw {
            RawTerminal::Tail { recovery, .. } => recovery,
            RawTerminal::Error(e) => e.recovery,
            _ => None,
        }
    }
    pub fn error(&self) -> Option<TerminalError> {
        match self.raw {
            RawTerminal::Error(e) => Some(match e.class {
                ErrorClass::NoCompletePacket(_) => TerminalError::NoCompletePacket,
                ErrorClass::Io(k) => TerminalError::Io(k),
                ErrorClass::Admission => TerminalError::Admission,
                ErrorClass::Pool => TerminalError::Pool,
                ErrorClass::Header => TerminalError::Header,
                ErrorClass::RecoveryLimit(limit) => TerminalError::RecoveryLimit { limit },
                ErrorClass::Unsupported => TerminalError::Unsupported,
            }),
            _ => None,
        }
    }
    pub fn label(&self) -> &'static str {
        "producer context; not individual owner replay"
    }
}
macro_rules! bounded_debug{($($t:ident),*)=>{$(impl fmt::Debug for $t<'_>{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.debug_struct(stringify!($t)).finish_non_exhaustive()}})*};}
bounded_debug!(
    Record, Receipt, Change, Seal, Continuity, Evidence, Terminal
);
