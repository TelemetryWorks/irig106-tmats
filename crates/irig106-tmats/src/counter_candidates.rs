//! Complete physical counter evidence access, not membership/coverage evaluation.
use crate::{
    AsciiNameShape, CounterIndexRead, CounterIndexSelection, CounterIndexSelectionError,
    DiagnosticParentPrefixError, DiagnosticParentPrefixRelation, IndexToken, ProjectionError,
    RawItem, RawItems, TmatsDocument,
};
use std::{
    fmt,
    iter::{Enumerate, FusedIterator},
};

/// One actual physical region and every available selector/prefix result.
/// No branch certifies member identity, usable counter, record or coverage.
/// Parent-prefix None means no prefix assessment was needed/performed, not
/// unrelatedness or absence: the selector Result must also be inspected.
pub struct CounterIndexCandidate<'d, 'm> {
    ordinal: usize,
    item: RawItem<'d>,
    read: Result<CounterIndexRead<'d, 'm>, CounterIndexSelectionError>,
    prefix: Result<Option<DiagnosticParentPrefixRelation>, DiagnosticParentPrefixError>,
}
impl<'d, 'm> CounterIndexCandidate<'d, 'm> {
    // Synthetic defensive refusal only; production always retains the fresh read.
    #[cfg(test)]
    pub(crate) fn with_test_read_error(mut self, error: CounterIndexSelectionError) -> Self {
        self.read = Err(error);
        self
    }
    /// Document-local physical ordinal including empty/layout/raw-only regions.
    /// Not a global item, revision or same-record identity proof.
    pub fn physical_ordinal(&self) -> usize {
        self.ordinal
    }
    pub fn raw_item(&self) -> &RawItem<'d> {
        &self.item
    }
    /// Original fresh selector result, including every unaligned/error outcome.
    pub fn read(&self) -> Result<&CounterIndexRead<'d, 'm>, &CounterIndexSelectionError> {
        self.read.as_ref()
    }
    /// Negative-only prefix evidence for wrong-arity/damaged framed names.
    /// NoContradiction is unfinished, not compatible/cannot-evaluate/coverage.
    /// EOF/no-name never gains a counter prefix and no proof fabricates slots.
    pub fn prefix_constraint(
        &self,
    ) -> Result<Option<DiagnosticParentPrefixRelation>, &DiagnosticParentPrefixError> {
        self.prefix.as_ref().copied()
    }
}
impl fmt::Debug for CounterIndexCandidate<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterIndexCandidate")
            .field("physical_ordinal", &self.ordinal)
            .field("raw_span", &self.item.region().raw_span())
            .field("read_ok", &self.read.is_ok())
            .finish_non_exhaustive()
    }
}

