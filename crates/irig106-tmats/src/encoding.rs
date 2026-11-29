//! INT-037 prefix guard; no encoding inference, decoding or field validity.

use crate::Span;

/// A recognized unsupported leading marker, located in original text bytes.
///
/// Its span identifies the signature only, not proof of the body's encoding.
/// In particular, `FF FE` also catches the start of `FF FE 00 00`; no choice
/// between UTF-16LE and UTF-32LE is inferred from that shared prefix.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsupportedEncodingMarker {
    span: Span,
}

impl UnsupportedEncodingMarker {
    /// Original signature bytes at assembled text offset zero.
    pub fn span(&self) -> Span {
        self.span
    }
}

pub(crate) fn leading_marker(source: &[u8]) -> Option<UnsupportedEncodingMarker> {
    // Unicode BOM table, as adopted by owner-approved INT-037. Chapter 9
    // section 9.4.1 (106-24R1 p. 9-2) specifies ASCII, not Unicode decoding.
    // Examine original bytes before control/padding omission; never skip layout.
    let len = if source.starts_with(b"\xef\xbb\xbf") {
        3
    } else if source.starts_with(b"\xfe\xff") || source.starts_with(b"\xff\xfe") {
        2
    } else if source.starts_with(b"\x00\x00\xfe\xff") {
        4
    } else {
        return None;
    };
    debug_assert!(len <= source.len(), "a matched prefix fits in the source");
    Some(UnsupportedEncodingMarker {
        span: Span::new(0, len, source.len())?,
    })
}

/// One exact raw non-ASCII run outside a recognized leading marker.
///
/// This is byte evidence, not a decoded character, severity, wire code or
/// effective-field verdict. Original bytes remain available through the span.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NonAsciiFinding {
    span: Span,
}

impl NonAsciiFinding {
    /// Contiguous original bytes, each in 80–FF; no neighbouring ASCII included.
    pub fn span(&self) -> Span {
        self.span
    }
}

/// Borrowed high-byte evidence across all retained text, including non-fields.
///
/// IRIG 106-24R1 Ch9 section 9.4.1 p. 9-2 specifies 7-bit ASCII. INT-037
/// retains/locates 80–FF without Unicode/Latin-1 decoding. Only the recognized
/// offset-zero marker is excluded here: its own guard already locates it.
/// No leading padding is skipped and no field is fabricated from raw material.
pub struct NonAsciiFindings<'a> {
    source: &'a [u8],
    cursor: usize,
}

impl<'a> NonAsciiFindings<'a> {
    pub(crate) fn new(source: &'a [u8]) -> Self {
        let cursor = leading_marker(source)
            .and_then(|marker| marker.span().get(source))
            .map_or(0, |prefix| prefix.len());
        Self { source, cursor }
    }
}

impl Iterator for NonAsciiFindings<'_> {
    type Item = NonAsciiFinding;

    fn next(&mut self) -> Option<Self::Item> {
        debug_assert!(self.cursor <= self.source.len());
        let remaining = self.source.get(self.cursor..)?;
        let Some(relative) = remaining.iter().position(|&byte| byte >= 0x80) else {
            self.cursor = self.source.len();
            return None;
        };
        let start = self.cursor.checked_add(relative)?;
        let len = self
            .source
            .get(start..)?
            .iter()
            .take_while(|&&byte| byte >= 0x80)
            .count();
        let end = start.checked_add(len)?;
        debug_assert!(end > start && end <= self.source.len());
        self.cursor = end;
        Some(NonAsciiFinding {
            span: Span::new(start, len, self.source.len())?,
        })
    }
}

impl std::iter::FusedIterator for NonAsciiFindings<'_> {}

impl std::fmt::Debug for NonAsciiFindings<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NonAsciiFindings")
            .field("source_len", &self.source.len())
            .field("cursor", &self.cursor)
            .finish_non_exhaustive()
    }
}
