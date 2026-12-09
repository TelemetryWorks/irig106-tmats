//! Owned TMATS source/items, literal framing and replay; semantic parsing is not implemented.
//!
//! The retired prototype is preserved at the repository's `prototype-0` tag.
//! The required `std` feature is on by default; this is not a `no_std` promise.

#![forbid(unsafe_code)]

/// Library version, shared with the CLI through the workspace manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

mod admission;
mod admitted_ascii_indices;
mod admitted_counter_operands;
mod admitted_counter_union;
mod admitted_counters;
mod admitted_diagnostic_name;
mod admitted_literals;
mod admitted_names;
mod admitted_setup_frames;
mod ascii_indices;
mod ascii_shape;
mod budget;
mod character;
// #287 private raw-domain qualification; no SHA/flex production kernel.
#[cfg_attr(not(test), allow(dead_code))]
mod checksum_domain;
// Private E1 capture is staged until enclosing core-receipt integration.
#[cfg_attr(not(test), allow(dead_code))]
mod core_evidence;
mod core_source;
mod counter_candidates;
mod counter_identity_index;
mod counter_indices;
mod counter_operand_binding;
mod counter_operand_candidates;
mod counter_operand_local;
mod counter_operand_presence;
mod counter_operand_summary;
mod counter_property_items;
mod counter_property_set;
mod counter_union_gaps;
mod counter_union_observations;
mod decimal_local;
mod diagnostic_eof;
mod diagnostic_family;
mod diagnostic_literal;
mod diagnostic_occurrence;
mod diagnostic_parent;
mod diagnostic_parent_prefix;
mod diagnostic_projection;
mod document;
mod document_presence;
mod encoding;
mod findings;
mod framing;
mod index_collisions;
mod index_domain;
mod index_token;
mod literal_name_candidates;
mod name_candidates;
mod name_pattern;
mod owned_setup;
mod owned_setup_fragments;
mod paired_spans;
mod positive_index_gaps;
mod presence_evidence;
mod presence_target;
mod projection;
mod provenanced_setup;
mod qualified_presence;
mod raw_decimal;
mod raw_items;
// Private R2b input guards, without phase/closure authority.
#[cfg_attr(not(test), allow(dead_code))]
mod record_inputs;
// Private frozen-source replay, #290. Remove allowance at public consumer integration.
#[cfg_attr(not(test), allow(dead_code))]
mod replay;
mod scalar_duplicates;
mod sequence_framing;
mod setup_data;
mod setup_join;
// Private context-bound raw setup fields; producer/phase composition follows.
#[cfg_attr(not(test), allow(dead_code))]
mod setup_layout;
mod setup_provenance;
mod setup_sequence;
mod setup_stream;
mod sorted_index_witnesses;
// Private raw source projection; layout/phase producer integration follows R1b.
#[cfg_attr(not(test), allow(dead_code))]
mod source_observation;
mod span;
mod standalone_comments;
// Private diagnostic traversal projection; actual host/closure coupling follows R2.
#[cfg_attr(not(test), allow(dead_code))]
mod traversal_ingress;
mod work_counter;

