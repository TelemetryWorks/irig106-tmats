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
