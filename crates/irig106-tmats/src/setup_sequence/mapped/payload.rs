//! Closed private modes, never a caller extension point or authority grade.
use super::{AdmissionError, JoinState, SetupStreamEvent, Source};
use crate::core_evidence::{
    BoundCoreEvidence, OwnedCoreEvidence, capture_bound, validate_header_observation,
};
use crate::{CorePacketSource, SetupPacketObservation, Span, budget::BudgetReservation};
#[derive(Debug)]
pub(crate) enum CorePayload {
    Packet(OwnedCoreEvidence),
    NoPacketInfo,
}
pub(crate) enum PendingCore<'p> {
    Packet(BoundCoreEvidence<'p>),
    NoPacketInfo,
}
mod sealed {
    pub trait Sealed {}
    impl Sealed for () {}
    impl Sealed for super::CorePayload {}
    impl Sealed for super::super::summary::HostPayload {}
    impl Sealed for super::super::phase::recipient::ProducerPayload {}
}
pub(crate) trait Mode: sealed::Sealed + Sized {
    type Summary: Copy + std::fmt::Debug + Eq;
    fn empty_summary() -> Self::Summary;
    fn record_summary(
        _: &mut Self::Summary,
        _: JoinState,
        _: JoinState,
        _: SetupStreamEvent,
        _: Option<CorePacketSource<'_>>,
    ) {
    }
    type Pending<'p>;
    fn preflight(
        packet: Option<CorePacketSource<'_>>,
        obs: SetupPacketObservation,
        text: bool,
    ) -> Result<(), AdmissionError>;
    fn check_text(
        packet: Option<CorePacketSource<'_>>,
        source: Source<'_, '_, '_>,
        obs: SetupPacketObservation,
    ) -> Result<(), AdmissionError>;
    fn capture<'p>(
        packet: Option<CorePacketSource<'p>>,
        reserved: &BudgetReservation<'_>,
    ) -> Result<Self::Pending<'p>, AdmissionError>;
    fn validate(
        pending: &Self::Pending<'_>,
        packet: Option<CorePacketSource<'_>>,
        obs: SetupPacketObservation,
        text: bool,
    ) -> Result<(), AdmissionError>;
    fn finish(pending: Self::Pending<'_>) -> Self;
}
impl Mode for () {
    type Summary = ();
    fn empty_summary() {}
    type Pending<'p> = ();
    fn preflight(
        packet: Option<CorePacketSource<'_>>,
        _: SetupPacketObservation,
        _: bool,
    ) -> Result<(), AdmissionError> {
        if packet.is_some() {
            Err(AdmissionError::InconsistentBuild)
        } else {
            Ok(())
        }
    }
    fn check_text(
        _: Option<CorePacketSource<'_>>,
        _: Source<'_, '_, '_>,
        _: SetupPacketObservation,
    ) -> Result<(), AdmissionError> {
        Ok(())
    }
    fn capture<'p>(
        _: Option<CorePacketSource<'p>>,
        _: &BudgetReservation<'_>,
    ) -> Result<(), AdmissionError> {
        Ok(())
    }
    fn validate(
        _: &(),
        packet: Option<CorePacketSource<'_>>,
        obs: SetupPacketObservation,
        text: bool,
    ) -> Result<(), AdmissionError> {
        Self::preflight(packet, obs, text)
    }
    fn finish(_: ()) {}
}
impl Mode for CorePayload {
    type Summary = ();
    fn empty_summary() {}
    type Pending<'p> = PendingCore<'p>;
    fn preflight(
        packet: Option<CorePacketSource<'_>>,
        obs: SetupPacketObservation,
        text: bool,
    ) -> Result<(), AdmissionError> {
        match packet {
            Some(packet) => validate_header_observation(packet, obs)
                .map_err(|_| AdmissionError::InconsistentBuild),
            None if !text => Ok(()),
            None => Err(AdmissionError::InconsistentBuild),
        }
    }
    fn check_text(
        packet: Option<CorePacketSource<'_>>,
        source: Source<'_, '_, '_>,
        obs: SetupPacketObservation,
    ) -> Result<(), AdmissionError> {
        check_core_text(
            packet.ok_or(AdmissionError::InconsistentBuild)?,
            source,
            obs,
        )
    }
    fn capture<'p>(
        packet: Option<CorePacketSource<'p>>,
        reserved: &BudgetReservation<'_>,
    ) -> Result<PendingCore<'p>, AdmissionError> {
        match packet {
            Some(packet) => capture_bound(packet, reserved)
                .map(PendingCore::Packet)
                .map_err(|_| AdmissionError::InconsistentBuild),
            None => Ok(PendingCore::NoPacketInfo),
        }
    }
    fn validate(
        pending: &PendingCore<'_>,
        packet: Option<CorePacketSource<'_>>,
        obs: SetupPacketObservation,
        text: bool,
    ) -> Result<(), AdmissionError> {
        match (pending, packet) {
            (PendingCore::Packet(bound), Some(packet)) => bound
                .validate_receiver(packet, obs)
                .map_err(|_| AdmissionError::InconsistentBuild),
            (PendingCore::NoPacketInfo, None) if !text => Ok(()),
            _ => Err(AdmissionError::InconsistentBuild),
        }
    }
    fn finish(pending: PendingCore<'_>) -> Self {
        match pending {
            PendingCore::Packet(bound) => Self::Packet(bound.into_owned()),
            PendingCore::NoPacketInfo => Self::NoPacketInfo,
        }
    }
}
fn check_core_text(
    packet: CorePacketSource<'_>,
    source: Source<'_, '_, '_>,
    obs: SetupPacketObservation,
) -> Result<(), AdmissionError> {
    let fail = || AdmissionError::InconsistentBuild;
    let info = packet.info();
    let bound = usize::try_from(info.header.packet_length()).map_err(|_| fail())?;
    let start = usize::try_from(info.ranges.data.start).map_err(|_| fail())?;
    let end = usize::try_from(info.ranges.data.end).map_err(|_| fail())?;
    let len = end.checked_sub(start).ok_or_else(fail)?;
    if len < 4
        || source.data.data_len() != len
        || packet.data_spans().try_fold(0usize, |n, s| {
            crate::work_counter::input(1);
            n.checked_add(s.len())
        }) != Some(len)
    {
        return Err(fail());
    }
    let mut prefix = [0; 4];
    for (out, byte) in prefix.iter_mut().zip(packet.data_spans().flatten().take(4)) {
        crate::work_counter::input(1);
        *out = *byte;
    }
    let text_start = start.checked_add(4).ok_or_else(fail)?;
    let text_len = len - 4;
    let span = Span::new(text_start, text_len, bound).ok_or_else(fail)?;
    if source.data.csdw_bytes() != prefix
        || obs.raw_csdw != Some(prefix)
        || !(obs.text_span == Some(span) || (text_len == 0 && obs.text_span.is_none()))
    {
        return Err(fail());
    }
    let mut skip = 4;
    let mut original = packet.data_spans().filter_map(move |s| {
        crate::work_counter::input(1);
        let n = skip.min(s.len());
        skip -= n;
        let s = &s[n..];
        (!s.is_empty()).then_some(s)
    });
    let mut offset = text_start;
    let mut count = 0;
    for text in source.data.text_spans() {
        crate::work_counter::input(1);
        let actual = original.next().ok_or_else(fail)?;
        if !std::ptr::eq(text, actual) {
            return Err(fail());
        }
        let piece = source.pieces.get(count).ok_or_else(fail)?;
        if piece.block.is_some() || Some(piece.packet_span) != Span::new(offset, text.len(), bound)
        {
            return Err(fail());
        }
        offset = offset.checked_add(text.len()).ok_or_else(fail)?;
        count += 1;
    }
    if original.next().is_some() || count != source.pieces.len() || offset != end {
        return Err(fail());
    }
    Ok(())
}

// Closed packet-capable modes; supplied () cannot take the actual-core route.
pub(crate) trait PacketMode: Mode {}
impl PacketMode for CorePayload {}
impl PacketMode for super::summary::HostPayload {}

impl PacketMode for super::phase::recipient::ProducerPayload {}
