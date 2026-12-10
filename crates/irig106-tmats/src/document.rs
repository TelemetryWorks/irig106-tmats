//! Owned source, literal framing and raw-backed projection primitives.

use std::collections::TryReserveError;

use crate::encoding::leading_marker;
use crate::{
    ByteProjection, CharacterFindings, FramedRegion, FramedRegions, FramingFindings, IndexToken,
    NonAsciiFindings, ProjectionError, RawItems, Span, UnsupportedEncodingMarker,
};

/// Known document-owned vector capacities, not an allocator/RSS budget.
///
/// This snapshot excludes allocator headers/rounding, caller input, borrowed
/// core blocks, assembler runs/provenance/snapshots and error-path state.
/// Those domains require the reviewed aggregate model before a hard-bound claim.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DocumentStorage {
    source_len: usize,
    source_capacity: usize,
    region_count: usize,
    region_capacity: usize,
}
impl DocumentStorage {
    pub fn source_len(self) -> usize {
        self.source_len
    }
    pub fn source_capacity(self) -> usize {
        self.source_capacity
    }
    pub fn region_count(self) -> usize {
        self.region_count
    }
    pub fn region_capacity(self) -> usize {
        self.region_capacity
    }
    pub fn region_capacity_bytes(self) -> Option<usize> {
        self.region_capacity
            .checked_mul(std::mem::size_of::<FramedRegion>())
    }
    pub fn vector_capacity_bytes(self) -> Option<usize> {
        self.source_capacity
            .checked_add(self.region_capacity_bytes()?)
    }
    pub fn inline_document_bytes(self) -> usize {
        std::mem::size_of::<TmatsDocument>()
    }
    /// Document admission charge: both vector capacities plus inline headers.
    /// Excludes allocator-private overhead and the aggregate owner's other state.
    pub fn managed_document_bytes(self) -> Option<usize> {
        self.vector_capacity_bytes()?
            .checked_add(self.inline_document_bytes())
    }
}

/// Owns the original source bytes without borrowing the caller's input.
///
/// The constructor retains one source buffer and ordered literal frame spans.
/// It does not interpret names/values, validate encoding, classify record
/// completeness, select definitions or establish a usable setup. Derived keys
/// and indexes do not replace the immutable physical item sequence.
/// Debug prints only source length/region count; it is not raw display.
pub struct TmatsDocument {
    source: Vec<u8>,
    items: Vec<FramedRegion>,
}

impl TmatsDocument {
    /// Copy caller bytes once and retain literal item spans, fallibly.
    ///
    /// One source buffer owns all bytes; separate metadata stores every INT-035
    /// physical region in order, including malformed/layout/EOF material.
    /// Source/metadata allocation failure leaves caller bytes untouched. This
    /// is not semantic parsing/validation; no resource cap or whole-parser
    /// memory bound is implied by successful reservation.
    pub fn copy_source(source: &[u8]) -> Result<Self, TryReserveError> {
        let count = FramedRegions::new(source).count();
        Self::copy_source_counted(source, count)
    }

    // Both callers count the same immutable input before any allocation. The
    // exact metadata reservation cannot be sized from an untrusted TMATS count.
    pub(crate) fn copy_source_counted(
        source: &[u8],
        count: usize,
    ) -> Result<Self, TryReserveError> {
        let mut owned = Vec::new();
        owned.try_reserve_exact(source.len())?;
        owned.extend_from_slice(source);
        let mut items = Vec::new();
        items.try_reserve_exact(count)?;
        items.extend(FramedRegions::new(&owned));
        Ok(Self {
            source: owned,
            items,
        })
    }

    /// Observe actual retained capacities without claiming a memory limit.
    ///
    /// Includes metadata capacity, not just source length. admit_source charges
    /// these document capacities plus inline headers; this inventory alone does
    /// not prove full aggregate ownership accounting or a process heap bound.
    pub fn storage_inventory(&self) -> DocumentStorage {
        DocumentStorage {
            source_len: self.source.len(),
            source_capacity: self.source.capacity(),
            region_count: self.items.len(),
            region_capacity: self.items.capacity(),
        }
    }

