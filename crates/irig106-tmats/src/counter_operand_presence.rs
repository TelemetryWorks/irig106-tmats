//! Bound per-item field-presence proofs, never a document/record or value verdict.
use crate::presence_target::ScopedTarget;
use crate::{
    AdmittedCounterOperandCandidates, AdmittedScopedCounterUnion, CounterOperandCandidate,
    CounterOperandNameRead, CounterOperandNameRelation, CounterOperandSourceError,
    DiagnosticPresenceError, DiagnosticPresenceEvidence,
};
use std::{fmt, iter::FusedIterator};

/// Located operational refusal, not field Missing, Invalid or an absence answer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterOperandPresenceError {
    Name(CounterOperandSourceError),
    Diagnostic(DiagnosticPresenceError),
}
/// One original candidate and its diagnostic proof/refusal. Private fields keep
/// the actual inventory association; no caller-supplied proof or source factory.
/// Inspect candidate() for original name/local/raw evidence. No collection,
/// membership, completeness, scalar choice or usable N follows from an item.
pub struct CounterOperandPresenceItem<'c, 'i, 'd, 'p, 'b> {
    candidate: &'c CounterOperandCandidate<'i, 'd, 'p, 'b>,
    evidence: Result<DiagnosticPresenceEvidence, CounterOperandPresenceError>,
}
impl<'c, 'i, 'd, 'p, 'b> CounterOperandPresenceItem<'c, 'i, 'd, 'p, 'b> {
    pub fn candidate(&self) -> &'c CounterOperandCandidate<'i, 'd, 'p, 'b> {
        self.candidate
    }
    pub fn physical_ordinal(&self) -> usize {
        self.candidate.physical_ordinal()
    }
    pub fn evidence(&self) -> Result<DiagnosticPresenceEvidence, CounterOperandPresenceError> {
        self.evidence
    }
}
impl fmt::Debug for CounterOperandPresenceItem<'_, '_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterOperandPresenceItem")
            .field("physical_ordinal", &self.physical_ordinal())
            .field(
                "raw_span",
                &self
                    .candidate
                    .physical_item()
                    .raw_item()
                    .region()
                    .raw_span(),
            )
            .field("evidence", &self.evidence)
            .finish_non_exhaustive()
    }
}
impl<'i, 'd, 'p, 'b> AdmittedCounterOperandCandidates<'i, 'd, 'p, 'b> {
    /// Fresh field-presence evidence for EVERY original candidate in order.
    /// Marker/actual-arity guards precede even empty cursors; per-item errors,
    /// duplicates, raw-only and unrelated regions remain inspectable. Aligned
    /// names use position-based #212 proofs, never a zip of reordered mappings.
    /// Unaligned family/prefix/completion proofs reuse the reviewed legacy tail.
    ///
    /// Exact is physical name evidence only; values are not read. Compatible and
    /// AnalysisRequired never supply repaired fields, absence, default or unique
    /// usable operands. No counter MEMBER/index, summary, semantic bool or record
    /// eligibility is added. Allocation-free and fused; original inventory/source
    /// and ledger stay unchanged. Retained controls/backing need aggregate
    /// accounting; future complete reduction and record/rule/basis gates stand.
    pub fn diagnostic_presence_items<'c>(
        &'c self,
    ) -> Result<
        impl FusedIterator<Item = CounterOperandPresenceItem<'c, 'i, 'd, 'p, 'b>> + 'c,
        CounterOperandSourceError,
    > {
        let scoped: &'c AdmittedScopedCounterUnion<'d, 'c, 'c, 'c, 'c> = self.scoped_owner();
        let target = ScopedTarget::new(scoped, self.binding())?;
        Ok(self
            .entries()
            .iter()
            .map(move |candidate| CounterOperandPresenceItem {
                candidate,
                evidence: assess(candidate, &target),
            }))
    }
}
fn assess(
    candidate: &CounterOperandCandidate<'_, '_, '_, '_>,
    target: &ScopedTarget<'_, '_, '_, '_>,
) -> Result<DiagnosticPresenceEvidence, CounterOperandPresenceError> {
    assess_with(candidate, target, || {
        crate::counter_operand_candidates::read_name(candidate.physical_item().raw_item(), target)
    })
}
// Private fresh-read seam only: release always uses read_name on the actual item.
fn assess_with(
    candidate: &CounterOperandCandidate<'_, '_, '_, '_>,
    target: &ScopedTarget<'_, '_, '_, '_>,
    read: impl FnOnce() -> Result<CounterOperandNameRead, CounterOperandSourceError>,
) -> Result<DiagnosticPresenceEvidence, CounterOperandPresenceError> {
    use CounterOperandPresenceError as E;
    let retained = candidate.read().map_err(|e| E::Name(*e))?;
    let fresh = read().map_err(E::Name)?;
    if fresh != *retained {
        return Err(E::Diagnostic(DiagnosticPresenceError::ProofMismatch));
    }
    match fresh {
        CounterOperandNameRead::Aligned(e) => Ok(match e.relation() {
            CounterOperandNameRelation::Exact => DiagnosticPresenceEvidence::Exact,
            CounterOperandNameRelation::UnresolvedIndices => {
                DiagnosticPresenceEvidence::CompatibleIndexDamage
            }
            CounterOperandNameRelation::Contradictory { position, span, .. } => {
                DiagnosticPresenceEvidence::ExcludedIndex {
                    position,
                    source_span: span,
                }
            }
        }),
        CounterOperandNameRead::Unaligned(_) => {
            let raw = candidate.physical_item().raw_item();
            let framed = raw
                .diagnostic_code_name_projection()
                .map_err(|e| E::Diagnostic(DiagnosticPresenceError::Projection(e)))?;
            crate::presence_evidence::assess_unaligned(
                target.scoped_owner().document().source_bytes(),
                raw,
                &target.binding().pattern(),
                target,
                framed,
            )
            .map_err(E::Diagnostic)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AdmittedScopedCounterUnion, AsciiIndexPosition as P, CounterIndexSelection,
        CounterOperandBinding, CounterPropertySet, Group, ManagedBudget, NamePartPattern,
        NamePattern, ProjectionError, TmatsDocument,
    };
    fn fixture(
        f: impl FnOnce(
            &AdmittedScopedCounterUnion<'_, '_, '_, '_, '_>,
            CounterOperandBinding<'_, 'static>,
        ),
    ) {
        let mut budget = ManagedBudget::new(65536);
        let document =
            TmatsDocument::admit_source(b"G\\106:24;BROKEN;G\\106:24;", &mut budget).unwrap();
        let members = [NamePartPattern::new(b"WP", 4).unwrap()];
        let selection = [CounterIndexSelection::new(
            NamePattern::new(Group::D, true, &members).unwrap(),
            &[],
            P::PartIndex { part: 0, index: 3 },
        )
        .unwrap()];
        let set = CounterPropertySet::new(Group::D, 0, &selection).unwrap();
        let scoped = document
            .admit_scoped_counter_union(set, &[], &mut budget)
            .unwrap();
        // G106 API shape only: 106-24R1 Table 9-2 p.9-10, not a counter rule.
        let parts = [NamePartPattern::new(b"106", 0).unwrap()];
        let binding =
            CounterOperandBinding::new(NamePattern::new(Group::G, false, &parts).unwrap(), 0, &[])
                .unwrap();
        f(&scoped, binding)
    }
    #[test]
    fn retained_name_refusal_does_not_invoke_the_fresh_reader_or_hide_later_items() {
        fixture(|scoped, binding| {
            let target = ScopedTarget::new(scoped, binding).unwrap();
            let error = CounterOperandSourceError::Projection(ProjectionError::OutOfBounds);
            let first = scoped
                .counter_operand_candidates(binding)
                .unwrap()
                .next()
                .unwrap()
                .with_test_read_error(error);
            assert_eq!(
                assess_with(&first, &target, || panic!("re-read retained error")).unwrap_err(),
                CounterOperandPresenceError::Name(error)
            );
            assert_eq!(first.physical_ordinal(), 0);
            assert_eq!(first.read().err(), Some(&error));
            let later = scoped
                .counter_operand_candidates(binding)
                .unwrap()
                .nth(2)
                .unwrap();
            assert_eq!(
                assess(&later, &target).unwrap(),
                DiagnosticPresenceEvidence::Exact
            );
        });
    }
    #[test]
    fn fresh_read_errors_and_disagreement_with_retained_proof_are_typed_not_evidence() {
        fixture(|scoped, binding| {
            let target = ScopedTarget::new(scoped, binding).unwrap();
            let first = scoped
                .counter_operand_candidates(binding)
                .unwrap()
                .next()
                .unwrap();
            let error = CounterOperandSourceError::Projection(ProjectionError::OutOfBounds);
            let mut calls = 0;
            assert_eq!(
                assess_with(&first, &target, || {
                    calls += 1;
                    Err(error)
                })
                .unwrap_err(),
                CounterOperandPresenceError::Name(error)
            );
            assert_eq!(calls, 1);
            let raw = scoped
                .counter_operand_candidates(binding)
                .unwrap()
                .nth(1)
                .unwrap();
            assert_eq!(
                assess_with(&first, &target, || Ok(*raw.read().unwrap())).unwrap_err(),
                CounterOperandPresenceError::Diagnostic(DiagnosticPresenceError::ProofMismatch)
            );
            assert!(
                matches!(first.read(),Ok(CounterOperandNameRead::Aligned(e))if e.relation()==CounterOperandNameRelation::Exact)
            );
            assert_eq!(
                assess(&first, &target).unwrap(),
                DiagnosticPresenceEvidence::Exact
            );
        });
    }
}
