//! Explicit definition metadata, not registry recognition or a universal grammar.

use std::collections::TryReserveError;
use std::hash::{Hash, Hasher};
use std::iter::Peekable;

use crate::{ByteProjection, Group, IndexToken, NoncanonicalIndexFinding, ProjectionError, Span};

/// One literal path element and its exact number of hyphen-delimited indices.
/// Supply from a reviewed definition; this bounded matcher supports nonempty
/// ASCII-alphanumeric literals only. Unsupported metadata says nothing about
/// the validity of retained source or private H/V/X grammar.
#[derive(Clone, Copy, Debug)]
pub struct NamePartPattern<'a> {
    literal: &'a [u8],
    indices: usize,
}
impl<'a> NamePartPattern<'a> {
    pub(crate) fn diagnostic_literal(&self) -> &[u8] {
        self.literal
    }
    pub(crate) fn diagnostic_arity(&self) -> usize {
        self.indices
    }
    pub fn new(literal: &'a [u8], indices: usize) -> Option<Self> {
        if literal.is_empty() || !literal.iter().all(u8::is_ascii_alphanumeric) {
            return None;
        }
        Some(Self { literal, indices })
    }
}

/// Explicit group/occurrence/path metadata; not CLI/query syntax or a registry.
/// No source pattern or omitted occurrence is inferred. The caller is
/// responsible for selecting a reviewed definition and its edition basis.
#[derive(Clone, Copy, Debug)]
pub struct NamePattern<'a> {
    group: Group,
    occurrence: bool,
    parts: &'a [NamePartPattern<'a>],
}
impl<'a> NamePattern<'a> {
    pub(crate) fn diagnostic_parts(&self) -> &[NamePartPattern<'a>] {
        self.parts
    }
    pub fn new(group: Group, occurrence: bool, parts: &'a [NamePartPattern<'a>]) -> Option<Self> {
        if parts.is_empty() {
            return None;
        }
        Some(Self {
            group,
            occurrence,
            parts,
        })
    }
    pub fn group(&self) -> Group {
        self.group
    }

    pub(crate) fn has_occurrence(&self) -> bool {
        self.occurrence
    }

    pub(crate) fn index_binding_count(&self) -> Option<usize> {
        self.parts
            .iter()
            .try_fold(0usize, |total, part| total.checked_add(part.indices))
    }

    // Only use after a complete source match proves the metadata shape.
    pub(crate) fn capture_heap_plan(&self) -> Option<usize> {
        self.parts
            .len()
            .checked_mul(std::mem::size_of::<NameSegment<'_>>())?
            .checked_add(
                self.index_binding_count()?
                    .checked_mul(std::mem::size_of::<IndexToken<'_>>())?,
            )
    }

    // Shape only: index values/ranges/cardinality remain separate.
    pub(crate) fn accepts_key(&self, key: &NameMatch<'_>) -> bool {
        self.group == key.group
            && self.occurrence == key.occurrence.is_some()
            && self.parts.len() == key.segments.len()
            && self.parts.iter().zip(&key.segments).all(|(part, segment)| {
                part.indices == segment.indices.len()
                    && part
                        .literal
                        .iter()
                        .map(|b| b.to_ascii_uppercase())
                        .eq(segment
                            .literal
                            .located_bytes()
                            .map(|(_, b)| b.to_ascii_uppercase()))
            })
    }
}

/// Operational/encoding refusal, separate from a nonmatching name and findings.
#[derive(Debug)]
pub enum NameMatchError {
    Projection(ProjectionError),
    Allocation(TryReserveError),
}
impl From<ProjectionError> for NameMatchError {
    fn from(error: ProjectionError) -> Self {
        Self::Projection(error)
    }
}
impl From<TryReserveError> for NameMatchError {
    fn from(error: TryReserveError) -> Self {
        Self::Allocation(error)
    }
}

/// One matched literal's raw correspondence and its ordered, attached indices.
#[derive(Debug)]
pub struct NameSegment<'a> {
    literal: ByteProjection<'a>,
    indices: Vec<IndexToken<'a>>,
}
impl NameSegment<'_> {
    pub fn literal(&self) -> &ByteProjection<'_> {
        &self.literal
    }
    pub fn indices(&self) -> &[IndexToken<'_>] {
        &self.indices
    }
}

/// Pair relation only, not a collision finding, duplicate scope or record state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndexSpellingRelation {
    DifferentCanonicalKeys,
    SameTuple,
    DistinctTuples,
}