    /// Borrow all original bytes without mutable source access or decoding.
    pub fn source_bytes(&self) -> &[u8] {
        &self.source
    }

    /// Borrow a raw range from this source, rejecting out-of-bounds descriptors.
    ///
    /// A span identifies coordinates only, not an item, document or revision.
    pub fn raw_bytes(&self, span: Span) -> Option<&[u8]> {
        span.get(&self.source)
    }

    /// Traverse literal raw regions without findings or semantic interpretation.
    ///
    /// This is not a parse/validation result or a semantic lookup. It retains
    /// malformed/empty regions and EOF suffixes; it does not classify layout,
    /// decode, apply edition rules or establish a usable setup record.
    pub fn framed_regions(&self) -> FramedRegions<'_> {
        FramedRegions::new(&self.source)
    }

    /// Borrow raw physical item/field views without recognition or lookup.
    ///
    /// This preserves literal input order/multiplicity and raw-only material.
    /// Display decoding is available only through explicitly named requests;
    /// it cannot validate a field, remove findings or qualify record use.
    /// This borrows the retained item-span sequence without rescanning source
    /// or allocating. It constructs no derived keys, registry index or item IDs.
    pub fn raw_items(&self) -> RawItems<'_> {
        RawItems::new(&self.source, &self.items)
    }

    /// Reject a recognized unsupported marker at original text offset zero.
    ///
    /// `Err` is a located INT-037 guard for future semantic access; raw bytes,
    /// framing and replay stay available. `Ok` means only that no listed prefix
    /// matched, not that bytes are ASCII, valid, decoded or usable TMATS.
    /// Offset zero is the first supplied text byte, after caller assembly/CSDW
    /// removal if this is recording text. No padding is skipped, no encoding
    /// is guessed and no bytes are stripped or transcoded. Field qualification,
    /// semantic lookup and complete field qualification are not implemented yet.
    pub fn check_leading_encoding_marker(&self) -> Result<(), UnsupportedEncodingMarker> {
        match leading_marker(&self.source) {
            Some(marker) => Err(marker),
            None => Ok(()),
        }
    }

    /// Project a caller-selected raw name range, retaining source coordinates.
    ///
    /// Omit INT-036 controls, trim only edge SP, and retain internal SP/case.
    /// This is a text primitive, not name recognition or semantic lookup;
    /// ranges carry no document/item identity. Marker/high-byte guards run
    /// before projection. Character findings are available separately; no semantic validity is implied.
    pub fn code_name_projection(&self, span: Span) -> Result<ByteProjection<'_>, ProjectionError> {
        ByteProjection::new(&self.source, span, true)
    }

    /// Project general text bytes, omitting controls but retaining every SP.
    ///
    /// This does not parse or qualify field/record meaning, emit character
    /// findings itself or implement display rendering. Do not use it to repair numeric
    /// values/codes: INT-055 checks their RAW bytes, never this projection.
    pub fn text_value_projection(&self, span: Span) -> Result<ByteProjection<'_>, ProjectionError> {
        ByteProjection::new(&self.source, span, false)
    }

    /// Read a caller-selected index token, not a numeric field value or full key.
    ///
    /// INT-038: require nonempty ASCII digits after INT-036 control omission,
    /// retain raw bytes/offsets and compare/hash canonical decimal strings.
    /// All ordinary blanks reject; no token-edge trimming, integer conversion
    /// or index-sized allocation is performed. INT-037 guards and actual source
    /// bounds are checked before interpretation. Ok(None) means no digit token,
    /// not an effective-field state or permission to repair a name.
    ///
    /// The caller must identify an index position from a reviewed pattern;
    /// this primitive does not discover positions, collect findings, qualify a
    /// record/key or implement INT-055's raw-byte numeric field rules. The token
    /// offers an explicit spelling-notice request and optional checked u64
    /// conversion, separate from its canonical-string equality/hash.
    pub fn index_token(&self, span: Span) -> Result<Option<IndexToken<'_>>, ProjectionError> {
        IndexToken::new(&self.source, span)
    }

    /// Traverse located framing findings without changing source or regions.
    ///
    /// Findings are typed library data, not rendered text/JSON. Character and
    /// name validity, encoding markers and semantic/record qualification remain
    /// separate; no finding or lack of findings establishes a usable setup.
    pub fn framing_findings(&self) -> FramingFindings<'_> {
        FramingFindings::new(&self.source)
    }

    /// Locate every high-byte run outside the recognized leading-marker prefix.
    ///
    /// All original bytes remain, including malformed/non-field material.
    /// This does not decode, choose a severity or implement effective-field
    /// Invalid results. Affected projections remain refused by their guards;
    /// unaffected raw data stays available. It establishes no usable record.
    pub fn non_ascii_findings(&self) -> NonAsciiFindings<'_> {
        NonAsciiFindings::new(&self.source)
    }

    /// Inspect raw candidate name/value fields for INT-036 information notices.
    ///
    /// All exact internal-omission/NUL runs remain located even if projection
    /// refuses. This performs no decoding or qualification, chooses no report
    /// ordering/wire codes and does not turn raw-only suffixes into fields.
    pub fn character_findings(&self) -> CharacterFindings<'_> {
        CharacterFindings::new(&self.source)
    }

    /// Replay all original bytes to the caller's writer without interpretation.
    ///
    /// Success means the writer accepted the entire original byte sequence.
    /// Legal short writes continue with the remaining bytes in order. The first
    /// error, including `Interrupted` or `WouldBlock`, is returned unchanged;
    /// this method does not retry errors or use `Write::write_all`.
    ///
    /// Callers own retry. An error does not roll back bytes already accepted by
    /// the sink or change this document or its findings. A new call starts at
    /// byte zero, so retrying into a partly written sink can duplicate its prefix.
    /// No flush, destination choice or validation/completeness claim is made.
    ///
    /// Empty sources never call the writer. Zero progress on a nonempty slice
    /// returns `WriteZero`; an over-reported count returns `InvalidData`.
    pub fn write_to(&self, writer: &mut dyn std::io::Write) -> std::io::Result<()> {
        let mut remaining = self.source.as_slice();
        while !remaining.is_empty() {
            let written = writer.write(remaining)?;
            if written == 0 {
                return Err(std::io::ErrorKind::WriteZero.into());
            }
            if written > remaining.len() {
                return Err(std::io::ErrorKind::InvalidData.into());
            }
            remaining = &remaining[written..];
        }
        Ok(())
    }
}

