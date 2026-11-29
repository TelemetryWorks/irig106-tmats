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

impl<'a> NameMatch<'a> {
    pub(crate) fn read(
        source: &'a [u8],
        raw_name: Span,
        pattern: &NamePattern<'_>,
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
            let mut indices = Vec::new();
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
                indices.try_reserve(1)?;
                indices.push(token);
            }
            segments.try_reserve(1)?;
            segments.push(NameSegment { literal, indices });
        }
        if bytes.next().is_some() {
            return Ok(None);
        }
        Ok(Some(Self {
            group: pattern.group,
            raw_name,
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
