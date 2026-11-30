//! First slice-4 proof: a closed readable occurrence before unresolved suffix damage.
use crate::{
    DiagnosticLiteralEnd, DiagnosticNameProjection, Group, IndexToken, NamePattern,
    ProjectionError, Span,
};

/// Negative prefix constraint only, never family relevance, absence or presence.
/// NoContradiction includes unproved/unusable occurrence evidence. It must NOT
/// become a final compatible-scope/cannot-evaluate verdict without later analysis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticOccurrenceRelation {
    ExcludedGroup,
    ExcludedOccurrence,
    NoContradiction,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticOccurrenceError {
    Projection(ProjectionError),
    /// Caller metadata declares no occurrence; do not infer a default slot.
    PatternWithoutOccurrence,
}

/// Borrowed necessary prefix facts from an actual framed or raw-only EOF name.
/// Does not qualify the remaining literal path or prove any later parent slot.
/// INT-040 exact-family counter relevance remains a separate gate; EOF/high-byte
/// evidence is not a counter member. No allocation, source change or full key.
/// Host-retained views/control and backing still need aggregate accounting.
pub struct DiagnosticOccurrencePrefix<'a> {
    raw_span: Span,
    name_span: Span,
    name_end: DiagnosticLiteralEnd,
    group_matches: Option<bool>,
    occurrence_span: Option<Span>,
    occurrence: Option<IndexToken<'a>>,
}
impl<'a> DiagnosticOccurrencePrefix<'a> {
    // Actual item/EOF spans only; no public transferable proof constructor.
    pub(crate) fn new(
        source: &'a [u8],
        raw_span: Span,
        name_span: Span,
        name_end: DiagnosticLiteralEnd,
        pattern: &NamePattern<'_>,
    ) -> Result<Self, DiagnosticOccurrenceError> {
        let name = DiagnosticNameProjection::new(source, name_span)
            .map_err(DiagnosticOccurrenceError::Projection)?;
        if !pattern.has_occurrence() {
            return Err(DiagnosticOccurrenceError::PatternWithoutOccurrence);
        }
        let mut result = Self {
            raw_span,
            name_span,
            name_end,
            group_matches: None,
            occurrence_span: None,
            occurrence: None,
        };
        let mut bytes = name.located_bytes();
        let Some((_, first)) = bytes.next() else {
            return Ok(result);
        };
        if first >= 0x80 {
            return Ok(result);
        }
        result.group_matches = Some(first.eq_ignore_ascii_case(&group_literal(pattern.group())));
        if result.group_matches != Some(true) {
            return Ok(result);
        }
        let Some((hyphen, b'-')) = bytes.next() else {
            return Ok(result);
        };
        let start = hyphen
            .checked_add(1)
            .ok_or(DiagnosticOccurrenceError::Projection(
                ProjectionError::OutOfBounds,
            ))?;
        for (offset, byte) in bytes {
            if byte >= 0x80 || byte == b'-' {
                return Ok(result);
            }
            if byte == b'\\' {
                let len =
                    offset
                        .checked_sub(start)
                        .ok_or(DiagnosticOccurrenceError::Projection(
                            ProjectionError::OutOfBounds,
                        ))?;
                let span = Span::new(start, len, source.len()).ok_or(
                    DiagnosticOccurrenceError::Projection(ProjectionError::OutOfBounds),
                )?;
                result.occurrence_span = Some(span);
                result.occurrence =
                    IndexToken::new(source, span).map_err(DiagnosticOccurrenceError::Projection)?;
                return Ok(result);
            }
        }
        // Name end (including EOF) cannot substitute for the actual path delimiter.
        Ok(result)
    }
    pub fn raw_span(&self) -> Span {
        self.raw_span
    }
    pub fn name_span(&self) -> Span {
        self.name_span
    }
    pub fn name_end(&self) -> DiagnosticLiteralEnd {
        self.name_end
    }
    /// Some(false) is a readable first-byte contradiction; Some(true) alone is
    /// not approval of group/header grammar. None means no readable first byte.
    pub fn group_matches(&self) -> Option<bool> {
        self.group_matches
    }
    /// Some span locates a cleanly delimited slot, even if its token is unusable.
    /// None means no header alignment proof; no suffix is guessed into the slot.
    pub fn occurrence_span(&self) -> Option<Span> {
        self.occurrence_span
    }
    pub fn occurrence(&self) -> Option<&IndexToken<'a>> {
        self.occurrence.as_ref()
    }
    /// Query token is identity only. Exclusions decide despite unresolved suffix
    /// evidence; NoContradiction supplies neither coverage nor a scoped verdict.
    pub fn compare(&self, requested: &IndexToken<'_>) -> DiagnosticOccurrenceRelation {
        if self.group_matches == Some(false) {
            return DiagnosticOccurrenceRelation::ExcludedGroup;
        }
        if self
            .occurrence
            .as_ref()
            .is_some_and(|fact| fact != requested)
        {
            return DiagnosticOccurrenceRelation::ExcludedOccurrence;
        }
        DiagnosticOccurrenceRelation::NoContradiction
    }
}
impl std::fmt::Debug for DiagnosticOccurrencePrefix<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiagnosticOccurrencePrefix")
            .field("raw_span", &self.raw_span)
            .field("name_span", &self.name_span)
            .field("name_end", &self.name_end)
            .field("group_matches", &self.group_matches)
            .field("occurrence_span", &self.occurrence_span)
            .field("readable", &self.occurrence.is_some())
            .finish()
    }
}
// 106-24R1 Ch9 Table 9-1 p.9-5: only the declared group's literal, no aliases.
pub(crate) fn group_literal(group: Group) -> u8 {
    match group {
        Group::G => b'G',
        Group::T => b'T',
        Group::R => b'R',
        Group::M => b'M',
        Group::P => b'P',
        Group::D => b'D',
        Group::B => b'B',
        Group::S => b'S',
        Group::Q => b'Q',
        Group::C => b'C',
        Group::H => b'H',
        Group::V => b'V',
        Group::X => b'X',
    }
}
