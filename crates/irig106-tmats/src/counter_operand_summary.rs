//! Complete source-bound diagnostic counts, never effective-field or record authority.
use crate::{
    AdmittedCounterOperandCandidates, CounterOperandCandidate, CounterOperandLocalError,
    CounterOperandLocalRead, CounterOperandNameRead, CounterOperandNameRelation,
    CounterOperandPresenceError, CounterOperandPresenceItem, CounterOperandSourceError,
    DecimalLocalRead, DecimalRange, DiagnosticPresenceEvidence, DiagnosticPresenceStatus,
};
use std::{fmt, iter::FusedIterator};

/// An operation refusal withholds the whole summary; item views remain replayable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterOperandSummaryError {
    Request(CounterOperandSourceError),
    Presence {
        physical_ordinal: usize,
        error: CounterOperandPresenceError,
    },
    Local {
        physical_ordinal: usize,
        error: CounterOperandLocalError,
    },
    ProofMismatch {
        physical_ordinal: usize,
    },
    CountOverflow,
}
/// Counts of this successful full scan only, not field states, rule/record
/// coverage, uniqueness or a preferred value. Private fields, no public builder.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CounterOperandDiagnosticCounts {
    scanned: usize,
    exact: usize,
    compatible: usize,
    analysis: usize,
    excluded: usize,
    layout: usize,
    accepted: usize,
    unavailable: usize,
    invalid: usize,
}
impl CounterOperandDiagnosticCounts {
    pub fn scanned_regions(&self) -> usize {
        self.scanned
    }
    pub fn exact_matches(&self) -> usize {
        self.exact
    }
    pub fn compatible_damage(&self) -> usize {
        self.compatible
    }
    pub fn analysis_required(&self) -> usize {
        self.analysis
    }
    pub fn excluded_regions(&self) -> usize {
        self.excluded
    }
    pub fn layout_regions(&self) -> usize {
        self.layout
    }
    pub fn accepted_values(&self) -> usize {
        self.accepted
    }
    pub fn unavailable_values(&self) -> usize {
        self.unavailable
    }
    pub fn invalid_values(&self) -> usize {
        self.invalid
    }
    fn zero() -> Self {
        Self {
            scanned: 0,
            exact: 0,
            compatible: 0,
            analysis: 0,
            excluded: 0,
            layout: 0,
            accepted: 0,
            unavailable: 0,
            invalid: 0,
        }
    }
    fn status(&self) -> DiagnosticPresenceStatus {
        if self.exact > 0 {
            DiagnosticPresenceStatus::Present
        } else if self.compatible > 0 {
            DiagnosticPresenceStatus::CannotEvaluate
        } else if self.analysis > 0 {
            DiagnosticPresenceStatus::AnalysisRequired
        } else {
            DiagnosticPresenceStatus::Absent
        }
    }
    fn record(&mut self, category: Category) -> Result<(), CounterOperandSummaryError> {
        let mut next = *self;
        increment(&mut next.scanned)?;
        match category {
            Category::Exact(local) => {
                increment(&mut next.exact)?;
                increment(match local {
                    LocalCategory::Accepted => &mut next.accepted,
                    LocalCategory::Unavailable => &mut next.unavailable,
                    LocalCategory::Invalid => &mut next.invalid,
                })?;
            }
            Category::Compatible => increment(&mut next.compatible)?,
            Category::Analysis => increment(&mut next.analysis)?,
            Category::Excluded => increment(&mut next.excluded)?,
            Category::Layout => increment(&mut next.layout)?,
        }
        *self = next;
        Ok(())
    }
}
fn increment(n: &mut usize) -> Result<(), CounterOperandSummaryError> {
    *n = n
        .checked_add(1)
        .ok_or(CounterOperandSummaryError::CountOverflow)?;
    Ok(())
}

