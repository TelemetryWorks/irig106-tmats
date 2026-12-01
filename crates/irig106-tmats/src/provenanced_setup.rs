//! Atomic current-packet text copy plus source geometry; no stream decisions.
use crate::setup_provenance::PreparedProvenance;
use crate::{
    AdmissionPhase, BudgetExhausted, Format1Data, ManagedBudget, OwnedSetupFragment,
    SetupPacketObservation, SetupProvenance, SetupProvenanceAdmissionError, SetupProvenanceInput,
    SetupSourcePiece,
};
use std::{collections::TryReserveError, fmt, mem::size_of};

/// A single copied setup fragment and its owned geometry, published together.
///
/// ADR-0036 setup copy A; L2-ROB-003/L3-ROB-004 and L3-CH10-013/014.
/// 106-24R1 Ch11 section 11.2.7.2 / Figure 11-34 p. 11-50 supplies the
/// four-byte CSDW/text split through Format1Data. All byte values stay raw.
/// No second full text copy, generic metadata owner, core lease or source borrow
/// is retained. Source identities/bounds are host assertions, not authenticated
/// core provenance. This does not decode, classify, join, recover an undecidable
/// stream or authorize semantic use. It requires no unpublished types.
///
/// Use this INSTEAD OF separately admitting the same source text and map.
/// It does not adopt/re-copy existing admitted owners or silently transfer/refund
/// their charge. Missing coordinates remain a mapping capability gap; they do
/// not forbid separate qualified raw retention/extract via the existing path.
/// Full PacketInfo, multi-fragment stream/history pairing and reader proof remain
/// separate obligations. Drop does not refund: release managed_bytes after
/// actual last-owner release. Allocator overhead is uncertainty, not RSS.
pub struct ProvenancedSetupFragment {
    fragment: OwnedSetupFragment,
    provenance: SetupProvenance,
}
impl ProvenancedSetupFragment {
    /// Validate associations/geometry, reserve the ENTIRE plan, then build privately.
    /// Any failure drops both private owners and restores the prior ledger charge.
    /// Retry is caller-explicit with source still available/reacquired; no prefix,
    /// buffered request, stream stop, EOF or qualification update is published.
    /// Hold one shared-ledger synchronization guard across the whole call.
    pub fn admit(
        data: &Format1Data<'_>,
        observation: SetupPacketObservation,
        pieces: &[SetupSourcePiece],
        budget: &mut ManagedBudget,
    ) -> Result<Self, ProvenancedSetupAdmissionError> {
        let input = [SetupProvenanceInput {
            observation,
            text_len: data.text_len(),
            pieces,
        }];
        let prepared = PreparedSetupFragment::new(data, &input)?;
        admit_with_builder(
            data.csdw_bytes(),
            data.text_len(),
            prepared.planned_heap_bytes(),
            budget,
            || prepared.build(data),
        )
    }

