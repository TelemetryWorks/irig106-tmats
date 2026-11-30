//! INT-031/034/048 gate over a complete diagnostic scan; no record classifier.
use crate::{DiagnosticPresenceStatus, DiagnosticPresenceSummary};
use std::fmt;

/// Caller-supplied INT-034 completeness facet for THIS document/revision.
/// Complete is not aggregate authorization: field/split ambiguity is separate.
/// Open/provisional or unproved completeness must remain Unavailable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordCompleteness {
    Complete,
    Incomplete,
    Unavailable,
}
/// Caller-supplied INT-048 ambiguity evidence, not inferred from a query's values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordAmbiguity {
    NonAmbiguous,
    Ambiguous,
    Unavailable,
}
/// Explicit host facts bound to the queried record/revision. Preserve original
/// source/closure/ambiguity evidence externally; this is not assembler proof.
/// Missing leading text is a retained cut even when the last byte is ';'.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PresenceRecordEvidence {
    pub completeness: RecordCompleteness,
    pub ambiguity: RecordAmbiguity,
    pub retained_cut: bool,
}
/// Nonblank caller label for an explicit per-query INT-031 ambiguity assumption.
/// Borrowed metadata; never copied into source or remembered on the document.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct AmbiguityAcceptanceLabel<'a>(&'a str);
impl<'a> AmbiguityAcceptanceLabel<'a> {
    pub fn new(label: &'a str) -> Option<Self> {
        (!label.trim().is_empty()).then_some(Self(label))
    }
    pub fn as_str(self) -> &'a str {
        self.0
    }
}
impl fmt::Debug for AmbiguityAcceptanceLabel<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AmbiguityAcceptanceLabel")
            .finish_non_exhaustive()
    }
}
/// Supplied on EVERY call; no remembered/session-wide acceptance. AcceptAmbiguity
/// cannot bypass incomplete, unavailable or cut text, or authorize governance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresenceAccess<'a> {
    Strict,
    AcceptAmbiguity(AmbiguityAcceptanceLabel<'a>),
}
/// Necessary raw-text boundary check, NEVER proof of assembled completeness.
/// NoSubstantiveAttributes is Q25's no-attributes reason, not inferred truncation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresenceTextBoundary {
    Terminated,
    NoSubstantiveAttributes,
    Unterminated,
}
/// Qualified predicate only. Distinct diagnostic uncertainties remain accessible
/// through diagnostic_summary; neither supplies a semantic false answer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QualifiedPresenceStatus {
    Present,
    Absent,
    CannotEvaluate,
}
/// Fixed-size result retaining all diagnostic counts, supplied facets/policy and
/// actual text boundary. No default/public constructor can bypass the query gate.
/// Labels/backing/control retained by the host still require aggregate accounting.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct QualifiedPresence<'a> {
    diagnostic: DiagnosticPresenceSummary,
    record: PresenceRecordEvidence,
    boundary: PresenceTextBoundary,
    access: PresenceAccess<'a>,
}
impl<'a> QualifiedPresence<'a> {
    pub fn diagnostic_summary(&self) -> DiagnosticPresenceSummary {
        self.diagnostic
    }
    pub fn record_evidence(&self) -> PresenceRecordEvidence {
        self.record
    }
    pub fn text_boundary(&self) -> PresenceTextBoundary {
        self.boundary
    }
    pub fn access_policy(&self) -> PresenceAccess<'a> {
        self.access
    }
    fn eligible(&self) -> bool {
        self.boundary == PresenceTextBoundary::Terminated
            && !self.record.retained_cut
            && self.record.completeness == RecordCompleteness::Complete
            && match self.record.ambiguity {
                RecordAmbiguity::NonAmbiguous => true,
                RecordAmbiguity::Ambiguous => {
                    matches!(self.access, PresenceAccess::AcceptAmbiguity(_))
                }
                RecordAmbiguity::Unavailable => false,
            }
    }
    /// Label the actual ambiguity exception, never a blocked or strict answer.
    /// Access policy is separately retained even when the gate blocks its use.
    pub fn accepted_ambiguity_label(&self) -> Option<&'a str> {
        if self.eligible() && self.record.ambiguity == RecordAmbiguity::Ambiguous {
            if let PresenceAccess::AcceptAmbiguity(label) = self.access {
                return Some(label.as_str());
            }
        }
        None
    }
    /// Qualification precedes even diagnostic Present. No known answer from cut,
    /// incomplete, unknown or unaccepted ambiguous records. No governing effect.
    pub fn status(&self) -> QualifiedPresenceStatus {
        use QualifiedPresenceStatus::*;
        if !self.eligible() {
            return CannotEvaluate;
        }
        match self.diagnostic.status() {
            DiagnosticPresenceStatus::Present => Present,
            DiagnosticPresenceStatus::Absent => Absent,
            DiagnosticPresenceStatus::CannotEvaluate
            | DiagnosticPresenceStatus::AnalysisRequired => CannotEvaluate,
        }
    }
    /// Plain semantic bool: false only after the record gate AND full absence proof.
    pub fn known_is_specified(&self) -> Option<bool> {
        match self.status() {
            QualifiedPresenceStatus::Present => Some(true),
            QualifiedPresenceStatus::Absent => Some(false),
            QualifiedPresenceStatus::CannotEvaluate => None,
        }
    }
    pub fn known_is_not_specified(&self) -> Option<bool> {
        self.known_is_specified().map(|b| !b)
    }
}
impl fmt::Debug for QualifiedPresence<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QualifiedPresence")
            .field("status", &self.status())
            .field("record", &self.record)
            .field("text_boundary", &self.boundary)
            .field(
                "ambiguity_opt_in",
                &matches!(self.access, PresenceAccess::AcceptAmbiguity(_)),
            )
            .finish()
    }
}
pub(crate) fn qualify<'a>(
    diagnostic: DiagnosticPresenceSummary,
    source: &[u8],
    record: PresenceRecordEvidence,
    access: PresenceAccess<'a>,
) -> QualifiedPresence<'a> {
    // ';' is a framing delimiter, NOT layout. Empty terminated regions have
    // no substantive attribute body (Q25). Do not filter invalid/unknown fields.
    let substantive = source
        .iter()
        .any(|b| *b != b';' && !crate::findings::is_layout(b));
    let boundary = if !substantive {
        PresenceTextBoundary::NoSubstantiveAttributes
    } else if source.iter().rfind(|b| !crate::findings::is_layout(b)) == Some(&b';') {
        PresenceTextBoundary::Terminated
    } else {
        PresenceTextBoundary::Unterminated
    };
    QualifiedPresence {
        diagnostic,
        record,
        boundary,
        access,
    }
}
