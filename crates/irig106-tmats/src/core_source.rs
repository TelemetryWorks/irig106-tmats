//! Current-packet bridge to the published core reader; no retained block owners.
use crate::{ManagedBudget, PairedDataSpans, SpanListAdmissionError};
use irig106_core::{PacketBuf, PacketInfo};
use irig106_types::PacketFacts;
use std::fmt;

/// The actual completed core packet and its unchanged sideband, borrowed together.
///
/// ADR-0036 / setup copy A: this view does not clone core blocks or copy DATA.
/// It does not route data types, interpret CSDW, qualify records, or infer source
/// or session identity. PacketInfo is original core evidence, not a TMATS grade.
/// Retained views remain host-owned inline metadata in the aggregate domain.
///
/// A view cannot outlive its packet:
/// ```compile_fail,E0597
/// use irig106_core::{BlockPool, PacketBuf};
/// use irig106_tmats::CorePacketSource;
/// let source = {
///     let packet = PacketBuf::new(BlockPool::with_defaults().unwrap()).unwrap();
///     CorePacketSource::new(&packet)
/// };
/// println!("{:?}", source);
/// ```
#[derive(Clone, Copy)]
pub struct CorePacketSource<'p> {
    packet: &'p PacketBuf,
    info: &'p PacketInfo,
}
impl<'p> CorePacketSource<'p> {
    /// None before a complete packet is present, including after clear/tail.
    /// No allocation, charge, normalization or caller-supplied association.
    pub fn new(packet: &'p PacketBuf) -> Option<Self> {
        Some(Self {
            packet,
            info: packet.info()?,
        })
    }
    /// Original admission, ranges and all integrity readings, without choosing
    /// an alternative RDG-008 checksum reading or upgrading NotChecked.
    pub fn info(&self) -> &'p PacketInfo {
        self.info
    }
    /// Core's scalar types-0.2 header observations, not trust or completeness.
    pub fn packet_facts(&self) -> PacketFacts {
        self.info.packet_facts()
    }
    /// Crate-private original DATA traversal for association checks; no list/copy.
    pub(crate) fn data_spans(&self) -> impl Iterator<Item = &'p [u8]> {
        self.packet
            .data_spans()
            .inspect(|_| crate::work_counter::input(1))
    }
    /// Explicitly admit only a temporary borrowed DATA-reference list.
    ///
    /// Reuses PairedDataSpans's reserve/build/actual-capacity transaction. Core's
    /// pool owns the payload; TMATS charges only list capacity and its inline.
    /// Hold the external ledger lock for the entire call. After dropping the
    /// list, explicitly release its metadata_bytes; Drop never refunds.
    ///
    /// A refused source stays in the same packet; retry requires keeping it or
    /// reacquiring it. No automatic copy/coalescing, buffering or run termination.
    /// format1_data on the result still requires host routing to Format 1.
    /// Neither a view nor its list may survive packet mutation/reuse:
    /// ```compile_fail,E0502
    /// use irig106_core::PacketBuf;
    /// use irig106_tmats::{CorePacketSource, ManagedBudget};
    /// fn reuse(packet: &mut PacketBuf, budget: &mut ManagedBudget) {
    ///     let source = CorePacketSource::new(packet).unwrap();
    ///     let list = source.admit_data_spans(budget).unwrap();
    ///     packet.clear();
    ///     println!("{:?}", list.spans());
    /// }
    /// ```
    pub fn admit_data_spans(
        &self,
        budget: &mut ManagedBudget,
    ) -> Result<PairedDataSpans<'p, PacketInfo, PacketBuf>, SpanListAdmissionError> {
        let packet = self.packet;
        PairedDataSpans::admit(|| packet.data_spans(), self.info, packet, budget)
    }
}
impl fmt::Debug for CorePacketSource<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CorePacketSource")
            .field("data_len", &self.info.header.data_length())
            .field("span_count", &self.packet.data_spans().count())
            .finish_non_exhaustive()
    }
}
