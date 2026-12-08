use super::*;
use crate::Span;
use crate::phase_trust::FramingTrust;
use crate::record_inputs::{
    ChannelUse, CheckReading, ClockReadings, Eligibility, Geometry, Revision,
};
use crate::setup_layout::{LayoutReadError, RawField};
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Finding {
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
    /// Derived composition: coordinator ruling layered on generic owner Q1,
    /// reported without objection, not explicitly owner-approved.
    /// See ADR-0042, derived-first-srcc-framing-condition; guide example 10.
    FirstSrccFramingWithheld,
    InitialStartUnavailable,
    BindingConflict,
    RecoveryBeforePacket,
    InitialSealBoundary,
    UpdateSealBoundary,
    FirstContinuousFollower,
}
impl Finding {
    pub(super) const ALL: [Self; 32] = [
        Self::FirstTimeCandidate,
        Self::InitialOrderingViolation,
        Self::SourceInventoryUnavailable,
        Self::LayoutBindingUnavailable,
        Self::InitialFirstCandidateUntrusted,
        Self::FirstSrccDisagreement,
        Self::MarkerUnsupportedProfile,
        Self::MarkerReservedType,
        Self::MarkerUnsupportedRevision,
        Self::MarkerShortCsdw,
        Self::MarkerUnsupportedShape,
        Self::MarkerUnsupportedSelector,
        Self::MarkerSecondaryFailed,
        Self::MarkerSecondaryUnavailable,
        Self::MarkerDataFailed,
        Self::MarkerDataNotChecked,
        Self::MarkerDataUnsupportedFuture,
        Self::FramingStreamOptIn,
        Self::FramingUnsupportedFuture,
        Self::MarkerChannelUseFinding,
        Self::FirstSrccZero,
        Self::FirstSrccUndefined,
        Self::FirstSrccDataFailed,
        Self::FirstSrccDataNotChecked,
        Self::FirstSrccDataUnsupportedFuture,
        Self::FirstSrccFramingWithheld,
        Self::InitialStartUnavailable,
        Self::BindingConflict,
        Self::RecoveryBeforePacket,
        Self::InitialSealBoundary,
        Self::UpdateSealBoundary,
        Self::FirstContinuousFollower,
    ];
    pub(super) fn bit(self) -> u8 {
        match self {
            Self::FirstTimeCandidate => 0,
            Self::InitialOrderingViolation => 1,
            Self::SourceInventoryUnavailable => 2,
            Self::LayoutBindingUnavailable => 3,
            Self::InitialFirstCandidateUntrusted => 4,
            Self::FirstSrccDisagreement => 5,
            Self::MarkerUnsupportedProfile => 6,
            Self::MarkerReservedType => 7,
            Self::MarkerUnsupportedRevision => 8,
            Self::MarkerShortCsdw => 9,
            Self::MarkerUnsupportedShape => 10,
            Self::MarkerUnsupportedSelector => 11,
            Self::MarkerSecondaryFailed => 12,
            Self::MarkerSecondaryUnavailable => 13,
            Self::MarkerDataFailed => 14,
            Self::MarkerDataNotChecked => 15,
            Self::MarkerDataUnsupportedFuture => 16,
            Self::FramingStreamOptIn => 17,
            Self::FramingUnsupportedFuture => 18,
            Self::MarkerChannelUseFinding => 19,
            Self::FirstSrccZero => 20,
            Self::FirstSrccUndefined => 21,
            Self::FirstSrccDataFailed => 22,
            Self::FirstSrccDataNotChecked => 23,
            Self::FirstSrccDataUnsupportedFuture => 24,
            Self::FirstSrccFramingWithheld => 25,
            Self::InitialStartUnavailable => 26,
            Self::BindingConflict => 27,
            Self::RecoveryBeforePacket => 28,
            Self::InitialSealBoundary => 29,
            Self::UpdateSealBoundary => 30,
            Self::FirstContinuousFollower => 31,
        }
    }
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadingKind {
    Layout,
    Framing,
    SetupVersion,
    SetupSrcc,
    SetupFormat,
    SetupReserved,
    MarkerEligibility,
    MarkerRevision,
    MarkerGeometry,
    MarkerSelector,
    ClockDate,
    ClockFormat,
    ClockSource,
    ClockIts,
    ClockNtf,
    ClockTs,
    ClockReserved,
    SecondaryChecksum,
    DataChecksum,
    ChannelUse,
}
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadingStatus {
    Present,
    Supported,
    Passed,
    Failed,
    NotChecked,
    NotApplicable,
    NotDefined,
    Unavailable,
    Unsupported,
    Conflicting,
    Withheld,
    Finding,
    NoFinding,
}
/// One qualified stored reading; labels are diagnostics, not stable identifiers.
#[derive(Debug)]
pub struct Reading<'a> {
    kind: ReadingKind,
    status: ReadingStatus,
    label: &'static str,
    layout: Option<PacketLayout>,
    expected: Option<u64>,
    actual: Option<u64>,
    offset: Option<u64>,
    word: Option<Span>,
    body: Option<Span>,
    _lifetime: std::marker::PhantomData<&'a ()>,
}
impl Reading<'_> {
    pub fn kind(&self) -> ReadingKind {
        self.kind
    }
    pub fn status(&self) -> ReadingStatus {
        self.status
    }
    pub fn label(&self) -> &'static str {
        self.label
    }
    pub fn layout(&self) -> Option<PacketLayout> {
        self.layout
    }
    pub fn expected(&self) -> Option<u64> {
        self.expected
    }
    pub fn actual(&self) -> Option<u64> {
        self.actual
    }
    pub fn offset(&self) -> Option<u64> {
        self.offset
    }
    pub fn word_span(&self) -> Option<Span> {
        self.word
    }
    pub fn body_span(&self) -> Option<Span> {
        self.body
    }
    fn new(kind: ReadingKind, status: ReadingStatus, label: &'static str) -> Self {
        Self {
            kind,
            status,
            label,
            layout: None,
            expected: None,
            actual: None,
            offset: None,
            word: None,
            body: None,
            _lifetime: std::marker::PhantomData,
        }
    }
}
pub(super) fn project<'a>(
    raw: Option<super::super::super::Readings>,
    layout: Result<&'static crate::setup_layout::LayoutDescriptor, LayoutReadError>,
    info: Option<&irig106_core::PacketInfo>,
) -> [Option<Reading<'a>>; 32] {
    use ReadingKind as K;
    use ReadingStatus as S;
    let mut out = std::array::from_fn(|_| {
        crate::work_counter::input(1);
        None
    });
    let Some(raw) = raw else { return out };
    let mut n = 0;
    let mut put = |r| {
        crate::work_counter::input(1);
        out[n] = Some(r);
        n += 1;
    };
    let mut l = Reading::new(
        K::Layout,
        S::Unavailable,
        "missing explicit packet-format premise",
    );
    match layout {
        Ok(d) => {
            l.status = S::Supported;
            l.layout = Some(d.edition());
            l.label = "supported explicit packet-format premise";
        }
        Err(LayoutReadError::Unsupported { raw, .. }) => {
            l.status = S::Unsupported;
            l.actual = Some(u64::from(raw));
            l.label = "unsupported opaque caller premise"
        }
        Err(LayoutReadError::Conflicting { first, second }) => {
            l.status = S::Conflicting;
            l.expected = Some(first as u64);
            l.actual = Some(second as u64);
            l.label = "conflicting premise indices"
        }
        _ => {}
    }
    put(l);
    let mut f = Reading::new(K::Framing, S::Passed, "confirmed size admission");
    match raw.framing {
        FramingTrust::WithinSoft => {}
        FramingTrust::NextHeader { offset } => {
            f.offset = Some(offset);
            f.label = "confirmed by next header"
        }
        FramingTrust::ExactEof => {
            f.status = S::Supported;
            f.label = "unconfirmed, last packet"
        }
        FramingTrust::WithheldStreamOptIn => {
            f.status = S::Withheld;
            f.label = "stream opt-in withholds phase proof"
        }
        // Current pinned core cannot emit a future authorization. This label
        // belongs to the private fail-closed projection, not fabricated public evidence.
        FramingTrust::UnavailableFuture => {
            f.status = S::Unsupported;
            f.label = "unsupported future size authorization"
        }
    };
    put(f);
    if let Some(fields) = raw.setup {
        match fields {
            Ok(v) => {
                let mut field = |kind, value: RawField<u64>, label| {
                    let mut r = Reading::new(kind, S::Present, label);
                    match value {
                        RawField::Present(n) => r.actual = Some(n),
                        RawField::NotDefinedByLayout => r.status = S::NotDefined,
                    };
                    put(r)
                };
                let wide = |x| match x {
                    RawField::Present(n) => RawField::Present(u64::from(n)),
                    RawField::NotDefinedByLayout => RawField::NotDefinedByLayout,
                };
                let bit = |x| match x {
                    RawField::Present(n) => RawField::Present(u64::from(n)),
                    RawField::NotDefinedByLayout => RawField::NotDefinedByLayout,
                };
                field(
                    K::SetupVersion,
                    wide(v.version()),
                    v.version_name()
                        .map_or("version not defined by layout", |n| n.label()),
                );
                field(K::SetupSrcc, bit(v.srcc()), "SRCC raw bit");
                field(K::SetupFormat, bit(v.frmt()), "FRMT raw bit");
                field(
                    K::SetupReserved,
                    RawField::Present(u64::from(v.reserved_bits())),
                    "setup reserved bits",
                );
            }
            Err(_) => {
                for k in [
                    K::SetupVersion,
                    K::SetupSrcc,
                    K::SetupFormat,
                    K::SetupReserved,
                ] {
                    put(Reading::new(k, S::Unavailable, "setup binding unavailable"))
                }
            }
        }
    }
    if let Ok(m) = raw.marker {
        let status = match m.eligibility {
            Eligibility::Recognized(_) => S::Supported,
            Eligibility::NotMarker => S::NotApplicable,
            _ => S::Unsupported,
        };
        let mut e = Reading::new(
            K::MarkerEligibility,
            status,
            "recognition is separate from marker trust",
        );
        e.actual = info.map(|i| u64::from(i.header.data_type()));
        put(e);
        let mut revision = Reading::new(
            K::MarkerRevision,
            S::NotApplicable,
            "marker Data Type Version",
        );
        match m.revision {
            Revision::Supported { expected } => {
                revision.status = S::Supported;
                revision.expected = Some(u64::from(expected));
                revision.actual = revision.expected
            }
            Revision::Unsupported { expected, actual } => {
                revision.status = S::Unsupported;
                revision.expected = Some(u64::from(expected));
                revision.actual = Some(u64::from(actual))
            }
            _ => {}
        };
        put(revision);
        let mut g = Reading::new(K::MarkerGeometry, S::NotApplicable, "marker geometry");
        match m.geometry {
            Geometry::Supported { csdw, body } => {
                g.status = S::Supported;
                g.word = Some(csdw);
                g.body = Some(body)
            }
            Geometry::ShortCsdw { actual } => {
                g.status = S::Unavailable;
                g.expected = Some(4);
                g.actual = Some(actual as u64)
            }
            Geometry::UnsupportedShape { actual, expected } => {
                g.status = S::Unsupported;
                g.expected = Some(expected as u64);
                g.actual = Some(actual as u64)
            }
            Geometry::UnsupportedSelector { raw } => {
                g.status = S::Unsupported;
                let mut selector = Reading::new(
                    K::MarkerSelector,
                    S::Unsupported,
                    "unsupported marker selector",
                );
                selector.actual = Some(u64::from(raw));
                put(selector)
            }
            _ => {}
        };
        put(g);
        if let Some(clock) = m.clock {
            let mut clockfield = |kind, value: u64, label| {
                let mut r = Reading::new(kind, S::Present, label);
                r.actual = Some(value);
                put(r)
            };
            match clock {
                ClockReadings::Format1 {
                    date,
                    fmt,
                    src,
                    its,
                    reserved,
                } => {
                    clockfield(K::ClockDate, u64::from(date), "DATE raw bits");
                    clockfield(K::ClockFormat, u64::from(fmt), "FMT raw bits");
                    clockfield(K::ClockSource, u64::from(src), "SRC raw bits");
                    clockfield(K::ClockReserved, u64::from(reserved), "time reserved bits");
                    match its {
                        RawField::Present(v) => {
                            clockfield(K::ClockIts, u64::from(v), "ITS raw bits")
                        }
                        RawField::NotDefinedByLayout => put(Reading::new(
                            K::ClockIts,
                            S::NotDefined,
                            "ITS not defined by layout",
                        )),
                    }
                }
                ClockReadings::Format2 { ntf, ts, reserved } => {
                    clockfield(K::ClockNtf, u64::from(ntf), "NTF raw bits");
                    clockfield(K::ClockTs, u64::from(ts), "TS raw bits");
                    clockfield(K::ClockReserved, u64::from(reserved), "time reserved bits")
                }
            }
        }
        let status = match m.secondary {
            CheckReading::Passed => S::Passed,
            CheckReading::Failed => S::Failed,
            CheckReading::Unavailable => S::Unavailable,
            CheckReading::NotApplicable => S::NotApplicable,
        };
        put(Reading::new(
            K::SecondaryChecksum,
            status,
            "core-selected secondary checksum; alternatives in PacketInfo",
        ));
        let mut c = Reading::new(
            K::ChannelUse,
            S::NotApplicable,
            "channel use is separate from marker support",
        );
        match m.channel_use {
            ChannelUse::Finding { packet_offset, .. } => {
                c.status = S::Finding;
                c.offset = Some(packet_offset)
            }
            ChannelUse::NoViolationInThisCheck => c.status = S::NoFinding,
            ChannelUse::UnavailableHistoricalScope => c.status = S::Unavailable,
            _ => {}
        };
        put(c);
    }
    if let Some(info) = info {
        let mut d = Reading::new(K::DataChecksum, S::Unsupported, "core DATA checksum");
        match info.ranges.data_checksum {
            irig106_core::DataChecksumState::Absent => d.status = S::NotApplicable,
            irig106_core::DataChecksumState::NotChecked => d.status = S::NotChecked,
            irig106_core::DataChecksumState::Verified { value, .. } => {
                d.status = S::Passed;
                d.expected = Some(u64::from(value));
                d.actual = d.expected
            }
            irig106_core::DataChecksumState::Mismatch {
                stored, computed, ..
            } => {
                d.status = S::Failed;
                d.expected = Some(u64::from(computed));
                d.actual = Some(u64::from(stored))
            }
            _ => {}
        };
        put(d);
    }
    out
}
