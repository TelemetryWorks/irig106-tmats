//! Completed-component necessary constraints, never final relevance or scope coverage.
use crate::projection::{name_bounds, omitted};
use crate::{
    AsciiIndexPosition, DiagnosticLiteralEnd, DiagnosticNameProjection, IndexToken, NamePattern,
    ProjectionError, Span,
};

/// Only negative constraints decide here. NoContradiction includes unproved or
/// unusable positions; it is NOT compatible/cannot-evaluate/presence/coverage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticParentPrefixRelation {
    ExcludedGroup,
    /// First contradiction in the caller's parent order, with original evidence.
    ExcludedParent {
        parent: usize,
        source_span: Span,
    },
    NoContradiction,
}
/// Invalid request, never an unknown source position or data incompatibility.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticParentPrefixError {
    Projection(ProjectionError),
    ArityMismatch {
        expected: usize,
        supplied: usize,
    },
    UndeclaredPosition {
        parent: usize,
        position: AsciiIndexPosition,
    },
}
pub(crate) fn validate(
    pattern: &NamePattern<'_>,
    parents: &[AsciiIndexPosition],
    supplied: usize,
) -> Result<(), DiagnosticParentPrefixError> {
    if parents.len() != supplied {
        return Err(DiagnosticParentPrefixError::ArityMismatch {
            expected: parents.len(),
            supplied,
        });
    }
    for (parent, &position) in parents.iter().enumerate() {
        let declared = match position {
            AsciiIndexPosition::Occurrence => pattern.has_occurrence(),
            AsciiIndexPosition::PartIndex { part, index } => pattern
                .diagnostic_parts()
                .get(part)
                .is_some_and(|p| index < p.diagnostic_arity()),
        };
        if !declared {
            return Err(DiagnosticParentPrefixError::UndeclaredPosition { parent, position });
        }
    }
    Ok(())
}
// Actual item/EOF name only. All declared request positions were validated by
// the entry point BEFORE an exclusion can return. No stored pattern/probe used.
pub(crate) fn check(
    source: &[u8],
    name_span: Span,
    end: DiagnosticLiteralEnd,
    pattern: &NamePattern<'_>,
    parents: &[AsciiIndexPosition],
    requested: &[&IndexToken<'_>],
) -> Result<DiagnosticParentPrefixRelation, ProjectionError> {
    let name = DiagnosticNameProjection::new(source, name_span)?;
    let group = crate::diagnostic_occurrence::group_literal(pattern.group());
    if name
        .located_bytes()
        .next()
        .is_some_and(|(_, b)| b < 0x80 && !b.eq_ignore_ascii_case(&group))
    {
        return Ok(DiagnosticParentPrefixRelation::ExcludedGroup);
    }
    let raw = name.raw_bytes();
    let (begin, finish) = name_bounds(raw)?;
    let window = raw.get(begin..finish).ok_or(ProjectionError::OutOfBounds)?;
    let start = name_span
        .start()
        .checked_add(begin)
        .ok_or(ProjectionError::OutOfBounds)?;
    for (parent, (&position, &query)) in parents.iter().zip(requested).enumerate() {
        if let Some(fact) = token_at(source, window, start, end, pattern, position)? {
            if &fact != query {
                return Ok(DiagnosticParentPrefixRelation::ExcludedParent {
                    parent,
                    source_span: fact.raw_span(),
                });
            }
        }
    }
    Ok(DiagnosticParentPrefixRelation::NoContradiction)
}
pub(crate) struct Component<'a> {
    pub(crate) raw: &'a [u8],
    pub(crate) start: usize,
    pub(crate) next: Option<usize>,
}
pub(crate) fn component(
    window: &[u8],
    cursor: usize,
    start: usize,
) -> Result<Component<'_>, ProjectionError> {
    let tail = window.get(cursor..).ok_or(ProjectionError::OutOfBounds)?;
    let separator = tail.iter().position(|&b| b == b'\\');
    let len = separator.unwrap_or(tail.len());
    let raw = tail.get(..len).ok_or(ProjectionError::OutOfBounds)?;
    let next = match separator {
        Some(n) => Some(
            cursor
                .checked_add(n)
                .and_then(|n| n.checked_add(1))
                .ok_or(ProjectionError::OutOfBounds)?,
        ),
        None => None,
    };
    let start = start
        .checked_add(cursor)
        .ok_or(ProjectionError::OutOfBounds)?;
    Ok(Component { raw, start, next })
}
pub(crate) fn exact(component: &Component<'_>, literal: &[u8], arity: usize) -> bool {
    if component.raw.iter().any(|&b| b >= 0x80) {
        return false;
    }
    component
        .raw
        .iter()
        .copied()
        .take_while(|&b| b != b'-')
        .filter(|&b| !omitted(b))
        .map(|b| b.to_ascii_uppercase())
        .eq(literal.iter().map(u8::to_ascii_uppercase))
        && component.raw.iter().filter(|&&b| b == b'-').count() == arity
}
pub(crate) fn token<'a>(
    source: &'a [u8],
    component: &Component<'_>,
    index: usize,
) -> Result<Option<IndexToken<'a>>, ProjectionError> {
    // Enumerate ACTUAL delimiters, never the requested number or metadata arity.
    let Some(hyphen) = component
        .raw
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == b'-')
        .nth(index)
        .map(|(n, _)| n)
    else {
        return Ok(None);
    };
    let begin = hyphen.checked_add(1).ok_or(ProjectionError::OutOfBounds)?;
    let tail = component
        .raw
        .get(begin..)
        .ok_or(ProjectionError::OutOfBounds)?;
    let len = tail.iter().position(|&b| b == b'-').unwrap_or(tail.len());
    let start = component
        .start
        .checked_add(begin)
        .ok_or(ProjectionError::OutOfBounds)?;
    let span = Span::new(start, len, source.len()).ok_or(ProjectionError::OutOfBounds)?;
    IndexToken::new(source, span)
}
fn token_at<'a>(
    source: &'a [u8],
    window: &[u8],
    start: usize,
    end: DiagnosticLiteralEnd,
    pattern: &NamePattern<'_>,
    selected: AsciiIndexPosition,
) -> Result<Option<IndexToken<'a>>, ProjectionError> {
    let header = component(window, 0, start)?;
    // As #176: only an actual path separator closes the header. Name end cannot.
    if header.next.is_none()
        || !exact(
            &header,
            &[crate::diagnostic_occurrence::group_literal(pattern.group())],
            usize::from(pattern.has_occurrence()),
        )
    {
        return Ok(None);
    }
    if selected == AsciiIndexPosition::Occurrence {
        return token(source, &header, 0);
    }
    let Some(mut cursor) = header.next else {
        return Ok(None);
    };
    for (part, p) in pattern.diagnostic_parts().iter().enumerate() {
        let current = component(window, cursor, start)?;
        let last = part.checked_add(1) == Some(pattern.diagnostic_parts().len());
        let closed = current.next.is_some() || (last && end == DiagnosticLiteralEnd::Complete);
        if !closed || !exact(&current, p.diagnostic_literal(), p.diagnostic_arity()) {
            return Ok(None);
        }
        if let AsciiIndexPosition::PartIndex {
            part: selected_part,
            index,
        } = selected
        {
            if part == selected_part {
                return token(source, &current, index);
            }
        }
        let Some(next) = current.next else {
            return Ok(None);
        };
        cursor = next; // consumes at least the actual '\', even for an empty component
    }
    Ok(None)
}
