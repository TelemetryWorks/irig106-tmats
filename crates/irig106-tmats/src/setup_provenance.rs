//! Owned coordinate history only; no continuity, qualification or payload decisions.
use crate::{AdmissionPhase, BudgetExhausted, ManagedBudget, SetupPacketObservation, Span};
use std::{collections::TryReserveError, fmt, iter::FusedIterator, mem::size_of, slice};

/// One host-supplied CSDW-stripped source piece, retaining a block boundary label.
/// `block` is an opaque scalar, never a core owner/lease. Packet coordinates and
/// identity association must come from the host, not a fixed header-length guess.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupSourcePiece {
    pub packet_span: Span,
    pub block: Option<u64>,
}
/// Temporary borrowed metadata input; no source bytes are copied by this API.
/// `text_len` is the retained fragment's byte length, supplied by its owner.
#[derive(Clone, Copy, Debug)]
pub struct SetupProvenanceInput<'a> {
    pub observation: SetupPacketObservation,
    pub text_len: usize,
    pub pieces: &'a [SetupSourcePiece],
}
/// Every input fragment, including duplicates and empty fragments, in input order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupProvenanceFragment {
    observation: SetupPacketObservation,
    text: Span,
    first_piece: usize,
    piece_count: usize,
}
impl SetupProvenanceFragment {
    pub(crate) fn observation_ref(&self) -> &SetupPacketObservation {
        &self.observation
    }
    pub fn observation(self) -> SetupPacketObservation {
        self.observation
    }
    pub fn text_span(self) -> Span {
        self.text
    }
}
/// One original source piece and its unchanged position within the supplied history.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupProvenancePiece {
    source: SetupSourcePiece,
    text: Span,
    fragment: usize,
    ordinal: usize,
}
impl SetupProvenancePiece {
    pub fn source(self) -> SetupSourcePiece {
        self.source
    }
    pub fn text_span(self) -> Span {
        self.text
    }
    pub fn fragment_ordinal(self) -> usize {
        self.fragment
    }
    pub fn piece_ordinal(self) -> usize {
        self.ordinal
    }
}
/// Construction cannot authenticate source identities or invent absent coordinates.
/// These are library input/operational errors, not wire findings or TMATS validity.
#[derive(Debug)]
pub enum SetupProvenanceAdmissionError {
    UnavailableTextSpan {
        fragment: usize,
    },
    TextLengthMismatch {
        fragment: usize,
        text_len: usize,
        span_len: usize,
    },
    SourceGap {
        fragment: usize,
        piece: usize,
        expected_start: usize,
        actual_start: usize,
    },
    PieceLengthMismatch {
        fragment: usize,
        text_len: usize,
        piece_len: usize,
    },
    LengthOverflow {
        fragment: usize,
    },
    BudgetExhausted {
        phase: AdmissionPhase,
        limit: usize,
        charged: usize,
        requested: Option<usize>,
        overflowed: bool,
    },
    Allocation(TryReserveError),
    InconsistentBuild,
}
/// A request invalid for THIS map, even if its descriptor fit some larger source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupProvenanceRangeError {
    pub requested: Span,
    pub text_len: usize,
}
/// One contribution, borrowing only owned metadata, never a packet/block owner.
/// Source identities/qualifications remain exactly as supplied, including None.
/// Retained results/collections need separate owner accounting.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupMappedRange<'a> {
    pub observation: &'a SetupPacketObservation,
    pub assembled: Span,
    pub packet_span: Span,
    pub fragment_ordinal: usize,
    pub piece_ordinal: usize,
    pub block: Option<u64>,
}
/// Owned source geometry for an explicitly supplied fragment history.
///
/// L3-CH10-013/014, ADR-0025/0036: 106-24R1 Ch11 section 11.2.7.2 /
/// Figure 11-34 p. 11-50 supplies per-fragment CSDW/text separation. The HOST
/// supplies already stripped packet-relative spans, not DATA/header/checksum
/// guesses. Pieces must tile each available text span exactly. Unknown source
/// identity fields stay unknown; nonempty text without packet coordinates gives
/// an explicit UnavailableTextSpan, not an empty success. This does not refuse
/// or alter raw text retained elsewhere, classify a record or authorize its use.
///
/// No channel/continuity/phase rule is applied; the owner-held unknown-channel
/// question is untouched. Core facts, real source association and atomic pairing
/// with payload/stream history remain separate integration obligations.
/// Charge these two owned metadata capacities plus inline storage to the SAME
/// aggregate ledger as retained text. Payload/backing bytes are NOT copied or
/// charged again here. Drop does not refund; explicitly release managed_bytes
/// only after actual release. External shared-ledger locks cover the entire
/// admission. Allocator-private overhead is uncertainty, not an RSS bound.
pub struct SetupProvenance {
    fragments: Vec<SetupProvenanceFragment>,
    pieces: Vec<SetupProvenancePiece>,
    text_len: usize,
}
#[derive(Clone, Copy)]
struct Plan {
    fragments: usize,
    pieces: usize,
    text_len: usize,
}
impl SetupProvenance {
    pub fn admit(
        input: &[SetupProvenanceInput<'_>],
        budget: &mut ManagedBudget,
    ) -> Result<Self, SetupProvenanceAdmissionError> {
        let plan = validate(input)?;
        admit_with_builder(plan, budget, || build(input, plan))
    }
    pub fn text_len(&self) -> usize {
        self.text_len
    }
    pub fn fragments(&self) -> &[SetupProvenanceFragment] {
        &self.fragments
    }
    pub fn pieces(&self) -> &[SetupProvenancePiece] {
        &self.pieces
    }
    pub fn fragment_capacity(&self) -> usize {
        self.fragments.capacity()
    }
    pub fn piece_capacity(&self) -> usize {
        self.pieces.capacity()
    }
    pub fn fragment_pieces(&self, ordinal: usize) -> Option<&[SetupProvenancePiece]> {
        let fragment = self.fragments.get(ordinal)?;
        let end = fragment.first_piece.checked_add(fragment.piece_count)?;
        self.pieces.get(fragment.first_piece..end)
    }
    pub fn managed_bytes(&self) -> Option<usize> {
        charge(self.fragments.capacity(), self.pieces.capacity())
    }
    /// Allocation-free intersection with every contributing original piece.
    /// Zero-length requests yield no byte locations, including at the body end.
    /// No clamping, normalization, inferred source location or qualification upgrade.
    pub fn map_range(
        &self,
        requested: Span,
    ) -> Result<SetupMappedRanges<'_>, SetupProvenanceRangeError> {
        let error = SetupProvenanceRangeError {
            requested,
            text_len: self.text_len,
        };
        Span::new(requested.start(), requested.len(), self.text_len).ok_or(error)?;
        let end = span_end(requested).ok_or(error)?;
        Ok(SetupMappedRanges {
            map: self,
            pieces: self.pieces.iter(),
            start: requested.start(),
            end,
        })
    }
}
impl fmt::Debug for SetupProvenance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupProvenance")
            .field("fragment_count", &self.fragments.len())
            .field("piece_count", &self.pieces.len())
            .field("text_len", &self.text_len)
            .field("managed_bytes", &self.managed_bytes())
            .finish_non_exhaustive()
    }
}
pub struct SetupMappedRanges<'a> {
    map: &'a SetupProvenance,
    pieces: slice::Iter<'a, SetupProvenancePiece>,
    start: usize,
    end: usize,
}
impl<'a> Iterator for SetupMappedRanges<'a> {
    type Item = SetupMappedRange<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.start == self.end {
            return None;
        }
        for piece in self.pieces.by_ref() {
            let start = self.start.max(piece.text.start());
            // Private construction proved all spans fit the admitted text length.
            let end = self.end.min(span_end(piece.text)?);
            if start >= end {
                continue;
            }
            let len = end.checked_sub(start)?;
            let within = start.checked_sub(piece.text.start())?;
            let packet_start = piece.source.packet_span.start().checked_add(within)?;
            let packet_end = span_end(piece.source.packet_span)?;
            let fragment = self.map.fragments.get(piece.fragment)?;
            return Some(SetupMappedRange {
                observation: &fragment.observation,
                assembled: Span::new(start, len, self.map.text_len)?,
                packet_span: Span::new(packet_start, len, packet_end)?,
                fragment_ordinal: piece.fragment,
                piece_ordinal: piece.ordinal,
                block: piece.source.block,
            });
        }
        None
    }
}
impl FusedIterator for SetupMappedRanges<'_> {}
impl fmt::Debug for SetupMappedRanges<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupMappedRanges").finish_non_exhaustive()
    }
}
// Validated immutable metadata input for a larger enclosing admission transaction.
// This owns no allocations/credits and is not exported from the crate.
pub(crate) struct PreparedProvenance<'input, 'pieces> {
    input: &'input [SetupProvenanceInput<'pieces>],
    plan: Plan,
}
impl<'input, 'pieces> PreparedProvenance<'input, 'pieces> {
    pub(crate) fn new(
        input: &'input [SetupProvenanceInput<'pieces>],
    ) -> Result<Self, SetupProvenanceAdmissionError> {
        Ok(Self {
            input,
            plan: validate(input)?,
        })
    }
    pub(crate) fn planned_heap_bytes(&self) -> Option<usize> {
        heap_bytes_for_counts(self.plan.fragments, self.plan.pieces)
    }
    // Caller must reserve the complete enclosing charge before calling build.
    pub(crate) fn build(self) -> Result<SetupProvenance, SetupProvenanceAdmissionError> {
        let (fragments, pieces) = build(self.input, self.plan)?;
        if fragments.len() != self.plan.fragments || pieces.len() != self.plan.pieces {
            return Err(SetupProvenanceAdmissionError::InconsistentBuild);
        }
        Ok(SetupProvenance {
            fragments,
            pieces,
            text_len: self.plan.text_len,
        })
    }
}
impl SetupProvenance {
    // Enclosing owners count the embedded map header in their own inline size.
    pub(crate) fn heap_bytes(&self) -> Option<usize> {
        heap_bytes_for_counts(self.fragments.capacity(), self.pieces.capacity())
    }
}
fn span_end(span: Span) -> Option<usize> {
    span.start().checked_add(span.len())
}
fn charge(fragments: usize, pieces: usize) -> Option<usize> {
    heap_bytes_for_counts(fragments, pieces)?.checked_add(size_of::<SetupProvenance>())
}
// Arithmetic only: counts do not establish source geometry or admit storage.
pub(crate) fn heap_bytes_for_counts(fragments: usize, pieces: usize) -> Option<usize> {
    fragments
        .checked_mul(size_of::<SetupProvenanceFragment>())?
        .checked_add(pieces.checked_mul(size_of::<SetupProvenancePiece>())?)
}
fn validate(input: &[SetupProvenanceInput<'_>]) -> Result<Plan, SetupProvenanceAdmissionError> {
    let mut plan = Plan {
        fragments: input.len(),
        pieces: 0,
        text_len: 0,
    };
    for (ordinal, fragment) in input.iter().enumerate() {
        crate::work_counter::input(1);
        let overflow = || SetupProvenanceAdmissionError::LengthOverflow { fragment: ordinal };
        plan.pieces = plan
            .pieces
            .checked_add(fragment.pieces.len())
            .ok_or_else(overflow)?;
        plan.text_len = plan
            .text_len
            .checked_add(fragment.text_len)
            .ok_or_else(overflow)?;
        let mut next = match fragment.observation.text_span {
            Some(span) => {
                if span.len() != fragment.text_len {
                    return Err(SetupProvenanceAdmissionError::TextLengthMismatch {
                        fragment: ordinal,
                        text_len: fragment.text_len,
                        span_len: span.len(),
                    });
                }
                Some(span.start())
            }
            None if fragment.text_len == 0 => None,
            None => {
                return Err(SetupProvenanceAdmissionError::UnavailableTextSpan {
                    fragment: ordinal,
                });
            }
        };
        let mut piece_len = 0usize;
        for (piece_ordinal, piece) in fragment.pieces.iter().enumerate() {
            crate::work_counter::input(1);
            if let Some(expected) = next {
                if piece.packet_span.start() != expected {
                    return Err(SetupProvenanceAdmissionError::SourceGap {
                        fragment: ordinal,
                        piece: piece_ordinal,
                        expected_start: expected,
                        actual_start: piece.packet_span.start(),
                    });
                }
                next = Some(span_end(piece.packet_span).ok_or_else(overflow)?);
            }
            piece_len = piece_len
                .checked_add(piece.packet_span.len())
                .ok_or_else(overflow)?;
        }
        if piece_len != fragment.text_len {
            return Err(SetupProvenanceAdmissionError::PieceLengthMismatch {
                fragment: ordinal,
                text_len: fragment.text_len,
                piece_len,
            });
        }
    }
    Ok(plan)
}
fn build(
    input: &[SetupProvenanceInput<'_>],
    plan: Plan,
) -> Result<(Vec<SetupProvenanceFragment>, Vec<SetupProvenancePiece>), SetupProvenanceAdmissionError>
{
    let mut fragments = Vec::new();
    let mut pieces = Vec::new();
    fragments
        .try_reserve_exact(plan.fragments)
        .map_err(SetupProvenanceAdmissionError::Allocation)?;
    pieces
        .try_reserve_exact(plan.pieces)
        .map_err(SetupProvenanceAdmissionError::Allocation)?;
    let mut cursor = 0usize;
    for (ordinal, input) in input.iter().enumerate() {
        crate::work_counter::input(1);
        if fragments.len() == plan.fragments {
            return Err(SetupProvenanceAdmissionError::InconsistentBuild);
        }
        let text = Span::new(cursor, input.text_len, plan.text_len)
            .ok_or(SetupProvenanceAdmissionError::InconsistentBuild)?;
        let first_piece = pieces.len();
        for (local_ordinal, source) in input.pieces.iter().enumerate() {
            crate::work_counter::input(1);
            if pieces.len() == plan.pieces {
                return Err(SetupProvenanceAdmissionError::InconsistentBuild);
            }
            let text = Span::new(cursor, source.packet_span.len(), plan.text_len)
                .ok_or(SetupProvenanceAdmissionError::InconsistentBuild)?;
            cursor = span_end(text).ok_or(SetupProvenanceAdmissionError::InconsistentBuild)?;
            pieces.push(SetupProvenancePiece {
                source: *source,
                text,
                fragment: ordinal,
                ordinal: local_ordinal,
            });
        }
        fragments.push(SetupProvenanceFragment {
            observation: input.observation,
            text,
            first_piece,
            piece_count: input.pieces.len(),
        });
    }
    Ok((fragments, pieces))
}
fn refusal(error: BudgetExhausted, phase: AdmissionPhase) -> SetupProvenanceAdmissionError {
    SetupProvenanceAdmissionError::BudgetExhausted {
        phase,
        limit: error.limit(),
        charged: error.charged(),
        requested: Some(error.requested()),
        overflowed: error.overflowed(),
    }
}
fn admit_with_builder(
    plan: Plan,
    budget: &mut ManagedBudget,
    build: impl FnOnce() -> Result<
        (Vec<SetupProvenanceFragment>, Vec<SetupProvenancePiece>),
        SetupProvenanceAdmissionError,
    >,
) -> Result<SetupProvenance, SetupProvenanceAdmissionError> {
    let planned = charge(plan.fragments, plan.pieces).ok_or(
        SetupProvenanceAdmissionError::BudgetExhausted {
            phase: AdmissionPhase::Preflight,
            limit: budget.limit(),
            charged: budget.charged(),
            requested: None,
            overflowed: true,
        },
    )?;
    let reservation = budget
        .reserve(planned)
        .map_err(|e| refusal(e, AdmissionPhase::Preflight))?;
    let (fragments, pieces) = build()?;
    if fragments.len() != plan.fragments || pieces.len() != plan.pieces {
        return Err(SetupProvenanceAdmissionError::InconsistentBuild);
    }
    let (limit, charged) = reservation.before_state();
    let actual = charge(fragments.capacity(), pieces.capacity()).ok_or(
        SetupProvenanceAdmissionError::BudgetExhausted {
            phase: AdmissionPhase::ActualCapacity,
            limit,
            charged,
            requested: None,
            overflowed: true,
        },
    )?;
    reservation
        .commit(actual)
        .map_err(|e| refusal(e, AdmissionPhase::ActualCapacity))?;
    Ok(SetupProvenance {
        fragments,
        pieces,
        text_len: plan.text_len,
    })
}

impl fmt::Display for SetupProvenanceAdmissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "setup provenance admission refused: {self:?}")
    }
}
impl std::error::Error for SetupProvenanceAdmissionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Allocation(e) => Some(e),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Only sibling unit tests may inject spare metadata capacity.
    impl SetupProvenance {
        pub(crate) fn with_test_spare_capacity(
            mut self,
            fragments: usize,
            pieces: usize,
        ) -> Result<Self, SetupProvenanceAdmissionError> {
            self.fragments
                .try_reserve_exact(fragments)
                .map_err(SetupProvenanceAdmissionError::Allocation)?;
            self.pieces
                .try_reserve_exact(pieces)
                .map_err(SetupProvenanceAdmissionError::Allocation)?;
            Ok(self)
        }
    }

    fn empty_plan() -> Plan {
        Plan {
            fragments: 0,
            pieces: 0,
            text_len: 0,
        }
    }
    #[test]
    fn preflight_charges_both_arrays_and_inline_before_build_and_overflow_is_typed() {
        let fragment_size = size_of::<SetupProvenanceFragment>();
        let piece_size = size_of::<SetupProvenancePiece>();
        let inline = size_of::<SetupProvenance>();
        let mut budget = ManagedBudget::new(usize::MAX);
        budget.try_add(7).unwrap();
        // Each component is independently necessary BEFORE any allocation.
        for omitted in [fragment_size, piece_size, inline] {
            let plan = Plan {
                fragments: 1,
                pieces: 1,
                text_len: 0,
            };
            budget
                .try_set_limit(7 + fragment_size + piece_size + inline - omitted)
                .unwrap();
            assert!(matches!(
                admit_with_builder(plan, &mut budget, || panic!(
                    "builder before full admission"
                )),
                Err(SetupProvenanceAdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    ..
                })
            ));
            assert_eq!(budget.charged(), 7);
        }
        budget.try_set_limit(usize::MAX).unwrap();
        let inline_case = (0..piece_size)
            .find_map(|fragments| {
                let bytes = fragments.checked_mul(fragment_size)?;
                let pieces = usize::MAX.checked_sub(bytes)?.checked_div(piece_size)?;
                let sum = bytes.checked_add(pieces.checked_mul(piece_size)?)?;
                (usize::MAX - sum < inline).then_some(Plan {
                    fragments,
                    pieces,
                    text_len: 0,
                })
            })
            .unwrap();
        for plan in [
            Plan {
                fragments: usize::MAX / fragment_size + 1,
                ..empty_plan()
            },
            Plan {
                pieces: usize::MAX / piece_size + 1,
                ..empty_plan()
            },
            Plan {
                fragments: usize::MAX / fragment_size,
                pieces: usize::MAX / piece_size,
                text_len: 0,
            },
            inline_case,
        ] {
            assert!(matches!(
                admit_with_builder(plan, &mut budget, || panic!("overflow reached builder")),
                Err(SetupProvenanceAdmissionError::BudgetExhausted {
                    phase: AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                })
            ));
            assert_eq!(budget.charged(), 7);
        }
        println!(
            "pointer_bits={} provenance_fragment_bytes={fragment_size} provenance_piece_bytes={piece_size}",
            usize::BITS
        );
    }
    #[test]
    fn allocation_and_inconsistent_build_roll_back_then_actual_capacity_reconciles_once() {
        let mut budget = ManagedBudget::new(4096);
        budget.try_add(7).unwrap();
        assert!(matches!(
            admit_with_builder(empty_plan(), &mut budget, || {
                let mut pieces = Vec::<SetupProvenancePiece>::new();
                pieces
                    .try_reserve_exact(usize::MAX)
                    .map_err(SetupProvenanceAdmissionError::Allocation)?;
                Ok((Vec::new(), pieces))
            }),
            Err(SetupProvenanceAdmissionError::Allocation(_))
        ));
        assert_eq!(budget.charged(), 7);
        assert!(matches!(
            admit_with_builder(
                Plan {
                    fragments: 1,
                    ..empty_plan()
                },
                &mut budget,
                || Ok((Vec::new(), Vec::new()))
            ),
            Err(SetupProvenanceAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
        assert!(matches!(
            admit_with_builder(
                Plan {
                    pieces: 1,
                    ..empty_plan()
                },
                &mut budget,
                || Ok((Vec::new(), Vec::new()))
            ),
            Err(SetupProvenanceAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
        let build_spare = || {
            let mut fragments = Vec::new();
            let mut pieces = Vec::new();
            fragments
                .try_reserve_exact(3)
                .map_err(SetupProvenanceAdmissionError::Allocation)?;
            pieces
                .try_reserve_exact(4)
                .map_err(SetupProvenanceAdmissionError::Allocation)?;
            Ok((fragments, pieces))
        };
        budget
            .try_set_limit(7 + size_of::<SetupProvenance>())
            .unwrap();
        let actual = size_of::<SetupProvenance>()
            + 3 * size_of::<SetupProvenanceFragment>()
            + 4 * size_of::<SetupProvenancePiece>();
        assert!(
            matches!(admit_with_builder(empty_plan(), &mut budget, build_spare), Err(SetupProvenanceAdmissionError::BudgetExhausted { phase: AdmissionPhase::ActualCapacity, charged: 7, requested: Some(n), .. }) if n == actual)
        );
        assert_eq!(budget.charged(), 7);
        budget.try_set_limit(7 + actual).unwrap();
        let map = admit_with_builder(empty_plan(), &mut budget, build_spare).unwrap();
        assert_eq!(map.fragment_capacity(), 3);
        assert_eq!(map.piece_capacity(), 4);
        assert_eq!(map.managed_bytes(), Some(actual));
        assert_eq!(budget.charged(), 7 + actual);
    }
    fn observation(span: Option<Span>) -> SetupPacketObservation {
        SetupPacketObservation {
            origin: crate::SetupPacketOrigin {
                recording: None,
                input: None,
                packet_ordinal: None,
                packet_offset: None,
            },
            fields: crate::SetupJoinFields {
                channel: None,
                data_type: None,
                sequence: None,
                format: None,
                rccver: None,
            },
            raw_csdw: None,
            text_span: span,
        }
    }
    #[test]
    fn logical_overflow_and_maximum_coordinate_need_no_large_source_or_allocation() {
        let wide = Span::new(0, usize::MAX, usize::MAX).unwrap();
        let one = Span::new(0, 1, 1).unwrap();
        let wide_piece = [SetupSourcePiece {
            packet_span: wide,
            block: None,
        }];
        let one_piece = [SetupSourcePiece {
            packet_span: one,
            block: None,
        }];
        let input = [
            SetupProvenanceInput {
                observation: observation(Some(wide)),
                text_len: usize::MAX,
                pieces: &wide_piece,
            },
            SetupProvenanceInput {
                observation: observation(Some(one)),
                text_len: 1,
                pieces: &one_piece,
            },
        ];
        let mut budget = ManagedBudget::new(4096);
        budget.try_add(7).unwrap();
        assert!(matches!(
            SetupProvenance::admit(&input, &mut budget),
            Err(SetupProvenanceAdmissionError::LengthOverflow { fragment: 1 })
        ));
        assert_eq!(budget.charged(), 7);
        let map = SetupProvenance::admit(&input[..1], &mut budget).unwrap();
        let last = Span::new(usize::MAX - 1, 1, usize::MAX).unwrap();
        let range = map.map_range(last).unwrap().next().unwrap();
        assert_eq!(range.assembled, last);
        assert_eq!(range.packet_span, last);
        assert_eq!(range.block, None);
        assert_eq!(*range.observation, input[0].observation);
    }
    #[test]
    fn private_build_never_grows_past_reserved_fragment_or_piece_count() {
        let empty = SetupProvenanceInput {
            observation: observation(None),
            text_len: 0,
            pieces: &[],
        };
        assert!(matches!(
            build(
                &[empty, empty],
                Plan {
                    fragments: 1,
                    pieces: 0,
                    text_len: 0
                }
            ),
            Err(SetupProvenanceAdmissionError::InconsistentBuild)
        ));
        let zero = Span::new(0, 0, 0).unwrap();
        let source = [SetupSourcePiece {
            packet_span: zero,
            block: None,
        }];
        let row = SetupProvenanceInput {
            observation: observation(Some(zero)),
            text_len: 0,
            pieces: &source,
        };
        assert!(matches!(
            build(
                &[row],
                Plan {
                    fragments: 1,
                    pieces: 0,
                    text_len: 0
                }
            ),
            Err(SetupProvenanceAdmissionError::InconsistentBuild)
        ));
    }
}

#[cfg(test)]
mod count_charge_tests {
    use super::*;

    #[test]
    fn counted_heap_is_only_fragment_and_piece_backing_with_checked_arithmetic() {
        for (fragments, pieces) in [(0, 0), (1, 0), (1, 2), (3, 7)] {
            assert_eq!(
                heap_bytes_for_counts(fragments, pieces),
                Some(
                    fragments * size_of::<SetupProvenanceFragment>()
                        + pieces * size_of::<SetupProvenancePiece>()
                )
            );
        }
        assert!(heap_bytes_for_counts(usize::MAX, 0).is_none());
        assert!(heap_bytes_for_counts(0, usize::MAX).is_none());
        let fragments = usize::MAX / size_of::<SetupProvenanceFragment>();
        let pieces = usize::MAX / size_of::<SetupProvenancePiece>();
        assert!(heap_bytes_for_counts(fragments, 0).is_some());
        assert!(heap_bytes_for_counts(0, pieces).is_some());
        assert!(heap_bytes_for_counts(fragments, pieces).is_none());
        println!("counted provenance pointer_bits={}", usize::BITS);
    }
}
