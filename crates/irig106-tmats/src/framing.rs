//! Raw framing under INT-035; no findings, projection or semantic lookup.

use crate::Span;

/// Raw coordinates of one physical region, including any actual terminator.
///
/// An unterminated suffix has only a raw span: it is not an explicit value.
/// A terminated region without a colon has a semicolon but no components.
/// Empty name/value spans are present coordinates, not validity judgments.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FramedRegion {
    raw: Span,
    // 0 = unterminated; 1 = terminated without colon; >=2 = colon offset + 2.
    // A colon in a terminated body satisfies offset + 2 <= raw.len(), so this
    // tag fits usize without narrowing source offsets or imposing a size cap.
    syntax: usize,
}

impl FramedRegion {
    /// Construct only from a checked scan, with a relative first-colon offset.
    /// No source identity or semantic qualification is conferred by spans.
    pub(crate) fn scanned(raw: Span, colon: Option<usize>, terminated: bool) -> Option<Self> {
        let syntax = if terminated {
            let body_len = raw.len().checked_sub(1)?;
            match colon {
                Some(c) if c < body_len => c.checked_add(2)?,
                Some(_) => return None,
                None => 1,
            }
        } else {
            if raw.is_empty() || colon.is_some() {
                return None;
            }
            0
        };
        Some(Self { raw, syntax })
    }
    /// Complete physical region, retaining all original bytes.
    pub fn raw_span(&self) -> Span {
        self.raw
    }

    fn end(&self) -> Option<usize> {
        self.raw.start().checked_add(self.raw.len())
    }

    /// Raw name before the first colon of a terminated region, without trimming.
    pub fn code_name_span(&self) -> Option<Span> {
        let len = self.syntax.checked_sub(2)?;
        Span::new(self.raw.start(), len, self.end()?)
    }

    /// Raw value after that colon, excluding the semicolon; possibly empty.
    pub fn value_span(&self) -> Option<Span> {
        let start = self.colon_span()?.start().checked_add(1)?;
        let end = self.semicolon_span()?.start();
        Span::new(start, end.checked_sub(start)?, self.end()?)
    }

    /// The first colon of a terminated region, if present.
    pub fn colon_span(&self) -> Option<Span> {
        let offset = self.syntax.checked_sub(2)?;
        let start = self.raw.start().checked_add(offset)?;
        Span::new(start, 1, self.end()?)
    }

    /// The actual semicolon, never an invented terminator at EOF.
    pub fn semicolon_span(&self) -> Option<Span> {
        if self.syntax == 0 {
            return None;
        }
        let end = self.end()?;
        Span::new(end.checked_sub(1)?, 1, end)
    }
}

/// Borrowed, allocation-free traversal of physical source regions.
///
/// IRIG 106-24R1 Ch9 section 9.4.2 p. 9-2 supplies colon/semicolon framing;
/// owner-approved INT-035 specifies literal partitioning and suffix retention.
/// This cursor exposes every physical region, including empty/layout regions,
/// without interpreting it or emitting the later framing/character findings.
pub struct FramedRegions<'a> {
    source: &'a [u8],
    cursor: usize,
}

impl<'a> FramedRegions<'a> {
    pub(crate) fn new(source: &'a [u8]) -> Self {
        Self { source, cursor: 0 }
    }
}

impl Iterator for FramedRegions<'_> {
    type Item = FramedRegion;

    fn next(&mut self) -> Option<Self::Item> {
        debug_assert!(
            self.cursor <= self.source.len(),
            "cursor must remain in source"
        );
        let remaining = self.source.get(self.cursor..)?;
        if remaining.is_empty() {
            return None;
        }
        let semicolon = remaining.iter().position(|&byte| byte == b';');
        let body_len = semicolon.unwrap_or(remaining.len());
        let region_len = body_len.checked_add(usize::from(semicolon.is_some()))?;
        let end = self.cursor.checked_add(region_len)?;
        debug_assert!(
            end > self.cursor && end <= self.source.len(),
            "region must advance within source"
        );
        let syntax = if semicolon.is_some() {
            match remaining
                .get(..body_len)?
                .iter()
                .position(|&byte| byte == b':')
            {
                Some(colon) => colon.checked_add(2)?,
                None => 1,
            }
        } else {
            0
        };
        let region = FramedRegion {
            raw: Span::new(self.cursor, region_len, self.source.len())?,
            syntax,
        };
        // Every Some consumes >=1 source byte. At EOF every later call is None;
        // a length-N source therefore needs at most N+1 calls to reach None.
        self.cursor = end;
        Some(region)
    }
}

impl std::iter::FusedIterator for FramedRegions<'_> {}

impl std::fmt::Debug for FramedRegions<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FramedRegions")
            .field("source_len", &self.source.len())
            .field("cursor", &self.cursor)
            .finish_non_exhaustive()
    }
}