/// A borrowed original presence item and optional independent local result.
/// Only Exact attempts a value read; None is not Missing/default. Retained
/// result/view controls and all backing need same-domain managed accounting.
pub struct CounterOperandObservation<'c, 'i, 'd, 'p, 'b> {
    presence: CounterOperandPresenceItem<'c, 'i, 'd, 'p, 'b>,
    range: DecimalRange,
    local: Option<Result<CounterOperandLocalRead<'d>, CounterOperandLocalError>>,
}
impl<'c, 'i, 'd, 'p, 'b> CounterOperandObservation<'c, 'i, 'd, 'p, 'b> {
    pub fn presence(&self) -> &CounterOperandPresenceItem<'c, 'i, 'd, 'p, 'b> {
        &self.presence
    }
    pub fn candidate(&self) -> &'c CounterOperandCandidate<'i, 'd, 'p, 'b> {
        self.presence.candidate()
    }
    pub fn physical_ordinal(&self) -> usize {
        self.presence.physical_ordinal()
    }
    pub fn range(&self) -> DecimalRange {
        self.range
    }
    pub fn local_read(
        &self,
    ) -> Option<Result<&CounterOperandLocalRead<'d>, &CounterOperandLocalError>> {
        self.local.as_ref().map(Result::as_ref)
    }
}
impl fmt::Debug for CounterOperandObservation<'_, '_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterOperandObservation")
            .field("physical_ordinal", &self.physical_ordinal())
            .field("range", &self.range)
            .field("presence", &self.presence.evidence())
            .field("local", &self.local)
            .finish_non_exhaustive()
    }
}
/// Full diagnostic result tied to the ACTUAL retained inventory and range even
/// when empty. Present is not uniqueness; compatible/analysis counts survive it.
/// Absent concerns this available input only and never authorizes Missing/default
/// or semantic false. No field/record state, usable N, member/index or pass follows.
/// Real rule/basis/applicability/default and assembled-record INT-031/034/048
/// gates remain required. Inspection allocates nothing and changes no ledger;
/// retained controls/backing stay separately accounted in the aggregate domain.
pub struct CounterOperandDiagnosticSummary<'c, 'i, 'd, 'p, 'b> {
    inventory: &'c AdmittedCounterOperandCandidates<'i, 'd, 'p, 'b>,
    range: DecimalRange,
    counts: CounterOperandDiagnosticCounts,
}
impl<'c, 'i, 'd, 'p, 'b> CounterOperandDiagnosticSummary<'c, 'i, 'd, 'p, 'b> {
    pub fn inventory(&self) -> &'c AdmittedCounterOperandCandidates<'i, 'd, 'p, 'b> {
        self.inventory
    }
    pub fn range(&self) -> DecimalRange {
        self.range
    }
    pub fn counts(&self) -> CounterOperandDiagnosticCounts {
        self.counts
    }
    /// Diagnostic status only; there is deliberately no semantic bool accessor.
    pub fn status(&self) -> DiagnosticPresenceStatus {
        self.counts.status()
    }
    pub fn items(
        &self,
    ) -> Result<
        impl FusedIterator<Item = CounterOperandObservation<'c, 'i, 'd, 'p, 'b>> + 'c,
        CounterOperandSourceError,
    > {
        self.inventory.diagnostic_observations(self.range)
    }
}
impl fmt::Debug for CounterOperandDiagnosticSummary<'_, '_, '_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CounterOperandDiagnosticSummary")
            .field("range", &self.range)
            .field("counts", &self.counts)
            .finish_non_exhaustive()
    }
}
impl<'i, 'd, 'p, 'b> AdmittedCounterOperandCandidates<'i, 'd, 'p, 'b> {
    /// Fresh fused observations of EVERY physical candidate, in order. Source
    /// guards precede even empty cursors. Per-item errors stay located and do not
    /// stop later iteration. No filter, source copy, local-result array or ledger
    /// change. Each exact name reads only its own original raw value under the
    /// supplied range; that range is not proof of correct reviewed dispatch.
    pub fn diagnostic_observations<'c>(
        &'c self,
        range: DecimalRange,
    ) -> Result<
        impl FusedIterator<Item = CounterOperandObservation<'c, 'i, 'd, 'p, 'b>> + 'c,
        CounterOperandSourceError,
    > {
        let items = self.diagnostic_presence_items()?;
        Ok(items.map(move |presence| {
            let candidate = presence.candidate();
            observe_with(presence, range, || candidate.read_decimal_local(range))
        }))
    }
    /// Complete checked #215 diagnostic reduction; no early success after Exact,
    /// repeats or local Invalid. Any request/item/local error, invariant failure
    /// or overflow withholds the entire summary, leaving all original data and
    /// the ledger unchanged. Replay via items() retains original provenance and
    /// warnings, including empty/no-exact cases. No field/default resolver or N.
    pub fn diagnostic_summary<'c>(
        &'c self,
        range: DecimalRange,
    ) -> Result<CounterOperandDiagnosticSummary<'c, 'i, 'd, 'p, 'b>, CounterOperandSummaryError>
    {
        let items = self
            .diagnostic_observations(range)
            .map_err(CounterOperandSummaryError::Request)?;
        let counts = reduce(items.map(|item| classify(&item)))?;
        Ok(CounterOperandDiagnosticSummary {
            inventory: self,
            range,
            counts,
        })
    }
}
// Private injection seam; production always reads the actual candidate/range.
fn observe_with<'c, 'i, 'd, 'p, 'b>(
    presence: CounterOperandPresenceItem<'c, 'i, 'd, 'p, 'b>,
    range: DecimalRange,
    read: impl FnOnce() -> Result<CounterOperandLocalRead<'d>, CounterOperandLocalError>,
) -> CounterOperandObservation<'c, 'i, 'd, 'p, 'b> {
    let local = if presence.evidence() == Ok(DiagnosticPresenceEvidence::Exact) {
        Some(read())
    } else {
        None
    };
    CounterOperandObservation {
        presence,
        range,
        local,
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LocalCategory {
    Accepted,
    Unavailable,
    Invalid,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Category {
    Exact(LocalCategory),
    Compatible,
    Analysis,
    Excluded,
    Layout,
}
fn classify(
    item: &CounterOperandObservation<'_, '_, '_, '_, '_>,
) -> Result<Category, CounterOperandSummaryError> {
    use CounterOperandSummaryError as E;
    let ordinal = item.physical_ordinal();
    let presence = item.presence.evidence().map_err(|error| E::Presence {
        physical_ordinal: ordinal,
        error,
    })?;
    let name = item.candidate().read().map_err(|error| E::Presence {
        physical_ordinal: ordinal,
        error: CounterOperandPresenceError::Name(*error),
    })?;
    let exact = presence == DiagnosticPresenceEvidence::Exact;
    if exact
        != matches!(name,CounterOperandNameRead::Aligned(e)if e.relation()==CounterOperandNameRelation::Exact)
        || (!exact && item.local.is_some())
    {
        return Err(E::ProofMismatch {
            physical_ordinal: ordinal,
        });
    }
    Ok(match presence {
        DiagnosticPresenceEvidence::Exact => {
            let local = item
                .local_read()
                .ok_or(E::ProofMismatch {
                    physical_ordinal: ordinal,
                })?
                .map_err(|error| E::Local {
                    physical_ordinal: ordinal,
                    error: *error,
                })?;
            let CounterOperandLocalRead::Exact(local) = local else {
                return Err(E::ProofMismatch {
                    physical_ordinal: ordinal,
                });
            };
            Category::Exact(match local {
                DecimalLocalRead::Accepted(_) => LocalCategory::Accepted,
                DecimalLocalRead::Unavailable(_) => LocalCategory::Unavailable,
                DecimalLocalRead::Invalid(_) => LocalCategory::Invalid,
            })
        }
        DiagnosticPresenceEvidence::CompatibleIndexDamage
        | DiagnosticPresenceEvidence::CompatibleNameCompletion => Category::Compatible,
        DiagnosticPresenceEvidence::AnalysisRequired => Category::Analysis,
        DiagnosticPresenceEvidence::ExcludedFamily(_)
        | DiagnosticPresenceEvidence::ExcludedIndex { .. } => Category::Excluded,
        DiagnosticPresenceEvidence::NoDiagnosticName => {
            if crate::document_presence::layout_only(item.candidate().physical_item().raw_item())
                .map_err(|error| E::Presence {
                    physical_ordinal: ordinal,
                    error: CounterOperandPresenceError::Diagnostic(error),
                })?
            {
                Category::Layout
            } else {
                Category::Analysis
            }
        }
    })
}
fn reduce(
    items: impl Iterator<Item = Result<Category, CounterOperandSummaryError>>,
) -> Result<CounterOperandDiagnosticCounts, CounterOperandSummaryError> {
    let mut counts = CounterOperandDiagnosticCounts::zero();
    for item in items {
        counts.record(item?)?;
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AsciiIndexPosition as P, CounterIndexSelection, CounterOperandBinding, CounterPropertySet,
        Group, ManagedBudget, NamePartPattern, NamePattern, ProjectionError, TmatsDocument,
    };
    #[test]
    fn every_counter_overflow_preserves_the_entire_prior_state_on_both_widths() {
        for (field, category) in [
            (0, Category::Layout),
            (1, Category::Exact(LocalCategory::Accepted)),
            (2, Category::Compatible),
            (3, Category::Analysis),
            (4, Category::Excluded),
            (5, Category::Layout),
            (6, Category::Exact(LocalCategory::Accepted)),
            (7, Category::Exact(LocalCategory::Unavailable)),
            (8, Category::Exact(LocalCategory::Invalid)),
        ] {
            let mut counts = CounterOperandDiagnosticCounts::zero();
            *match field {
                0 => &mut counts.scanned,
                1 => &mut counts.exact,
                2 => &mut counts.compatible,
                3 => &mut counts.analysis,
                4 => &mut counts.excluded,
                5 => &mut counts.layout,
                6 => &mut counts.accepted,
                7 => &mut counts.unavailable,
                8 => &mut counts.invalid,
                _ => unreachable!(),
            } = usize::MAX;
            let before = counts;
            assert_eq!(
                counts.record(category),
                Err(CounterOperandSummaryError::CountOverflow)
            );
            assert_eq!(counts, before, "counter {field}");
        }
        let mut counts = CounterOperandDiagnosticCounts::zero();
        counts.scanned = usize::MAX - 1;
        counts.record(Category::Layout).unwrap();
        assert_eq!(counts.scanned, usize::MAX);
        assert_eq!(counts.layout, 1);
        println!(
            "operand summary pointer_bits={} overflow_fields=9",
            usize::BITS
        );
    }
    #[test]
    fn synthetic_status_combinations_keep_residual_uncertainty_and_every_local_category() {
        for exact in 0..=3 {
            for compatible in 0..=2 {
                for analysis in 0..=2 {
                    for excluded in 0..=1 {
                        for layout in 0..=1 {
                            let mut c = CounterOperandDiagnosticCounts::zero();
                            for i in 0..exact {
                                c.record(Category::Exact(match i {
                                    0 => LocalCategory::Accepted,
                                    1 => LocalCategory::Unavailable,
                                    _ => LocalCategory::Invalid,
                                }))
                                .unwrap();
                            }
                            for _ in 0..compatible {
                                c.record(Category::Compatible).unwrap();
                            }
                            for _ in 0..analysis {
                                c.record(Category::Analysis).unwrap();
                            }
                            for _ in 0..excluded {
                                c.record(Category::Excluded).unwrap();
                            }
                            for _ in 0..layout {
                                c.record(Category::Layout).unwrap();
                            }
                            let expected = if exact > 0 {
                                DiagnosticPresenceStatus::Present
                            } else if compatible > 0 {
                                DiagnosticPresenceStatus::CannotEvaluate
                            } else if analysis > 0 {
                                DiagnosticPresenceStatus::AnalysisRequired
                            } else {
                                DiagnosticPresenceStatus::Absent
                            };
                            assert_eq!(c.status(), expected);
                            assert_eq!(
                                c.scanned,
                                exact + compatible + analysis + excluded + layout
                            );
                            assert_eq!((c.compatible, c.analysis), (compatible, analysis));
                            assert_eq!(c.accepted + c.unavailable + c.invalid, c.exact);
                        }
                    }
                }
            }
        }
    }
    fn fixture(f: impl FnOnce(&AdmittedCounterOperandCandidates<'_, '_, '_, '_>)) {
        let mut budget = ManagedBudget::new(65536);
        let document =
            TmatsDocument::admit_source(b"G\\106:24;BROKEN;G\\106:24;", &mut budget).unwrap();
        let members = [NamePartPattern::new(b"WP", 4).unwrap()];
        let selections = [CounterIndexSelection::new(
            NamePattern::new(Group::D, true, &members).unwrap(),
            &[],
            P::PartIndex { part: 0, index: 3 },
        )
        .unwrap()];
        let set = CounterPropertySet::new(Group::D, 0, &selections).unwrap();
        let scoped = document
            .admit_scoped_counter_union(set, &[], &mut budget)
            .unwrap();
        // G106 local-range API shape only: 106-24R1 Table 9-2 p.9-10.
        let parts = [NamePartPattern::new(b"106", 0).unwrap()];
        let binding =
            CounterOperandBinding::new(NamePattern::new(Group::G, false, &parts).unwrap(), 0, &[])
                .unwrap();
        let inventory = scoped
            .admit_counter_operand_candidates(binding, &mut budget)
            .unwrap();
        f(&inventory)
    }
    #[test]
    fn late_errors_and_local_gate_disagreement_withhold_the_whole_summary() {
        let error = CounterOperandSummaryError::Presence {
            physical_ordinal: 2,
            error: crate::CounterOperandPresenceError::Name(CounterOperandSourceError::Projection(
                ProjectionError::OutOfBounds,
            )),
        };
        for prefix in [
            vec![Category::Exact(LocalCategory::Accepted)],
            vec![
                Category::Exact(LocalCategory::Accepted),
                Category::Exact(LocalCategory::Accepted),
            ],
            vec![Category::Exact(LocalCategory::Invalid)],
        ] {
            assert_eq!(
                reduce(
                    prefix
                        .into_iter()
                        .map(Ok)
                        .chain(std::iter::once(Err(error)))
                )
                .unwrap_err(),
                error
            );
        }
        fixture(|inventory| {
            let range = DecimalRange::new(0, 99).unwrap();
            let mut items = inventory.diagnostic_presence_items().unwrap();
            let first = items.next().unwrap();
            let candidate = first.candidate();
            let first = observe_with(first, range, || candidate.read_decimal_local(range));
            assert_eq!(
                classify(&first).unwrap(),
                Category::Exact(LocalCategory::Accepted)
            );
            let raw = items.next().unwrap();
            let raw = observe_with(raw, range, || panic!("local read on non-exact"));
            assert!(raw.local_read().is_none());
            assert_eq!(classify(&raw).unwrap(), Category::Analysis);
            let last = observe_with(items.next().unwrap(), range, || {
                Err(CounterOperandLocalError::MissingValueSpan)
            });
            let expected = CounterOperandSummaryError::Local {
                physical_ordinal: 2,
                error: CounterOperandLocalError::MissingValueSpan,
            };
            assert_eq!(
                reduce([classify(&first), classify(&raw), classify(&last)].into_iter())
                    .unwrap_err(),
                expected
            );
            let raw = inventory
                .diagnostic_presence_items()
                .unwrap()
                .nth(1)
                .unwrap();
            let mut illicit = observe_with(raw, range, || panic!("non-exact local read"));
            illicit.local = Some(Err(CounterOperandLocalError::MissingValueSpan));
            assert_eq!(
                classify(&illicit),
                Err(CounterOperandSummaryError::ProofMismatch {
                    physical_ordinal: 1
                })
            );
            let p = inventory
                .diagnostic_presence_items()
                .unwrap()
                .next()
                .unwrap();
            let name = *p.candidate().read().unwrap();
            let mismatch = observe_with(p, range, || Ok(CounterOperandLocalRead::NotExact(name)));
            assert_eq!(
                classify(&mismatch),
                Err(CounterOperandSummaryError::ProofMismatch {
                    physical_ordinal: 0
                })
            );
            let p = inventory
                .diagnostic_presence_items()
                .unwrap()
                .next()
                .unwrap();
            let candidate = p.candidate();
            let mut missing = observe_with(p, range, || candidate.read_decimal_local(range));
            missing.local = None;
            assert_eq!(
                classify(&missing),
                Err(CounterOperandSummaryError::ProofMismatch {
                    physical_ordinal: 0
                })
            );
        });
    }
}