/// Complete structural match, not known-definition/value/range/record validity.
/// All bytes stay in the original document. Equality/hash preserve group,
/// occurrence absence, ordered path/arity and INT-038 canonical index strings;
/// they never compare values, pick duplicates or resolve links. Hash is not
/// a stable persisted digest or wire encoding.
#[derive(Debug)]
pub struct NameMatch<'a> {
    group: Group,
    raw_name: Span,
    occurrence: Option<IndexToken<'a>>,
    segments: Vec<NameSegment<'a>>,
}
impl NameMatch<'_> {
    pub fn group(&self) -> Group {
        self.group
    }
    pub fn raw_name_span(&self) -> Span {
        self.raw_name
    }
    pub fn occurrence(&self) -> Option<&IndexToken<'_>> {
        self.occurrence.as_ref()
    }
    pub fn segments(&self) -> &[NameSegment<'_>] {
        &self.segments
    }

    /// Actual capture-owned capacities only; no admission/refund or RSS claim.
    ///
    /// Includes inline fields, segment slots and every live segment's index
    /// capacity, without double-counting headers or the inline occurrence.
    /// Borrowed document backing, caller collections, grouping/provenance and
    /// allocator-private overhead are separate, not zero-cost/released owners.
    pub fn storage_inventory(&self) -> NameCaptureStorage {
        capture_storage(
            self.occurrence.is_some(),
            self.segments.len(),
            self.segments.capacity(),
            self.segments
                .iter()
                .map(|s| (s.indices.len(), s.indices.capacity())),
        )
    }

    /// Each live segment's index-vector count/capacity, in source order.
    /// The scalar snapshots allocate nothing and exclude borrowed token bytes.
    pub fn index_storage(&self) -> impl Iterator<Item = NameIndexStorage> + '_ {
        self.segments
            .iter()
            .enumerate()
            .map(|(ordinal, segment)| NameIndexStorage {
                segment_ordinal: ordinal,
                index_count: segment.indices.len(),
                index_capacity: segment.indices.capacity(),
            })
    }

    /// Original index token bytes: occurrence first, then ordered part indices.
    ///
    /// INT-038 / L3-READ-029 uses original spelling tuples, including controls
    /// within each token and redundant zeros. No literal/value/name-edge bytes
    /// are tuple members. Slices borrow their existing raw spans; nothing is
    /// copied, decoded, canonicalized or allocated by this iterator.
    pub fn raw_index_spellings(&self) -> impl Iterator<Item = &[u8]> + '_ {
        self.occurrence
            .iter()
            .chain(
                self.segments
                    .iter()
                    .flat_map(|segment| segment.indices.iter()),
            )
            .map(IndexToken::raw_bytes)
    }

    /// Compare raw tuples only after COMPLETE canonical key identity agrees.
    ///
    /// INT-038 / L3-READ-029: different groups/occurrences/paths/index positions
    /// cannot be a normalization-only full-key collision. For equal keys,
    /// compare each original token's bytes, retaining tuple boundaries. Values,
    /// literal case and name-edge layout cannot create another raw index tuple.
    /// No integer conversion, hashing shortcut or allocation is performed.
    ///
    /// This pair relation is not a group finding, uniqueness proof, candidate
    /// selection or authority to merge documents/duplicates or upgrade any
    /// Ambiguous/cut state. Group reporting must retain EVERY original in its
    /// own document with all diagnostics and reviewed retention accounting.
    pub fn compare_index_spellings(&self, other: &Self) -> IndexSpellingRelation {
        if self != other {
            IndexSpellingRelation::DifferentCanonicalKeys
        } else if self.raw_index_spellings().eq(other.raw_index_spellings()) {
            IndexSpellingRelation::SameTuple
        } else {
            IndexSpellingRelation::DistinctTuples
        }
    }

    /// Every INT-038 noncanonical-index information notice in raw source order.
    ///
    /// Visit the occurrence, then each segment's attached indices. Every token
    /// keeps its entire original span; repeated/equal identities are not merged.
    /// Controls alone cause no spelling notice, and independent character
    /// findings stay available. No conversion, range check or source change is
    /// performed. Iteration borrows existing captures and allocates nothing.
    ///
    /// This operates on one complete structural match, not registry selection,
    /// document lookup, cross-item collision grouping or rendered report order.
    pub fn noncanonical_findings(&self) -> impl Iterator<Item = NoncanonicalIndexFinding> + '_ {
        self.occurrence
            .iter()
            .chain(
                self.segments
                    .iter()
                    .flat_map(|segment| segment.indices.iter()),
            )
            .filter_map(IndexToken::noncanonical_finding)
    }
}

// Mismatch never returns a captured prefix. Every loop consumes actual source;
// metadata arities are never used as allocation sizes or numeric index limits.
macro_rules! present {
    ($value:expr) => {
        match $value {
            Some(value) => value,
            None => return Ok(None),
        }
    };
}

