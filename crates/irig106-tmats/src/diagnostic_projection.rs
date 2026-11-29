//! Located whole-name diagnostic projection, never a semantic ByteProjection.
use crate::encoding::leading_marker;
use crate::projection::{located_bytes, name_bounds};
use crate::{ProjectionError, Span};

/// Borrowed INT-036 name projection with high bytes retained for INT-042 diagnostics.
/// This distinct type cannot be used as an approved semantic projection or key.
/// Controls are omitted, only whole-name edge SP is trimmed, and every surviving
/// byte keeps its original absolute offset. Findings/raw bytes remain independent.
/// No component split, parent alignment, absence/presence or record authority is
/// established. Consumers must retain unknown separator alignment under INT-040.
/// Allocation-free; retained view/control and source backing still need accounting.
pub struct DiagnosticNameProjection<'a> {
    raw_span: Span,
    raw: &'a [u8],
    window: &'a [u8],
    window_start: usize,
}
impl<'a> DiagnosticNameProjection<'a> {
    pub(crate) fn new(source: &'a [u8], raw_span: Span) -> Result<Self, ProjectionError> {
        if let Some(marker) = leading_marker(source) {
            return Err(ProjectionError::UnsupportedLeadingMarker(marker));
        }
        let raw = raw_span.get(source).ok_or(ProjectionError::OutOfBounds)?;
        let (begin, end) = name_bounds(raw)?;
        let window = raw.get(begin..end).ok_or(ProjectionError::OutOfBounds)?;
        let window_start = raw_span
            .start()
            .checked_add(begin)
            .ok_or(ProjectionError::OutOfBounds)?;
        Ok(Self {
            raw_span,
            raw,
            window,
            window_start,
        })
    }
    pub fn raw_span(&self) -> Span {
        self.raw_span
    }
    pub fn raw_bytes(&self) -> &'a [u8] {
        self.raw
    }
    /// Omitted controls leave gaps, high bytes are unchanged, and offsets are
    /// absolute source coordinates. This is not decoded or repaired text.
    pub fn located_bytes(&self) -> impl Iterator<Item = (usize, u8)> + '_ {
        located_bytes(self.window, self.window_start)
    }
}
impl std::fmt::Debug for DiagnosticNameProjection<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiagnosticNameProjection")
            .field("raw_span", &self.raw_span)
            .field("window_start", &self.window_start)
            .field("window_len", &self.window.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostic_constructor_rechecks_actual_bounds() {
        for span in [
            Span::new(0, 4, 4).unwrap(),
            Span::new(usize::MAX, 0, usize::MAX).unwrap(),
        ] {
            assert!(matches!(
                DiagnosticNameProjection::new(b"abc", span),
                Err(ProjectionError::OutOfBounds)
            ));
        }
        assert!(matches!(
            DiagnosticNameProjection::new(b"\xef\xbb\xbfabc", Span::new(3,3,6).unwrap()),
            Err(ProjectionError::UnsupportedLeadingMarker(found)) if found.span()==Span::new(0,3,6).unwrap()
        ));
        let end = DiagnosticNameProjection::new(b"abc", Span::new(3, 0, 3).unwrap()).unwrap();
        assert!(end.raw_bytes().is_empty());
        assert_eq!(end.located_bytes().next(), None);
    }
}
