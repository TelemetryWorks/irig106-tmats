//! Per-item scoped evidence used by the diagnostic document reducer.
use crate::diagnostic_parent_prefix::{component, exact, token};
use crate::presence_target::{ExpectedTarget, LegacyTarget};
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
    let target = LegacyTarget::new(pattern, key)?;
    let requested = target.positions().map(|position| {
        target
            .expected(position)
            .map(|expected| (position, expected))
    });
    if let AsciiIndexRead::Aligned(slots) =
        item.aligned_ascii_indices(pattern).map_err(E::Projection)?
    {
        let mut query = requested.clone();
        let mut unknown = false;
        for slot in slots {
            let slot = slot.map_err(E::Projection)?;
            let (position, expected) = query.next().ok_or(E::ProofMismatch)??;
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
    assess_unaligned(source, item, pattern, &target, framed)
}
// Shared reviewed tail only. Legacy aligned ordering is intentionally separate
// from the bound counter's position-based read and first-mapping witness.
pub(crate) fn assess_unaligned(
    source: &[u8],
    item: &RawItem<'_>,
    pattern: &NamePattern<'_>,
    target: &impl ExpectedTarget,
    framed: Option<DiagnosticNameProjection<'_>>,
) -> Result<DiagnosticPresenceEvidence, DiagnosticPresenceError> {
    use DiagnosticPresenceError as E;
    use DiagnosticPresenceEvidence::*;
    match item
        .diagnostic_family_constraint(pattern)
        .map_err(E::Projection)?
    {
        Some(DiagnosticFamilyConstraint::NoContradiction) => {}
        Some(excluded) => return Ok(ExcludedFamily(excluded)),
        None => return Ok(NoDiagnosticName),
    }
    // Check every independently proved position before unfinished/witness status.
    for position in target.positions() {
        let expected = target.expected(position)?;
        match item
            .diagnostic_parent_prefix(pattern, &[position], &[expected])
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
    if completion_witness(source, &name, end, pattern, target)? {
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
    target: &impl ExpectedTarget,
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
    if pattern.has_occurrence() {
        let q = target.expected(AsciiIndexPosition::Occurrence)?;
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
        for position in target.positions() {
            let AsciiIndexPosition::PartIndex {
                part: target_part,
                index,
            } = position
            else {
                continue;
            };
            if target_part != part {
                continue;
            }
            let expected = target.expected(position)?;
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

#[cfg(test)]
mod target_tests {
    use super::*;
    use crate::presence_target::{LegacyTarget, ScopedTarget};
    use crate::{
        AsciiIndexPosition as P, CounterIndexSelection, CounterOperandBinding, CounterPropertySet,
        Group, ManagedBudget, NamePartPattern, TmatsDocument,
    };
    // Both targets use the same canonical query; the legacy capture is only an
    // independent test comparator, never a counter-path allocation in release.
    fn compare(
        source: &[u8],
        parts: &[NamePartPattern<'_>],
        group: Group,
        occurrence: bool,
        key_source: &[u8],
        mapping: &[(P, usize)],
        expected: bool,
    ) {
        let mut budget = ManagedBudget::new(65536);
        let document = TmatsDocument::admit_source(source, &mut budget).unwrap();
        let qdocs = [b"1".as_slice(), b"2", b"3", b"4"]
            .map(|s| TmatsDocument::admit_source(s, &mut budget).unwrap());
        let tokens = qdocs
            .each_ref()
            .map(|d| d.index_token(Span::new(0, 1, 1).unwrap()).unwrap().unwrap());
        let query = tokens.each_ref();
        let members = [NamePartPattern::new(b"WP", 4).unwrap()];
        let roles = [
            P::Occurrence,
            P::PartIndex { part: 0, index: 0 },
            P::PartIndex { part: 0, index: 1 },
            P::PartIndex { part: 0, index: 2 },
        ];
        let selections = [CounterIndexSelection::new(
            NamePattern::new(Group::D, true, &members).unwrap(),
            &roles,
            P::PartIndex { part: 0, index: 3 },
        )
        .unwrap()];
        let set = CounterPropertySet::new(Group::D, 4, &selections).unwrap();
        let scoped = document
            .admit_scoped_counter_union(set, &query, &mut budget)
            .unwrap();
        let pattern = NamePattern::new(group, occurrence, parts).unwrap();
        let binding = CounterOperandBinding::new(pattern, 4, mapping).unwrap();
        let target = ScopedTarget::new(&scoped, binding).unwrap();
        let key_document = TmatsDocument::copy_source(key_source).unwrap();
        let key = key_document
            .raw_items()
            .next()
            .unwrap()
            .match_name(&pattern)
            .unwrap()
            .unwrap();
        let legacy = LegacyTarget::new(&pattern, &key).unwrap();
        let item = document.raw_items().next().unwrap();
        let (name, end) = if let Some(name) = item.diagnostic_code_name_projection().unwrap() {
            (name, DiagnosticLiteralEnd::Complete)
        } else {
            let eof = item.diagnostic_eof_name().unwrap().unwrap();
            (
                DiagnosticNameProjection::new(document.source_bytes(), eof.name().raw_span())
                    .unwrap(),
                eof.name_end(),
            )
        };
        let charge = budget.charged();
        let inventory = scoped.managed_bytes();
        assert_eq!(
            completion_witness(document.source_bytes(), &name, end, &pattern, &legacy).unwrap(),
            expected,
            "legacy {source:?}"
        );
        assert_eq!(
            completion_witness(document.source_bytes(), &name, end, &pattern, &target).unwrap(),
            expected,
            "bound {source:?}"
        );
        assert_eq!(budget.charged(), charge);
        assert_eq!(scoped.managed_bytes(), inventory);
        assert_eq!(document.source_bytes(), source);
    }
    #[test]
    fn shared_completion_witness_preserves_literal_damage_indices_arity_and_eof_for_both_targets() {
        let parts = [
            NamePartPattern::new(b"MNF", 0).unwrap(),
            NamePartPattern::new(b"N", 3).unwrap(),
        ];
        let mapping = [
            (P::PartIndex { part: 1, index: 2 }, 3),
            (P::Occurrence, 0),
            (P::PartIndex { part: 1, index: 0 }, 1),
            (P::PartIndex { part: 1, index: 1 }, 2),
        ];
        for (source, expected) in [
            (b"D-1\\MN\xff\\N-2-3-4:v;".as_slice(), true),
            (b"D-1\\MN\xff\\N-2-3-5:v;", false),
            (b"D-2\\MN\xff\\N-2-3-4:v;", false),
            (b"D-1\\MNF\\N-2-3-4:v", true),
            (b"D-1\\MN", false),
            (b"D-1\\MN\xff\\N-2-3-4-5:v;", false),
            (b"D-1\\MN\xff\\N-2-\xff-4:v;", false),
            (b"D-1\\\xff\\N-2-3-4:v;", true),
            (b"D-1\\FN\xffM\\N-2-3-4:v;", false),
            (b"D-1\\MN\xff\\N-02-3-004:v;", true),
        ] {
            compare(
                source,
                &parts,
                Group::D,
                true,
                br"D-1\MNF\N-2-3-4:v;",
                &mapping,
                expected,
            );
        }
    }
    #[test]
    fn shared_zero_index_literal_digit_witness_keeps_open_and_complete_name_ends_distinct() {
        let parts = [NamePartPattern::new(b"106", 0).unwrap()];
        for (source, expected) in [
            (b"G\\10\xff:v;".as_slice(), true),
            (b"G\\10:v;", false),
            (b"G\\10", true),
            (b"G\\106:v", true),
        ] {
            compare(source, &parts, Group::G, false, br"G\106:v;", &[], expected);
        }
    }
}
