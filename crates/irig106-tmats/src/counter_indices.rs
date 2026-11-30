//! Explicit syntactic counter-position selection, not membership or validation.
use crate::{
    AsciiIndexPosition, AsciiIndexSlot, AsciiIndexSlots, AsciiNameShape, AsciiNameShapeProbe,
    DiagnosticParentCompatibility, IndexToken, NamePattern, ProjectionError, RawItem, Span,
};
use std::{fmt, iter::FusedIterator};

/// Invalid metadata/query or source guard; never a field/counter verdict.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterIndexSelectionError {
    Projection(ProjectionError),
    UndeclaredParent {
        parent: usize,
        position: AsciiIndexPosition,
    },
    UndeclaredGoverned {
        position: AsciiIndexPosition,
    },
    ParentArityMismatch {
        expected: usize,
        supplied: usize,
    },
}

/// Caller-selected syntactic roles for ONE explicit reviewed name pattern.
/// Construction checks position existence only, not semantic roles/review/basis.
/// Repeated/overlapping declared roles remain literal selections; no deduplication,
/// parent order, governed position or standard rule is inferred. Retain metadata
/// under the host's aggregate budget; this borrowed descriptor allocates nothing.
#[derive(Clone, Copy)]
pub struct CounterIndexSelection<'p, 'm> {
    pattern: NamePattern<'p>,
    parents: &'m [AsciiIndexPosition],
    governed: AsciiIndexPosition,
}
impl<'p, 'm> CounterIndexSelection<'p, 'm> {
    pub fn new(
        pattern: NamePattern<'p>,
        parents: &'m [AsciiIndexPosition],
        governed: AsciiIndexPosition,
    ) -> Result<Self, CounterIndexSelectionError> {
        for (parent, &position) in parents.iter().enumerate() {
            if !declared(&pattern, position) {
                return Err(CounterIndexSelectionError::UndeclaredParent { parent, position });
            }
        }
        if !declared(&pattern, governed) {
            return Err(CounterIndexSelectionError::UndeclaredGoverned { position: governed });
        }
        Ok(Self {
            pattern,
            parents,
            governed,
        })
    }
    pub(crate) fn pattern(&self) -> NamePattern<'p> {
        self.pattern
    }
    pub(crate) fn validate_parent_arity(
        &self,
        supplied: usize,
    ) -> Result<(), CounterIndexSelectionError> {
        if supplied != self.parents.len() {
            return Err(CounterIndexSelectionError::ParentArityMismatch {
                expected: self.parents.len(),
                supplied,
            });
        }
        Ok(())
    }
    pub fn parent_positions(&self) -> &'m [AsciiIndexPosition] {
        self.parents
    }
    pub fn governed_position(&self) -> AsciiIndexPosition {
        self.governed
    }
}
impl fmt::Debug for CounterIndexSelection<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterIndexSelection")
            .field("parent_count", &self.parents.len())
            .field("governed", &self.governed)
            .finish_non_exhaustive()
    }
}
pub(crate) fn declared(pattern: &NamePattern<'_>, position: AsciiIndexPosition) -> bool {
    match position {
        AsciiIndexPosition::Occurrence => pattern.has_occurrence(),
        AsciiIndexPosition::PartIndex { part, index } => pattern
            .diagnostic_parts()
            .get(part)
            .is_some_and(|p| index < p.diagnostic_arity()),
    }
}

/// Exact fresh source shape supplies positions; every other probe stays Unaligned.
/// No membership, full key, scope readiness, counter/pass or coverage verdict.
#[derive(Debug)]
pub enum CounterIndexRead<'s, 'm> {
    Aligned(CounterIndexEvidence<'s, 'm>),
    Unaligned(AsciiNameShapeProbe),
}