fn index<'a, I: Iterator<Item = (usize, u8)>>(
    source: &'a [u8],
    bytes: &mut Peekable<I>,
    start: usize,
    limit: usize,
) -> Result<Option<IndexToken<'a>>, NameMatchError> {
    if !bytes.peek().is_some_and(|(_, byte)| byte.is_ascii_digit()) {
        return Ok(None);
    }
    while bytes.peek().is_some_and(|(_, byte)| byte.is_ascii_digit()) {
        bytes.next();
    }
    let end = bytes.peek().map_or(limit, |&(offset, _)| offset);
    let span = present!(Span::new(
        start,
        present!(end.checked_sub(start)),
        source.len()
    ));
    Ok(IndexToken::new(source, span)?)
}

// Probe shares the complete grammar but never materializes capture vectors.
#[derive(Clone, Copy, Eq, PartialEq)]
enum CaptureMode {
    Probe,
    Grow,
    Exact,
}
struct NameRead<'a> {
    occurrence: Option<IndexToken<'a>>,
    segments: Vec<NameSegment<'a>>,
}
impl<'a> NameRead<'a> {
    fn into_match(self, group: Group, raw_name: Span) -> NameMatch<'a> {
        NameMatch {
            group,
            raw_name,
            occurrence: self.occurrence,
            segments: self.segments,
        }
    }
}
impl<'a> NameMatch<'a> {
    pub(crate) fn probe(
        source: &'a [u8],
        raw_name: Span,
        pattern: &NamePattern<'_>,
    ) -> Result<bool, NameMatchError> {
        Ok(NameRead::scan(source, raw_name, pattern, CaptureMode::Probe)?.is_some())
    }

    // Caller must first probe this immutable source/pattern before Exact allocates.
    pub(crate) fn read_exact(
        source: &'a [u8],
        raw_name: Span,
        pattern: &NamePattern<'_>,
    ) -> Result<Option<Self>, NameMatchError> {
        Ok(
            NameRead::scan(source, raw_name, pattern, CaptureMode::Exact)?
                .map(|read| read.into_match(pattern.group, raw_name)),
        )
    }

    #[cfg(test)]
    pub(crate) fn reserve_spare_for_test(&mut self) -> Result<(), TryReserveError> {
        self.segments.try_reserve_exact(5)?;
        for segment in &mut self.segments {
            segment.indices.try_reserve_exact(5)?;
        }
        Ok(())
    }

    pub(crate) fn read(
        source: &'a [u8],
        raw_name: Span,
        pattern: &NamePattern<'_>,
    ) -> Result<Option<Self>, NameMatchError> {
        Self::read_with_growth(source, raw_name, pattern, || 1)
    }

    // Private production path; only unit tests inject non-one requests.
    fn read_with_growth(
        source: &'a [u8],
        raw_name: Span,
        pattern: &NamePattern<'_>,
        growth: impl FnMut() -> usize,
    ) -> Result<Option<Self>, NameMatchError> {
        Ok(
            NameRead::scan_with_growth(source, raw_name, pattern, CaptureMode::Grow, growth)?
                .map(|read| read.into_match(pattern.group, raw_name)),
        )
    }

    pub(crate) fn admit(
        source: &'a [u8],
        raw_name: Span,
        pattern: &NamePattern<'_>,
        budget: &mut crate::ManagedBudget,
    ) -> Result<Option<Self>, NameCaptureAdmissionError> {
        if NameRead::scan(source, raw_name, pattern, CaptureMode::Probe)?.is_none() {
            return Ok(None);
        }
        // Only complete immutable source validation makes these counts trusted.
        admit_capture_with_builder(
            budget,
            pattern.parts.len(),
            pattern.index_binding_count(),
            || {
                Ok(
                    NameRead::scan(source, raw_name, pattern, CaptureMode::Exact)?
                        .map(|read| read.into_match(pattern.group, raw_name)),
                )
            },
        )
    }
}
impl<'a> NameRead<'a> {
    fn scan(
        source: &'a [u8],
        raw_name: Span,
        pattern: &NamePattern<'_>,
        mode: CaptureMode,
    ) -> Result<Option<Self>, NameMatchError> {
        Self::scan_with_growth(source, raw_name, pattern, mode, || 1)
    }