    pub fn fragment(&self) -> &OwnedSetupFragment {
        &self.fragment
    }
    pub fn provenance(&self) -> &SetupProvenance {
        &self.provenance
    }
    pub fn managed_bytes(&self) -> Option<usize> {
        self.heap_bytes()?.checked_add(size_of::<Self>())
    }
    // The enclosing pair SLOT accounts for all inline headers in compound owners.
    pub(crate) fn heap_bytes(&self) -> Option<usize> {
        heap_charge(
            self.fragment.storage_inventory().text_capacity(),
            self.provenance.heap_bytes()?,
        )
    }
}
/// Allocation-free current-packet preparation, never an admitted owner.
/// Caller must reserve its ENTIRE transaction before build (including slots/
/// history/overlap if enclosing). No public hook can supply a substitute source.
pub(crate) struct PreparedSetupFragment<'data, 'spans, 'input, 'pieces> {
    data: &'data Format1Data<'spans>,
    provenance: PreparedProvenance<'input, 'pieces>,
}
impl<'data, 'spans, 'input, 'pieces> PreparedSetupFragment<'data, 'spans, 'input, 'pieces> {
    pub(crate) fn new(
        data: &'data Format1Data<'spans>,
        input: &'input [SetupProvenanceInput<'pieces>],
    ) -> Result<Self, ProvenancedSetupAdmissionError> {
        if input.len() != 1 || input[0].text_len != data.text_len() {
            return Err(ProvenancedSetupAdmissionError::InconsistentBuild);
        }
        let prefix = data.csdw_bytes();
        if let Some(reported) = input[0].observation.raw_csdw {
            if reported != prefix {
                return Err(ProvenancedSetupAdmissionError::PrefixMismatch {
                    reported,
                    actual: prefix,
                });
            }
        }
        let provenance =
            PreparedProvenance::new(input).map_err(ProvenancedSetupAdmissionError::Provenance)?;
        Ok(Self { data, provenance })
    }
    // Heap only: enclosing owners add their inline/slot charges independently.
    pub(crate) fn planned_heap_bytes(&self) -> Option<usize> {
        heap_charge(self.data.text_len(), self.provenance.planned_heap_bytes()?)
    }
    // Temporary source association is checked before allocating. The returned
    // pair owns bytes/scalars only, with no current-packet borrow or core credit.
    pub(crate) fn build(
        self,
        expected: &Format1Data<'_>,
    ) -> Result<ProvenancedSetupFragment, ProvenancedSetupAdmissionError> {
        if !std::ptr::eq(self.data, expected) {
            return Err(ProvenancedSetupAdmissionError::InconsistentBuild);
        }
        let provenance = self
            .provenance
            .build()
            .map_err(ProvenancedSetupAdmissionError::Provenance)?;
        let fragment = OwnedSetupFragment::copy_unadmitted(self.data)
            .map_err(ProvenancedSetupAdmissionError::PayloadAllocation)?;
        let pair = ProvenancedSetupFragment {
            fragment,
            provenance,
        };
        validate_pair(&pair, self.data.csdw_bytes(), self.data.text_len())?;
        Ok(pair)
    }
}
pub(crate) fn validate_pair(
    pair: &ProvenancedSetupFragment,
    prefix: [u8; 4],
    text_len: usize,
) -> Result<(), ProvenancedSetupAdmissionError> {
    if pair.fragment.text_bytes().len() != text_len
        || pair.fragment.csdw_bytes() != prefix
        || pair.provenance.text_len() != text_len
        || pair.provenance.fragments().len() != 1
    {
        return Err(ProvenancedSetupAdmissionError::InconsistentBuild);
    }
    Ok(())
}

impl fmt::Debug for ProvenancedSetupFragment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProvenancedSetupFragment")
            .field("text_len", &self.fragment.text_bytes().len())
            .field("source_piece_count", &self.provenance.pieces().len())
            .field("managed_bytes", &self.managed_bytes())
            .finish_non_exhaustive()
    }
}
/// Operational/input refusal, not a wire finding or malformed-record verdict.
#[derive(Debug)]
pub enum ProvenancedSetupAdmissionError {
    PrefixMismatch {
        reported: [u8; 4],
        actual: [u8; 4],
    },
    Provenance(SetupProvenanceAdmissionError),
    PayloadAllocation(TryReserveError),
    BudgetExhausted {
        phase: AdmissionPhase,
        limit: usize,
        charged: usize,
        requested: Option<usize>,
        overflowed: bool,
    },
    InconsistentBuild,
}
fn heap_charge(text: usize, metadata: usize) -> Option<usize> {
    text.checked_add(metadata)
}
fn refusal(e: BudgetExhausted, phase: AdmissionPhase) -> ProvenancedSetupAdmissionError {
    ProvenancedSetupAdmissionError::BudgetExhausted {
        phase,
        limit: e.limit(),
        charged: e.charged(),
        requested: Some(e.requested()),
        overflowed: e.overflowed(),
    }
}
fn overflow(
    (limit, charged): (usize, usize),
    phase: AdmissionPhase,
) -> ProvenancedSetupAdmissionError {
    ProvenancedSetupAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    }
}
fn admit_with_builder(
    prefix: [u8; 4],
    text_len: usize,
    planned_heap: Option<usize>,
    budget: &mut ManagedBudget,
    build: impl FnOnce() -> Result<ProvenancedSetupFragment, ProvenancedSetupAdmissionError>,
) -> Result<ProvenancedSetupFragment, ProvenancedSetupAdmissionError> {
    let before = (budget.limit(), budget.charged());
    let planned = planned_heap
        .and_then(|heap| heap.checked_add(size_of::<ProvenancedSetupFragment>()))
        .ok_or_else(|| overflow(before, AdmissionPhase::Preflight))?;
    let reservation = budget
        .reserve(planned)
        .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
    let pair = build()?;
    validate_pair(&pair, prefix, text_len)?;
    let actual = pair
        .managed_bytes()
        .ok_or_else(|| overflow(before, AdmissionPhase::ActualCapacity))?;
    reservation
        .commit(actual)
        .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
    Ok(pair)
}

