//! Fresh, source-only counter operand name observations.
use crate::presence_target::{ExpectedTarget, ScopedTarget};
use crate::{
    AdmittedScopedCounterUnion, AsciiIndexPosition, AsciiIndexRead, AsciiIndexSlot,
    AsciiNameShapeProbe, CounterOperandBinding, CounterUnionItem, IndexToken, ProjectionError,
    RawItem, Span, TmatsDocument,
};
use std::{fmt, iter::FusedIterator};

/// Request or defensive source refusal; never a field Invalid verdict.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterOperandSourceError {
    Projection(ProjectionError),
    ParentArityMismatch { expected: usize, supplied: usize },
    InconsistentSlots,
}
/// Name evidence only: Exact is neither Explicit nor a usable counter operand.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterOperandNameRelation {
    Exact,
    Contradictory {
        mapping: usize,
        position: AsciiIndexPosition,
        span: Span,
    },
    UnresolvedIndices,
}
/// Fresh aligned evidence. Unknown slots never hide a readable contradiction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CounterOperandNameEvidence {
    relation: CounterOperandNameRelation,
    unreadable: usize,
}
impl CounterOperandNameEvidence {
    pub fn relation(&self) -> CounterOperandNameRelation {
        self.relation
    }
    pub fn unreadable_slot_count(&self) -> usize {
        self.unreadable
    }
}
/// Unaligned shapes remain distinct; none establishes field absence or coverage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterOperandNameRead {
    Aligned(CounterOperandNameEvidence),
    Unaligned(AsciiNameShapeProbe),
}
/// One original physical occurrence, including duplicates, errors and raw-only
/// regions. Borrows its scoped owner, source, query and explicit metadata.
/// The name scan does not read values; read_decimal_local is an explicit
/// independent local check. Retained controls/backing need aggregate accounting;
/// collecting this lazy view does not create a budget-admitted inventory.
pub struct CounterOperandCandidate<'i, 'd, 'p, 'b> {
    document: &'d TmatsDocument,
    requested: &'i [&'i IndexToken<'i>],
    item: &'i CounterUnionItem<'d>,
    binding: CounterOperandBinding<'p, 'b>,
    read: Result<CounterOperandNameRead, CounterOperandSourceError>,
}
impl<'i, 'd, 'p, 'b> CounterOperandCandidate<'i, 'd, 'p, 'b> {
    // Defensive retained-entry error seam only; not a release construction path.
    #[cfg(test)]
    pub(crate) fn with_test_read_error(mut self, error: CounterOperandSourceError) -> Self {
        self.read = Err(error);
        self
    }
    pub fn physical_ordinal(&self) -> usize {
        self.item.physical_ordinal()
    }
    pub fn physical_item(&self) -> &'i CounterUnionItem<'d> {
        self.item
    }
    pub fn document(&self) -> &'d TmatsDocument {
        self.document
    }
    pub fn requested_parents(&self) -> &'i [&'i IndexToken<'i>] {
        self.requested
    }
    pub fn binding(&self) -> CounterOperandBinding<'p, 'b> {
        self.binding
    }
    pub fn read(&self) -> Result<&CounterOperandNameRead, &CounterOperandSourceError> {
        self.read.as_ref()
    }
    /// Fresh diagnostic slots, never a caller-substitutable alignment proof.
    pub fn slots(&self) -> Result<AsciiIndexRead<'d>, ProjectionError> {
        self.item
            .raw_item()
            .aligned_ascii_indices(&self.binding.pattern())
    }
}
impl fmt::Debug for CounterOperandCandidate<'_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterOperandCandidate")
            .field("physical_ordinal", &self.physical_ordinal())
            .field("raw_span", &self.item.raw_item().region().raw_span())
            .field("status", &if self.read.is_ok() { "ok" } else { "err" })
            .finish_non_exhaustive()
    }
}
impl<'d, 's, 'mp, 'm, 'q> AdmittedScopedCounterUnion<'d, 's, 'mp, 'm, 'q> {
    /// Scan every original physical item, in order, using fresh name alignment.
    /// Marker then actual query-arity checks precede even empty/no-name results.
    /// Allocates nothing and changes no ledger. Unaligned/unknown observations
    /// are not all-scopes blockers: later composition must apply proven prefix
    /// exclusions and field, basis, applicability and record qualification.
    pub fn counter_operand_candidates<'i, 'p: 'i, 'b: 'i>(
        &'i self,
        binding: CounterOperandBinding<'p, 'b>,
    ) -> Result<
        impl FusedIterator<Item = CounterOperandCandidate<'i, 'd, 'p, 'b>> + 'i,
        CounterOperandSourceError,
    > {
        let target = ScopedTarget::new(self, binding)?;
        let scoped = target.scoped_owner();
        Ok(scan(
            scoped.document(),
            scoped.union().physical_items(),
            scoped.requested_parents(),
            target.binding(),
            move |item| read_name(item, &target),
        ))
    }
}
fn scan<'i, 'd, 'p: 'i, 'b: 'i>(
    document: &'d TmatsDocument,
    items: &'i [CounterUnionItem<'d>],
    requested: &'i [&'i IndexToken<'i>],
    binding: CounterOperandBinding<'p, 'b>,
    mut read: impl FnMut(&RawItem<'d>) -> Result<CounterOperandNameRead, CounterOperandSourceError> + 'i,
) -> impl FusedIterator<Item = CounterOperandCandidate<'i, 'd, 'p, 'b>> + 'i {
    items.iter().map(move |item| CounterOperandCandidate {
        document,
        requested,
        item,
        binding,
        read: read(item.raw_item()),
    })
}
pub(crate) fn read_name(
    item: &RawItem<'_>,
    target: &ScopedTarget<'_, '_, '_, '_>,
) -> Result<CounterOperandNameRead, CounterOperandSourceError> {
    match item
        .aligned_ascii_indices(&target.binding().pattern())
        .map_err(CounterOperandSourceError::Projection)?
    {
        AsciiIndexRead::Unaligned(probe) => Ok(CounterOperandNameRead::Unaligned(probe)),
        AsciiIndexRead::Aligned(slots) => {
            read_slots(target, slots).map(CounterOperandNameRead::Aligned)
        }
    }
}
fn read_slots<'d>(
    target: &impl ExpectedTarget,
    slots: impl Iterator<Item = Result<AsciiIndexSlot<'d>, ProjectionError>>,
) -> Result<CounterOperandNameEvidence, CounterOperandSourceError> {
    use CounterOperandSourceError as E;
    let mut seen = 0usize;
    let mut unreadable = 0usize;
    let mut contradiction: Option<(usize, AsciiIndexPosition, Span)> = None;
    for slot in slots {
        let slot = slot.map_err(E::Projection)?;
        let mapping = target
            .positions()
            .position(|position| position == slot.position())
            .ok_or(E::InconsistentSlots)?;
        let query = target
            .expected(slot.position())
            .map_err(|_| E::InconsistentSlots)?;
        seen = seen.checked_add(1).ok_or(E::InconsistentSlots)?;
        if let Some(token) = slot.token() {
            if token != query && contradiction.is_none_or(|(prior, _, _)| mapping < prior) {
                contradiction = Some((mapping, slot.position(), slot.raw_span()));
            }
        } else {
            unreadable = unreadable.checked_add(1).ok_or(E::InconsistentSlots)?;
        }
    }
    if seen != target.positions().count() {
        return Err(E::InconsistentSlots);
    }
    let relation = if let Some((mapping, position, span)) = contradiction {
        CounterOperandNameRelation::Contradictory {
            mapping,
            position,
            span,
        }
    } else if unreadable != 0 {
        CounterOperandNameRelation::UnresolvedIndices
    } else {
        CounterOperandNameRelation::Exact
    };
    Ok(CounterOperandNameEvidence {
        relation,
        unreadable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AsciiIndexPosition as P, CounterIndexSelection, CounterPropertySet, Group, ManagedBudget,
        NamePartPattern, NamePattern, Span,
    };
    fn fixture(
        f: impl FnOnce(
            AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>,
            CounterOperandBinding<'_, 'static>,
            &mut ManagedBudget,
        ),
    ) {
        let mut budget = ManagedBudget::new(65536);
        let doc = TmatsDocument::admit_source(b"G\\106:24;G\\106:24;", &mut budget).unwrap();
        let member = [NamePartPattern::new(b"WP", 4).unwrap()];
        let selections = [CounterIndexSelection::new(
            NamePattern::new(Group::D, true, &member).unwrap(),
            &[],
            P::PartIndex { part: 0, index: 3 },
        )
        .unwrap()];
        let set = CounterPropertySet::new(Group::D, 0, &selections).unwrap();
        let owner = doc
            .admit_scoped_counter_union(set, &[], &mut budget)
            .unwrap();
        let parts = [NamePartPattern::new(b"106", 0).unwrap()];
        let binding =
            CounterOperandBinding::new(NamePattern::new(Group::G, false, &parts).unwrap(), 0, &[])
                .unwrap();
        f(owner, binding, &mut budget)
    }
    #[test]
    fn defensive_per_item_errors_keep_original_location_and_do_not_stop_later_items() {
        fixture(|owner, binding, budget| {
            let charge = budget.charged();
            let mut calls = 0;
            let mut cursor = scan(
                owner.document(),
                owner.union().physical_items(),
                owner.requested_parents(),
                binding,
                |item| {
                    calls += 1;
                    if calls == 1 {
                        Err(CounterOperandSourceError::Projection(
                            ProjectionError::OutOfBounds,
                        ))
                    } else {
                        read_name(item, &ScopedTarget::new(&owner, binding).unwrap())
                    }
                },
            );
            let first = cursor.next().unwrap();
            assert_eq!(first.physical_ordinal(), 0);
            assert!(std::ptr::eq(
                first.physical_item(),
                &owner.union().physical_items()[0]
            ));
            assert_eq!(
                first.read().err(),
                Some(&CounterOperandSourceError::Projection(
                    ProjectionError::OutOfBounds
                ))
            );
            assert_eq!(
                first.physical_item().raw_item().region().raw_span(),
                Span::new(0, 9, 18).unwrap()
            );
            let second = cursor.next().unwrap();
            assert_eq!(second.physical_ordinal(), 1);
            let CounterOperandNameRead::Aligned(e) = second.read().unwrap() else {
                panic!()
            };
            assert_eq!(e.relation(), CounterOperandNameRelation::Exact);
            assert!(cursor.next().is_none());
            assert!(cursor.next().is_none());
            drop(cursor);
            assert_eq!(calls, 2);
            assert_eq!(
                owner.counter_operand_candidates(binding).unwrap().count(),
                2
            );
            assert_eq!(budget.charged(), charge);
        });
    }
    #[test]
    fn marker_guard_wiring_precedes_query_check_and_empty_iteration() {
        for marker in [
            b"\xef\xbb\xbf".as_slice(),
            b"\xff\xfe",
            b"\xfe\xff",
            b"\0\0\xfe\xff",
        ] {
            fixture(|owner, binding, budget| {
                let marked = TmatsDocument::copy_source(marker).unwrap();
                let bad = owner.with_test_document(&marked);
                for arity in [0, 1] {
                    let b = CounterOperandBinding::new(binding.pattern(), arity, &[]).unwrap();
                    let e = bad.counter_operand_candidates(b).err().unwrap();
                    let CounterOperandSourceError::Projection(
                        ProjectionError::UnsupportedLeadingMarker(m),
                    ) = e
                    else {
                        panic!("marker must precede arity")
                    };
                    assert_eq!(m.span(), Span::new(0, marker.len(), marker.len()).unwrap());
                }
                assert!(budget.charged() > 0);
            });
        }
    }
    #[test]
    fn short_extra_unmapped_and_error_slots_never_fabricate_an_exact_name() {
        let doc = TmatsDocument::copy_source(b"D-1\\MNF\\N-1-1-1:v;").unwrap();
        let item = doc.raw_items().next().unwrap();
        let parts = [
            NamePartPattern::new(b"MNF", 0).unwrap(),
            NamePartPattern::new(b"N", 3).unwrap(),
        ];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let mappings = [
            (P::Occurrence, 0),
            (P::PartIndex { part: 1, index: 0 }, 1),
            (P::PartIndex { part: 1, index: 1 }, 2),
            (P::PartIndex { part: 1, index: 2 }, 3),
        ];
        let binding = CounterOperandBinding::new(pattern, 4, &mappings).unwrap();
        let qdoc = TmatsDocument::copy_source(b"1").unwrap();
        let q = qdoc
            .index_token(Span::new(0, 1, 1).unwrap())
            .unwrap()
            .unwrap();
        let requested = [&q; 4];
        let members = [NamePartPattern::new(b"WP", 4).unwrap()];
        let parents = [
            P::Occurrence,
            P::PartIndex { part: 0, index: 0 },
            P::PartIndex { part: 0, index: 1 },
            P::PartIndex { part: 0, index: 2 },
        ];
        let selections = [CounterIndexSelection::new(
            NamePattern::new(Group::D, true, &members).unwrap(),
            &parents,
            P::PartIndex { part: 0, index: 3 },
        )
        .unwrap()];
        let set = CounterPropertySet::new(Group::D, 4, &selections).unwrap();
        let mut budget = ManagedBudget::new(65536);
        let scoped = doc
            .admit_scoped_counter_union(set, &requested, &mut budget)
            .unwrap();
        let target = ScopedTarget::new(&scoped, binding).unwrap();
        let slots = || {
            let AsciiIndexRead::Aligned(s) = item.aligned_ascii_indices(&pattern).unwrap() else {
                panic!()
            };
            s
        };
        assert!(matches!(
            read_slots(&target, slots().take(3)),
            Err(CounterOperandSourceError::InconsistentSlots)
        ));
        assert!(matches!(
            read_slots(&target, slots().chain(slots().take(1))),
            Err(CounterOperandSourceError::InconsistentSlots)
        ));
        let other = TmatsDocument::copy_source(b"R-1\\TK1-1-1-1:v;").unwrap();
        let pp = [NamePartPattern::new(b"TK1", 3).unwrap()]; // API-only synthetic shape.
        let p = NamePattern::new(Group::R, true, &pp).unwrap();
        let AsciiIndexRead::Aligned(unmapped) = other
            .raw_items()
            .next()
            .unwrap()
            .aligned_ascii_indices(&p)
            .unwrap()
        else {
            panic!()
        };
        assert!(matches!(
            read_slots(&target, unmapped),
            Err(CounterOperandSourceError::InconsistentSlots)
        ));
        let error =
            ProjectionError::NonAsciiByte(Span::new(5, 1, doc.source_bytes().len()).unwrap());
        assert_eq!(
            read_slots(&target, std::iter::once(Err(error))).unwrap_err(),
            CounterOperandSourceError::Projection(error)
        );
    }
}