    fn scan_with_growth(
        source: &'a [u8],
        raw_name: Span,
        pattern: &NamePattern<'_>,
        mode: CaptureMode,
        mut growth: impl FnMut() -> usize,
    ) -> Result<Option<Self>, NameMatchError> {
        let projection = ByteProjection::new(source, raw_name, true)?;
        let last = present!(projection.located_bytes().last()).0;
        let limit = present!(last.checked_add(1));
        let mut bytes = projection.located_bytes().peekable();
        present!(bytes.next()); // RawItem already checked the actual group.
        let occurrence = if pattern.occurrence {
            let (offset, byte) = present!(bytes.next());
            if byte != b'-' {
                return Ok(None);
            }
            Some(present!(index(
                source,
                &mut bytes,
                present!(offset.checked_add(1)),
                limit
            )?))
        } else {
            None
        };
        let mut segments = Vec::new();
        if mode == CaptureMode::Exact {
            segments.try_reserve_exact(pattern.parts.len())?;
        }
        for part in pattern.parts {
            if present!(bytes.next()).1 != b'\\' {
                return Ok(None);
            }
            let mut first = None;
            let mut end = 0;
            for &expected in part.literal {
                let (offset, byte) = present!(bytes.next());
                if !byte.eq_ignore_ascii_case(&expected) {
                    return Ok(None);
                }
                first.get_or_insert(offset);
                end = present!(offset.checked_add(1));
            }
            let start = present!(first);
            let span = present!(Span::new(
                start,
                present!(end.checked_sub(start)),
                source.len()
            ));
            let literal = ByteProjection::new(source, span, false)?;
            let mut indices = (mode != CaptureMode::Probe).then(Vec::new);
            if mode == CaptureMode::Exact {
                if let Some(indices) = &mut indices {
                    indices.try_reserve_exact(part.indices)?;
                }
            }
            for _ in 0..part.indices {
                let (offset, byte) = present!(bytes.next());
                if byte != b'-' {
                    return Ok(None);
                }
                let token = present!(index(
                    source,
                    &mut bytes,
                    present!(offset.checked_add(1)),
                    limit
                )?);
                if let Some(indices) = &mut indices {
                    if mode == CaptureMode::Grow {
                        indices.try_reserve(growth())?;
                    }
                    indices.push(token);
                }
            }
            if let Some(indices) = indices {
                if mode == CaptureMode::Grow {
                    segments.try_reserve(growth())?;
                }
                segments.push(NameSegment { literal, indices });
            }
        }
        if bytes.next().is_some() {
            return Ok(None);
        }
        Ok(Some(Self {
            occurrence,
            segments,
        }))
    }
}

impl PartialEq for NameSegment<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.literal
            .located_bytes()
            .map(|(_, b)| b.to_ascii_uppercase())
            .eq(other
                .literal
                .located_bytes()
                .map(|(_, b)| b.to_ascii_uppercase()))
            && self.indices == other.indices
    }
}
impl Eq for NameSegment<'_> {}
impl Hash for NameSegment<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for (_, byte) in self.literal.located_bytes() {
            state.write_u8(byte.to_ascii_uppercase());
        }
        state.write_u8(0xff);
        self.indices.hash(state);
    }
}
impl PartialEq for NameMatch<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.group == other.group
            && self.occurrence == other.occurrence
            && self.segments == other.segments
    }
}
impl Eq for NameMatch<'_> {}
impl Hash for NameMatch<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.group.hash(state);
        self.occurrence.hash(state);
        self.segments.hash(state);
    }
}

