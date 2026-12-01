//! ADR-0042: source-bound local trust dimensions, not a phase/record verdict.
use crate::{
    CorePacketSource,
    record_inputs::{
        BoundMarkerGuards, CheckReading, Eligibility, Geometry, InputError, MarkerReadings,
        Revision,
    },
    setup_layout::{BoundSetupFields, RawField, SetupLayoutContext},
};
use irig106_core::{Authorization, DataChecksumState, UnconfirmedReason};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FramingTrust {
    WithinSoft,
    NextHeader { offset: u64 },
    ExactEof,
    WithheldStreamOptIn,
    UnavailableFuture,
}
impl FramingTrust {
    pub(crate) fn read(source: CorePacketSource<'_>) -> Self {
        framing(source.info().admission.authorization)
    }
    pub(crate) fn supports(self) -> bool {
        matches!(
            self,
            Self::WithinSoft | Self::NextHeader { .. } | Self::ExactEof
        )
    }
}
// Shared fail-closed fallback; guide labels its future case hypothetical.
fn unknown_authorization() -> FramingTrust {
    FramingTrust::UnavailableFuture
}
fn framing(authorization: Authorization) -> FramingTrust {
    match authorization {
        Authorization::WithinSoft => FramingTrust::WithinSoft,
        Authorization::NextHeader { offset, .. } => FramingTrust::NextHeader { offset },
        Authorization::Unconfirmed(UnconfirmedReason::ExactEof) => FramingTrust::ExactEof,
        Authorization::StreamOptIn => FramingTrust::WithheldStreamOptIn,
        _ => unknown_authorization(),
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SetupChecksum {
    NotApplicable,
    Verified,
    Failed,
    NotChecked,
    UnavailableFuture,
}
impl SetupChecksum {
    pub(crate) fn read(source: CorePacketSource<'_>) -> Self {
        setup_checksum(&source.info().ranges.data_checksum)
    }
    fn supports_srcc(self) -> bool {
        matches!(self, Self::NotApplicable | Self::Verified)
    }
}
fn setup_checksum(state: &DataChecksumState) -> SetupChecksum {
    match state {
        DataChecksumState::Absent => SetupChecksum::NotApplicable,
        DataChecksumState::Verified { .. } => SetupChecksum::Verified,
        DataChecksumState::Mismatch { .. } => SetupChecksum::Failed,
        DataChecksumState::NotChecked => SetupChecksum::NotChecked,
        _ => SetupChecksum::UnavailableFuture,
    }
}
/// Keeps each original guard/check and the original admission on the source.
pub(crate) struct BoundMarkerTrust<'p, 'c> {
    guards: BoundMarkerGuards<'p, 'c>,
    framing: FramingTrust,
}
impl<'p, 'c> BoundMarkerTrust<'p, 'c> {
    pub(crate) fn read(
        source: CorePacketSource<'p>,
        context: &'c SetupLayoutContext<'c>,
    ) -> Result<Self, InputError> {
        let guards = BoundMarkerGuards::read(source, context)?;
        Ok(Self {
            guards,
            framing: framing(source.info().admission.authorization),
        })
    }
    pub(crate) fn framing(&self) -> FramingTrust {
        self.framing
    }
    pub(crate) fn readings(&self) -> MarkerReadings {
        self.guards.readings()
    }
    pub(crate) fn supports_seal(&self) -> bool {
        let r = self.guards.readings();
        self.framing.supports()
            && matches!(r.eligibility, Eligibility::Recognized(_))
            && matches!(r.revision, Revision::Supported { .. })
            && matches!(r.geometry, Geometry::Supported { .. })
            && matches!(
                r.secondary,
                CheckReading::Passed | CheckReading::NotApplicable
            )
            && matches!(
                r.data_checksum,
                CheckReading::Passed | CheckReading::NotApplicable
            )
    }
    pub(crate) fn validate_receiver(
        &self,
        receiver: CorePacketSource<'_>,
        context: &SetupLayoutContext<'_>,
    ) -> Result<(), InputError> {
        self.guards.validate_receiver(receiver, context)?;
        if self.framing != framing(receiver.info().admission.authorization) {
            return Err(InputError::InconsistentProjection);
        }
        Ok(())
    }
}
/// First-fragment field proof only; caller still owes phase/start/boundary evidence.
pub(crate) struct BoundSetupTrust<'b, 'r, 'p, 'c> {
    binding: &'b BoundSetupFields<'r, 'p, 'c>,
    framing: FramingTrust,
    checksum: SetupChecksum,
}
impl<'b, 'r, 'p, 'c> BoundSetupTrust<'b, 'r, 'p, 'c> {
    pub(crate) fn read(
        binding: &'b BoundSetupFields<'r, 'p, 'c>,
        receiver: CorePacketSource<'_>,
        context: &SetupLayoutContext<'_>,
    ) -> Result<Self, InputError> {
        binding
            .validate_receiver(receiver, context)
            .map_err(InputError::Layout)?;
        Ok(Self {
            binding,
            framing: framing(receiver.info().admission.authorization),
            checksum: setup_checksum(&receiver.info().ranges.data_checksum),
        })
    }
    pub(crate) fn framing(&self) -> FramingTrust {
        self.framing
    }
    pub(crate) fn checksum(&self) -> SetupChecksum {
        self.checksum
    }
    pub(crate) fn raw_srcc(&self) -> RawField<bool> {
        self.binding.fields().srcc()
    }
    /// INT-045/051/034 derivation: DATA never covers primary header type.
    /// This per-packet fact is always true for a bound setup (binding rejects
    /// other types); it is not complete/trusted initial-prefix proof.
    pub(crate) fn format1_ordering_fact(&self) -> bool {
        self.binding.raw().source().packet_facts().data_type() == 1
    }
    pub(crate) fn supports_srcc(&self) -> bool {
        self.raw_srcc() == RawField::Present(true)
            && self.checksum.supports_srcc()
            && self.framing.supports()
    }
    pub(crate) fn validate_receiver(
        &self,
        receiver: CorePacketSource<'_>,
        context: &SetupLayoutContext<'_>,
    ) -> Result<(), InputError> {
        let fresh = Self::read(self.binding, receiver, context)?;
        if self.framing != fresh.framing || self.checksum != fresh.checksum {
            return Err(InputError::InconsistentProjection);
        }
        Ok(())
    }
}
#[cfg(test)]
mod guide_examples;