/// Lazy source-ordered access to EVERY region; no filtering, collection or sorting.
/// Fixed borrowed control only; caller-retained source/query/role metadata and
/// collected candidates require aggregate accounting. This is not a registry or
/// rule-bound readiness/coverage result, nor a managed collection admission.
pub struct CounterIndexCandidates<'d, 'p, 'm, 'q> {
    items: Enumerate<RawItems<'d>>,
    selection: CounterIndexSelection<'p, 'm>,
    requested: &'q [&'q IndexToken<'q>],
}
impl TmatsDocument {
    /// Scan all physical counter-position evidence in this immutable document.
    /// Marker then query arity refuse BEFORE empty/no-name success. Query tokens
    /// provide identity only, not evidence or eligibility imported from a record.
    /// Keep every original item, duplicate, selector error and unaligned probe;
    /// proved negative prefix exclusions accompany framed wrong-shape/damage.
    /// No values are decoded/selected, EOF is never a member/prefix and no input
    /// or ledger is mutated. No allocation or payload copy. Work follows actual
    /// names and selected parent entries, not numeric magnitude/declared arity.
    /// Exhaustion never proves complete membership, pass or semantic absence.
    pub fn counter_index_candidates<'d, 'p, 'm, 'q>(
        &'d self,
        selection: CounterIndexSelection<'p, 'm>,
        requested: &'q [&'q IndexToken<'q>],
    ) -> Result<CounterIndexCandidates<'d, 'p, 'm, 'q>, CounterIndexSelectionError> {
        self.check_leading_encoding_marker().map_err(|marker| {
            CounterIndexSelectionError::Projection(ProjectionError::UnsupportedLeadingMarker(
                marker,
            ))
        })?;
        selection.validate_parent_arity(requested.len())?;
        Ok(CounterIndexCandidates {
            items: self.raw_items().enumerate(),
            selection,
            requested,
        })
    }
}
// Shared #197 gating; selectors/prefix errors stay separate. This adds no
// alternate source projection or public proof-construction path.
pub(crate) fn property_prefix_constraint(
    item: &RawItem<'_>,
    selection: &CounterIndexSelection<'_, '_>,
    requested: &[&IndexToken<'_>],
    read: &Result<CounterIndexRead<'_, '_>, CounterIndexSelectionError>,
) -> Result<Option<DiagnosticParentPrefixRelation>, DiagnosticParentPrefixError> {
    match read {
        Ok(CounterIndexRead::Unaligned(probe))
            if matches!(
                probe.shape(),
                AsciiNameShape::WrongShape | AsciiNameShape::NeedsDamageAnalysis { .. }
            ) =>
        {
            item.diagnostic_parent_prefix(
                &selection.pattern(),
                selection.parent_positions(),
                requested,
            )
        }
        _ => Ok(None),
    }
}
impl<'d, 'p, 'm, 'q> CounterIndexCandidates<'d, 'p, 'm, 'q> {
    // Production uses the fresh selector. Only unit tests substitute a refusal.
    fn next_with<F>(&mut self, read: F) -> Option<CounterIndexCandidate<'d, 'm>>
    where
        F: FnOnce(&RawItem<'d>) -> Result<CounterIndexRead<'d, 'm>, CounterIndexSelectionError>,
    {
        let (ordinal, item) = self.items.next()?;
        let read = read(&item);
        let prefix = property_prefix_constraint(&item, &self.selection, self.requested, &read);
        Some(CounterIndexCandidate {
            ordinal,
            item,
            read,
            prefix,
        })
    }
}
impl<'d, 'm> Iterator for CounterIndexCandidates<'d, '_, 'm, '_> {
    type Item = CounterIndexCandidate<'d, 'm>;
    fn next(&mut self) -> Option<Self::Item> {
        let selection = self.selection;
        let requested = self.requested;
        self.next_with(|item| item.select_counter_indices(&selection, requested))
    }
}
impl FusedIterator for CounterIndexCandidates<'_, '_, '_, '_> {}
impl fmt::Debug for CounterIndexCandidates<'_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterIndexCandidates")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AsciiIndexPosition, Group, NamePartPattern, NamePattern, Span};
    #[test]
    fn injected_selector_error_keeps_original_item_and_continues() {
        let source = b";D-1\\WP-1-1-1-2:v;";
        let doc = TmatsDocument::copy_source(source).unwrap();
        let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let selection =
            CounterIndexSelection::new(pattern, &[], AsciiIndexPosition::Occurrence).unwrap();
        let mut scan = doc.counter_index_candidates(selection, &[]).unwrap();
        let injected = CounterIndexSelectionError::Projection(ProjectionError::OutOfBounds);
        let entry = scan.next_with(|_| Err(injected)).unwrap();
        assert_eq!(entry.physical_ordinal(), 0);
        assert_eq!(entry.read().err(), Some(&injected));
        assert_eq!(entry.raw_item().raw_bytes(), b";");
        assert_eq!(
            entry.raw_item().region().raw_span(),
            Span::new(0, 1, source.len()).unwrap()
        );
        assert_eq!(
            entry.raw_item().raw_bytes().as_ptr(),
            doc.source_bytes().as_ptr()
        );
        assert_eq!(entry.prefix_constraint().unwrap(), None);
        let next = scan.next().unwrap();
        assert_eq!(next.physical_ordinal(), 1);
        assert!(matches!(next.read(), Ok(CounterIndexRead::Aligned(_))));
        assert!(scan.next().is_none());
        assert!(scan.next().is_none());
        assert_eq!(doc.source_bytes(), source);
    }
}
