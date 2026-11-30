//! Per-item scoped evidence used by the diagnostic document reducer.
use crate::diagnostic_parent_prefix::{component, exact, token};
use crate::projection::name_bounds;
use crate::{
    AsciiIndexPosition, AsciiIndexRead, DiagnosticFamilyConstraint, DiagnosticLiteralCompatibility,
    DiagnosticLiteralEnd, DiagnosticNameMatchError, DiagnosticNameProjection,
    DiagnosticParentPrefixError, DiagnosticParentPrefixRelation, NameMatch, NamePattern,
    ProjectionError, RawItem, Span,
};

/// One physical item's evidence, never document absence or field/record validity.
/// Retain the original item/ordinal/findings using raw_items or managed raw owners.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticPresenceEvidence {
    /// Actual terminated name with complete canonical query identity. Values and
    /// duplicates are independent; no scalar winner or record authority follows.
    Exact,
    ExcludedFamily(DiagnosticFamilyConstraint),
    ExcludedIndex {
        position: AsciiIndexPosition,
        source_span: Span,
    },
    /// Exact framed ASCII slot alignment with unknown/unusable index positions
    /// and no contradictory readable query position (INT-040/042).
    CompatibleIndexDamage,
    /// At least one separator-free literal/EOF completion fits the fully bound
    /// query. This is a relevance witness only, never a repaired name or presence.
    CompatibleNameCompletion,
    /// No proof yet: MUST NOT become absence, compatibility or cannot-evaluate.
    /// A failed chosen witness does not exclude alternate hidden separators.
    AnalysisRequired,
    /// No framed/EOF diagnostic name, NOT a successful absence/coverage result.
    NoDiagnosticName,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticPresenceError {
    Projection(ProjectionError),
    KeyPatternMismatch,
    Prefix(DiagnosticParentPrefixError),
    Literal(DiagnosticNameMatchError),
    /// Private slot/query arity invariant failed; never silently drop positions.
    ProofMismatch,
    /// Checked document-summary count could not be represented.
    CountOverflow,
}
pub(crate) fn assess(
    source: &[u8],
    item: &RawItem<'_>,
    pattern: &NamePattern<'_>,
    key: &NameMatch<'_>,
) -> Result<DiagnosticPresenceEvidence, DiagnosticPresenceError> {
    use DiagnosticPresenceError as E;
    use DiagnosticPresenceEvidence::*;
    // Guard even raw-only/no-name input, then validate before ANY data result.
    let framed = item
        .diagnostic_code_name_projection()
        .map_err(E::Projection)?;
    if !pattern.accepts_key(key) {
        return Err(E::KeyPatternMismatch);
    }
    let requested = key
        .occurrence()
        .map(|t| (AsciiIndexPosition::Occurrence, t))
        .into_iter()
        .chain(key.segments().iter().enumerate().flat_map(|(part, s)| {
            s.indices()
                .iter()
                .enumerate()
                .map(move |(index, t)| (AsciiIndexPosition::PartIndex { part, index }, t))
        }));
    if let AsciiIndexRead::Aligned(slots) =
        item.aligned_ascii_indices(pattern).map_err(E::Projection)?
    {
        let mut query = requested.clone();
        let mut unknown = false;
        for slot in slots {
            let slot = slot.map_err(E::Projection)?;
            let (position, expected) = query.next().ok_or(E::ProofMismatch)?;
            if slot.position() != position {
                return Err(E::ProofMismatch);
            }
            match slot.token() {
                Some(fact) if fact != expected => {
                    return Ok(ExcludedIndex {
                        position,
                        source_span: fact.raw_span(),
                    });
                }
                None => unknown = true,
                _ => {}
            }
        }
        if query.next().is_some() {
            return Err(E::ProofMismatch);
        }
        return Ok(if unknown {
            CompatibleIndexDamage
        } else {
            Exact
        });
    }
    match item
        .diagnostic_family_constraint(pattern)
        .map_err(E::Projection)?
    {
        Some(DiagnosticFamilyConstraint::NoContradiction) => {}
        Some(excluded) => return Ok(ExcludedFamily(excluded)),
        None => return Ok(NoDiagnosticName),
    }
    // Check every independently proved position before unfinished/witness status.
    for (position, target) in requested {
        match item
            .diagnostic_parent_prefix(pattern, &[position], &[target])
            .map_err(E::Prefix)?
        {
            Some(DiagnosticParentPrefixRelation::ExcludedGroup) => {
                return Ok(ExcludedFamily(DiagnosticFamilyConstraint::ExcludedGroup));
            }
            Some(DiagnosticParentPrefixRelation::ExcludedParent { source_span, .. }) => {
                return Ok(ExcludedIndex {
                    position,
                    source_span,
                });
            }
            _ => {}
        }
    }
    let (name, end) = if let Some(name) = framed {
        (name, DiagnosticLiteralEnd::Complete)
    } else if let Some(eof) = item.diagnostic_eof_name().map_err(E::Projection)? {
        let end = eof.name_end();
        (
            DiagnosticNameProjection::new(source, eof.name().raw_span()).map_err(E::Projection)?,
            end,
        )
    } else {
        return Ok(NoDiagnosticName);
    };
    if completion_witness(source, &name, end, pattern, key)? {
        Ok(CompatibleNameCompletion)
    } else {
        Ok(AnalysisRequired)
    }
}
// An EXISTENTIAL witness, not an assumed unique split. Every unknown literal
// expansion uses only target alphanumeric bytes; failure never excludes.
fn completion_witness(
    source: &[u8],
    name: &DiagnosticNameProjection<'_>,
    end: DiagnosticLiteralEnd,
    pattern: &NamePattern<'_>,
    key: &NameMatch<'_>,
) -> Result<bool, DiagnosticPresenceError> {
    use DiagnosticPresenceError as E;
    if name.located_bytes().filter(|&(_, b)| b == b'\\').count() != pattern.diagnostic_parts().len()
    {
        return Ok(false);
    }
    let (begin, finish) = name_bounds(name.raw_bytes()).map_err(E::Projection)?;
    let window = name
        .raw_bytes()
        .get(begin..finish)
        .ok_or(E::Projection(ProjectionError::OutOfBounds))?;
    let start = name
        .raw_span()
        .start()
        .checked_add(begin)
        .ok_or(E::Projection(ProjectionError::OutOfBounds))?;
    let header = component(window, 0, start).map_err(E::Projection)?;
    if !exact(
        &header,
        &[crate::diagnostic_occurrence::group_literal(pattern.group())],
        usize::from(pattern.has_occurrence()),
    ) {
        return Ok(false);
    }
    let Some(mut cursor) = header.next else {
        return Ok(false);
    };
    if let Some(q) = key.occurrence() {
        if token(source, &header, 0).map_err(E::Projection)?.as_ref() != Some(q) {
            return Ok(false);
        }
    }
    for (part, p) in pattern.diagnostic_parts().iter().enumerate() {
        let current = component(window, cursor, start).map_err(E::Projection)?;
        let last = part.checked_add(1) == Some(pattern.diagnostic_parts().len());
        if last != current.next.is_none() {
            return Ok(false);
        }
        // Arity is a witness condition, never grounds to exclude another split.
        if current.raw.iter().filter(|&&b| b == b'-').count() != p.diagnostic_arity() {
            return Ok(false);
        }
        let literal_len = current
            .raw
            .iter()
            .position(|&b| b == b'-')
            .unwrap_or(current.raw.len());
        let indices = current
            .raw
            .get(literal_len..)
            .ok_or(E::Projection(ProjectionError::OutOfBounds))?;
        if indices.iter().any(|&b| b >= 0x80) {
            return Ok(false);
        }
        let query = key.segments().get(part).ok_or(E::ProofMismatch)?;
        for (index, expected) in query.indices().iter().enumerate() {
            if token(source, &current, index)
                .map_err(E::Projection)?
                .as_ref()
                != Some(expected)
            {
                return Ok(false);
            }
        }
        let span = Span::new(current.start, literal_len, source.len())
            .ok_or(E::Projection(ProjectionError::OutOfBounds))?;
        let literal_end = if last && literal_len == current.raw.len() {
            end
        } else {
            DiagnosticLiteralEnd::Complete
        };
        if name
            .component_literal_compatibility(span, p.diagnostic_literal(), literal_end)
            .map_err(E::Literal)?
            != DiagnosticLiteralCompatibility::Compatible
        {
            return Ok(false);
        }
        if let Some(next) = current.next {
            cursor = next;
        }
    }
    Ok(true)
}
