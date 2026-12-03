//! R2b's reviewed #248 projections. No phase, composite trust or record verdict.
use crate::{
    CorePacketSource, SetupPacketObservation, Span,
    setup_layout::{
        BoundSetupFields, ExactSetupLayout, LayoutDescriptor, LayoutReadError, RawField,
        SetupLayoutContext,
    },
};
use irig106_core::DataChecksumState;
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum InputError {
    Layout(LayoutReadError),
    InconsistentSource,
    ContextMismatch,
    InconsistentProjection,
}
/// Derived wire operands; retains the actual raw binding, not a caller's fields.
pub(crate) struct BoundJoinOperands<'b, 'r, 'p, 'c> {
    binding: &'b BoundSetupFields<'r, 'p, 'c>,
    observation: SetupPacketObservation,
}
impl<'b, 'r, 'p, 'c> BoundJoinOperands<'b, 'r, 'p, 'c> {
    pub(crate) fn project(
        binding: &'b BoundSetupFields<'r, 'p, 'c>,
        receiver: CorePacketSource<'_>,
        context: &SetupLayoutContext<'_>,
    ) -> Result<Self, InputError> {
        binding
            .validate_receiver(receiver, context)
            .map_err(InputError::Layout)?;
        let mut observation = binding.raw().observation();
        // INT-011 literal wire equality. Not INT-012/016/017 interpretation:
        // reserved bytes survive, absent physical fields never become zero.
        observation.fields.format = operand(binding.fields().frmt());
        observation.fields.rccver = operand(binding.fields().version());
        Ok(Self {
            binding,
            observation,
        })
    }
    pub(crate) fn binding(&self) -> &'b BoundSetupFields<'r, 'p, 'c> {
        self.binding
    }
    pub(crate) fn observation(&self) -> SetupPacketObservation {
        self.observation
    }
    pub(crate) fn binding_agreement(
        &self,
        other: &BoundJoinOperands<'_, '_, '_, '_>,
    ) -> Option<bool> {
        if !std::ptr::eq(self.binding.descriptor(), other.binding.descriptor()) {
            Some(false)
        } else if std::ptr::eq(self.binding.context(), other.binding.context()) {
            Some(true)
        } else {
            None
        }
    }
    pub(crate) fn validate_receiver(
        &self,
        receiver: CorePacketSource<'_>,
        context: &SetupLayoutContext<'_>,
    ) -> Result<(), InputError> {
        let fresh = Self::project(self.binding, receiver, context)?;
        if self.observation != fresh.observation {
            return Err(InputError::InconsistentProjection);
        }
        Ok(())
    }
}
fn operand<T: Copy>(value: RawField<T>) -> Option<T> {
    match value {
        RawField::Present(v) => Some(v),
        RawField::NotDefinedByLayout => None,
    }
}
impl fmt::Debug for BoundJoinOperands<'_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoundJoinOperands")
            .field("edition", &self.binding.descriptor().edition())
            .field("observation", &self.observation)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MarkerKind {
    Format1,
    Format2,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Eligibility {
    NotMarker,
    UnsupportedProfile,
    ReservedType,
    Recognized(MarkerKind),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Revision {
    NotApplicable,
    Supported { expected: u8 },
    Unsupported { expected: u8, actual: u8 },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Geometry {
    NotApplicable,
    ShortCsdw { actual: usize },
    UnsupportedShape { actual: usize, expected: usize },
    UnsupportedSelector { raw: u8 },
    Supported { csdw: Span, body: Span },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CheckReading {
    NotApplicable,
    Passed,
    Failed,
    Unavailable,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ClockReadings {
    Format1 {
        date: u8,
        fmt: u8,
        src: u8,
        its: RawField<u8>,
        reserved: u32,
    },
    Format2 {
        ntf: u8,
        ts: u8,
        reserved: u32,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ChannelUse {
    NotTime,
    UnavailableHistoricalScope,
    NoViolationInThisCheck,
    Finding {
        packet_offset: u64,
        source: &'static str,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct MarkerReadings {
    pub(crate) eligibility: Eligibility,
    pub(crate) revision: Revision,
    pub(crate) prefix: Option<[u8; 4]>,
    pub(crate) geometry: Geometry,
    pub(crate) clock: Option<ClockReadings>,
    pub(crate) secondary: CheckReading,
    pub(crate) data_checksum: CheckReading,
    pub(crate) channel_use: ChannelUse,
}
#[derive(Debug)]
pub(crate) struct MarkerProfile {
    pub(crate) edition: ExactSetupLayout,
    pub(crate) type_table: &'static str,
    pub(crate) format1: &'static str,
    pub(crate) format2: Option<&'static str>,
    pub(crate) format1_revision: u8,
    // Cited Format1 CSDW: ITS is defined only in these exact 17+ descriptors.
    has_its: bool,
}
// Closed exact-edition descriptors, not an edition decoder or active registry.
// Sources: #248's fingerprinted table, cited per row; PDF hash/byte order are
// retained by edition.descriptor().source(), never inferred from a header code.
use ExactSetupLayout as E;
static PROFILES: [MarkerProfile; 12] = [
    MarkerProfile {
        edition: E::V07,
        type_table: "Table10-7 p.10-35",
        format1: "10.6.3.2 Fig.10-22/23/24 pp.10-47-48",
        format2: None,
        format1_revision: 3,
        has_its: false,
    },
    MarkerProfile {
        edition: E::V09,
        type_table: "Table10-7 p.10-32",
        format1: "10.6.3.2 Fig.10-22/23/24 pp.10-44-45",
        format2: None,
        format1_revision: 3,
        has_its: false,
    },
    MarkerProfile {
        edition: E::V11,
        type_table: "Table10-7 p.10-33",
        format1: "10.6.3.2 Fig.10-26/27/28 pp.10-44-45",
        format2: None,
        format1_revision: 3,
        has_its: false,
    },
    MarkerProfile {
        edition: E::V13,
        type_table: "Table10-10 p.10-30",
        format1: "10.6.3.2 Fig.10-19/20/21 pp.10-44-45",
        format2: None,
        format1_revision: 3,
        has_its: false,
    },
    MarkerProfile {
        edition: E::V15,
        type_table: "Table10-10 p.10-27",
        format1: "10.6.3.2 Fig.10-19/20/21 pp.10-41-42",
        format2: None,
        format1_revision: 6,
        has_its: false,
    },
    MarkerProfile {
        edition: E::V17,
        type_table: "Table11-4 p.11-6",
        format1: "11.2.3.2 Fig.11-11/12/13 pp.11-20-23",
        format2: Some("11.2.3.3 Fig.11-14/15/16 pp.11-23-24"),
        format1_revision: 6,
        has_its: true,
    },
    MarkerProfile {
        edition: E::V19,
        type_table: "Table11-4 p.11-6",
        format1: "11.2.3.2 Fig.11-12/13/14 pp.11-22-24",
        format2: Some("11.2.3.3 Fig.11-15/16/17 pp.11-25-26"),
        format1_revision: 6,
        has_its: true,
    },
    MarkerProfile {
        edition: E::V20,
        type_table: "Table11-4 p.11-6",
        format1: "11.2.3.2 Fig.11-12/13/14 pp.11-22-24",
        format2: Some("11.2.3.3 Fig.11-15/16/17 pp.11-25-26"),
        format1_revision: 6,
        has_its: true,
    },
    MarkerProfile {
        edition: E::V22,
        type_table: "Table11-4 pp.11-6-7",
        format1: "11.2.3.2 Fig.11-12/13/14 pp.11-23-26",
        format2: Some("11.2.3.3 Fig.11-15/16/17 pp.11-26-27"),
        format1_revision: 6,
        has_its: true,
    },
    MarkerProfile {
        edition: E::V23,
        type_table: "Table11-4 pp.11-6-7",
        format1: "11.2.3.2 Fig.11-12/13/14 pp.11-23-26",
        format2: Some("11.2.3.3 Fig.11-15/16/17 pp.11-26-27"),
        format1_revision: 6,
        has_its: true,
    },
    MarkerProfile {
        edition: E::V24,
        type_table: "Table11-4 pp.11-6-7",
        format1: "11.2.3.2 Fig.11-12/13/14 pp.11-23-26",
        format2: Some("11.2.3.3 Fig.11-15/16/17 pp.11-26-27"),
        format1_revision: 6,
        has_its: true,
    },
    MarkerProfile {
        edition: E::V24R1,
        type_table: "Table11-4 pp.11-6-7",
        format1: "11.2.3.2 Fig.11-12/13/14 pp.11-23-26",
        format2: Some("11.2.3.3 Fig.11-15/16/17 pp.11-26-27"),
        format1_revision: 6,
        has_its: true,
    },
];
fn profile(edition: E) -> Option<&'static MarkerProfile> {
    PROFILES
        .iter()
        .inspect(|_| crate::work_counter::input(1))
        .find(|p| p.edition == edition)
}
/// No Clone/Default/from_parts. Every reading borrows its receiving packet;
/// no time, composite trust, closure or source-prefix verdict is produced.
pub(crate) struct BoundMarkerGuards<'p, 'c> {
    source: CorePacketSource<'p>,
    context: &'c SetupLayoutContext<'c>,
    descriptor: &'static LayoutDescriptor,
    profile: Option<&'static MarkerProfile>,
    readings: MarkerReadings,
}
impl<'p, 'c> BoundMarkerGuards<'p, 'c> {
    pub(crate) fn read(
        source: CorePacketSource<'p>,
        context: &'c SetupLayoutContext<'c>,
    ) -> Result<Self, InputError> {
        let descriptor = context.select().map_err(InputError::Layout)?;
        let profile = profile(descriptor.edition());
        let facts = source.packet_facts();
        let actual = facts.data_type();
        let eligibility = if ![0x11, 0x12].contains(&actual) {
            Eligibility::NotMarker
        } else {
            match profile {
                None => Eligibility::UnsupportedProfile,
                Some(p) if actual == 0x12 && p.format2.is_none() => Eligibility::ReservedType,
                Some(_) if actual == 0x11 => Eligibility::Recognized(MarkerKind::Format1),
                Some(_) => Eligibility::Recognized(MarkerKind::Format2),
            }
        };
        let secondary = match (
            facts.has_secondary_header(),
            source.info().secondary_integrity.as_ref(),
        ) {
            (false, None) => CheckReading::NotApplicable,
            // Core's selected RDG-008 reading. Never choose/OR the alternative.
            (true, Some(s)) => {
                if s.byte_valid() {
                    CheckReading::Passed
                } else {
                    CheckReading::Failed
                }
            }
            _ => return Err(InputError::InconsistentSource),
        };
        let data_checksum = match &source.info().ranges.data_checksum {
            DataChecksumState::Absent => CheckReading::NotApplicable,
            DataChecksumState::Verified { .. } => CheckReading::Passed,
            DataChecksumState::Mismatch { .. } => CheckReading::Failed,
            _ => CheckReading::Unavailable,
        };
        let channel_use = if ![0x11, 0x12].contains(&actual) {
            ChannelUse::NotTime
        } else if !matches!(
            descriptor.edition(),
            E::V17 | E::V19 | E::V20 | E::V22 | E::V23 | E::V24 | E::V24R1
        ) {
            ChannelUse::UnavailableHistoricalScope
        } else if facts.channel_id() == 0 {
            // INT-045: edition-bound conformance finding, NOT type/closure trust.
            ChannelUse::Finding {
                packet_offset: facts.byte_offset(),
                source: "11.2.1.1 b p.11-5",
            }
        } else {
            ChannelUse::NoViolationInThisCheck
        };
        let mut readings = MarkerReadings {
            eligibility,
            revision: Revision::NotApplicable,
            prefix: None,
            geometry: Geometry::NotApplicable,
            clock: None,
            secondary,
            data_checksum,
            channel_use,
        };
        if let (Eligibility::Recognized(kind), Some(p)) = (eligibility, profile) {
            let expected = if kind == MarkerKind::Format1 {
                p.format1_revision
            } else {
                8
            };
            readings.revision = if facts.data_type_version() == expected {
                Revision::Supported { expected }
            } else {
                Revision::Unsupported {
                    expected,
                    actual: facts.data_type_version(),
                }
            };
            let packet_len = usize::try_from(facts.packet_length())
                .map_err(|_| InputError::InconsistentSource)?;
            let range = &source.info().ranges.data;
            let start = usize::try_from(range.start).map_err(|_| InputError::InconsistentSource)?;
            let end = usize::try_from(range.end).map_err(|_| InputError::InconsistentSource)?;
            let len = end
                .checked_sub(start)
                .ok_or(InputError::InconsistentSource)?;
            if u32::try_from(len).ok() != Some(facts.data_length())
                || Span::new(start, len, packet_len).is_none()
            {
                return Err(InputError::InconsistentSource);
            }
            readings.prefix = read_prefix(source.data_spans(), len)?;
            readings.geometry = if let Some(prefix) = readings.prefix {
                let word = u32::from_le_bytes(prefix);
                let (clock, expected) = match kind {
                    MarkerKind::Format1 => {
                        let its = if p.has_its {
                            RawField::Present(((word >> 12) & 15) as u8)
                        } else {
                            RawField::NotDefinedByLayout
                        };
                        let defined = if p.has_its { 0xf3ff } else { 0x03ff };
                        (
                            ClockReadings::Format1 {
                                date: ((word >> 8) & 15) as u8,
                                fmt: ((word >> 4) & 15) as u8,
                                src: (word & 15) as u8,
                                its,
                                reserved: word & !defined,
                            },
                            Some(if word & 0x200 == 0 { 10 } else { 12 }),
                        )
                    }
                    MarkerKind::Format2 => {
                        let ntf = ((word >> 4) & 15) as u8;
                        (
                            ClockReadings::Format2 {
                                ntf,
                                ts: (word & 15) as u8,
                                reserved: word & !0xff,
                            },
                            if ntf <= 2 { Some(12) } else { None },
                        )
                    }
                };
                readings.clock = Some(clock);
                match expected {
                    None => Geometry::UnsupportedSelector {
                        raw: ((word >> 4) & 15) as u8,
                    },
                    Some(expected) if len != expected => Geometry::UnsupportedShape {
                        actual: len,
                        expected,
                    },
                    Some(expected) => Geometry::Supported {
                        csdw: Span::new(start, 4, packet_len)
                            .ok_or(InputError::InconsistentSource)?,
                        body: Span::new(
                            start.checked_add(4).ok_or(InputError::InconsistentSource)?,
                            expected - 4,
                            packet_len,
                        )
                        .ok_or(InputError::InconsistentSource)?,
                    },
                }
            } else {
                Geometry::ShortCsdw { actual: len }
            };
        }
        Ok(Self {
            source,
            context,
            descriptor,
            profile,
            readings,
        })
    }
    pub(crate) fn source(&self) -> CorePacketSource<'p> {
        self.source
    }
    pub(crate) fn context(&self) -> &'c SetupLayoutContext<'c> {
        self.context
    }
    pub(crate) fn descriptor(&self) -> &'static LayoutDescriptor {
        self.descriptor
    }
    pub(crate) fn profile(&self) -> Option<&'static MarkerProfile> {
        self.profile
    }
    pub(crate) fn readings(&self) -> MarkerReadings {
        self.readings
    }
    pub(crate) fn validate_receiver(
        &self,
        receiver: CorePacketSource<'_>,
        context: &SetupLayoutContext<'_>,
    ) -> Result<(), InputError> {
        if !std::ptr::eq(self.source.info(), receiver.info()) {
            return Err(InputError::InconsistentSource);
        }
        if !std::ptr::eq(self.context, context) {
            return Err(InputError::ContextMismatch);
        }
        let fresh = BoundMarkerGuards::read(receiver, context)?;
        let same_profile = match (self.profile, fresh.profile) {
            (None, None) => true,
            (Some(a), Some(b)) => std::ptr::eq(a, b),
            _ => false,
        };
        if !std::ptr::eq(self.descriptor, fresh.descriptor)
            || !same_profile
            || self.readings != fresh.readings
        {
            return Err(InputError::InconsistentProjection);
        }
        Ok(())
    }
}
impl fmt::Debug for BoundMarkerGuards<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoundMarkerGuards")
            .field("edition", &self.descriptor.edition())
            .field("readings", &self.readings)
            .finish_non_exhaustive()
    }
}
// Pure cursor seam, not a source proof. All actual reads are tied to the source
// above; no payload list/heap. Four original bytes maximum, exact total checked.
fn read_prefix<'a>(
    spans: impl Iterator<Item = &'a [u8]>,
    expected: usize,
) -> Result<Option<[u8; 4]>, InputError> {
    let mut total = 0usize;
    let mut copied = 0;
    let mut prefix = [0; 4];
    for span in spans {
        crate::work_counter::input(1);
        total = total
            .checked_add(span.len())
            .ok_or(InputError::InconsistentSource)?;
        let n = (4 - copied).min(span.len());
        prefix[copied..copied + n].copy_from_slice(&span[..n]);
        copied += n;
    }
    if total != expected {
        return Err(InputError::InconsistentSource);
    }
    Ok(if copied == 4 { Some(prefix) } else { None })
}
#[cfg(test)]
mod tests;
