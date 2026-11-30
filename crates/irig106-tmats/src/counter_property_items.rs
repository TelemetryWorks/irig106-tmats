//! One physical source item with all property relations, not a semantic union.
use crate::{
    CounterIndexRead, CounterIndexSelection, CounterIndexSelectionError, CounterPropertySet,
    DiagnosticParentPrefixError, DiagnosticParentPrefixRelation, IndexToken, ProjectionError,
    RawItem, RawItems, Span, TmatsDocument, counter_candidates::property_prefix_constraint,
};
use std::{
    fmt,
    iter::{Enumerate, FusedIterator},
};

/// Every original physical region once; metadata/query are borrowed for replay.
/// No collection/admission, source copy, rule readiness or counter verdict.
pub struct CounterPropertyItems<'d, 's, 'p, 'm, 'q> {
    items: Enumerate<RawItems<'d>>,
    properties: CounterPropertySet<'s, 'p, 'm>,
    requested: &'q [&'q IndexToken<'q>],
}
/// One original RawItem/header, not one copied row per property. The row may
/// outlive the outer cursor, but its source/property/query backing must remain
/// alive for lazy assessments. Retained controls/backing still need aggregate
/// admission; the future 4c union must charge all owned capacities explicitly.
pub struct CounterPropertyItem<'d, 's, 'p, 'm, 'q> {
    ordinal: usize,
    item: RawItem<'d>,
    properties: CounterPropertySet<'s, 'p, 'm>,
    requested: &'q [&'q IndexToken<'q>],
}
/// One property's original read/prefix evidence, linked to the original region.
/// Multiple assessments never fabricate additional physical source occurrences.
/// No query/set controls are retained; source and parent roles remain borrowed.
/// Ordinals are document/slice-local, not registry/review/record identity proofs.
pub struct CounterPropertyAssessment<'d, 'm> {
    physical: usize,
    property: usize,
    raw_span: Span,
    read: Result<CounterIndexRead<'d, 'm>, CounterIndexSelectionError>,
    prefix: Result<Option<DiagnosticParentPrefixRelation>, DiagnosticParentPrefixError>,
}
impl<'d, 'm> CounterPropertyAssessment<'d, 'm> {
    // Private malformed-read seam, absent from release; publication validates
    // source identity/uniqueness and error retention without fabricating input.
    #[cfg(test)]
    pub(crate) fn with_test_read(
        mut self,
        read: Result<CounterIndexRead<'d, 'm>, CounterIndexSelectionError>,
    ) -> Self {
        self.read = read;
        self
    }
    #[cfg(test)]
    pub(crate) fn with_test_location(
        mut self,
        physical: usize,
        property: usize,
        raw_span: Span,
    ) -> Self {
        self.physical = physical;
        self.property = property;
        self.raw_span = raw_span;
        self
    }
    pub fn physical_ordinal(&self) -> usize {
        self.physical
    }
    pub fn property_ordinal(&self) -> usize {
        self.property
    }
    pub fn raw_span(&self) -> Span {
        self.raw_span
    }
    /// Complete fresh selector result; errors/unaligned evidence are never dropped.
    pub fn read(&self) -> Result<&CounterIndexRead<'d, 'm>, &CounterIndexSelectionError> {
        self.read.as_ref()
    }
    /// #197's negative-only prefix constraint for WrongShape/damaged framed names.
    /// NoContradiction is unfinished. None never masks an error or proves absence.
    pub fn prefix_constraint(
        &self,
    ) -> Result<Option<DiagnosticParentPrefixRelation>, &DiagnosticParentPrefixError> {
        self.prefix.as_ref().copied()
    }
}
impl<'d, 's, 'p, 'm, 'q> CounterPropertyItem<'d, 's, 'p, 'm, 'q> {
    pub fn physical_ordinal(&self) -> usize {
        self.ordinal
    }
    pub fn raw_item(&self) -> &RawItem<'d> {
        &self.item
    }
    /// Fresh fused traversal of EVERY property in descriptor order, using each
    /// property's own role mapping. No early match, property exclusion or error
    /// filters another property's evidence. No truth/readiness/absence reduction.
    /// Values never select; EOF never gains a property. No allocation or ledger
    /// mutation. Returned values need source/roles, not this row/query/set, alive.
    pub fn assessments(&self) -> impl FusedIterator<Item = CounterPropertyAssessment<'d, 'm>> + '_ {
        self.assessments_with(|_, item, selection| {
            item.select_counter_indices(selection, self.requested)
        })
    }
    // Production always calls the fresh selector. Only cfg(test) callers inject
    // a defensive per-property refusal through this module-private reader seam.
    fn assessments_with<'i, F>(
        &'i self,
        mut read: F,
    ) -> impl FusedIterator<Item = CounterPropertyAssessment<'d, 'm>> + 'i
    where
        F: FnMut(
                usize,
                &RawItem<'d>,
                &CounterIndexSelection<'p, 'm>,
            ) -> Result<CounterIndexRead<'d, 'm>, CounterIndexSelectionError>
            + 'i,
    {
        self.properties
            .properties()
            .iter()
            .enumerate()
            .map(move |(property, selection)| {
                let read = read(property, &self.item, selection);
                self.make_assessment(property, selection, read)
            })
    }
    fn make_assessment(
        &self,
        property: usize,
        selection: &CounterIndexSelection<'p, 'm>,
        read: Result<CounterIndexRead<'d, 'm>, CounterIndexSelectionError>,
    ) -> CounterPropertyAssessment<'d, 'm> {
        let prefix = property_prefix_constraint(&self.item, selection, self.requested, &read);
        CounterPropertyAssessment {
            physical: self.ordinal,
            property,
            raw_span: self.item.region().raw_span(),
            read,
            prefix,
        }
    }
    // Crate-private moves for the flat 4c owner; no payload/header clone or Vec.
    pub(crate) fn into_source_item(self) -> (usize, RawItem<'d>) {
        (self.ordinal, self.item)
    }
    pub(crate) fn into_assessments(
        self,
    ) -> impl FusedIterator<Item = CounterPropertyAssessment<'d, 'm>> {
        let properties = self.properties.properties();
        properties
            .iter()
            .enumerate()
            .map(move |(property, selection)| {
                let read = self.item.select_counter_indices(selection, self.requested);
                self.make_assessment(property, selection, read)
            })
    }
}
impl TmatsDocument {
    /// Guarded all-physical/all-property source access for the reviewed #200
    /// descriptor. Document marker FIRST, then explicit query arity, even on
    /// empty/layout/no-name input. Metadata construction itself has no document.
    /// INT-035–040, 106-24R1 Ch9 §9.4.2 / §9.5.1 a: every original item, duplicate,
    /// selector error and per-property negative/unfinished result stays visible.
    /// No allocation, payload copy, semantic member/rule/counter/readiness/coverage
    /// result or ledger effect. Query tokens supply identity only. Retaining
    /// controls/collections/source/metadata still needs aggregate accounting.
    pub fn counter_property_items<'d, 's, 'p, 'm, 'q>(
        &'d self,
        properties: CounterPropertySet<'s, 'p, 'm>,
        requested: &'q [&'q IndexToken<'q>],
    ) -> Result<CounterPropertyItems<'d, 's, 'p, 'm, 'q>, CounterIndexSelectionError> {
        self.check_leading_encoding_marker().map_err(|marker| {
            CounterIndexSelectionError::Projection(ProjectionError::UnsupportedLeadingMarker(
                marker,
            ))
        })?;
        if requested.len() != properties.parent_arity() {
            return Err(CounterIndexSelectionError::ParentArityMismatch {
                expected: properties.parent_arity(),
                supplied: requested.len(),
            });
        }
        Ok(CounterPropertyItems {
            items: self.raw_items().enumerate(),
            properties,
            requested,
        })
    }
}
impl<'d, 's, 'p, 'm, 'q> Iterator for CounterPropertyItems<'d, 's, 'p, 'm, 'q> {
    type Item = CounterPropertyItem<'d, 's, 'p, 'm, 'q>;
    fn next(&mut self) -> Option<Self::Item> {
        let (ordinal, item) = self.items.next()?;
        Some(CounterPropertyItem {
            ordinal,
            item,
            properties: self.properties,
            requested: self.requested,
        })
    }
}
impl FusedIterator for CounterPropertyItems<'_, '_, '_, '_, '_> {}
impl fmt::Debug for CounterPropertyItems<'_, '_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterPropertyItems")
            .finish_non_exhaustive()
    }
}
impl fmt::Debug for CounterPropertyItem<'_, '_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterPropertyItem")
            .field("physical_ordinal", &self.ordinal)
            .field("raw_span", &self.item.region().raw_span())
            .field("property_count", &self.properties.properties().len())
            .finish_non_exhaustive()
    }
}
impl fmt::Debug for CounterPropertyAssessment<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterPropertyAssessment")
            .field("physical_ordinal", &self.physical)
            .field("property_ordinal", &self.property)
            .field("raw_span", &self.raw_span)
            .field("read_ok", &self.read.is_ok())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AsciiIndexPosition, Group, NamePartPattern, NamePattern};
    #[test]
    fn injected_error_keeps_both_property_relations_and_later_physical_rows() {
        let source = b"D-1\\WI-1-1-1-2:v;D-1\\WP-1-1-1-2:v;";
        let doc = TmatsDocument::copy_source(source).unwrap();
        let wp = [NamePartPattern::new(b"WP", 4).unwrap()];
        let wi = [NamePartPattern::new(b"WI", 4).unwrap()];
        let properties = [
            CounterIndexSelection::new(
                NamePattern::new(Group::D, true, &wp).unwrap(),
                &[],
                AsciiIndexPosition::Occurrence,
            )
            .unwrap(),
            CounterIndexSelection::new(
                NamePattern::new(Group::D, true, &wi).unwrap(),
                &[],
                AsciiIndexPosition::Occurrence,
            )
            .unwrap(),
        ];
        let set = CounterPropertySet::new(Group::D, 0, &properties).unwrap();
        let mut scan = doc.counter_property_items(set, &[]).unwrap();
        let row = scan.next().unwrap();
        let error = CounterIndexSelectionError::Projection(ProjectionError::OutOfBounds);
        let values = row
            .assessments_with(|property, item, selection| {
                if property == 0 {
                    Err(error)
                } else {
                    item.select_counter_indices(selection, &[])
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(values.len(), 2);
        assert_eq!(
            (values[0].physical_ordinal(), values[0].property_ordinal()),
            (0, 0)
        );
        assert_eq!(values[0].raw_span(), row.raw_item().region().raw_span());
        assert_eq!(values[0].read().err(), Some(&error));
        assert_eq!(values[0].prefix_constraint().unwrap(), None);
        assert_eq!(values[1].property_ordinal(), 1);
        assert!(matches!(values[1].read(), Ok(CounterIndexRead::Aligned(_))));
        let next = scan.next().unwrap();
        assert_eq!(next.physical_ordinal(), 1);
        assert!(matches!(
            next.assessments().next().unwrap().read(),
            Ok(CounterIndexRead::Aligned(_))
        ));
        assert!(scan.next().is_none());
        assert!(scan.next().is_none());
        assert_eq!(row.assessments().count(), 2);
        assert_eq!(doc.source_bytes(), source);
    }
}
