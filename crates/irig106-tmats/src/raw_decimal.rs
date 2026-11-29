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
impl RawDecimalToken<'_> {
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
    pub fn raw_decimal_token(
        &self,
        span: Span,
        representation: DecimalRepresentation,
    ) -> Result<Option<RawDecimalToken<'_>>, DecimalTokenError> {
        let source = self.source_bytes();
        if let Some(marker) = leading_marker(source) {
            return Err(DecimalTokenError::DocumentEncodingMarker(marker));
        }
        let error = DecimalTokenError::OutOfBounds {
            requested: span,
            source_len: source.len(),
        };
        let raw = span.get(source).ok_or(error)?;
        if raw.is_empty() || raw.len() > 10 || !raw.iter().all(u8::is_ascii_digit) {
            return Ok(None);
        }
        let first = raw.iter().position(|&b| b != b'0').unwrap_or(raw.len() - 1);
        let canonical = raw.get(first..).ok_or(error)?;
        Ok(Some(RawDecimalToken {
            raw,
            canonical,
            span,
            representation,
        }))
    }
}
