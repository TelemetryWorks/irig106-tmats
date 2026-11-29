//! Caller-selected local decimal checks. No definition/record/scalar resolution.
use crate::{
    DecimalMembershipError, DecimalMembershipVerdict, DecimalNoTokenEvidence, DecimalRange,
    DecimalRangeError, DecimalRangeVerdict, DecimalRepresentation, DecimalSyntax,
    DecimalTokenError, RawDecimalToken, Span, TmatsDocument,
};
use std::fmt;

#[derive(Clone, Copy)]
enum Constraint<'a> {
    Range(DecimalRange),
    Codes(&'a [u64]),
}
/// A caller-selected decimal constraint, NOT proof of a reviewed field/edition.
/// It selects representation from explicit metadata, never from value spelling.
/// Correct definition/basis and non-decimal exclusion are still host obligations.
#[derive(Clone, Copy)]
pub struct DecimalLocalRule<'a> {
    constraint: Constraint<'a>,
}
impl<'a> DecimalLocalRule<'a> {
    pub fn range(range: DecimalRange) -> Self {
        Self {
            constraint: Constraint::Range(range),
        }
    }
    pub fn numeric_codes(codes: &'a [u64]) -> Result<Self, DecimalMembershipError> {
        if codes.is_empty() {
            return Err(DecimalMembershipError::EmptyCodeSet);
        }
        Ok(Self {
            constraint: Constraint::Codes(codes),
        })
    }
}
impl fmt::Debug for DecimalLocalRule<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("DecimalLocalRule");
        match self.constraint {
            Constraint::Range(range) => {
                debug.field("range", &range);
            }
            Constraint::Codes(codes) => {
                debug.field("numeric_code_count", &codes.len());
            }
        }
        debug.finish_non_exhaustive()
    }
}
/// Invalid local data under the supplied rule, retaining original evidence/token.
/// A range/member failure does not discard an accepted spelling warning.
#[derive(Debug)]
pub enum DecimalLocalInvalid<'a> {
    Syntax(DecimalNoTokenEvidence),
    Range {
        token: RawDecimalToken<'a>,
        range: DecimalRange,
        verdict: DecimalRangeVerdict,
    },
    Membership {
        token: RawDecimalToken<'a>,
    },
}
/// Local check only, NOT the supported-field five-state result or a sixth state.
/// Accepted is not Explicit: reviewed basis, scalar cardinality, applicability,
/// conditions/defaults and record-use guards remain separate. Unavailable never
/// means absence; Invalid proves data failure only under correct reviewed dispatch.
#[derive(Debug)]
pub enum DecimalLocalRead<'a> {
    Accepted(RawDecimalToken<'a>),
    Unavailable(DecimalNoTokenEvidence),
    Invalid(DecimalLocalInvalid<'a>),
}
/// Guard/checked-operation refusal, not a field data verdict or missing value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalLocalError {
    Token(DecimalTokenError),
    Range(DecimalRangeError),
    Membership(DecimalMembershipError),
}
impl TmatsDocument {
    /// INT-041/055: raw grammar, blank/failure precedence, then selected constraint.
    /// Range rules select DecimalInteger; code sets select NumericEnumerationCode.
    /// No definition is discovered or reviewed by this selection. Only a token
    /// proceeds to a constraint check; no control omission, trim, default or repair.
    /// Borrows source/rule, allocates nothing, changes no ledger and retains no
    /// rule/set reference in the result. Retained results need owner accounting.
    pub fn read_decimal_local(
        &self,
        span: Span,
        rule: DecimalLocalRule<'_>,
    ) -> Result<DecimalLocalRead<'_>, DecimalLocalError> {
        let representation = match rule.constraint {
            Constraint::Range(_) => DecimalRepresentation::DecimalInteger,
            Constraint::Codes(_) => DecimalRepresentation::NumericEnumerationCode,
        };
        let syntax = self
            .inspect_raw_decimal(span, representation)
            .map_err(DecimalLocalError::Token)?
            .classify_syntax();
        let token = match syntax {
            DecimalSyntax::Unavailable(evidence) => {
                return Ok(DecimalLocalRead::Unavailable(evidence));
            }
            DecimalSyntax::Invalid(evidence) => {
                return Ok(DecimalLocalRead::Invalid(DecimalLocalInvalid::Syntax(
                    evidence,
                )));
            }
            DecimalSyntax::Digits(token) => token,
        };
        Ok(match rule.constraint {
            Constraint::Range(range) => {
                match token.check_range(range).map_err(DecimalLocalError::Range)? {
                    DecimalRangeVerdict::Within => DecimalLocalRead::Accepted(token),
                    verdict => DecimalLocalRead::Invalid(DecimalLocalInvalid::Range {
                        token,
                        range,
                        verdict,
                    }),
                }
            }
            Constraint::Codes(codes) => match token
                .check_membership(codes)
                .map_err(DecimalLocalError::Membership)?
            {
                DecimalMembershipVerdict::Member => DecimalLocalRead::Accepted(token),
                DecimalMembershipVerdict::NotMember => {
                    DecimalLocalRead::Invalid(DecimalLocalInvalid::Membership { token })
                }
            },
        })
    }
}