#[cfg(test)]
mod storage_tests {
    use super::{DocumentStorage, FramedRegion};

    #[test]
    fn inventory_arithmetic_uses_capacity_and_reports_overflow() {
        // Synthetic quantities test arithmetic only, not allocator accuracy.
        let usage = DocumentStorage {
            source_len: 1,
            source_capacity: 7,
            region_count: 1,
            region_capacity: 3,
        };
        let metadata = 3 * std::mem::size_of::<FramedRegion>();
        assert_eq!(usage.region_capacity_bytes(), Some(metadata));
        assert_eq!(usage.vector_capacity_bytes(), Some(7 + metadata));
        let overflow = DocumentStorage {
            region_capacity: usize::MAX,
            ..usage
        };
        assert_eq!(overflow.region_capacity_bytes(), None);
        assert_eq!(overflow.vector_capacity_bytes(), None);
        let overflow = DocumentStorage {
            source_capacity: usize::MAX,
            ..usage
        };
        assert_eq!(overflow.vector_capacity_bytes(), None);
        let inline_overflow = DocumentStorage {
            source_capacity: usize::MAX,
            region_count: 0,
            region_capacity: 0,
            ..usage
        };
        assert_eq!(inline_overflow.vector_capacity_bytes(), Some(usize::MAX));
        assert_eq!(inline_overflow.managed_document_bytes(), None);
    }
}

#[cfg(test)]
mod admission_tests {
    use super::*;
    use crate::admission::admit_with_builder;
    use crate::{AdmissionPhase, DocumentAdmissionError, ManagedBudget};
    use std::cell::Cell;
    use std::mem::size_of;