pub use admission::{AdmissionPhase, DocumentAdmissionError};
pub use admitted_ascii_indices::{
    AdmittedAsciiIndices, AsciiIndexAdmission, AsciiIndicesAdmissionError, ParentSelectionError,
};
pub use admitted_counter_union::{
    AdmittedCounterPropertyUnion, AdmittedScopedCounterUnion, CounterUnionGroup, CounterUnionItem,
    CounterUnionWitness,
};
pub use admitted_counters::{AdmittedCounterIndexCandidates, CounterCandidatesAdmissionError};
pub use admitted_diagnostic_name::{AdmittedDiagnosticName, DiagnosticNameAdmissionError};
pub use admitted_literals::{AdmittedLiteralNameCandidates, LiteralCandidatesAdmissionError};
pub use admitted_names::{
    AdmittedNameCandidates, NameCandidatesAdmissionError, NameCandidatesStorage,
};
pub use ascii_indices::{
    AsciiIndexPosition, AsciiIndexRead, AsciiIndexSlot, AsciiIndexSlots, AsciiIndexValue,
};
pub use ascii_shape::{AsciiNameShape, AsciiNameShapeProbe};
pub use budget::{BudgetEditError, BudgetExhausted, DEFAULT_MANAGED_CAPACITY, ManagedBudget};
pub use character::{
    CharacterFieldKind, CharacterFinding, CharacterFindingKind, CharacterFindings,
};
pub use core_source::CorePacketSource;
pub use counter_candidates::{CounterIndexCandidate, CounterIndexCandidates};
pub use counter_identity_index::{
    AdmittedCounterIdentityIndex, CounterIdentityGroup, CounterIdentityWitness,
};
pub use counter_indices::{
    CounterIndexEvidence, CounterIndexRead, CounterIndexSelection, CounterIndexSelectionError,
};
pub use counter_operand_binding::{CounterOperandBinding, CounterOperandBindingError};
pub use counter_property_items::{
    CounterPropertyAssessment, CounterPropertyItem, CounterPropertyItems,
};
pub use counter_property_set::{CounterPropertySet, CounterPropertySetError};
pub use counter_union_gaps::CounterUnionGap;
pub use counter_union_observations::CounterUnionDomainGroup;
pub use decimal_local::{
    DecimalLocalError, DecimalLocalInvalid, DecimalLocalRead, DecimalLocalRule,
};
pub use diagnostic_eof::DiagnosticEofName;
pub use diagnostic_family::DiagnosticFamilyConstraint;
pub use diagnostic_literal::{
    DiagnosticLiteralCompatibility, DiagnosticLiteralEnd, DiagnosticLiteralError,
    diagnostic_literal_compatibility,
};
pub use diagnostic_occurrence::{
    DiagnosticOccurrenceError, DiagnosticOccurrencePrefix, DiagnosticOccurrenceRelation,
};
pub use diagnostic_parent::{
    DiagnosticParentCompatibility, DiagnosticParentError, diagnostic_parent_compatibility,
};
pub use diagnostic_parent_prefix::{DiagnosticParentPrefixError, DiagnosticParentPrefixRelation};
pub use diagnostic_projection::{DiagnosticNameMatchError, DiagnosticNameProjection};
pub use document::{DocumentStorage, TmatsDocument};
pub use document_presence::{
    DiagnosticPresenceItem, DiagnosticPresenceItems, DiagnosticPresenceQuery,
    DiagnosticPresenceStatus, DiagnosticPresenceSummary,
};
pub use encoding::{NonAsciiFinding, NonAsciiFindings, UnsupportedEncodingMarker};
pub use findings::{FramingFinding, FramingFindingKind, FramingFindings};
pub use framing::{FramedRegion, FramedRegions};
pub use index_collisions::{IndexSpellingCollision, IndexSpellingCollisions};
pub use index_domain::{
    IndexCardinalityComparison, IndexDomainGroup, IndexDomainRelation, IndexDomainRequestError,
};
pub use index_token::{IndexToken, NoncanonicalIndexFinding};
pub use literal_name_candidates::{
    LiteralNameCandidate, LiteralNameCandidates, LiteralNameQueryError,
};
pub use name_candidates::{
    BoundNameCandidates, ExactNameCandidates, KeyPatternMismatch, NameBindingError, NameCandidate,
    NameCandidates,
};
pub use name_pattern::{
    IndexSpellingRelation, NameCaptureAdmissionError, NameCaptureStorage, NameIndexStorage,
    NameMatch, NameMatchError, NamePartPattern, NamePattern, NameSegment,
};
pub use owned_setup::{OwnedSetupFragment, SetupFragmentAdmissionError, SetupFragmentStorage};
pub use owned_setup_fragments::{OwnedSetupFragments, SetupFragmentsAdmissionError};
pub use paired_spans::{PairedDataSpans, SpanListAdmissionError};
pub use positive_index_gaps::PositiveIndexGap;
pub use presence_evidence::{DiagnosticPresenceError, DiagnosticPresenceEvidence};
pub use projection::{ByteProjection, ProjectionError};
pub use provenanced_setup::{ProvenancedSetupAdmissionError, ProvenancedSetupFragment};
pub use sequence_framing::{SetupFramedRegions, SetupFramingError};
// Record-gated predicates; raw diagnostic booleans remain explicitly labelled.
pub use qualified_presence::{
    AmbiguityAcceptanceLabel, PresenceAccess, PresenceRecordEvidence, PresenceTextBoundary,
    QualifiedPresence, QualifiedPresenceStatus, RecordAmbiguity, RecordCompleteness,
};

