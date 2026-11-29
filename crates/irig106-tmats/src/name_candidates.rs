//! Document-local diagnostic structural scanning; not semantic field resolution.
use crate::{
    NameMatch, NameMatchError, NamePattern, RawItem, RawItems, TmatsDocument,
    UnsupportedEncodingMarker,
};
use std::{
    fmt,
    iter::{Enumerate, FusedIterator},
};

/// A structural match or matching refusal, paired with its original raw item.
///
/// Neither branch proves field validity, record usability, semantic presence or
/// governance. Errors are not candidates with usable keys or successful absence.
pub struct NameCandidate<'a> {
    ordinal: usize,
    item: RawItem<'a>,
    matched: Result<NameMatch<'a>, NameMatchError>,
}
impl<'a> NameCandidate<'a> {
    /// Zero-based physical region ordinal, local to this immutable document.
    /// Counts malformed/layout regions too; not a persisted/cross-document ID.
    pub fn physical_ordinal(&self) -> usize {
        self.ordinal
    }
    pub fn raw_item(&self) -> &RawItem<'a> {
        &self.item
    }
    /// Structural key only, or the original matching refusal.
    pub fn matched_name(&self) -> Result<&NameMatch<'a>, &NameMatchError> {
        self.matched.as_ref()
    }
}
impl fmt::Debug for NameCandidate<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NameCandidate")
            .field("physical_ordinal", &self.ordinal)
            .field("raw_span", &self.item.region().raw_span())
            .field("matched", &self.matched.is_ok())
            .finish_non_exhaustive()
    }
}

/// Lazy structural matches/refusals in original physical source order.
///
/// No result index is collected. Each attempted match has the existing
/// fallible capture allocation of RawItem::match_name; retained outputs are
/// caller-owned, not automatically budget-admitted. Definition metadata and
/// edition selection remain caller responsibilities. This is not a registry
/// query, wildcard syntax, qualified-record access or a typed getter. The
/// explicit with_exact_key filter supplies diagnostic canonical-key selection.
pub struct NameCandidates<'d, 'p> {
    items: Enumerate<RawItems<'d>>,
    pattern: NamePattern<'p>,
}
impl TmatsDocument {
    /// Scan one document with explicit reviewed structural definition metadata.
    ///
    /// INT-036/037/038 and 106-24R1 Ch9 section 9.4.2, p. 9-2 supply the
    /// existing matcher rules. A leading marker refuses before iteration,
    /// never empty success. Whole matches and matching errors retain their raw
    /// item and physical ordinal; nonmatching names are skipped. Values do not
    /// select candidates. Raw-only suffixes do not acquire fabricated names.
    /// Errors include names whose group cannot be safely projected, even when
    /// their visible prefix suggests another group; they are scan diagnostics,
    /// not evidence that the requested definition has an erroneous value.
    ///
    /// All duplicate spellings/values remain in source order. No record/field
    /// qualification is computed or upgraded; this diagnostic scan does not
    /// authorize semantic/governing access under INT-031. Matching errors and
    /// exhaustion do not prove absence or enable defaults. Findings/raw replay
    /// remain available unchanged. No aggregate capture-memory bound is claimed.
    pub fn name_candidates<'d, 'p>(
        &'d self,
        pattern: NamePattern<'p>,
    ) -> Result<NameCandidates<'d, 'p>, UnsupportedEncodingMarker> {
        self.check_leading_encoding_marker()?;
        Ok(NameCandidates {
            items: self.raw_items().enumerate(),
            pattern,
        })
    }
}
impl<'d> Iterator for NameCandidates<'d, '_> {
    type Item = NameCandidate<'d>;
    fn next(&mut self) -> Option<Self::Item> {
        for (ordinal, item) in self.items.by_ref() {
            let matched = match item.match_name(&self.pattern) {
                Ok(None) => continue,
                Ok(Some(name)) => Ok(name),
                Err(error) => Err(error),
            };
            return Some(NameCandidate {
                ordinal,
                item,
                matched,
            });
        }
        None
    }
}
impl FusedIterator for NameCandidates<'_, '_> {}
impl fmt::Debug for NameCandidates<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NameCandidates").finish_non_exhaustive()
    }
}

/// The complete supplied key does not fit the scan's structural metadata.
/// This is an unavailable query, not a successful empty result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyPatternMismatch;

/// Lazy exact-key matches and preserved scan errors, in original source order.
///
/// The borrowed key supplies identity only, not candidates from its document.
/// No result index, copying or additional capture allocation is introduced;
/// existing per-item captures remain fallible/caller-owned and unbudgeted.
/// No scalar/field/record state, default or governing association is established.
pub struct ExactNameCandidates<'d, 'p, 'k> {
    candidates: NameCandidates<'d, 'p>,
    key: &'k NameMatch<'k>,
}
impl<'d, 'p> NameCandidates<'d, 'p> {
    /// Filter the remaining scan by complete key, keeping every scan refusal.
    ///
    /// INT-036/038/039; L3-VIEW-001/002 and L3-VIEW-059/060. Before iteration,
    /// require the key's group, occurrence presence, ordered literals and index
    /// arities to fit the supplied pattern. Unsupported pairing refuses rather
    /// than masquerading as an empty successful query. No private grammar,
    /// field-value parse, numeric range check or missing occurrence is inferred.
    ///
    /// Values do not select matches. Exact repeats and canonical spelling
    /// variants keep every original ordinal/raw item. Scan errors (including
    /// foreign-group projection failures) remain errors, not evidence that the
    /// requested key has a bad value. Exhaustion does not prove semantic absence.
    /// This remains diagnostic access, not authorization under INT-031 or a
    /// replacement for record qualifications, source provenance or owner budgets.
    pub fn with_exact_key<'k>(
        self,
        key: &'k NameMatch<'k>,
    ) -> Result<ExactNameCandidates<'d, 'p, 'k>, KeyPatternMismatch> {
        if !self.pattern.accepts_key(key) {
            return Err(KeyPatternMismatch);
        }
        Ok(ExactNameCandidates {
            candidates: self,
            key,
        })
    }
}
impl<'d> Iterator for ExactNameCandidates<'d, '_, '_> {
    type Item = NameCandidate<'d>;
    fn next(&mut self) -> Option<Self::Item> {
        for candidate in self.candidates.by_ref() {
            match candidate.matched_name() {
                Ok(name) if name != self.key => continue,
                _ => return Some(candidate),
            }
        }
        None
    }
}
impl FusedIterator for ExactNameCandidates<'_, '_, '_> {}
impl fmt::Debug for ExactNameCandidates<'_, '_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExactNameCandidates")
            .finish_non_exhaustive()
    }
}
