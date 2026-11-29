//! INT-042 literal compatibility only; never a repaired key or scoped presence.
use crate::projection::omitted;

/// Whether the supplied component is complete or an established raw EOF prefix.
/// A packet/block boundary alone is not permission to choose EofSuffix.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticLiteralEnd {
    Complete,
    EofSuffix,
}
/// Diagnostic relevance only: Compatible does not prove exact match or presence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticLiteralCompatibility {
    Compatible,
    Incompatible,
}
/// Relative input offsets, not document locations or field findings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticLiteralError {
    EmptyLiteral,
    InvalidLiteralByte { offset: usize },
    UnprojectedControl { offset: usize },
}
/// Compare one already projected diagnostic component to a nonempty ASCII
/// alphanumeric literal, case-insensitively (owner-signed INT-042 clarification).
/// Each maximal 80–FF run stands for zero or more unknown bytes. Other readable
/// bytes stay in order with no implicit gaps. EOF may lack an unread remainder.
///
/// Callers must establish the related family, whole-document INT-037 guard,
/// INT-036 projection and scope. This function does not trim, project, decode,
/// find/split components, infer parents, produce a key or evaluate presence.
/// Runs that could hide separators must remain unassigned under INT-040; this
/// answer cannot authorize a guessed alignment. Empty EOF input alone does not
/// establish related damage. Internal SP is readable and never silently dropped.
///
/// Allocation-free, constant auxiliary state; worst-case O((observed + 1) × (literal + 1)),
/// without enumerating replacements. Input/result retention needs host accounting.
pub fn diagnostic_literal_compatibility(
    observed: &[u8],
    literal: &[u8],
    end: DiagnosticLiteralEnd,
) -> Result<DiagnosticLiteralCompatibility, DiagnosticLiteralError> {
    use DiagnosticLiteralCompatibility::{Compatible, Incompatible};
    if literal.is_empty() {
        return Err(DiagnosticLiteralError::EmptyLiteral);
    }
    if let Some(offset) = literal
        .iter()
        .position(|byte| !byte.is_ascii_alphanumeric())
    {
        return Err(DiagnosticLiteralError::InvalidLiteralByte { offset });
    }
    if let Some(offset) = observed.iter().position(|&byte| omitted(byte)) {
        return Err(DiagnosticLiteralError::UnprojectedControl { offset });
    }
    let (mut i, mut j) = (0, 0);
    let mut retry: Option<(usize, usize)> = None;
    while j < literal.len() {
        debug_assert!(i <= observed.len());
        if observed.get(i).is_some_and(|&byte| byte >= 0x80) {
            // Each increment is bounded by the actual slice length, so it fits.
            while observed.get(i).is_some_and(|&byte| byte >= 0x80) {
                i += 1;
            }
            retry = Some((i, j));
            continue;
        }
        if observed
            .get(i)
            .is_some_and(|byte| byte.eq_ignore_ascii_case(&literal[j]))
        {
            i += 1;
            j += 1;
            continue;
        }
        if i == observed.len() && end == DiagnosticLiteralEnd::EofSuffix {
            return Ok(Compatible);
        }
        if let Some((after_run, consumed)) = &mut retry {
            if *consumed < literal.len() {
                *consumed += 1;
                j = *consumed;
                i = *after_run;
                continue;
            }
        }
        return Ok(Incompatible);
    }
    // A trailing run may cover zero unknown bytes, but readable bytes cannot vanish.
    while observed.get(i).is_some_and(|&byte| byte >= 0x80) {
        i += 1;
    }
    Ok(if i == observed.len() {
        Compatible
    } else {
        Incompatible
    })
}
