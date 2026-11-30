//! INT-055 raw decimal lexical primitive; no definition dispatch/field state.
use crate::encoding::leading_marker;
use crate::{Span, TmatsDocument, UnsupportedEncodingMarker};
use std::fmt;

/// A HOST-SELECTED reviewed representation, never inferred from digit spelling.
/// This tag is not proof of a reviewed definition/basis or field eligibility.
/// Binary/masks/patterns, floats, hex, text, indices and G\SHA are not variants.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalRepresentation {
    DecimalInteger,
    /// Numeric arm of an explicit reviewed enumeration, never a binary pattern.
    NumericEnumerationCode,
}
/// Bounds/document-marker refusal, distinct from a nonmatching raw grammar.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalTokenError {
    OutOfBounds { requested: Span, source_len: usize },
    DocumentEncodingMarker(UnsupportedEncodingMarker),
}
/// INT-055 warning-level spelling evidence on the entire original numeric span.
/// It is not a wire code/severity catalogue or a field validity result. A later
/// range/membership failure must retain this independently accepted spelling warning.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoncanonicalDecimalWarning {
    span: Span,
}
impl NoncanonicalDecimalWarning {
    pub fn span(self) -> Span {
        self.span
    }
}
/// Borrowed 1–10 RAW ASCII digits, not an Explicit/defaulted/valid field value.
/// Original bytes stay unchanged; only comparison digits omit leading zeros.
/// Registry dispatch, enum membership, ranges, multiplicity, applicability,
/// basis/record qualification and report emission remain separately required.
/// Tokens/warnings allocate nothing; retained arrays/control need their own
/// managed accounting, with document backing charged separately.
pub struct RawDecimalToken<'a> {
    raw: &'a [u8],
    canonical: &'a [u8],
    span: Span,
    representation: DecimalRepresentation,
}
/// Caller-supplied inclusive decimal bounds. Construction validates order only,
/// not that a field/edition's reviewed definition supplies these bounds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecimalRange {
    min: u64,
    max: u64,
}
impl DecimalRange {
    pub fn new(min: u64, max: u64) -> Result<Self, DecimalRangeError> {
        if min > max {
            Err(DecimalRangeError::InvertedBounds { min, max })
        } else {
            Ok(Self { min, max })
        }
    }
    pub fn min(self) -> u64 {
        self.min
    }
    pub fn max(self) -> u64 {
        self.max
    }
}
/// Request/conversion refusal, never a field Invalid finding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalRangeError {
    InvertedBounds {
        min: u64,
        max: u64,
    },
    /// Defensive checked conversion failure. A current private token's 1–10
    /// ASCII digits always fit u64; a failure is never a clipped numeric value.
    UnrepresentableToken,
}
/// Relation to the supplied bounds only. Within does not prove enum membership,
/// reviewed basis, applicability, scalar cardinality or usable record data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalRangeVerdict {
    Below,
    Within,
    Above,
}
/// Relation to an explicit caller-supplied numeric code set only. Member does
/// not prove definition/basis, code meaning, applicability or an Explicit field.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalMembershipVerdict {
    Member,
    NotMember,
}
/// Invalid membership request/checked conversion, never a data finding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalMembershipError {
    RepresentationMismatch {
        actual: DecimalRepresentation,
    },
    /// An explicit nonempty code set is required; absent metadata is not a
    /// universal nonmembership verdict. This does not validate table provenance.
    EmptyCodeSet,
    /// Defensive: privately constructed 1–10 raw ASCII digits always fit u64.
    UnrepresentableToken,
}
impl RawDecimalToken<'_> {
    /// Compare an accepted numeric-enumeration token with explicit numeric codes.
    /// The caller must supply the correct reviewed member set and basis; the tag
    /// and nonempty set are not evidence of that review. DecimalInteger refuses.
    /// Code order/repetition do not affect set membership; no meaning or winner
    /// is selected. Sparse holes remain nonmembers, never an enclosing range.
    /// Borrows token/set without allocation or retention. Raw bytes and warnings
    /// remain available on either verdict; no field/record authorization follows.
    /// Work is linear in code count; no throughput/resource-limit claim is made.
    pub fn check_membership(
        &self,
        codes: &[u64],
    ) -> Result<DecimalMembershipVerdict, DecimalMembershipError> {
        if self.representation != DecimalRepresentation::NumericEnumerationCode {
            return Err(DecimalMembershipError::RepresentationMismatch {
                actual: self.representation,
            });
        }
        if codes.is_empty() {
            return Err(DecimalMembershipError::EmptyCodeSet);
        }
        let value = self
            .checked_u64()
            .ok_or(DecimalMembershipError::UnrepresentableToken)?;
        Ok(if codes.contains(&value) {
            DecimalMembershipVerdict::Member
        } else {
            DecimalMembershipVerdict::NotMember
        })
    }
    /// INT-055: compare canonical digits against caller-supplied inclusive bounds.
    /// Only a syntactically accepted token can enter this method. It borrows the
    /// token unchanged, retaining its raw bytes and any noncanonical warning even
    /// when outside the range. No allocation, ledger change or definition dispatch.
    /// Below/Above prove local range failure only for the correct reviewed bounds;
    /// numeric codes still need their explicit reviewed membership check.
    pub fn check_range(
        &self,
        range: DecimalRange,
    ) -> Result<DecimalRangeVerdict, DecimalRangeError> {
        let value = self
            .checked_u64()
            .ok_or(DecimalRangeError::UnrepresentableToken)?;
        Ok(if value < range.min {
            DecimalRangeVerdict::Below
        } else if value > range.max {
            DecimalRangeVerdict::Above
        } else {
            DecimalRangeVerdict::Within
        })
    }
    pub fn raw_span(&self) -> Span {
        self.span
    }
    pub fn raw_bytes(&self) -> &[u8] {
        self.raw
    }
    pub fn canonical_digits(&self) -> &[u8] {
        self.canonical
    }
    pub fn representation(&self) -> DecimalRepresentation {
        self.representation
    }
    pub fn has_leading_zeroes(&self) -> bool {
        self.raw.len() > self.canonical.len()
    }
    pub fn noncanonical_warning(&self) -> Option<NoncanonicalDecimalWarning> {
        self.has_leading_zeroes()
            .then_some(NoncanonicalDecimalWarning { span: self.span })
    }
    /// Representability only: every accepted ten-digit token fits u64, including
    /// values above u32::MAX. This never checks a field range or enum membership.
    pub fn checked_u64(&self) -> Option<u64> {
        self.canonical.iter().try_fold(0u64, |value, digit| {
            value
                .checked_mul(10)?
                .checked_add(u64::from(digit.checked_sub(b'0')?))
        })
    }
}
impl fmt::Debug for RawDecimalToken<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RawDecimalToken")
            .field("raw_span", &self.span)
            .field("representation", &self.representation)
            .field("noncanonical", &self.has_leading_zeroes())
            .finish_non_exhaustive()
    }
}
/// Lexical source facts, not field states or a finding/severity catalogue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalNoTokenReasonKind {
    Empty,
    /// More than ten ASCII digits BEFORE zero stripping. This is a digit count,
    /// not merely a byte-length check that could count leading SP as a digit.
    TooLong,
    /// The complete contiguous raw SP prefix; controls are not omitted to find it.
    LeadingBlank,
    Control,
    Sign,
    /// Other ASCII nondigit, including SP after the initial SP prefix.
    NonDigit,
    HighByte,
}
impl DecimalNoTokenReasonKind {
    fn index(self) -> usize {
        match self {
            Self::Empty => 0,
            Self::TooLong => 1,
            Self::LeadingBlank => 2,
            Self::Control => 3,
            Self::Sign => 4,
            Self::NonDigit => 5,
            Self::HighByte => 6,
        }
    }
}
/// First representative location for one reason category. Empty uses the empty
/// requested span; TooLong uses the entire raw span; LeadingBlank uses its SP
/// prefix. Other categories locate their first original BYTE, not a decoded char.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecimalNoTokenReason {
    kind: DecimalNoTokenReasonKind,
    span: Span,
}
impl DecimalNoTokenReason {
    pub fn kind(self) -> DecimalNoTokenReasonKind {
        self.kind
    }
    pub fn span(self) -> Span {
        self.span
    }
}
/// Bounded complete category summary, including simultaneous defects. It retains
/// first representatives only, not every offending byte/run or report finding.
/// Existing source/character/high-byte diagnostics remain independently readable.
/// No absence/default, Invalid/unavailable precedence or registry readiness is
/// selected here. Retained summary/result control needs its own owner accounting.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct DecimalNoTokenEvidence {
    span: Span,
    representation: DecimalRepresentation,
    digits: usize,
    reasons: [Option<Span>; 7],
}
impl DecimalNoTokenEvidence {
    pub fn raw_span(&self) -> Span {
        self.span
    }
    pub fn representation(&self) -> DecimalRepresentation {
        self.representation
    }
    pub fn ascii_digit_count(&self) -> usize {
        self.digits
    }
    pub fn reason(&self, kind: DecimalNoTokenReasonKind) -> Option<DecimalNoTokenReason> {
        self.reasons
            .get(kind.index())
            .copied()
            .flatten()
            .map(|span| DecimalNoTokenReason { kind, span })
    }
    /// Fixed category order only; NOT report ordering or a wire format.
    pub fn reasons(&self) -> impl Iterator<Item = DecimalNoTokenReason> + '_ {
        use DecimalNoTokenReasonKind::*;
        [
            Empty,
            TooLong,
            LeadingBlank,
            Control,
            Sign,
            NonDigit,
            HighByte,
        ]
        .into_iter()
        .filter_map(|kind| self.reason(kind))
    }
}
impl fmt::Debug for DecimalNoTokenEvidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DecimalNoTokenEvidence")
            .field("raw_span", &self.span)
            .field("representation", &self.representation)
            .field("ascii_digit_count", &self.digits)
            .field("reason_count", &self.reasons().count())
            .finish_non_exhaustive()
    }
}
/// Typed raw grammar outcome, never an effective-field state.
#[derive(Debug)]
pub enum RawDecimalRead<'a> {
    Token(RawDecimalToken<'a>),
    NoToken(DecimalNoTokenEvidence),
}
/// Local syntax decision for an already selected reviewed decimal branch.
/// This is NOT the supported-field five-state result or an extra field state.
/// Digits do not imply Explicit: range/membership, multiplicity, reviewed basis,
/// applicability and record-use guards remain separate. Unavailable does not
/// imply absence/default; Invalid retains the complete category evidence.
/// No registry dispatch, non-decimal interpretation or report severity is chosen.
#[derive(Debug)]
pub enum DecimalSyntax<'a> {
    Digits(RawDecimalToken<'a>),
    Unavailable(DecimalNoTokenEvidence),
    Invalid(DecimalNoTokenEvidence),
}
impl<'a> RawDecimalRead<'a> {
    /// Apply owner-signed INT-041/055 local syntax precedence to existing facts.
    /// A leading SP prefix alone is unavailable. ANY independent failure wins
    /// over that guard, including empty, excess digits, controls or high bytes.
    /// Moves the unchanged token/evidence without reading source bytes, allocating
    /// or modifying the ledger. Retained results need separate owner accounting.
    pub fn classify_syntax(self) -> DecimalSyntax<'a> {
        match self {
            Self::Token(token) => DecimalSyntax::Digits(token),
            Self::NoToken(evidence) => {
                let blank_only = evidence
                    .reason(DecimalNoTokenReasonKind::LeadingBlank)
                    .is_some()
                    && evidence.reasons().count() == 1;
                if blank_only {
                    DecimalSyntax::Unavailable(evidence)
                } else {
                    DecimalSyntax::Invalid(evidence)
                }
            }
        }
    }
}
impl TmatsDocument {
    /// Read a caller-selected raw value span AFTER representation selection.
    ///
    /// INT-055 (owner-signed, 2026-11-25) and its approved #96 analysis: dispatch
    /// comes from a reviewed decimal-integer definition or numeric enum arm,
    /// NEVER the bytes alone. This method does not select/activate registry rows.
    /// Unknown/excluded representation metadata must not be sent down this path.
    /// Code-name indices use INT-038, not this ten-raw-digit grammar.
    ///
    /// No INT-036 projection/omission/trim occurs: require 1–10 ASCII digits
    /// BEFORE zero stripping. Controls, blanks, high bytes, signs, other syntax,
    /// empty values and eleven zeros produce Ok(None): NO DECIMAL TOKEN, not a
    /// field state. In particular, leading blank must later remain unavailable
    /// under INT-041; independent proved failures remain visible, not erased.
    /// None never means Missing, Invalid, zero, false, default or permission to repair.
    ///
    /// INT-037 marker guard runs first; actual source bounds are rechecked. All
    /// bytes/character findings remain available. No allocation, source change,
    /// lexical truncation, raw numeric warning suppression or qualification upgrade.
    /// Use inspect_raw_decimal for typed reasons instead of discarding nonmatch facts.
    pub fn raw_decimal_token(
        &self,
        span: Span,
        representation: DecimalRepresentation,
    ) -> Result<Option<RawDecimalToken<'_>>, DecimalTokenError> {
        let raw = checked_raw(self.source_bytes(), span)?;
        // Preserve the legacy constant-time long-span rejection. Call the
        // detailed API when all defect categories are required.
        if raw.len() > 10 {
            return Ok(None);
        }
        Ok(
            match inspect(raw, span, representation, self.source_bytes().len())? {
                RawDecimalRead::Token(token) => Some(token),
                RawDecimalRead::NoToken(_) => None,
            },
        )
    }
    /// Inspect all raw lexical reasons in one pass, without allocation/repair.
    /// Leading SP never hides a control, sign, high byte or other nondigit.
    /// More than ten ASCII digits is recorded even with other defects; leading
    /// SP does not itself count toward that digit limit. Categories/locations
    /// are facts for later INT-041/055 composition, not Invalid/unavailable.
    /// Uses the same representation-selection preconditions/guards as the
    /// token API. Diagnostics traverse the entire selected span, O(raw length).
    pub fn inspect_raw_decimal(
        &self,
        span: Span,
        representation: DecimalRepresentation,
    ) -> Result<RawDecimalRead<'_>, DecimalTokenError> {
        let raw = checked_raw(self.source_bytes(), span)?;
        inspect(raw, span, representation, self.source_bytes().len())
    }
}
fn checked_raw(source: &[u8], span: Span) -> Result<&[u8], DecimalTokenError> {
    if let Some(marker) = leading_marker(source) {
        return Err(DecimalTokenError::DocumentEncodingMarker(marker));
    }
    span.get(source).ok_or(DecimalTokenError::OutOfBounds {
        requested: span,
        source_len: source.len(),
    })
}
fn inspect(
    raw: &[u8],
    span: Span,
    representation: DecimalRepresentation,
    source_len: usize,
) -> Result<RawDecimalRead<'_>, DecimalTokenError> {
    use DecimalNoTokenReasonKind::*;
    let error = DecimalTokenError::OutOfBounds {
        requested: span,
        source_len,
    };
    let mut evidence = DecimalNoTokenEvidence {
        span,
        representation,
        digits: 0,
        reasons: [None; 7],
    };
    let mut leading = 0usize;
    for (index, &byte) in raw.iter().enumerate() {
        if byte.is_ascii_digit() {
            evidence.digits = evidence.digits.checked_add(1).ok_or(error)?;
            continue;
        }
        if byte == b' ' && index == leading {
            leading = leading.checked_add(1).ok_or(error)?;
            continue;
        }
        let kind = match byte {
            0..=0x1f | 0x7f => Control,
            b'+' | b'-' => Sign,
            0x80..=0xff => HighByte,
            _ => NonDigit,
        };
        let offset = span.start().checked_add(index).ok_or(error)?;
        let location = Span::new(offset, 1, source_len).ok_or(error)?;
        evidence
            .reasons
            .get_mut(kind.index())
            .ok_or(error)?
            .get_or_insert(location);
    }
    if raw.is_empty() {
        evidence.reasons[Empty.index()] = Some(span);
    }
    if evidence.digits > 10 {
        evidence.reasons[TooLong.index()] = Some(span);
    }
    if leading > 0 {
        evidence.reasons[LeadingBlank.index()] =
            Some(Span::new(span.start(), leading, source_len).ok_or(error)?);
    }
    if evidence.reasons().next().is_some() {
        return Ok(RawDecimalRead::NoToken(evidence));
    }
    // Absence of reasons establishes 1–10 raw digits; retain the canonical borrow.
    let first = raw.iter().position(|&b| b != b'0').unwrap_or(raw.len() - 1);
    let canonical = raw.get(first..).ok_or(error)?;
    Ok(RawDecimalRead::Token(RawDecimalToken {
        raw,
        canonical,
        span,
        representation,
    }))
}
