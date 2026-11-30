//! INT-039 ordered standalone COMMENT, reusing the reviewed raw literal scan.
use crate::{
    DefinitionCardinality, LiteralNameCandidate, LiteralNameCandidates, LiteralNameQueryError,
    ProjectionError, RawItem, TmatsDocument,
};
use std::{fmt, iter::FusedIterator};

/// Original COMMENT match OR a located unprojectable-name scan diagnostic.
/// It has no structural key/scalar-proof conversion or semantic value state.
/// Errors do not assert that the item was COMMENT or that its value is invalid.
pub struct StandaloneCommentEntry<'d> {
    candidate: LiteralNameCandidate<'d>,
}
impl<'d> StandaloneCommentEntry<'d> {
    pub fn physical_ordinal(&self) -> usize {
        self.candidate.physical_ordinal()
    }
    pub fn raw_item(&self) -> &RawItem<'d> {
        self.candidate.raw_item()
    }
    /// Ok means whole projected COMMENT recognition only; values stay raw.
    pub fn recognition_status(&self) -> Result<(), ProjectionError> {
        self.candidate.match_status()
    }
}
/// Independent fused traversal in physical order. Repeats are collection members,
/// never scalar duplicates. Source/item retention belongs to the original document.
pub struct StandaloneComments<'d> {
    inner: LiteralNameCandidates<'d, 'static>,
}
impl StandaloneComments<'_> {
    /// Cardinality of the recognized COMMENT target, NOT of failed-name entries.
    pub fn cardinality(&self) -> DefinitionCardinality {
        DefinitionCardinality::OrderedCollection
    }
}
impl TmatsDocument {
    /// Standalone COMMENT: 106-24R1 Ch9 §9.4.2 pp.9-2–3; INT-039's approved
    /// ordered-collection policy. Entire projected ASCII-insensitive name only;
    /// group COM fields stay separate scalar slots under reviewed metadata.
    /// All raw values, equal repeats, empty values and source order survive.
    ///
    /// Reuses the literal scan's INT-036/037 guards. A document marker refuses
    /// before any result, including empty/raw-only text. Per-name failures stay
    /// located entries (including foreign visible groups) and traversal continues.
    /// Missing-colon/EOF regions gain no name. No path splitting or repair.
    ///
    /// Borrowing-only, no allocation/ledger mutation/source copy or decoding.
    /// Retained controls/backing need host aggregate accounting. Exhaustion does
    /// not prove absence/completeness/uniqueness or qualify a record; no scalar
    /// winner/default, effective value, ambiguity update or registry activation.
    pub fn standalone_comments(&self) -> Result<StandaloneComments<'_>, LiteralNameQueryError> {
        Ok(StandaloneComments {
            inner: self.literal_name_candidates(b"COMMENT")?,
        })
    }
}
impl<'d> Iterator for StandaloneComments<'d> {
    type Item = StandaloneCommentEntry<'d>;
    fn next(&mut self) -> Option<Self::Item> {
        self.inner
            .next()
            .map(|candidate| StandaloneCommentEntry { candidate })
    }
}
impl FusedIterator for StandaloneComments<'_> {}
impl fmt::Debug for StandaloneComments<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StandaloneComments")
            .field("cardinality", &self.cardinality())
            .finish_non_exhaustive()
    }
}
impl fmt::Debug for StandaloneCommentEntry<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StandaloneCommentEntry")
            .field("physical_ordinal", &self.physical_ordinal())
            .field("raw_span", &self.raw_item().region().raw_span())
            .field("recognized", &self.recognition_status().is_ok())
            .finish_non_exhaustive()
    }
}
