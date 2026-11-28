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
    name: Option<Span>,
    value: Option<Span>,
    colon: Option<Span>,
    semicolon: Option<Span>,
}

impl FramedRegion {
    /// Complete physical region, retaining all original bytes.
    pub fn raw_span(&self) -> Span {
        self.raw
    }

    /// Raw name before the first colon of a terminated region, without trimming.
    pub fn code_name_span(&self) -> Option<Span> {
        self.name
    }

    /// Raw value after that colon, excluding the semicolon; possibly empty.
    pub fn value_span(&self) -> Option<Span> {
        self.value
    }

    /// The first colon of a terminated region, if present.
    pub fn colon_span(&self) -> Option<Span> {
        self.colon
    }

    /// The actual semicolon, never an invented terminator at EOF.
    pub fn semicolon_span(&self) -> Option<Span> {
        self.semicolon
    }
}

/// Borrowed, allocation-free traversal of physical source regions.
///
/// IRIG 106-24R1 Ch9 section 9.4.2 p. 9-2 supplies colon/semicolon framing;
/// owner-approved INT-035 specifies literal partitioning and suffix retention.
/// This cursor exposes every physical region, including empty/layout regions,
/// without interpreting it or emitting the later framing/character findings.
#[derive(Debug)]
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
        let mut region = FramedRegion {
            raw: Span::new(self.cursor, region_len, self.source.len())?,
            name: None,
            value: None,
            colon: None,
            semicolon: None,
        };
        // Every sum is bounded by source.len(): these spans partition an actual
        // nonempty subslice, not caller-provided integer coordinates.
        if semicolon.is_some() {
            region.semicolon = Some(Span::new(end.checked_sub(1)?, 1, self.source.len())?);
            let body = remaining.get(..body_len)?;
            if let Some(colon) = body.iter().position(|&byte| byte == b':') {
                let colon_start = self.cursor.checked_add(colon)?;
                let value_start = colon_start.checked_add(1)?;
                let value_len = body_len.checked_sub(colon)?.checked_sub(1)?;
                region.name = Some(Span::new(self.cursor, colon, self.source.len())?);
                region.colon = Some(Span::new(colon_start, 1, self.source.len())?);
                region.value = Some(Span::new(value_start, value_len, self.source.len())?);
            }
        }
        // Every Some consumes >=1 source byte. At EOF every later call is None;
        // a length-N source therefore needs at most N+1 calls to reach None.
        self.cursor = end;
        Some(region)
    }
}

impl std::iter::FusedIterator for FramedRegions<'_> {}
