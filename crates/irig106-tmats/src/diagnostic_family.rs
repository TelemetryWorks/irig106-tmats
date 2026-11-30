//! Necessary literal-family exclusions only; unknown separator splits remain unresolved.
use crate::{DiagnosticLiteralEnd, DiagnosticNameProjection, NamePattern, ProjectionError, Span};

/// Negative constraints, not full family relevance, presence or coverage.
/// NoContradiction includes unfinished separator/partial-component analysis and
/// must NOT become a final compatible/cannot-evaluate verdict. Parent exclusions
/// from the separate prefix guard still decide before analysis readiness.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticFamilyConstraint {
    ExcludedGroup,
    ExcludedPathCount {
        observed: usize,
        declared: usize,
    },
    /// First readable contradicting byte, or an empty span at the actual
    /// delimiter/name boundary that proves a closed too-short literal.
    ExcludedLiteral {
        part: usize,
        source_span: Span,
    },
    NoContradiction,
}
pub(crate) fn check(
    source: &[u8],
    span: Span,
    end: DiagnosticLiteralEnd,
    pattern: &NamePattern<'_>,
) -> Result<DiagnosticFamilyConstraint, ProjectionError> {
    use DiagnosticFamilyConstraint::*;
    let name = DiagnosticNameProjection::new(source, span)?;
    let group = crate::diagnostic_occurrence::group_literal(pattern.group());
    if name
        .located_bytes()
        .next()
        .is_some_and(|(_, b)| b < 0x80 && !b.eq_ignore_ascii_case(&group))
    {
        return Ok(ExcludedGroup);
    }
    let observed = name.located_bytes().filter(|&(_, b)| b == b'\\').count();
    let declared = pattern.diagnostic_parts().len();
    let high = name.located_bytes().any(|(_, b)| b >= 0x80);
    // Unknown bytes can add separators but cannot erase actual readable ones.
    // Only a Complete, fully ASCII name excludes for too few paths.
    if observed > declared
        || (observed < declared && end == DiagnosticLiteralEnd::Complete && !high)
    {
        return Ok(ExcludedPathCount { observed, declared });
    }
    let name_end = span
        .start()
        .checked_add(span.len())
        .ok_or(ProjectionError::OutOfBounds)?;
    let mut bytes = name.located_bytes().peekable();
    let mut path = false;
    for (_, b) in bytes.by_ref() {
        if b >= 0x80 {
            return Ok(NoContradiction);
        }
        if b == b'\\' {
            path = true;
            break;
        }
    }
    if !path {
        return Ok(NoContradiction);
    }
    for (part, p) in pattern.diagnostic_parts().iter().enumerate() {
        let literal = p.diagnostic_literal();
        let mut index = 0usize;
        let boundary = loop {
            match bytes.peek().copied() {
                Some((_, b)) if b >= 0x80 => return Ok(NoContradiction),
                Some((offset, b'-' | b'\\')) => break offset,
                Some((offset, b)) => {
                    if !literal
                        .get(index)
                        .is_some_and(|target| b.eq_ignore_ascii_case(target))
                    {
                        return excluded(part, offset, 1, source.len());
                    }
                    let _ = bytes.next();
                    index = index.checked_add(1).ok_or(ProjectionError::OutOfBounds)?;
                }
                None => {
                    if end == DiagnosticLiteralEnd::EofSuffix {
                        return Ok(NoContradiction);
                    }
                    break name_end;
                }
            }
        };
        if index != literal.len() {
            return excluded(part, boundary, 0, source.len());
        }
        // Index content/arity is not literal-family identity. Nevertheless ANY
        // high byte here may hide a path boundary, so do not align a later part.
        let mut next = false;
        for (_, b) in bytes.by_ref() {
            if b >= 0x80 {
                return Ok(NoContradiction);
            }
            if b == b'\\' {
                next = true;
                break;
            }
        }
        if !next {
            return Ok(NoContradiction);
        }
    }
    Ok(NoContradiction)
}
fn excluded(
    part: usize,
    start: usize,
    len: usize,
    source_len: usize,
) -> Result<DiagnosticFamilyConstraint, ProjectionError> {
    let source_span = Span::new(start, len, source_len).ok_or(ProjectionError::OutOfBounds)?;
    Ok(DiagnosticFamilyConstraint::ExcludedLiteral { part, source_span })
}