    #[test]
    fn preflight_refusal_never_invokes_the_builder() {
        let called = Cell::new(false);
        let mut budget = ManagedBudget::new(1);
        budget.try_add(1).unwrap();
        let result = admit_with_builder(b";", &mut budget, |source, count| {
            called.set(true);
            TmatsDocument::copy_source_counted(source, count)
        });
        assert!(matches!(
            result,
            Err(DocumentAdmissionError::BudgetExhausted {
                phase: AdmissionPhase::Preflight,
                ..
            })
        ));
        assert!(!called.get());
        assert_eq!((budget.limit(), budget.charged()), (1, 1));
    }

    #[test]
    fn deterministic_allocation_failure_rolls_back_the_reserved_charge() {
        let mut budget = ManagedBudget::new(4096);
        budget.try_add(7).unwrap();
        let error = Vec::<u8>::new().try_reserve(usize::MAX).unwrap_err();
        let result = admit_with_builder(b"X:v;", &mut budget, |_, _| Err(error));
        assert!(matches!(result, Err(DocumentAdmissionError::Allocation(_))));
        assert_eq!((budget.limit(), budget.charged()), (4096, 7));
    }

    #[test]
    fn excess_actual_source_or_metadata_capacity_refuses_and_restores_prior_state() {
        let planned = 4 + size_of::<FramedRegion>() + size_of::<TmatsDocument>();
        for extra_source in [true, false] {
            let mut budget = ManagedBudget::new(7 + planned);
            budget.try_add(7).unwrap();
            let actual = Cell::new(0);
            let result = admit_with_builder(b"X:v;", &mut budget, |source, count| {
                let mut document = TmatsDocument::copy_source_counted(source, count)?;
                if extra_source {
                    document.source.try_reserve_exact(64)?;
                } else {
                    document.items.try_reserve_exact(4)?;
                }
                actual.set(
                    document.source.capacity()
                        + document.items.capacity() * size_of::<FramedRegion>()
                        + size_of::<TmatsDocument>(),
                );
                Ok(document)
            });
            match result.unwrap_err() {
                DocumentAdmissionError::BudgetExhausted {
                    phase,
                    charged,
                    requested,
                    ..
                } => {
                    assert_eq!(phase, AdmissionPhase::ActualCapacity);
                    assert_eq!((charged, requested), (7, Some(actual.get())));
                }
                other => panic!("unexpected failure: {other:?}"),
            }
            assert!(actual.get() > planned);
            assert_eq!((budget.limit(), budget.charged()), (7 + planned, 7));
            budget.try_set_limit(4096).unwrap();
            let retry = TmatsDocument::admit_source(b"X:v;", &mut budget).unwrap();
            assert_eq!(
                budget.charged(),
                7 + retry.storage_inventory().managed_document_bytes().unwrap()
            );
            assert_eq!(retry.source_bytes(), b"X:v;");
        }
    }

    #[test]
    fn successful_reconciliation_charges_actual_capacity_not_estimates_or_twice() {
        let mut budget = ManagedBudget::new(4096);
        budget.try_add(7).unwrap();
        let actual = Cell::new(0);
        let document = admit_with_builder(b"X:v;", &mut budget, |source, count| {
            let mut document = TmatsDocument::copy_source_counted(source, count)?;
            document.source.try_reserve_exact(64)?;
            document.items.try_reserve_exact(4)?;
            actual.set(
                document.source.capacity()
                    + document.items.capacity() * size_of::<FramedRegion>()
                    + size_of::<TmatsDocument>(),
            );
            Ok(document)
        })
        .unwrap();
        assert_eq!(budget.charged(), 7 + actual.get());
        assert_eq!(
            document.storage_inventory().managed_document_bytes(),
            Some(actual.get())
        );
        drop(document);
        assert_eq!(budget.charged(), 7 + actual.get());
        budget.try_release(actual.get()).unwrap();
        assert_eq!(budget.charged(), 7);
    }
}

impl std::fmt::Debug for TmatsDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TmatsDocument")
            .field("source_len", &self.source.len())
            .field("region_count", &self.items.len())
            .finish_non_exhaustive()
    }
}
