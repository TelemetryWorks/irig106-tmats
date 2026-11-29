//! Owner Q5 literal raw-name lookup; no registry or private-name grammar.
use crate::{
    ByteProjection, ProjectionError, RawItem, RawItems, Span, TmatsDocument,
    UnsupportedEncodingMarker,
};
use std::{
    fmt,
    iter::{Enumerate, FusedIterator},
};

/// Refusal before iteration, with document/query context kept distinct.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LiteralNameQueryError {
    DocumentEncodingMarker(UnsupportedEncodingMarker),
    /// Locations refer to the original query bytes, not document coordinates.
    Query(ProjectionError),
}

/// Original raw item and its literal-match status, not a typed field/key.
/// A projection error is a scan diagnostic, not evidence about the query's value.
pub struct LiteralNameCandidate<'a> {
    ordinal: usize,
    item: RawItem<'a>,
    status: Result<(), ProjectionError>,
}
impl<'a> LiteralNameCandidate<'a> {
    /// Zero-based physical region ordinal, local to this immutable document.
    pub fn physical_ordinal(&self) -> usize {
        self.ordinal
    }
    pub fn raw_item(&self) -> &RawItem<'a> {
        &self.item
    }
    /// Success means literal-name agreement only, not validity/uniqueness.
    pub fn match_status(&self) -> Result<(), ProjectionError> {
        self.status
    }
}
impl fmt::Debug for LiteralNameCandidate<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LiteralNameCandidate")
            .field("physical_ordinal", &self.ordinal)
            .field("raw_span", &self.item.region().raw_span())
            .field("matched", &self.status.is_ok())
            .finish_non_exhaustive()
    }
}

/// Lazy literal-name matches and observable name-projection failures.
/// Borrows document/query; allocates and collects nothing. No source repair,
/// scalar resolution, semantic absence/default or record-qualification claim.
pub struct LiteralNameCandidates<'d, 'q> {
    document: &'d TmatsDocument,
    items: Enumerate<RawItems<'d>>,
    query: ByteProjection<'q>,
}
impl TmatsDocument {
    /// Owner Q5 / ADR-0038: retrieve raw items for any literal name.
    ///
    /// No registry, group/path split, definition or private index grammar is
    /// required. Compare the entire INT-036 projected name ASCII case-
    /// insensitively (106-24R1 Ch9 section 9.4.2 p. 9-2), preserving internal
    /// SP and every digit spelling. No index canonicalization occurs; use the
    /// explicit-pattern canonical-key filter for interpreted INT-038 identity.
    /// '*' is literal in this API, never a wildcard/regex/CLI escape rule.
    ///
    /// INT-037 document/query refusals are observable before iteration. Name
    /// projection failures remain located entries, including foreign visible
    /// groups. They do not imply the requested value is invalid. Values never
    /// filter candidates; all originals/duplicates and physical order remain.
    /// Empty framed names are retrievable diagnostically without being valid
    /// code names; raw-only suffixes and missing-colon regions gain no name.
    ///
    /// Raw access does not authorize semantic/governing use under INT-031 or
    /// upgrade record/field qualification. Matching/exhaustion does not prove
    /// absence, apply defaults or resolve links. Raw bytes/findings stay intact.
    pub fn literal_name_candidates<'d, 'q>(
        &'d self,
        query: &'q [u8],
    ) -> Result<LiteralNameCandidates<'d, 'q>, LiteralNameQueryError> {
        self.check_leading_encoding_marker()
            .map_err(LiteralNameQueryError::DocumentEncodingMarker)?;
        let span = Span::new(0, query.len(), query.len())
            .ok_or(LiteralNameQueryError::Query(ProjectionError::OutOfBounds))?;
        let query = ByteProjection::new(query, span, true).map_err(LiteralNameQueryError::Query)?;
        Ok(LiteralNameCandidates {
            document: self,
            items: self.raw_items().enumerate(),
            query,
        })
    }
}
impl<'d> Iterator for LiteralNameCandidates<'d, '_> {
    type Item = LiteralNameCandidate<'d>;
    fn next(&mut self) -> Option<Self::Item> {
        for (ordinal, item) in self.items.by_ref() {
            let Some(span) = item.region().code_name_span() else {
                continue;
            };
            let status = match self.document.code_name_projection(span) {
                Ok(name) => {
                    if !name
                        .located_bytes()
                        .map(|(_, b)| b.to_ascii_uppercase())
                        .eq(self
                            .query
                            .located_bytes()
                            .map(|(_, b)| b.to_ascii_uppercase()))
                    {
                        continue;
                    }
                    Ok(())
                }
                Err(error) => Err(error),
            };
            return Some(LiteralNameCandidate {
                ordinal,
                item,
                status,
            });
        }
        None
    }
}
impl FusedIterator for LiteralNameCandidates<'_, '_> {}
impl fmt::Debug for LiteralNameCandidates<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LiteralNameCandidates")
            .finish_non_exhaustive()
    }
}
