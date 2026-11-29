//! INT-036 projection primitives over immutable source; not semantic field results.

use crate::encoding::leading_marker;
use crate::{Span, UnsupportedEncodingMarker};

/// A projection refusal, not a wire code, severity or effective-field state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectionError {
    /// The supplied range does not fit this document's actual source.
    OutOfBounds,
    /// INT-037 blocks the document before any control/space omission.
    UnsupportedLeadingMarker(UnsupportedEncodingMarker),
    /// First high byte in the selected range; raw data remains available.
    NonAsciiByte(Span),
}

/// Raw-backed bytes for explicit code-name/text projection, not validated data.
///
/// This does not establish a valid code, keyword, numeric value, record or
/// governing setup, and does not emit the separate character findings. Human
/// display must use raw bytes with labelled decoding, not this filtered view.
/// Debug reports only raw/window coordinates. window_len is the raw trimmed
/// window extent, including internal omitted bytes, not a projected byte count.
pub struct ByteProjection<'a> {
    raw_span: Span,
    raw: &'a [u8],
    window: &'a [u8],
    window_start: usize,
}

// 106-24R1 Ch9 section 9.4.1 p. 9-2, with the precise owner-approved INT-036
// set: discard 00–1F/7F for text interpretation, never map them to SP.
pub(crate) fn omitted(byte: u8) -> bool {
    byte < 0x20 || byte == 0x7f
}

// Shared name-edge policy only: diagnostic projection keeps high bytes, while
// ByteProjection still refuses them before calling this helper.
pub(crate) fn name_bounds(raw: &[u8]) -> Result<(usize, usize), ProjectionError> {
    let boundary = |&byte: &u8| !omitted(byte) && byte != b' ';
    let begin = raw.iter().position(boundary).unwrap_or(raw.len());
    let end = match raw.iter().rposition(boundary) {
        Some(index) => index.checked_add(1).ok_or(ProjectionError::OutOfBounds)?,
        None => begin,
    };
    Ok((begin, end))
}

// Each window belongs to an actual checked source range, so offset sums fit;
// checked addition remains defensive, as in the original ByteProjection iterator.
pub(crate) fn located_bytes(window: &[u8], start: usize) -> impl Iterator<Item = (usize, u8)> + '_ {
    window.iter().enumerate().filter_map(move |(index, &byte)| {
        if omitted(byte) {
            None
        } else {
            start.checked_add(index).map(|offset| (offset, byte))
        }
    })
}

impl<'a> ByteProjection<'a> {
    pub(crate) fn new(
        source: &'a [u8],
        raw_span: Span,
        code_name: bool,
    ) -> Result<Self, ProjectionError> {
        if let Some(marker) = leading_marker(source) {
            return Err(ProjectionError::UnsupportedLeadingMarker(marker));
        }
        let raw = raw_span.get(source).ok_or(ProjectionError::OutOfBounds)?;
        // INT-037: no usable projection from an affected high-byte field;
        // do not strip high bytes or implicitly decode UTF-8/Latin-1.
        if let Some(index) = raw.iter().position(|&byte| byte >= 0x80) {
            let offset = raw_span
                .start()
                .checked_add(index)
                .ok_or(ProjectionError::OutOfBounds)?;
            let span = Span::new(offset, 1, source.len()).ok_or(ProjectionError::OutOfBounds)?;
            return Err(ProjectionError::NonAsciiByte(span));
        }
        // Ch9 section 9.4.2 and INT-036: trim only SP around projected names;
        // preserve internal SP and every value SP. Omitted edge controls do
        // not hide the first/last surviving non-SP byte.
        let (begin, end) = if code_name {
            name_bounds(raw)?
        } else {
            (0, raw.len())
        };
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

    /// Entire original field range, including omitted bytes and name-edge SP.
    pub fn raw_span(&self) -> Span {
        self.raw_span
    }

    /// Borrow original bytes for raw access/display; no decoding or filtering.
    pub fn raw_bytes(&self) -> &'a [u8] {
        self.raw
    }

    /// Yield original absolute offsets and surviving bytes without allocation.
    ///
    /// The gaps remain gaps in the source, never positions in a shorter string.
    pub fn located_bytes(&self) -> impl Iterator<Item = (usize, u8)> + '_ {
        located_bytes(self.window, self.window_start)
    }
}

impl std::fmt::Debug for ByteProjection<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ByteProjection")
            .field("raw_span", &self.raw_span)
            .field("window_start", &self.window_start)
            .field("window_len", &self.window.len())
            .finish_non_exhaustive()
    }
}
