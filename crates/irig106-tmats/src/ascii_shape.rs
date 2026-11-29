//! Source-alignment slice 1: ASCII shape only, never parent or index assignment.
use crate::{NamePattern, ProjectionError, RawItem, Span};
use std::iter::Peekable;

/// Diagnostic observation only, not a key, scope, presence or counter verdict.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AsciiNameShape {
    /// No actual framed name. Raw EOF evidence is handled separately, not absent.
    NoFramedName,
    /// INTERIM whole-name damage result. This does not assert cannot-evaluate for
    /// every scope: later proved readable-prefix exclusions must still apply.
    NeedsDamageAnalysis { first_high_byte: Span },
    /// Different complete ASCII literal group/path, including path length.
    LiteralMismatch,
    /// Exact literal group/path with wrong occurrence/index-slot delimiter arity.
    WrongShape,
    /// Literal/delimiter arity only; slots may be empty or unusable/non-numeric.
    ExactShape,
}
/// Source coordinate observation, not transferable source/pattern proof. Later
/// readers must revalidate association before assigning index/parent positions.
/// No source bytes are owned/copied; retained control/backing need host accounting.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AsciiNameShapeProbe {
    raw_span: Span,
    name_span: Option<Span>,
    shape: AsciiNameShape,
}
impl AsciiNameShapeProbe {
    pub fn raw_span(self) -> Span {
        self.raw_span
    }
    pub fn name_span(self) -> Option<Span> {
        self.name_span
    }
    pub fn shape(self) -> AsciiNameShape {
        self.shape
    }
}

pub(crate) fn probe(
    item: &RawItem<'_>,
    pattern: &NamePattern<'_>,
) -> Result<AsciiNameShapeProbe, ProjectionError> {
    let raw_span = item.region().raw_span();
    // The existing diagnostic entry checks the document marker before None.
    let Some(name) = item.diagnostic_code_name_projection()? else {
        return Ok(AsciiNameShapeProbe {
            raw_span,
            name_span: None,
            shape: AsciiNameShape::NoFramedName,
        });
    };
    let name_span = name.raw_span();
    let result = |shape| {
        Ok(AsciiNameShapeProbe {
            raw_span,
            name_span: Some(name_span),
            shape,
        })
    };
    // Do not mistake an unresolved high-byte split for an unrelated family.
    if let Some((offset, _)) = name.located_bytes().find(|&(_, byte)| byte >= 0x80) {
        let limit = name_span
            .start()
            .checked_add(name_span.len())
            .ok_or(ProjectionError::OutOfBounds)?;
        let first_high_byte = Span::new(offset, 1, limit).ok_or(ProjectionError::OutOfBounds)?;
        return result(AsciiNameShape::NeedsDamageAnalysis { first_high_byte });
    }
    if item.group()? != Some(pattern.group()) {
        return result(AsciiNameShape::LiteralMismatch);
    }
    // Every separator is an actual source byte; count cannot exceed source length.
    let paths = name
        .located_bytes()
        .filter(|&(_, byte)| byte == b'\\')
        .count();
    let parts = pattern.diagnostic_parts();
    if paths != parts.len() {
        // Unequal complete ASCII path lengths cannot be the exact literal family.
        return result(AsciiNameShape::LiteralMismatch);
    }
    let mut bytes = name.located_bytes().map(|(_, byte)| byte).peekable();
    let _ = bytes.next(); // Existing group recognition proved its single-byte head.
    let mut wrong_arity = count_slots(&mut bytes)? != usize::from(pattern.has_occurrence());
    for part in parts {
        if bytes.next() != Some(b'\\') {
            return result(AsciiNameShape::WrongShape);
        }
        if !literal(&mut bytes, part.diagnostic_literal())? {
            return result(AsciiNameShape::LiteralMismatch);
        }
        wrong_arity |= count_slots(&mut bytes)? != part.diagnostic_arity();
    }
    // Equal path counts and the component scanners consume the entire name.
    debug_assert!(bytes.peek().is_none());
    result(if wrong_arity {
        AsciiNameShape::WrongShape
    } else {
        AsciiNameShape::ExactShape
    })
}

// Consume only actual source bytes. No loops or allocation follow metadata arity.
fn count_slots<I: Iterator<Item = u8>>(bytes: &mut Peekable<I>) -> Result<usize, ProjectionError> {
    let mut count = 0usize;
    while let Some(&byte) = bytes.peek() {
        if byte == b'\\' {
            break;
        }
        let _ = bytes.next();
        if byte == b'-' {
            count = count.checked_add(1).ok_or(ProjectionError::OutOfBounds)?;
        }
    }
    Ok(count)
}
fn literal<I: Iterator<Item = u8>>(
    bytes: &mut Peekable<I>,
    expected: &[u8],
) -> Result<bool, ProjectionError> {
    let mut index = 0usize;
    let mut equal = true;
    while let Some(&byte) = bytes.peek() {
        if byte == b'-' || byte == b'\\' {
            break;
        }
        let _ = bytes.next();
        equal &= expected
            .get(index)
            .is_some_and(|target| byte.eq_ignore_ascii_case(target));
        index = index.checked_add(1).ok_or(ProjectionError::OutOfBounds)?;
    }
    Ok(equal && index == expected.len())
}
