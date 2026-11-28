//! Owned source storage and literal framing, without interpretation results.

use std::collections::TryReserveError;

use crate::encoding::leading_marker;
use crate::{FramedRegions, FramingFindings, Span, UnsupportedEncodingMarker};

/// Owns the original source bytes without borrowing the caller's input.
///
/// The current constructor only retains source; it does not parse attributes,
/// validate encoding, classify record completeness or establish a usable setup.
/// Literal framing is available separately; findings, items and interpreted
/// views will be introduced in their reviewed slices.
#[derive(Debug)]
pub struct TmatsDocument {
    source: Vec<u8>,
}

impl TmatsDocument {
    /// Copy caller bytes into one private source buffer using fallible allocation.
    ///
    /// This is a source-storage constructor, not a parse or validation result.
    /// Allocation failure leaves the caller's bytes untouched. No resource cap
    /// or whole-parser memory bound is implied by successful reservation.
    pub fn copy_source(source: &[u8]) -> Result<Self, TryReserveError> {
        let mut owned = Vec::new();
        owned.try_reserve_exact(source.len())?;
        owned.extend_from_slice(source);
        Ok(Self { source: owned })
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

    /// Reject a recognized unsupported marker at original text offset zero.
    ///
    /// `Err` is a located INT-037 guard for future semantic access; raw bytes,
    /// framing and replay stay available. `Ok` means only that no listed prefix
    /// matched, not that bytes are ASCII, valid, decoded or usable TMATS.
    /// Offset zero is the first supplied text byte, after caller assembly/CSDW
    /// removal if this is recording text. No padding is skipped, no encoding
    /// is guessed and no bytes are stripped or transcoded. Field qualification,
    /// marker-aware projection and semantic lookup are not implemented yet.
    pub fn check_leading_encoding_marker(&self) -> Result<(), UnsupportedEncodingMarker> {
        match leading_marker(&self.source) {
            Some(marker) => Err(marker),
            None => Ok(()),
        }
    }

    /// Traverse located framing findings without changing source or regions.
    ///
    /// Findings are typed library data, not rendered text/JSON. Character and
    /// name validity, encoding markers and semantic/record qualification remain
    /// separate; no finding or lack of findings establishes a usable setup.
    pub fn framing_findings(&self) -> FramingFindings<'_> {
        FramingFindings::new(&self.source)
    }

    /// Replay all original bytes to the caller's writer without interpretation.
    ///
    /// Success means `Write::write_all` accepted the full sequence. Partial
    /// acceptance is handled by that contract; terminal errors are returned
    /// without rolling back accepted bytes or changing this source. This does
    /// not flush, select a destination or claim validation/completeness.
    ///
    /// `Interrupted` errors follow std `write_all`: transient interruptions are
    /// retried, and a perpetually interrupted writer can retry without bound.
    /// L3-WRT-007's no-unbounded-retry clause is not yet satisfied. Its policy
    /// (a consecutive-interruption bound or terminal interruption) is deferred
    /// to the reviewed L3-WRT-007/008 slice; no policy is selected here.
    pub fn write_to(&self, writer: &mut dyn std::io::Write) -> std::io::Result<()> {
        writer.write_all(&self.source)
    }
}