/// Scalar snapshot of one capture's owned capacities, not a parser/owner budget.
/// Borrowed source storage and allocator-private overhead are excluded, not free.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NameCaptureStorage {
    has_occurrence: bool,
    segment_count: usize,
    segment_capacity: usize,
    path_index_count: Option<usize>,
    path_index_capacity: Option<usize>,
}
impl NameCaptureStorage {
    pub fn has_occurrence(self) -> bool {
        self.has_occurrence
    }
    pub fn segment_count(self) -> usize {
        self.segment_count
    }
    pub fn segment_capacity(self) -> usize {
        self.segment_capacity
    }
    /// Excludes the occurrence token, which is held inline, not in an index Vec.
    pub fn path_index_count(self) -> Option<usize> {
        self.path_index_count
    }
    pub fn path_index_capacity(self) -> Option<usize> {
        self.path_index_capacity
    }
    /// Includes optional occurrence, metadata, Vec header and struct padding.
    pub fn inline_capture_bytes(self) -> usize {
        std::mem::size_of::<NameMatch<'_>>()
    }
    pub fn segment_capacity_bytes(self) -> Option<usize> {
        self.segment_capacity
            .checked_mul(std::mem::size_of::<NameSegment<'_>>())
    }
    pub fn path_index_capacity_bytes(self) -> Option<usize> {
        self.path_index_capacity?
            .checked_mul(std::mem::size_of::<IndexToken<'_>>())
    }
    /// Inline plus owned Vec capacities, each charged once; None is NOT zero.
    /// When container slots already include this inline value, add only the
    /// two Vec-capacity components, not this standalone total again.
    /// No ledger charge/refund or backing-owner release is performed by inspection.
    pub fn managed_capture_bytes(self) -> Option<usize> {
        self.segment_capacity_bytes()?
            .checked_add(self.path_index_capacity_bytes()?)?
            .checked_add(self.inline_capture_bytes())
    }
}

/// One live segment's owned index-vector capacity, not the token source bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NameIndexStorage {
    segment_ordinal: usize,
    index_count: usize,
    index_capacity: usize,
}
impl NameIndexStorage {
    pub fn segment_ordinal(self) -> usize {
        self.segment_ordinal
    }
    pub fn index_count(self) -> usize {
        self.index_count
    }
    pub fn index_capacity(self) -> usize {
        self.index_capacity
    }
    pub fn capacity_bytes(self) -> Option<usize> {
        self.index_capacity
            .checked_mul(std::mem::size_of::<IndexToken<'_>>())
    }
}

// Production uses actual Vec quantities; only unit tests inject synthetic ones.
fn capture_storage(
    has_occurrence: bool,
    segment_count: usize,
    segment_capacity: usize,
    indices: impl Iterator<Item = (usize, usize)>,
) -> NameCaptureStorage {
    let mut path_index_count = Some(0usize);
    let mut path_index_capacity = Some(0usize);
    for (count, capacity) in indices {
        path_index_count = path_index_count.and_then(|n| n.checked_add(count));
        path_index_capacity = path_index_capacity.and_then(|n| n.checked_add(capacity));
    }
    NameCaptureStorage {
        has_occurrence,
        segment_count,
        segment_capacity,
        path_index_count,
        path_index_capacity,
    }
}

/// Standalone capture refusal; no partial publication, retry buffer or refund.
#[derive(Debug)]
pub enum NameCaptureAdmissionError {
    Match(NameMatchError),
    BudgetExhausted {
        phase: crate::AdmissionPhase,
        limit: usize,
        charged: usize,
        requested: Option<usize>,
        overflowed: bool,
    },
    /// Private construction disagreed with its completed immutable probe.
    InconsistentBuild,
}
impl From<NameMatchError> for NameCaptureAdmissionError {
    fn from(error: NameMatchError) -> Self {
        Self::Match(error)
    }
}
impl From<ProjectionError> for NameCaptureAdmissionError {
    fn from(error: ProjectionError) -> Self {
        Self::Match(error.into())
    }
}
fn capture_refusal(
    error: crate::BudgetExhausted,
    phase: crate::AdmissionPhase,
) -> NameCaptureAdmissionError {
    NameCaptureAdmissionError::BudgetExhausted {
        phase,
        limit: error.limit(),
        charged: error.charged(),
        requested: Some(error.requested()),
        overflowed: error.overflowed(),
    }
}
fn planned_capture_bytes(segments: usize, indices: usize) -> Option<usize> {
    segments
        .checked_mul(std::mem::size_of::<NameSegment<'_>>())?
        .checked_add(indices.checked_mul(std::mem::size_of::<IndexToken<'_>>())?)?
        .checked_add(std::mem::size_of::<NameMatch<'_>>())
}
// Production reaches this only after the allocation-free complete source probe.
// Synthetic counts/builders are injected only by private unit tests.
fn admit_capture_with_builder<'a>(
    budget: &mut crate::ManagedBudget,
    segments: usize,
    indices: Option<usize>,
    build: impl FnOnce() -> Result<Option<NameMatch<'a>>, NameMatchError>,
) -> Result<Option<NameMatch<'a>>, NameCaptureAdmissionError> {
    let overflow = |phase, (limit, charged)| NameCaptureAdmissionError::BudgetExhausted {
        phase,
        limit,
        charged,
        requested: None,
        overflowed: true,
    };
    let planned = indices
        .and_then(|indices| planned_capture_bytes(segments, indices))
        .ok_or_else(|| {
            overflow(
                crate::AdmissionPhase::Preflight,
                (budget.limit(), budget.charged()),
            )
        })?;
    let reservation = budget
        .reserve(planned)
        .map_err(|error| capture_refusal(error, crate::AdmissionPhase::Preflight))?;
    let matched = build()?.ok_or(NameCaptureAdmissionError::InconsistentBuild)?;
    let actual = matched
        .storage_inventory()
        .managed_capture_bytes()
        .ok_or_else(|| {
            overflow(
                crate::AdmissionPhase::ActualCapacity,
                reservation.before_state(),
            )
        })?;
    reservation
        .commit(actual)
        .map_err(|error| capture_refusal(error, crate::AdmissionPhase::ActualCapacity))?;
    Ok(Some(matched))
}

#[cfg(test)]
mod storage_tests {
    use super::*;
    use crate::TmatsDocument;
    use std::mem::size_of;

    #[test]
    fn actual_spare_capacity_including_empty_nested_vectors_is_charged() {
        let source = b"D-01\\MNF\\N-002-3-0004:v;";
        let document = TmatsDocument::copy_source(source).unwrap();
        let parts = [
            NamePartPattern::new(b"MNF", 0).unwrap(),
            NamePartPattern::new(b"N", 3).unwrap(),
        ];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let mut matched = document
            .raw_items()
            .next()
            .unwrap()
            .match_name(&pattern)
            .unwrap()
            .unwrap();
        matched.segments.try_reserve_exact(5).unwrap();
        matched.segments[0].indices.try_reserve_exact(5).unwrap();
        matched.segments[1].indices.try_reserve_exact(7).unwrap();
        let segment_capacity = matched.segments.capacity();
        let first_capacity = matched.segments[0].indices.capacity();
        let last_capacity = matched.segments[1].indices.capacity();
        assert!(segment_capacity > 2);
        assert!(first_capacity > 0);
        assert!(last_capacity > 3);
        let inventory = matched.storage_inventory();
        assert_eq!(inventory.segment_count(), 2);
        assert_eq!(inventory.segment_capacity(), segment_capacity);
        assert_eq!(inventory.path_index_count(), Some(3));
        assert_eq!(
            inventory.path_index_capacity(),
            Some(first_capacity + last_capacity)
        );
        assert_eq!(
            inventory.managed_capture_bytes(),
            Some(
                size_of::<NameMatch<'_>>()
                    + segment_capacity * size_of::<NameSegment<'_>>()
                    + (first_capacity + last_capacity) * size_of::<IndexToken<'_>>()
            )
        );
        let rows: Vec<_> = matched.index_storage().collect();
        assert_eq!(
            (rows[0].index_count(), rows[0].index_capacity()),
            (0, first_capacity)
        );
        assert_eq!(
            (rows[1].index_count(), rows[1].index_capacity()),
            (3, last_capacity)
        );
        let fresh = document
            .raw_items()
            .next()
            .unwrap()
            .match_name(&pattern)
            .unwrap()
            .unwrap();
        assert_eq!(matched, fresh);
        assert_eq!(document.source_bytes(), source);
    }

    #[test]
    fn synthetic_capacity_overflow_is_unavailable_never_zero_or_wrapped() {
        // Integer accounting quantities only, not real capture/parser coverage.
        let segment_size = size_of::<NameSegment<'_>>();
        let index_size = size_of::<IndexToken<'_>>();
        let segment_overflow = capture_storage(false, 0, usize::MAX, [].into_iter());
        assert_eq!(segment_overflow.segment_capacity_bytes(), None);
        assert_eq!(segment_overflow.managed_capture_bytes(), None);
        let index_overflow =
            capture_storage(false, 1, 1, [(0, usize::MAX / index_size + 1)].into_iter());
        assert_eq!(index_overflow.path_index_capacity_bytes(), None);
        assert_eq!(index_overflow.managed_capture_bytes(), None);
        let count_overflow =
            capture_storage(false, 2, 2, [(usize::MAX, usize::MAX), (1, 1)].into_iter());
        assert_eq!(count_overflow.path_index_count(), None);
        assert_eq!(count_overflow.path_index_capacity(), None);
        assert_eq!(count_overflow.managed_capture_bytes(), None);
        let near_segments = usize::MAX / segment_size;
        let index_slots = (usize::MAX % segment_size) / index_size + 1;
        let add_overflow = capture_storage(false, 1, near_segments, [(0, index_slots)].into_iter());
        assert!(add_overflow.segment_capacity_bytes().is_some());
        assert!(add_overflow.path_index_capacity_bytes().is_some());
        assert_eq!(add_overflow.managed_capture_bytes(), None);
        let inline_overflow =
            capture_storage(false, 0, 0, [(0, usize::MAX / index_size)].into_iter());
        assert!(inline_overflow.path_index_capacity_bytes().is_some());
        assert_eq!(inline_overflow.managed_capture_bytes(), None);
        let empty = capture_storage(false, 0, 0, [].into_iter());
        assert_eq!(
            empty.managed_capture_bytes(),
            Some(size_of::<NameMatch<'_>>())
        );
        let row = NameIndexStorage {
            segment_ordinal: 0,
            index_count: 0,
            index_capacity: usize::MAX,
        };
        assert_eq!(row.capacity_bytes(), None);
        println!(
            "capture arithmetic pointer_bits={} segment_bytes={} index_bytes={} inline_bytes={}",
            usize::BITS,
            segment_size,
            index_size,
            size_of::<NameMatch<'_>>()
        );
    }

    #[test]
    fn probe_materializes_no_capture_and_refusal_never_calls_builder() {
        let document = TmatsDocument::copy_source(b"R-1\\TK1-3:a;").unwrap();
        let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
        let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
        let span = document
            .raw_items()
            .next()
            .unwrap()
            .region()
            .code_name_span()
            .unwrap();
        let probe = NameRead::scan(document.source_bytes(), span, &pattern, CaptureMode::Probe)
            .unwrap()
            .unwrap();
        assert!(probe.occurrence.is_some());
        assert!(probe.segments.is_empty());
        assert_eq!(probe.segments.capacity(), 0);
        let planned = planned_capture_bytes(1, 1).unwrap();
        let mut budget = crate::ManagedBudget::new(7 + planned - 1);
        budget.try_add(7).unwrap();
        let called = std::cell::Cell::new(false);
        let error = admit_capture_with_builder(&mut budget, 1, Some(1), || {
            called.set(true);
            NameMatch::read(document.source_bytes(), span, &pattern)
        })
        .unwrap_err();
        assert!(matches!(
            error,
            NameCaptureAdmissionError::BudgetExhausted {
                phase: crate::AdmissionPhase::Preflight,
                ..
            }
        ));
        assert!(!called.get());
        assert_eq!(budget.charged(), 7);
    }

    #[test]
    fn capture_allocation_inconsistency_and_actual_capacity_failures_roll_back() {
        let document = TmatsDocument::copy_source(b"R-1\\TK1-3:a;").unwrap();
        let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
        let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
        let span = document
            .raw_items()
            .next()
            .unwrap()
            .region()
            .code_name_span()
            .unwrap();
        let mut budget = crate::ManagedBudget::default();
        budget.try_add(7).unwrap();
        let allocation = Vec::<u8>::new().try_reserve(usize::MAX).unwrap_err();
        let error = admit_capture_with_builder(&mut budget, 1, Some(1), || {
            Err(NameMatchError::Allocation(allocation))
        })
        .unwrap_err();
        assert!(matches!(
            error,
            NameCaptureAdmissionError::Match(NameMatchError::Allocation(_))
        ));
        assert_eq!(budget.charged(), 7);
        assert!(matches!(
            admit_capture_with_builder(&mut budget, 1, Some(1), || Ok(None)),
            Err(NameCaptureAdmissionError::InconsistentBuild)
        ));
        assert_eq!(budget.charged(), 7);
        let planned = planned_capture_bytes(1, 1).unwrap();
        budget.try_set_limit(7 + planned).unwrap();
        let build = || {
            let mut matched = NameMatch::read(document.source_bytes(), span, &pattern)?.unwrap();
            matched.segments.try_reserve_exact(5)?;
            Ok(Some(matched))
        };
        let error = admit_capture_with_builder(&mut budget, 1, Some(1), build).unwrap_err();
        match error {
            NameCaptureAdmissionError::BudgetExhausted {
                phase,
                charged,
                requested,
                overflowed,
                ..
            } => {
                assert_eq!(phase, crate::AdmissionPhase::ActualCapacity);
                assert_eq!(charged, 7);
                assert!(requested.unwrap() > planned);
                assert!(!overflowed);
            }
            error => panic!("unexpected actual-capacity error {error:?}"),
        }
        assert_eq!(budget.charged(), 7);
        budget
            .try_set_limit(crate::DEFAULT_MANAGED_CAPACITY)
            .unwrap();
        let matched = admit_capture_with_builder(&mut budget, 1, Some(1), build)
            .unwrap()
            .unwrap();
        assert_eq!(
            budget.charged(),
            7 + matched.storage_inventory().managed_capture_bytes().unwrap()
        );
        assert_eq!(document.source_bytes(), b"R-1\\TK1-3:a;");
    }

    #[test]
    fn capture_plan_overflow_refuses_before_tiny_builder_on_both_widths() {
        let document = TmatsDocument::copy_source(b"R-1\\TK1-3:a;").unwrap();
        let parts = [NamePartPattern::new(b"TK1", 1).unwrap()];
        let pattern = NamePattern::new(Group::R, true, &parts).unwrap();
        let span = document
            .raw_items()
            .next()
            .unwrap()
            .region()
            .code_name_span()
            .unwrap();
        let segment_size = size_of::<NameSegment<'_>>();
        let index_size = size_of::<IndexToken<'_>>();
        let cases = [
            (usize::MAX, Some(0)),
            (0, Some(usize::MAX)),
            (
                usize::MAX / segment_size,
                Some((usize::MAX % segment_size) / index_size + 1),
            ),
            (0, Some(usize::MAX / index_size)),
            (1, None),
        ];
        for (segments, indices) in cases {
            let mut budget = crate::ManagedBudget::default();
            budget.try_add(7).unwrap();
            let called = std::cell::Cell::new(false);
            // Synthetic counts only. A broken guard can build only this tiny source.
            let error = admit_capture_with_builder(&mut budget, segments, indices, || {
                called.set(true);
                NameMatch::read(document.source_bytes(), span, &pattern)
            })
            .unwrap_err();
            assert!(matches!(
                error,
                NameCaptureAdmissionError::BudgetExhausted {
                    phase: crate::AdmissionPhase::Preflight,
                    charged: 7,
                    requested: None,
                    overflowed: true,
                    ..
                }
            ));
            assert!(!called.get());
            assert_eq!(budget.charged(), 7);
        }
        println!(
            "capture admission pointer_bits={} injected_cases=5",
            usize::BITS
        );
    }

    #[test]
    fn legacy_grow_reserve_failures_keep_allocation_cause_and_stop_immediately() {
        // 106-24R1 Table 9-7 D-x\\MNF\\N-y-n-m, p. 9-117.
        let source = b"D-01\\MNF\\N-002-3-0004:v;";
        let document = TmatsDocument::copy_source(source).unwrap();
        let parts = [
            NamePartPattern::new(b"MNF", 0).unwrap(),
            NamePartPattern::new(b"N", 3).unwrap(),
        ];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let item = document.raw_items().next().unwrap();
        let span = item.region().code_name_span().unwrap();
        let expected = Vec::<u8>::new()
            .try_reserve(usize::MAX)
            .unwrap_err()
            .to_string();
        for fail_at in 1..=5 {
            let calls = std::cell::Cell::new(0);
            let error =
                NameMatch::read_with_growth(document.source_bytes(), span, &pattern, || {
                    let call = calls.get() + 1;
                    calls.set(call);
                    if call == fail_at { usize::MAX } else { 1 }
                })
                .unwrap_err();
            match error {
                NameMatchError::Allocation(cause) => assert_eq!(cause.to_string(), expected),
                error => panic!("unexpected injected reserve failure {error:?}"),
            }
            assert_eq!(calls.get(), fail_at);
            assert_eq!(document.source_bytes(), source);
            let fresh = item.match_name(&pattern).unwrap().unwrap();
            assert_eq!(fresh.noncanonical_findings().count(), 3);
            let mut replay = Vec::new();
            document.write_to(&mut replay).unwrap();
            assert_eq!(replay, source);
        }
        let calls = std::cell::Cell::new(0);
        let matched = NameMatch::read_with_growth(document.source_bytes(), span, &pattern, || {
            calls.set(calls.get() + 1);
            1
        })
        .unwrap()
        .unwrap();
        assert_eq!(calls.get(), 5); // Segment, three indices, segment.
        assert_eq!(matched, item.match_name(&pattern).unwrap().unwrap());
        assert_eq!(matched.noncanonical_findings().count(), 3);
        println!(
            "legacy Grow reserve pointer_bits={} failure_sites=5",
            usize::BITS
        );
    }

    #[test]
    fn probe_and_exact_never_consult_the_legacy_grow_request_hook() {
        let source = b"D-01\\MNF\\N-002-3-0004:v;";
        let document = TmatsDocument::copy_source(source).unwrap();
        let parts = [
            NamePartPattern::new(b"MNF", 0).unwrap(),
            NamePartPattern::new(b"N", 3).unwrap(),
        ];
        let pattern = NamePattern::new(Group::D, true, &parts).unwrap();
        let span = document
            .raw_items()
            .next()
            .unwrap()
            .region()
            .code_name_span()
            .unwrap();
        for mode in [CaptureMode::Probe, CaptureMode::Exact] {
            let read =
                NameRead::scan_with_growth(document.source_bytes(), span, &pattern, mode, || {
                    panic!("Grow-only hook reached Probe/Exact")
                })
                .unwrap()
                .unwrap();
            if mode == CaptureMode::Probe {
                assert!(read.segments.is_empty());
                assert_eq!(read.segments.capacity(), 0);
            } else {
                assert_eq!(read.segments.len(), 2);
                assert_eq!(read.segments[1].indices.len(), 3);
            }
        }
        assert_eq!(document.source_bytes(), source);
    }
}
