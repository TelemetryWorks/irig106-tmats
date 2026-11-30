//! Located framing findings under INT-035/036, not a rendered report schema.

use std::iter::Peekable;

use crate::{FramedRegions, Span};

/// Framing-only kinds; not JSON codes or field/record validation verdicts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FramingFindingKind {
    /// A substantive terminated region has no colon.
    MissingColon,
    /// A terminated region's name contains no bytes after layout omission.
    EmptyCodeName,
    /// A substantive EOF suffix has no semicolon; it stays raw-only.
    MissingTerminator,
    /// One information-level notice for a maximal terminated empty/layout run.
    EmptyRegionRunInformation,
}

/// A finding located in the original document's byte coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FramingFinding {
    kind: FramingFindingKind,
    span: Span,
}

impl FramingFinding {
    /// Typed framing kind; no default severity is chosen for malformed kinds.
    pub fn kind(&self) -> FramingFindingKind {
        self.kind
    }

    /// Original raw region, merged run or empty-name span (possibly zero length).
    pub fn span(&self) -> Span {
        self.span
    }
}

/// Borrowed traversal retaining the source and yielding located findings.
///
/// Ch9 sections 9.4.1/9.4.2, 106-24R1 p. 9-2 and approved INT-035/036:
/// malformed regions stay raw, empty/layout runs get one information notice,
/// and unterminated layout/padding stays silent. This supplies no character
/// findings, encoding-marker recognition, semantic lookup or usable setup.
pub struct FramingFindings<'a> {
    source: &'a [u8],
    regions: Peekable<FramedRegions<'a>>,
}

impl<'a> FramingFindings<'a> {
    pub(crate) fn new(source: &'a [u8]) -> Self {
        Self {
            source,
            regions: FramedRegions::new(source).peekable(),
        }
    }
}

// Exactly SP and the approved omitted controls, never Unicode whitespace.
pub(crate) fn is_layout(byte: &u8) -> bool {
    *byte <= 0x20 || *byte == 0x7f
}

impl Iterator for FramingFindings<'_> {
    type Item = FramingFinding;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let region = self.regions.next()?;
            let raw_span = region.raw_span();
            let raw = raw_span.get(self.source)?;
            let kind = if region.semicolon_span().is_none() {
                if raw.iter().all(is_layout) {
                    continue;
                }
                FramingFindingKind::MissingTerminator
            } else {
                let body = raw.get(..raw.len().checked_sub(1)?)?;
                if body.iter().all(is_layout) {
                    let start = raw_span.start();
                    let mut end = start.checked_add(raw.len())?;
                    while let Some(following) = self.regions.peek().copied() {
                        if following.semicolon_span().is_none() {
                            break; // Silent EOF layout must not extend this run.
                        }
                        let following_span = following.raw_span();
                        let following_raw = following_span.get(self.source)?;
                        let body = following_raw.get(..following_raw.len().checked_sub(1)?)?;
                        if !body.iter().all(is_layout) {
                            break;
                        }
                        end = following_span.start().checked_add(following_raw.len())?;
                        self.regions.next();
                    }
                    return Some(FramingFinding {
                        kind: FramingFindingKind::EmptyRegionRunInformation,
                        span: Span::new(start, end.checked_sub(start)?, self.source.len())?,
                    });
                }
                if region.colon_span().is_none() {
                    FramingFindingKind::MissingColon
                } else {
                    let name = region.code_name_span()?;
                    if name.get(self.source)?.iter().all(is_layout) {
                        return Some(FramingFinding {
                            kind: FramingFindingKind::EmptyCodeName,
                            span: name,
                        });
                    }
                    continue;
                }
            };
            return Some(FramingFinding {
                kind,
                span: raw_span,
            });
        }
    }
}

impl std::iter::FusedIterator for FramingFindings<'_> {}

impl std::fmt::Debug for FramingFindings<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FramingFindings")
            .field("source_len", &self.source.len())
            .finish_non_exhaustive()
    }
}