#[cfg(test)]
impl ProvenancedSetupFragment {
    pub(crate) fn from_test_parts(
        fragment: OwnedSetupFragment,
        provenance: SetupProvenance,
    ) -> Self {
        Self {
            fragment,
            provenance,
        }
    }
}

impl fmt::Display for ProvenancedSetupAdmissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "setup pair admission refused: {self:?}")
    }
}
impl std::error::Error for ProvenancedSetupAdmissionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Provenance(e) => Some(e),
            Self::PayloadAllocation(e) => Some(e),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        SetupJoinFields, SetupPacketOrigin, SetupProvenanceFragment, SetupProvenancePiece, Span,
    };
    fn admit_parts(
        prefix: [u8; 4],
        text_len: usize,
        metadata: Option<usize>,
        budget: &mut ManagedBudget,
        build: impl FnOnce() -> Result<
            (OwnedSetupFragment, SetupProvenance),
            ProvenancedSetupAdmissionError,
        >,
    ) -> Result<ProvenancedSetupFragment, ProvenancedSetupAdmissionError> {
        super::admit_with_builder(
            prefix,
            text_len,
            metadata.and_then(|m| heap_charge(text_len, m)),
            budget,
            || {
                let (fragment, provenance) = build()?;
                Ok(ProvenancedSetupFragment {
                    fragment,
                    provenance,
                })
            },
        )
    }
    fn observation(len: usize) -> SetupPacketObservation {
        SetupPacketObservation {
            origin: SetupPacketOrigin {
                recording: None,
                input: Some(0),
                packet_ordinal: None,
                packet_offset: None,
            },
            fields: SetupJoinFields {
                channel: None,
                data_type: None,
                sequence: None,
                format: None,
                rccver: None,
            },
            raw_csdw: None,
            text_span: Span::new(40, len, 80),
        }
    }
    fn map(len: usize) -> SetupProvenance {
        let pieces = [SetupSourcePiece {
            packet_span: Span::new(40, len, 80).unwrap(),
            block: None,
        }];
        let input = [SetupProvenanceInput {
            observation: observation(len),
            text_len: len,
            pieces: &pieces,
        }];
        PreparedProvenance::new(&input).unwrap().build().unwrap()
    }
    fn fragment() -> OwnedSetupFragment {
        let spans: &[&[u8]] = &[b"\x01\x02\x03\x04X:a;"];
        OwnedSetupFragment::copy_unadmitted(&Format1Data::new(spans).unwrap()).unwrap()
    }
    fn metadata() -> usize {
        size_of::<SetupProvenanceFragment>() + size_of::<SetupProvenancePiece>()
    }
    #[test]
    fn preflight_components_and_overflow_refuse_before_either_builder() {
        let inline = size_of::<ProvenancedSetupFragment>();
        let total = inline + 4 + metadata();
        let mut budget = ManagedBudget::new(usize::MAX);
        budget.try_add(7).unwrap();
        for omitted in [4, metadata(), inline] {
            budget.try_set_limit(7 + total - omitted).unwrap();
            assert!(
                matches!(admit_parts([1,2,3,4], 4, Some(metadata()), &mut budget, || panic!("built before full aggregate admission")), Err(ProvenancedSetupAdmissionError::BudgetExhausted { phase: AdmissionPhase::Preflight, charged: 7, requested: Some(n), .. }) if n == total)
            );
            assert_eq!(budget.charged(), 7);
        }
        budget.try_set_limit(usize::MAX).unwrap();
        for (text, heap) in [
            (usize::MAX, Some(1)),
            (usize::MAX - inline + 1, Some(0)),
            (0, Some(usize::MAX)),
            (0, None),
        ] {
            assert!(matches!(
                admit_parts([0; 4], text, heap, &mut budget, || panic!(
                    "overflow reached builders"
                )),
                Err(ProvenancedSetupAdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                })
            ));
            assert_eq!(budget.charged(), 7);
        }
        println!("pointer_bits={} paired_inline_bytes={inline}", usize::BITS);
    }
    #[test]
    fn both_allocation_error_paths_and_inconsistent_pairs_restore_prior_charge() {
        let mut budget = ManagedBudget::new(16384);
        budget.try_add(7).unwrap();
        for provenance_failure in [false, true] {
            let error = admit_parts([1, 2, 3, 4], 4, Some(metadata()), &mut budget, || {
                // Metadata is privately built first; a later payload failure must drop it too.
                let _map = map(4);
                let cause = Vec::<u8>::new().try_reserve_exact(usize::MAX).unwrap_err();
                if provenance_failure {
                    Err(ProvenancedSetupAdmissionError::Provenance(
                        SetupProvenanceAdmissionError::Allocation(cause),
                    ))
                } else {
                    Err(ProvenancedSetupAdmissionError::PayloadAllocation(cause))
                }
            })
            .unwrap_err();
            assert!(matches!(
                error,
                ProvenancedSetupAdmissionError::PayloadAllocation(_)
                    | ProvenancedSetupAdmissionError::Provenance(
                        SetupProvenanceAdmissionError::Allocation(_)
                    )
            ));
            assert_eq!(budget.charged(), 7);
        }
        // Each independently inconsistent owner must refuse before publication.
        for kind in 0..4 {
            assert!(matches!(
                admit_parts([1, 2, 3, 4], 4, Some(metadata()), &mut budget, || {
                    let pair = match kind {
                        0 => (OwnedSetupFragment::from_test_text(b"X:;".to_vec()), map(4)),
                        1 => {
                            let spans: &[&[u8]] = &[b"5678X:a;"];
                            (
                                OwnedSetupFragment::copy_unadmitted(
                                    &Format1Data::new(spans).unwrap(),
                                )
                                .unwrap(),
                                map(4),
                            )
                        }
                        2 => (fragment(), map(3)),
                        _ => (
                            fragment(),
                            PreparedProvenance::new(&[]).unwrap().build().unwrap(),
                        ),
                    };
                    Ok(pair)
                }),
                Err(ProvenancedSetupAdmissionError::InconsistentBuild)
            ));
            assert_eq!(budget.charged(), 7);
        }
    }
    #[test]
    fn empty_payload_still_requires_exactly_one_metadata_fragment() {
        let mut budget = ManagedBudget::new(16384);
        budget.try_add(7).unwrap();
        assert!(matches!(
            admit_parts(
                [1, 2, 3, 4],
                0,
                Some(size_of::<SetupProvenanceFragment>()),
                &mut budget,
                || {
                    Ok((
                        OwnedSetupFragment::from_test_text(Vec::new()),
                        PreparedProvenance::new(&[]).unwrap().build().unwrap(),
                    ))
                }
            ),
            Err(ProvenancedSetupAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
    }
    #[test]
    fn spare_text_and_metadata_capacities_are_reconciled_not_planned_or_double_charged() {
        for spare_metadata in [false, true] {
            let normal = size_of::<ProvenancedSetupFragment>() + 4 + metadata();
            let mut budget = ManagedBudget::new(7 + normal);
            budget.try_add(7).unwrap();
            let build = || {
                let provenance = if spare_metadata {
                    map(4).with_test_spare_capacity(3, 4).unwrap()
                } else {
                    map(4)
                };
                let fragment = if spare_metadata {
                    fragment()
                } else {
                    let mut text = Vec::new();
                    text.try_reserve_exact(12).unwrap();
                    text.extend_from_slice(b"X:a;");
                    OwnedSetupFragment::from_test_text(text)
                };
                Ok((fragment, provenance))
            };
            let actual = size_of::<ProvenancedSetupFragment>()
                + if spare_metadata {
                    4 + 4 * size_of::<SetupProvenanceFragment>()
                        + 5 * size_of::<SetupProvenancePiece>()
                } else {
                    12 + metadata()
                };
            assert!(
                matches!(admit_parts([1,2,3,4], 4, Some(metadata()), &mut budget, build), Err(ProvenancedSetupAdmissionError::BudgetExhausted { phase: AdmissionPhase::ActualCapacity, charged: 7, requested: Some(n), .. }) if n == actual)
            );
            assert_eq!(budget.charged(), 7);
            budget.try_set_limit(7 + actual).unwrap();
            let paired =
                admit_parts([1, 2, 3, 4], 4, Some(metadata()), &mut budget, build).unwrap();
            assert_eq!(paired.fragment().text_bytes(), b"X:a;");
            assert_eq!(paired.provenance().text_len(), 4);
            assert_eq!(paired.managed_bytes(), Some(actual));
            assert_eq!(budget.charged(), 7 + actual);
            if spare_metadata {
                assert_eq!(paired.provenance().fragment_capacity(), 4);
                assert_eq!(paired.provenance().piece_capacity(), 5);
            } else {
                assert_eq!(paired.fragment().storage_inventory().text_capacity(), 12);
            }
        }
    }
    #[test]
    fn prepared_heap_plan_and_owned_output_exclude_all_embedded_headers() {
        assert_eq!(heap_charge(usize::MAX, 1), None);
        assert_eq!(heap_charge(usize::MAX, 0), Some(usize::MAX));
        let spans: &[&[u8]] = &[b"1234X:", b"a;"];
        let data = Format1Data::new(spans).unwrap();
        let pieces = [
            SetupSourcePiece {
                packet_span: Span::new(40, 2, 80).unwrap(),
                block: Some(11),
            },
            SetupSourcePiece {
                packet_span: Span::new(42, 2, 80).unwrap(),
                block: None,
            },
        ];
        let input = [SetupProvenanceInput {
            observation: observation(4),
            text_len: 4,
            pieces: &pieces,
        }];
        let prepared = PreparedSetupFragment::new(&data, &input).unwrap();
        let heap = 4 + size_of::<SetupProvenanceFragment>() + 2 * size_of::<SetupProvenancePiece>();
        assert_eq!(prepared.planned_heap_bytes(), Some(heap));
        let mut budget = ManagedBudget::new(16384);
        budget.try_add(7).unwrap();
        let reservation = budget
            .reserve(heap + size_of::<ProvenancedSetupFragment>())
            .unwrap();
        let pair = prepared.build(&data).unwrap();
        assert_eq!(reservation.before_state(), (16384, 7));
        let actual = pair.fragment().storage_inventory().text_capacity()
            + pair.provenance().fragment_capacity() * size_of::<SetupProvenanceFragment>()
            + pair.provenance().piece_capacity() * size_of::<SetupProvenancePiece>();
        assert_eq!(pair.heap_bytes(), Some(actual));
        assert_eq!(
            pair.managed_bytes(),
            Some(actual + size_of::<ProvenancedSetupFragment>())
        );
        assert_eq!(pair.fragment().text_bytes(), b"X:a;");
        assert_eq!(pair.fragment().csdw_bytes(), [b'1', b'2', b'3', b'4']);
        assert_eq!(
            pair.provenance().fragments()[0].observation(),
            input[0].observation
        );
        assert_eq!(pair.provenance().pieces()[0].source(), pieces[0]);
        assert_eq!(pair.provenance().pieces()[1].source(), pieces[1]);
        drop(pair);
        drop(reservation);
        assert_eq!(budget.charged(), 7);
    }
    #[test]
    fn preparation_keeps_prefix_priority_and_geometry_refusals_without_allocating() {
        let spans: &[&[u8]] = &[b"1234X:a;"];
        let data = Format1Data::new(spans).unwrap();
        let mut input = [SetupProvenanceInput {
            observation: observation(4),
            text_len: 4,
            pieces: &[],
        }];
        input[0].observation.raw_csdw = Some([99; 4]);
        input[0].observation.text_span = None;
        assert!(matches!(
            PreparedSetupFragment::new(&data, &input),
            Err(ProvenancedSetupAdmissionError::PrefixMismatch {
                reported: [99, 99, 99, 99],
                actual: [b'1', b'2', b'3', b'4']
            })
        ));
        input[0].observation.raw_csdw = None;
        assert!(matches!(
            PreparedSetupFragment::new(&data, &input),
            Err(ProvenancedSetupAdmissionError::Provenance(
                SetupProvenanceAdmissionError::UnavailableTextSpan { fragment: 0 }
            ))
        ));
        input[0].observation = observation(3);
        assert!(matches!(
            PreparedSetupFragment::new(&data, &input),
            Err(ProvenancedSetupAdmissionError::Provenance(
                SetupProvenanceAdmissionError::TextLengthMismatch {
                    fragment: 0,
                    text_len: 4,
                    span_len: 3
                }
            ))
        ));
        assert!(matches!(
            PreparedSetupFragment::new(&data, &[]),
            Err(ProvenancedSetupAdmissionError::InconsistentBuild)
        ));
        input[0].text_len = 3;
        assert!(matches!(
            PreparedSetupFragment::new(&data, &input),
            Err(ProvenancedSetupAdmissionError::InconsistentBuild)
        ));
        let valid_piece = [SetupSourcePiece {
            packet_span: Span::new(40, 4, 80).unwrap(),
            block: None,
        }];
        input[0] = SetupProvenanceInput {
            observation: observation(4),
            text_len: 4,
            pieces: &valid_piece,
        };
        // Both entries are independently valid: only the count guard refuses.
        let doubled = [input[0], input[0]];
        assert!(matches!(
            PreparedSetupFragment::new(&data, &doubled),
            Err(ProvenancedSetupAdmissionError::InconsistentBuild)
        ));
    }
    #[test]
    fn equal_bytes_foreign_data_view_refuses_before_build_and_keeps_reservation_reversible() {
        for raw in [b"1234X:a;".as_slice(), b"1234"] {
            let spans = [raw];
            let data = Format1Data::new(&spans).unwrap();
            let foreign = Format1Data::new(&spans).unwrap();
            let piece = [SetupSourcePiece {
                packet_span: Span::new(40, data.text_len(), 80).unwrap(),
                block: None,
            }];
            let input = [SetupProvenanceInput {
                observation: observation(data.text_len()),
                text_len: data.text_len(),
                pieces: &piece,
            }];
            let prepared = PreparedSetupFragment::new(&data, &input).unwrap();
            let planned =
                prepared.planned_heap_bytes().unwrap() + size_of::<ProvenancedSetupFragment>();
            let mut budget = ManagedBudget::new(16384);
            budget.try_add(7).unwrap();
            let reservation = budget.reserve(planned).unwrap();
            assert!(matches!(
                prepared.build(&foreign),
                Err(ProvenancedSetupAdmissionError::InconsistentBuild)
            ));
            drop(reservation);
            assert_eq!(budget.charged(), 7);
        }
    }
    #[test]
    fn empty_prepared_pair_keeps_exactly_one_map_fragment_and_raw_prefix() {
        let spans: &[&[u8]] = &[b"12", b"", b"34"];
        let data = Format1Data::new(spans).unwrap();
        let mut observed = observation(0);
        observed.text_span = None;
        let input = [SetupProvenanceInput {
            observation: observed,
            text_len: 0,
            pieces: &[],
        }];
        let prepared = PreparedSetupFragment::new(&data, &input).unwrap();
        assert_eq!(
            prepared.planned_heap_bytes(),
            Some(size_of::<SetupProvenanceFragment>())
        );
        let pair = prepared.build(&data).unwrap();
        assert_eq!(pair.fragment().text_bytes(), b"");
        assert_eq!(pair.fragment().csdw_bytes(), *b"1234");
        assert_eq!(pair.provenance().fragments().len(), 1);
        assert_eq!(pair.provenance().fragments()[0].observation(), observed);
        assert!(pair.provenance().pieces().is_empty());
    }
}