/// Original selected evidence from one freshly proved exact ASCII name.
/// Unknown parents impose no restriction: Compatible does not mean fully known.
/// Check unreadable_parent_count and each original slot; unusable governed bytes
/// remain independently visible. Query identities import no source/record facts.
/// Retained control/source/metadata and collected slots need aggregate accounting;
/// this view owns no heap or source copy and mutates no ledger. Parent access
/// rescans actual name bytes in caller order, never declared arity/index magnitude.
pub struct CounterIndexEvidence<'s, 'm> {
    source: &'s [u8],
    raw: &'s [u8],
    raw_span: Span,
    name_span: Span,
    parents: &'m [AsciiIndexPosition],
    governed: AsciiIndexSlot<'s>,
    compatibility: DiagnosticParentCompatibility,
    unreadable: usize,
}
impl<'s> CounterIndexEvidence<'s, '_> {
    pub fn raw_span(&self) -> Span {
        self.raw_span
    }
    pub fn name_span(&self) -> Span {
        self.name_span
    }
    pub fn raw_bytes(&self) -> &'s [u8] {
        self.raw
    }
    pub fn governed(&self) -> &AsciiIndexSlot<'s> {
        &self.governed
    }
    pub fn parent_compatibility(&self) -> DiagnosticParentCompatibility {
        self.compatibility
    }
    pub fn unreadable_parent_count(&self) -> usize {
        self.unreadable
    }
    /// Fresh source slots in declared parent order, including every unusable slot.
    /// A defensive source failure is typed, never silently skipped or shifted.
    pub fn parent_slots(
        &self,
    ) -> impl FusedIterator<Item = Result<AsciiIndexSlot<'s>, ProjectionError>> + '_ {
        self.parents
            .iter()
            .map(move |&position| slot_at(self.source, self.name_span, position))
    }
}
impl fmt::Debug for CounterIndexEvidence<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterIndexEvidence")
            .field("raw_span", &self.raw_span)
            .field("parent_count", &self.parents.len())
            .field("unreadable_parents", &self.unreadable)
            .field("parent_compatibility", &self.compatibility)
            .finish_non_exhaustive()
    }
}
fn slot_at(
    source: &[u8],
    span: Span,
    selected: AsciiIndexPosition,
) -> Result<AsciiIndexSlot<'_>, ProjectionError> {
    for slot in AsciiIndexSlots::new(source, span)? {
        let slot = slot?;
        if slot.position() == selected {
            return Ok(slot);
        }
    }
    // ExactShape and declared positions prove this cannot occur on valid input.
    Err(ProjectionError::OutOfBounds)
}

pub(crate) fn select<'s, 'm>(
    source: &'s [u8],
    item: &RawItem<'s>,
    selection: &CounterIndexSelection<'_, 'm>,
    requested: &[&IndexToken<'_>],
) -> Result<CounterIndexRead<'s, 'm>, CounterIndexSelectionError> {
    use CounterIndexSelectionError::Projection;
    if let Some(marker) = crate::encoding::leading_marker(source) {
        return Err(Projection(ProjectionError::UnsupportedLeadingMarker(
            marker,
        )));
    }
    selection.validate_parent_arity(requested.len())?;
    let probe = item
        .probe_ascii_name_shape(&selection.pattern)
        .map_err(Projection)?;
    if probe.shape() != AsciiNameShape::ExactShape {
        return Ok(CounterIndexRead::Unaligned(probe));
    }
    let name_span = probe
        .name_span()
        .ok_or(Projection(ProjectionError::OutOfBounds))?;
    let governed = slot_at(source, name_span, selection.governed).map_err(Projection)?;
    let mut compatibility = DiagnosticParentCompatibility::Compatible;
    let mut unreadable = 0_usize;
    for (parent, (&position, &query)) in selection.parents.iter().zip(requested).enumerate() {
        let slot = slot_at(source, name_span, position).map_err(Projection)?;
        match slot.token() {
            None => {
                unreadable = unreadable
                    .checked_add(1)
                    .ok_or(Projection(ProjectionError::OutOfBounds))?
            }
            Some(token) if token != query => {
                if compatibility == DiagnosticParentCompatibility::Compatible {
                    compatibility =
                        DiagnosticParentCompatibility::Contradictory { position: parent };
                }
            }
            Some(_) => {}
        }
    }
    Ok(CounterIndexRead::Aligned(CounterIndexEvidence {
        source,
        raw: item.raw_bytes(),
        raw_span: probe.raw_span(),
        name_span,
        parents: selection.parents,
        governed,
        compatibility,
        unreadable,
    }))
}