pub use raw_decimal::{
    DecimalMembershipError, DecimalMembershipVerdict, DecimalNoTokenEvidence, DecimalNoTokenReason,
    DecimalNoTokenReasonKind, DecimalRange, DecimalRangeError, DecimalRangeVerdict,
    DecimalRepresentation, DecimalSyntax, DecimalTokenError, NoncanonicalDecimalWarning,
    RawDecimalRead, RawDecimalToken,
};
pub use raw_items::{Group, RawItem, RawItems};
pub use scalar_duplicates::{
    DefinitionCardinality, ScalarDuplicate, ScalarDuplicateRefusal, ScalarDuplicates,
};
pub use setup_data::{Format1Data, Format1DataError};
pub use setup_join::{
    SetupJoinCheck, SetupJoinContext, SetupJoinFields, SetupJoinPredicates, SetupJoinVerdict,
    check_setup_join,
};
pub use setup_provenance::{
    SetupMappedRange, SetupMappedRanges, SetupProvenance, SetupProvenanceAdmissionError,
    SetupProvenanceFragment, SetupProvenanceInput, SetupProvenancePiece, SetupProvenanceRangeError,
    SetupSourcePiece,
};
pub use setup_sequence::mapped::public::{
    CoreSetupCandidate, SetupCandidateAdmissionError, SetupCandidateReceipt, SetupCandidateWitness,
    SetupLossClass, SetupSummary, SetupSummaryClass, SetupSummaryCounter, SetupTextReceiptSummary,
};

pub use setup_sequence::{
    OwnedSetupSequence, SetupSequenceAdoption, SetupSequenceAdoptionError,
    SetupSequenceMappedRanges, SetupTextBytes, SetupTextRangeError, SetupTextRanges,
    SetupTextSource,
};
pub use setup_stream::{
    SetupJoinScope, SetupPacketObservation, SetupPacketOrigin, SetupStream,
    SetupStreamAdmissionError, SetupStreamEvent, SetupStreamEventKind,
};
pub use sorted_index_witnesses::{IndexWitnessOrderError, ObservedIndexGap, SortedIndexWitnesses};
pub use span::Span;
pub use standalone_comments::{StandaloneCommentEntry, StandaloneComments};

/// Compare byte sequences by ASCII letter case only (L3-READ-008).
///
/// IRIG 106-24R1 Chapter 9 section 9.4.2, p. 9-2 specifies case-insensitive
/// alphanumeric data; L1-READ-004 limits the comparison to ASCII. This maps
/// `a..=z` to `A..=Z` for equality and leaves every other byte unchanged.
/// It does not trim, omit controls, decode, validate or mutate either input.
/// Callers supply already identified sequences; equality does not establish
/// a usable name/value, link, numeric identity or record qualification.
pub fn eq_ascii_case_insensitive(left: &[u8], right: &[u8]) -> bool {
    left.eq_ignore_ascii_case(right)
}

pub use counter_operand_candidates::{
    CounterOperandCandidate, CounterOperandNameEvidence, CounterOperandNameRead,
    CounterOperandNameRelation, CounterOperandSourceError,
};

pub use admitted_counter_operands::{
    AdmittedCounterOperandCandidates, CounterOperandAdmissionError,
};

pub use counter_operand_local::{CounterOperandLocalError, CounterOperandLocalRead};

pub use counter_operand_presence::{CounterOperandPresenceError, CounterOperandPresenceItem};

pub use counter_operand_summary::{
    CounterOperandDiagnosticCounts, CounterOperandDiagnosticSummary, CounterOperandObservation,
    CounterOperandSummaryError,
};

pub use admitted_setup_frames::{AdmittedSetupFrames, SetupFramedItem, SetupFramesAdmissionError};

// Executable R3b D1 design oracle only; no source-bound append implementation.
#[cfg(test)]
mod suffix_framing_design_tests;

// Concrete R3b storage interface; shared framed transaction integration follows review.
#[cfg_attr(not(test), allow(dead_code))]
mod paged_slots;

// Accepted trust C local readings; phase transitions require their own reviewed storage.
#[cfg_attr(not(test), allow(dead_code))]
mod phase_trust;
// Private borrowed delivery fence; actual dynamic host follows R2d-b/c.
#[cfg_attr(not(test), allow(dead_code))]
mod producer_delivery;

// Logical design model only; not a producer or production work/allocator oracle.
#[cfg(test)]
mod producer_index_design_tests;

// Private storage only; P inheritance/source/recipient integration remain gated.
#[cfg_attr(not(test), allow(dead_code))]
mod active_index;

// Recipient interval design oracle only; no P/source/role-31 producer proof.
#[cfg(test)]
mod recipient_design_tests;

#[doc = include_str!("setup_sequence/mapped/phase/paged/host/rustdoc.md")]
pub mod core_host {
    pub use crate::setup_sequence::mapped::phase::paged::host::*;
}
