//! Complete raw-text presence reduction, not record/field qualification.
use crate::{
    DiagnosticPresenceError, DiagnosticPresenceEvidence, NameMatch, NamePattern, ProjectionError,
    RawItem, RawItems, TmatsDocument,
};
use std::{
    fmt,
    iter::{Enumerate, FusedIterator},
};

/// Diagnostic answer for this supplied text/full key only. No record eligibility,
/// completeness, linked-scope availability, scalar validity or defaults inferred.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticPresenceStatus {
    Present,
    Absent,
    CannotEvaluate,
    AnalysisRequired,
}
/// Fixed-size counts from one COMPLETE successful scan. Unknown states stay
/// distinct; a partial/error traversal cannot construct a successful report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiagnosticPresenceSummary {
    scanned: usize,
    exact: usize,
    compatible: usize,
    analysis: usize,
    excluded: usize,
    layout: usize,
}
impl DiagnosticPresenceSummary {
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
    pub fn status(&self) -> DiagnosticPresenceStatus {
        use DiagnosticPresenceStatus::*;
        if self.exact > 0 {
            Present
        } else if self.compatible > 0 {
            CannotEvaluate
        } else if self.analysis > 0 {
            AnalysisRequired
        } else {
            Absent
        }
    }
    /// Raw diagnostic bool only; use qualified_summary for semantic predicates.
    pub fn diagnostic_known_is_specified(&self) -> Option<bool> {
        match self.status() {
            DiagnosticPresenceStatus::Present => Some(true),
            DiagnosticPresenceStatus::Absent => Some(false),
            _ => None,
        }
    }
    /// Complement only known truth; never turn either uncertainty into a bool.
    pub fn diagnostic_known_is_not_specified(&self) -> Option<bool> {
        self.diagnostic_known_is_specified().map(|b| !b)
    }
    fn record(&mut self, category: Category) -> Result<(), DiagnosticPresenceError> {
        let mut next = *self;
        next.scanned = next
            .scanned
            .checked_add(1)
            .ok_or(DiagnosticPresenceError::CountOverflow)?;
        let count = match category {
            Category::Exact => &mut next.exact,
            Category::Compatible => &mut next.compatible,
            Category::Analysis => &mut next.analysis,
            Category::Excluded => &mut next.excluded,
            Category::Layout => &mut next.layout,
        };
        *count = count
            .checked_add(1)
            .ok_or(DiagnosticPresenceError::CountOverflow)?;
        *self = next;
        Ok(())
    }
}
/// Borrowed query with caller-reviewed definition/full-key binding. The key is
/// identity only; no candidate is imported from its source document. Retained
/// query/report/items/keys/backing need the host's same aggregate accounting.
pub struct DiagnosticPresenceQuery<'d, 'p, 'k> {
    document: &'d TmatsDocument,
    pattern: NamePattern<'p>,
    key: &'k NameMatch<'k>,
}
impl<'d, 'p, 'k> DiagnosticPresenceQuery<'d, 'p, 'k> {
    /// Fresh exhaustive physical order, including errors/no-name/duplicates.
    /// Does not borrow the query object or consume a shared cursor.
    pub fn items(&self) -> DiagnosticPresenceItems<'d, 'p, 'k> {
        DiagnosticPresenceItems {
            items: self.document.raw_items().enumerate(),
            pattern: self.pattern,
            key: self.key,
        }
    }
    /// Compose a complete diagnostic scan with explicit record/revision facts and
    /// a per-query access policy. Empty/padding/visibly cut text cannot be upgraded
    /// by supplied Complete evidence. Typed errors withhold the entire result.
    /// The host still owes correct source/scope/basis binding; no record classifier,
    /// defaults, value validity, linked-record availability or governance is inferred.
    pub fn qualified_summary<'a>(
        &self,
        record: crate::PresenceRecordEvidence,
        access: crate::PresenceAccess<'a>,
    ) -> Result<crate::QualifiedPresence<'a>, DiagnosticPresenceError> {
        Ok(crate::qualified_presence::qualify(
            self.summary()?,
            self.document.source_bytes(),
            record,
            access,
        ))
    }
    /// Scan all items; no early exit even for Exact. Any typed error withholds
    /// the entire report. Allocation-free, no source/key/ledger mutation. Repeated
    /// calls rescan; no throughput or whole-parser memory/RSS claim is made.
    pub fn summary(&self) -> Result<DiagnosticPresenceSummary, DiagnosticPresenceError> {
        reduce(self.items().map(|item| classify(&item)))
    }
}
impl TmatsDocument {
    /// Diagnostic presence in this supplied available text/full-key scope.
    /// Marker then request validation precede empty/no-name success. Absent
    /// concerns only this input; it does not assert session/record completeness,
    /// establish a linked scope or authorize INT-031 governing/semantic access.
    /// Host record/edition/condition binding remains separate. No defaults,
    /// registry selection, scalar winner, source repair or owned result index.
    pub fn diagnostic_presence<'d, 'p, 'k>(
        &'d self,
        pattern: NamePattern<'p>,
        key: &'k NameMatch<'k>,
    ) -> Result<DiagnosticPresenceQuery<'d, 'p, 'k>, DiagnosticPresenceError> {
        self.check_leading_encoding_marker().map_err(|m| {
            DiagnosticPresenceError::Projection(ProjectionError::UnsupportedLeadingMarker(m))
        })?;
        if !pattern.accepts_key(key) {
            return Err(DiagnosticPresenceError::KeyPatternMismatch);
        }
        Ok(DiagnosticPresenceQuery {
            document: self,
            pattern,
            key,
        })
    }
}
/// Each original item/ordinal and its unchanged per-item evidence or failure.
/// Debug prints metadata only; use raw_item explicitly for original bytes.
pub struct DiagnosticPresenceItem<'d> {
    ordinal: usize,
    item: RawItem<'d>,
    evidence: Result<DiagnosticPresenceEvidence, DiagnosticPresenceError>,
}
impl<'d> DiagnosticPresenceItem<'d> {
    pub fn physical_ordinal(&self) -> usize {
        self.ordinal
    }
    pub fn raw_item(&self) -> &RawItem<'d> {
        &self.item
    }
    pub fn evidence(&self) -> Result<DiagnosticPresenceEvidence, DiagnosticPresenceError> {
        self.evidence
    }
}
/// Lazy exhaustive source traversal, with no collection/allocation or filtering.
pub struct DiagnosticPresenceItems<'d, 'p, 'k> {
    items: Enumerate<RawItems<'d>>,
    pattern: NamePattern<'p>,
    key: &'k NameMatch<'k>,
}
impl<'d> Iterator for DiagnosticPresenceItems<'d, '_, '_> {
    type Item = DiagnosticPresenceItem<'d>;
    fn next(&mut self) -> Option<Self::Item> {
        let (ordinal, item) = self.items.next()?;
        let evidence = item.diagnostic_presence_evidence(&self.pattern, self.key);
        Some(DiagnosticPresenceItem {
            ordinal,
            item,
            evidence,
        })
    }
}
impl FusedIterator for DiagnosticPresenceItems<'_, '_, '_> {}
impl fmt::Debug for DiagnosticPresenceQuery<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DiagnosticPresenceQuery")
            .finish_non_exhaustive()
    }
}
impl fmt::Debug for DiagnosticPresenceItems<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DiagnosticPresenceItems")
            .finish_non_exhaustive()
    }
}
impl fmt::Debug for DiagnosticPresenceItem<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DiagnosticPresenceItem")
            .field("physical_ordinal", &self.ordinal)
            .field("raw_span", &self.item.region().raw_span())
            .field("evidence", &self.evidence)
            .finish()
    }
}
#[derive(Clone, Copy)]
enum Category {
    Exact,
    Compatible,
    Analysis,
    Excluded,
    Layout,
}
fn classify(item: &DiagnosticPresenceItem<'_>) -> Result<Category, DiagnosticPresenceError> {
    use DiagnosticPresenceEvidence::*;
    Ok(match item.evidence? {
        Exact => Category::Exact,
        CompatibleIndexDamage | CompatibleNameCompletion => Category::Compatible,
        AnalysisRequired => Category::Analysis,
        ExcludedFamily(_) | ExcludedIndex { .. } => Category::Excluded,
        NoDiagnosticName => {
            if layout_only(&item.item)? {
                Category::Layout
            } else {
                Category::Analysis
            }
        }
    })
}
// Shared checked INT-035 layout test; actual terminator only, no repair.
pub(crate) fn layout_only(item: &RawItem<'_>) -> Result<bool, DiagnosticPresenceError> {
    let raw = item.raw_bytes();
    let body = if item.region().semicolon_span().is_some() {
        raw.get(
            ..raw
                .len()
                .checked_sub(1)
                .ok_or(DiagnosticPresenceError::ProofMismatch)?,
        )
        .ok_or(DiagnosticPresenceError::ProofMismatch)?
    } else {
        raw
    };
    Ok(body.iter().all(crate::findings::is_layout))
}
// Private finite-category seam; production supplies a fresh complete item scan.
fn reduce(
    items: impl Iterator<Item = Result<Category, DiagnosticPresenceError>>,
) -> Result<DiagnosticPresenceSummary, DiagnosticPresenceError> {
    let mut report = DiagnosticPresenceSummary {
        scanned: 0,
        exact: 0,
        compatible: 0,
        analysis: 0,
        excluded: 0,
        layout: 0,
    };
    for item in items {
        report.record(item?)?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn zero() -> DiagnosticPresenceSummary {
        DiagnosticPresenceSummary {
            scanned: 0,
            exact: 0,
            compatible: 0,
            analysis: 0,
            excluded: 0,
            layout: 0,
        }
    }
    #[test]
    fn all_synthetic_category_counts_follow_the_presence_truth_table() {
        let categories = [
            Category::Exact,
            Category::Compatible,
            Category::Analysis,
            Category::Excluded,
            Category::Layout,
        ];
        for mut code in 0..243 {
            let mut n = [0; 5];
            for count in &mut n {
                *count = code % 3;
                code /= 3;
            }
            let mut report = zero();
            for (category, &count) in categories.iter().zip(&n) {
                for _ in 0..count {
                    report.record(*category).unwrap();
                }
            }
            let expected = if n[0] != 0 {
                DiagnosticPresenceStatus::Present
            } else if n[1] != 0 {
                DiagnosticPresenceStatus::CannotEvaluate
            } else if n[2] != 0 {
                DiagnosticPresenceStatus::AnalysisRequired
            } else {
                DiagnosticPresenceStatus::Absent
            };
            assert_eq!(report.status(), expected);
            assert_eq!(report.scanned_regions(), n.iter().sum());
            assert_eq!(
                [
                    report.exact_matches(),
                    report.compatible_damage(),
                    report.analysis_required(),
                    report.excluded_regions(),
                    report.layout_regions()
                ],
                n
            );
        }
    }
    #[test]
    fn count_overflow_and_operational_error_never_publish_a_partial_success() {
        let mut total = zero();
        total.scanned = usize::MAX;
        let before = total;
        assert_eq!(
            total.record(Category::Exact),
            Err(DiagnosticPresenceError::CountOverflow)
        );
        assert_eq!(total, before);
        for category in [
            Category::Exact,
            Category::Compatible,
            Category::Analysis,
            Category::Excluded,
            Category::Layout,
        ] {
            let mut report = zero();
            match category {
                Category::Exact => report.exact = usize::MAX,
                Category::Compatible => report.compatible = usize::MAX,
                Category::Analysis => report.analysis = usize::MAX,
                Category::Excluded => report.excluded = usize::MAX,
                Category::Layout => report.layout = usize::MAX,
            };
            let before = report;
            assert_eq!(
                report.record(category),
                Err(DiagnosticPresenceError::CountOverflow)
            );
            assert_eq!(report, before);
        }
        let facts = [
            Ok(Category::Exact),
            Err(DiagnosticPresenceError::ProofMismatch),
        ]
        .into_iter()
        .chain(std::iter::from_fn(|| panic!("pulled past typed failure")));
        assert_eq!(reduce(facts), Err(DiagnosticPresenceError::ProofMismatch));
        let doc = TmatsDocument::copy_source(b"T-1\\ID:v;").unwrap();
        let failed = DiagnosticPresenceItem {
            ordinal: 0,
            item: doc.raw_items().next().unwrap(),
            evidence: Err(DiagnosticPresenceError::ProofMismatch),
        };
        assert_eq!(
            failed.evidence(),
            Err(DiagnosticPresenceError::ProofMismatch)
        );
        assert!(matches!(
            classify(&failed),
            Err(DiagnosticPresenceError::ProofMismatch)
        ));
        assert_eq!(failed.raw_item().raw_bytes(), b"T-1\\ID:v;");
        println!("pointer_bits={} checked_categories=5", usize::BITS);
    }
}
