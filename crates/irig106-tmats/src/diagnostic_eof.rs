//! Located INT-042 EOF suffix evidence, without fabricating INT-035 fields.
use crate::encoding::leading_marker;
use crate::projection::omitted;
use crate::{DiagnosticLiteralEnd, DiagnosticNameProjection, FramedRegion, ProjectionError, Span};

/// Borrowed diagnostic name prefix of a substantive actual raw EOF suffix.
/// Whole suffix bytes remain raw-only, including text after its first colon.
/// A completed diagnostic name is NOT an explicit item or presence witness.
/// Component/family/parent alignment and source/record authority remain separate.
/// EOF is the supplied document text boundary, not proof of session/setup closure.
/// No allocation/copy; retained view/control/backing still need owner accounting.
pub struct DiagnosticEofName<'a> {
    raw_span: Span,
    raw: &'a [u8],
    name: DiagnosticNameProjection<'a>,
    colon: Option<Span>,
}
impl<'a> DiagnosticEofName<'a> {
    pub(crate) fn new(
        source: &'a [u8],
        region: FramedRegion,
    ) -> Result<Option<Self>, ProjectionError> {
        if let Some(marker) = leading_marker(source) {
            return Err(ProjectionError::UnsupportedLeadingMarker(marker));
        }
        if region.semicolon_span().is_some() {
            return Ok(None);
        }
        let raw_span = region.raw_span();
        let raw = raw_span.get(source).ok_or(ProjectionError::OutOfBounds)?;
        let end = raw_span
            .start()
            .checked_add(raw_span.len())
            .ok_or(ProjectionError::OutOfBounds)?;
        if end != source.len() {
            return Err(ProjectionError::OutOfBounds);
        }
        if raw.iter().all(|&byte| omitted(byte) || byte == b' ') {
            return Ok(None);
        }
        let colon_offset = raw.iter().position(|&byte| byte == b':');
        let name_len = colon_offset.unwrap_or(raw.len());
        let name_span = Span::new(raw_span.start(), name_len, source.len())
            .ok_or(ProjectionError::OutOfBounds)?;
        let colon = match colon_offset {
            Some(offset) => {
                let start = raw_span
                    .start()
                    .checked_add(offset)
                    .ok_or(ProjectionError::OutOfBounds)?;
                Some(Span::new(start, 1, source.len()).ok_or(ProjectionError::OutOfBounds)?)
            }
            None => None,
        };
        let name = DiagnosticNameProjection::new(source, name_span)?;
        Ok(Some(Self {
            raw_span,
            raw,
            name,
            colon,
        }))
    }
    pub fn raw_span(&self) -> Span {
        self.raw_span
    }
    pub fn raw_bytes(&self) -> &'a [u8] {
        self.raw
    }
    /// Diagnostic projection only, never a parsed name/key or value field.
    pub fn name(&self) -> &DiagnosticNameProjection<'a> {
        &self.name
    }
    /// First actual ':' in the raw suffix, not a fabricated framing component.
    pub fn colon_span(&self) -> Option<Span> {
        self.colon
    }
    /// A present colon closes the name; otherwise only the unread EOF remainder
    /// may be missing. This end mode cannot erase readable contradictions.
    pub fn name_end(&self) -> DiagnosticLiteralEnd {
        if self.colon.is_some() {
            DiagnosticLiteralEnd::Complete
        } else {
            DiagnosticLiteralEnd::EofSuffix
        }
    }
}
impl std::fmt::Debug for DiagnosticEofName<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiagnosticEofName")
            .field("raw_span", &self.raw_span)
            .field("name_span", &self.name.raw_span())
            .field("colon_span", &self.colon)
            .field("name_end", &self.name_end())
            .finish()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::FramedRegions;
    #[test]
    fn suffix_constructor_requires_actual_bounds_and_actual_source_end() {
        let region = FramedRegions::new(b"I").next().unwrap();
        for source in [b"".as_slice(), b"ID"] {
            assert!(matches!(
                DiagnosticEofName::new(source, region),
                Err(ProjectionError::OutOfBounds)
            ));
        }
        assert!(DiagnosticEofName::new(b"I", region).unwrap().is_some());
    }
}
