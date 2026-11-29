//! INT-040/042 compatibility over already aligned canonical parent facts only.
use crate::IndexToken;

/// Diagnostic relation, never a uniquely bound scope or a successful counter.
/// Compatible includes all-unknown evidence and cannot waive an unassigned guard.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticParentCompatibility {
    Compatible,
    /// First contradictory zero-based declared parent position; other positions
    /// may remain unknown. Input tokens/evidence are never discarded.
    Contradictory {
        position: usize,
    },
}
/// Caller request shape failure, not data incompatibility or guessed alignment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticParentError {
    ArityMismatch { expected: usize, supplied: usize },
}
/// Test INT-040/042's no-contradictory-readable-parent guard for one scope.
///
/// The caller supplies the reviewed declared parent-position order. Some(token)
/// is an unambiguously mapped readable fact; None is unknown, never zero/default.
/// Wrong-arity/separator-damaged source must remain unassigned: do not compact or
/// guess its token list into these positions. This validates array shape only,
/// not the mapping, literal family, record identity or evidence completeness.
/// Query tokens provide identity only, not evidence from another document.
///
/// Uses INT-038 canonical string equality, without integer conversion/range
/// filtering. Zero/out-of-domain parents remain evidence, not conforming values.
/// Any known contradiction decides despite unknowns elsewhere. No hypothetical
/// parent enumeration, allocation, source/ledger change or key/presence verdict.
/// Retained input/control storage and source association remain host obligations.
pub fn diagnostic_parent_compatibility(
    readable: &[Option<&IndexToken<'_>>],
    requested: &[&IndexToken<'_>],
) -> Result<DiagnosticParentCompatibility, DiagnosticParentError> {
    if readable.len() != requested.len() {
        return Err(DiagnosticParentError::ArityMismatch {
            expected: requested.len(),
            supplied: readable.len(),
        });
    }
    Ok(
        match readable
            .iter()
            .zip(requested)
            .position(|(fact, query)| fact.is_some_and(|token| token != *query))
        {
            Some(position) => DiagnosticParentCompatibility::Contradictory { position },
            None => DiagnosticParentCompatibility::Compatible,
        },
    )
}
