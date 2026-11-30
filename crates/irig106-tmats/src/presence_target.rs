//! Private borrowed expected-index providers, never field/record authority.
use crate::{
    AdmittedScopedCounterUnion, AsciiIndexPosition, CounterOperandBinding,
    CounterOperandSourceError, DiagnosticPresenceError, IndexToken, NameMatch, NamePattern,
    ProjectionError,
};
use std::fmt;

// No public custom target or from_parts constructor. Position iteration uses
// actual supplied slices/captures, never represented arities or index values.
pub(crate) trait ExpectedTarget {
    fn positions(&self) -> impl Iterator<Item = AsciiIndexPosition> + Clone;
    fn expected(
        &self,
        position: AsciiIndexPosition,
    ) -> Result<&IndexToken<'_>, DiagnosticPresenceError>;
}
pub(crate) struct LegacyTarget<'k, 'd> {
    key: &'k NameMatch<'d>,
}
impl<'k, 'd> LegacyTarget<'k, 'd> {
    // The presence entry performs its original document-marker guard FIRST.
    pub(crate) fn new(
        pattern: &NamePattern<'_>,
        key: &'k NameMatch<'d>,
    ) -> Result<Self, DiagnosticPresenceError> {
        if !pattern.accepts_key(key) {
            return Err(DiagnosticPresenceError::KeyPatternMismatch);
        }
        Ok(Self { key })
    }
}
impl ExpectedTarget for LegacyTarget<'_, '_> {
    fn positions(&self) -> impl Iterator<Item = AsciiIndexPosition> + Clone {
        self.key
            .occurrence()
            .map(|_| AsciiIndexPosition::Occurrence)
            .into_iter()
            .chain(
                self.key
                    .segments()
                    .iter()
                    .enumerate()
                    .flat_map(|(part, s)| {
                        s.indices()
                            .iter()
                            .enumerate()
                            .map(move |(index, _)| AsciiIndexPosition::PartIndex { part, index })
                    }),
            )
    }
    fn expected(
        &self,
        position: AsciiIndexPosition,
    ) -> Result<&IndexToken<'_>, DiagnosticPresenceError> {
        match position {
            AsciiIndexPosition::Occurrence => self.key.occurrence(),
            AsciiIndexPosition::PartIndex { part, index } => self
                .key
                .segments()
                .get(part)
                .and_then(|s| s.indices().get(index)),
        }
        .ok_or(DiagnosticPresenceError::ProofMismatch)
    }
}
#[derive(Clone, Copy)]
pub(crate) struct ScopedTarget<'i, 'd, 'p, 'b> {
    scoped: &'i AdmittedScopedCounterUnion<'d, 'i, 'i, 'i, 'i>,
    binding: CounterOperandBinding<'p, 'b>,
}
impl<'i, 'd, 'p: 'i, 'b: 'i> ScopedTarget<'i, 'd, 'p, 'b> {
    pub(crate) fn new(
        scoped: &'i AdmittedScopedCounterUnion<'d, 'i, 'i, 'i, 'i>,
        binding: CounterOperandBinding<'p, 'b>,
    ) -> Result<Self, CounterOperandSourceError> {
        scoped
            .document()
            .check_leading_encoding_marker()
            .map_err(|m| {
                CounterOperandSourceError::Projection(ProjectionError::UnsupportedLeadingMarker(m))
            })?;
        if binding.logical_parent_arity() != scoped.requested_parents().len() {
            return Err(CounterOperandSourceError::ParentArityMismatch {
                expected: binding.logical_parent_arity(),
                supplied: scoped.requested_parents().len(),
            });
        }
        Ok(Self { scoped, binding })
    }
    pub(crate) fn scoped_owner(&self) -> &'i AdmittedScopedCounterUnion<'d, 'i, 'i, 'i, 'i> {
        self.scoped
    }
    pub(crate) fn binding(&self) -> CounterOperandBinding<'p, 'b> {
        self.binding
    }
}
impl ExpectedTarget for ScopedTarget<'_, '_, '_, '_> {
    fn positions(&self) -> impl Iterator<Item = AsciiIndexPosition> + Clone {
        self.binding
            .mappings()
            .iter()
            .map(|(position, _)| *position)
    }
    fn expected(
        &self,
        position: AsciiIndexPosition,
    ) -> Result<&IndexToken<'_>, DiagnosticPresenceError> {
        let (_, query_index) = self
            .binding
            .mappings()
            .iter()
            .find(|(p, _)| *p == position)
            .ok_or(DiagnosticPresenceError::ProofMismatch)?;
        self.scoped
            .requested_parents()
            .get(*query_index)
            .copied()
            .ok_or(DiagnosticPresenceError::ProofMismatch)
    }
}
impl fmt::Debug for LegacyTarget<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LegacyTarget").finish_non_exhaustive()
    }
}
impl fmt::Debug for ScopedTarget<'_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScopedTarget").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AsciiIndexPosition as P, CounterIndexSelection, CounterPropertySet, Group, ManagedBudget,
        NamePartPattern, Span, TmatsDocument,
    };
    const MAP: [(P, usize); 4] = [
        (P::Occurrence, 0),
        (P::PartIndex { part: 1, index: 0 }, 1),
        (P::PartIndex { part: 1, index: 1 }, 2),
        (P::PartIndex { part: 1, index: 2 }, 3),
    ];
    fn fixture(
        f: impl FnOnce(
            &AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>,
            NamePattern<'_>,
            &mut ManagedBudget,
        ),
    ) {
        let mut budget = ManagedBudget::new(65536);
        let document = TmatsDocument::admit_source(b"", &mut budget).unwrap();
        let raw = [b"01".as_slice(), b"2", b"3", b"4"];
        let docs = raw.map(|b| TmatsDocument::admit_source(b, &mut budget).unwrap());
        let tokens = docs.each_ref().map(|d| {
            d.index_token(Span::new(0, d.source_bytes().len(), d.source_bytes().len()).unwrap())
                .unwrap()
                .unwrap()
        });
        let query = tokens.each_ref();
        let parts = [NamePartPattern::new(b"WP", 4).unwrap()];
        let roles = [
            P::Occurrence,
            P::PartIndex { part: 0, index: 0 },
            P::PartIndex { part: 0, index: 1 },
            P::PartIndex { part: 0, index: 2 },
        ];
        let selection = [CounterIndexSelection::new(
            NamePattern::new(Group::D, true, &parts).unwrap(),
            &roles,
            P::PartIndex { part: 0, index: 3 },
        )
        .unwrap()];
        let set = CounterPropertySet::new(Group::D, 4, &selection).unwrap();
        let scoped = document
            .admit_scoped_counter_union(set, &query, &mut budget)
            .unwrap();
        let counter = [
            NamePartPattern::new(b"MNF", 0).unwrap(),
            NamePartPattern::new(b"N", 3).unwrap(),
        ];
        let pattern = NamePattern::new(Group::D, true, &counter).unwrap();
        f(&scoped, pattern, &mut budget)
    }
    #[test]
    fn scoped_target_uses_declared_queries_for_all_mapping_permutations_and_keeps_origin_when_empty()
     {
        fixture(|scoped, pattern, budget| {
            let charged = budget.charged();
            let inventory = scoped.managed_bytes();
            let mut seen = 0;
            for a in 0..4 {
                for b in 0..4 {
                    for c in 0..4 {
                        for d in 0..4 {
                            let order = [a, b, c, d];
                            if order
                                .iter()
                                .enumerate()
                                .any(|(i, x)| order[..i].contains(x))
                            {
                                continue;
                            }
                            let map = order.map(|i| MAP[i]);
                            let binding = CounterOperandBinding::new(pattern, 4, &map).unwrap();
                            let target = ScopedTarget::new(scoped, binding).unwrap();
                            assert!(std::ptr::eq(target.scoped_owner(), scoped));
                            assert!(std::ptr::eq(target.binding().mappings(), map.as_slice()));
                            assert_eq!(target.positions().collect::<Vec<_>>(), map.map(|(p, _)| p));
                            assert_eq!(target.positions().clone().count(), 4);
                            for (position, q) in MAP {
                                let token = target.expected(position).unwrap();
                                assert!(std::ptr::eq(token, scoped.requested_parents()[q]));
                            }
                            assert_eq!(
                                target
                                    .expected(P::PartIndex { part: 1, index: 3 })
                                    .unwrap_err(),
                                DiagnosticPresenceError::ProofMismatch
                            );
                            assert_eq!(
                                target
                                    .expected(P::PartIndex { part: 0, index: 0 })
                                    .unwrap_err(),
                                DiagnosticPresenceError::ProofMismatch
                            );
                            seen += 1;
                        }
                    }
                }
            }
            assert_eq!(seen, 24);
            assert_eq!(budget.charged(), charged);
            assert_eq!(scoped.managed_bytes(), inventory);
        });
    }
    #[test]
    fn repeated_unused_queries_are_explicit_and_guard_errors_are_data_independent() {
        fixture(|scoped, pattern, budget| {
            let before = budget.charged();
            let map = MAP.map(|(p, _)| (p, 1));
            let binding = CounterOperandBinding::new(pattern, 4, &map).unwrap();
            let target = ScopedTarget::new(scoped, binding).unwrap();
            for position in target.positions() {
                assert!(std::ptr::eq(
                    target.expected(position).unwrap(),
                    scoped.requested_parents()[1]
                ));
            }
            let wrong = CounterOperandBinding::new(pattern, 5, &map).unwrap();
            assert_eq!(
                ScopedTarget::new(scoped, wrong).unwrap_err(),
                CounterOperandSourceError::ParentArityMismatch {
                    expected: 5,
                    supplied: 4
                }
            );
            let zero_parts = [NamePartPattern::new(b"106", 0).unwrap()];
            let zero = CounterOperandBinding::new(
                NamePattern::new(Group::G, false, &zero_parts).unwrap(),
                4,
                &[],
            )
            .unwrap();
            let zero = ScopedTarget::new(scoped, zero).unwrap();
            assert_eq!(zero.positions().count(), 0);
            assert_eq!(
                zero.expected(P::Occurrence).unwrap_err(),
                DiagnosticPresenceError::ProofMismatch
            );
            assert_eq!(zero.binding().pattern().group(), Group::G);
            assert_eq!(budget.charged(), before);
        });
    }
    #[test]
    fn legacy_target_retains_syntactic_order_canonical_bytes_and_pattern_refusal() {
        let doc = TmatsDocument::copy_source(b"D-00018446744073709551616\\MNF\\N-00-1\r\n0-03:v;")
            .unwrap();
        let parts = [
            NamePartPattern::new(b"MNF", 0).unwrap(),
            NamePartPattern::new(b"N", 3).unwrap(),
        ];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let key = doc
            .raw_items()
            .next()
            .unwrap()
            .match_name(&pattern)
            .unwrap()
            .unwrap();
        let target = LegacyTarget::new(&pattern, &key).unwrap();
        assert_eq!(target.positions().collect::<Vec<_>>(), MAP.map(|(p, _)| p));
        for (position, expected) in [
            (P::Occurrence, b"18446744073709551616".as_slice()),
            (MAP[1].0, b"0"),
            (MAP[2].0, b"10"),
            (MAP[3].0, b"3"),
        ] {
            assert_eq!(
                target
                    .expected(position)
                    .unwrap()
                    .canonical_digits()
                    .collect::<Vec<_>>(),
                expected
            );
        }
        assert!(std::ptr::eq(
            target.expected(P::Occurrence).unwrap(),
            key.occurrence().unwrap()
        ));
        assert_eq!(
            target
                .expected(P::PartIndex {
                    part: usize::MAX,
                    index: 0
                })
                .unwrap_err(),
            DiagnosticPresenceError::ProofMismatch
        );
        let other = [
            NamePartPattern::new(b"MML", 0).unwrap(),
            NamePartPattern::new(b"N", 2).unwrap(),
        ];
        let other = NamePattern::new(Group::D, true, &other).unwrap();
        assert_eq!(
            LegacyTarget::new(&other, &key).unwrap_err(),
            DiagnosticPresenceError::KeyPatternMismatch
        );
        assert!(format!("{target:?}").len() < 128);
        assert!(format!("{target:#?}").len() < 128);
    }
    #[test]
    fn target_debug_is_exact_and_never_dumps_query_or_mapping_backing() {
        fixture(|scoped, pattern, _| {
            let target = ScopedTarget::new(
                scoped,
                CounterOperandBinding::new(pattern, 4, &MAP).unwrap(),
            )
            .unwrap();
            assert_eq!(format!("{target:?}"), "ScopedTarget { .. }");
            assert!(format!("{target:#?}").len() < 64);
            let legacy_doc = TmatsDocument::copy_source(b"D-1\\MNF\\N-2-3-4:v;").unwrap();
            let key = legacy_doc
                .raw_items()
                .next()
                .unwrap()
                .match_name(&pattern)
                .unwrap()
                .unwrap();
            assert_eq!(
                format!("{:?}", LegacyTarget::new(&pattern, &key).unwrap()),
                "LegacyTarget { .. }"
            );
        });
    }
}
