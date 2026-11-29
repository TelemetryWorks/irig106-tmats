//! Diagnostic slots after a fresh exact ASCII literal/arity proof (INT-040).
use std::{fmt, iter::FusedIterator};

use crate::{AsciiNameShapeProbe, IndexToken, ProjectionError, Span};

/// Exact shape permits slots; every other shape retains its unaligned evidence.
/// Neither variant assigns parent roles, membership, presence or field validity.
#[derive(Debug)]
pub enum AsciiIndexRead<'a> {
    Aligned(AsciiIndexSlots<'a>),
    Unaligned(AsciiNameShapeProbe),
}

/// Syntactic position only; path parts and attached indices are zero-based.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AsciiIndexPosition {
    Occurrence,
    PartIndex { part: usize, index: usize },
}

/// Canonical index syntax, never an index-domain or effective-field judgment.
#[derive(Debug)]
pub enum AsciiIndexValue<'a> {
    Readable(IndexToken<'a>),
    /// This slot exists, but its projected bytes are not a nonempty digit token.
    Unusable,
}

/// One original token position, including empty or unusable tokens.
/// Controls inside the whole-name window remain in the raw span; ignored
/// whole-name edge layout stays available through the iterator's raw name.
pub struct AsciiIndexSlot<'a> {
    position: AsciiIndexPosition,
    raw_span: Span,
    raw: &'a [u8],
    value: AsciiIndexValue<'a>,
}
impl<'a> AsciiIndexSlot<'a> {
    pub fn position(&self) -> AsciiIndexPosition {
        self.position
    }
    pub fn raw_span(&self) -> Span {
        self.raw_span
    }
    pub fn raw_bytes(&self) -> &'a [u8] {
        self.raw
    }
    pub fn value(&self) -> &AsciiIndexValue<'a> {
        &self.value
    }
    /// None means an existing unusable slot, never a missing tuple position.
    pub fn token(&self) -> Option<&IndexToken<'a>> {
        match &self.value {
            AsciiIndexValue::Readable(token) => Some(token),
            AsciiIndexValue::Unusable => None,
        }
    }
}
impl fmt::Debug for AsciiIndexSlot<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AsciiIndexSlot")
            .field("position", &self.position)
            .field("raw_span", &self.raw_span)
            .field("readable", &self.token().is_some())
            .finish()
    }
}

/// Allocation-free slots in source order, borrowing only the immutable source.
/// No collection, parent selection or managed-retention claim is made. Caller
/// collections need their own capacity admission. Each yielded slot consumes
/// an actual '-' byte; work is driven by source bytes, never pattern arity.
/// Errors end this iterator only, not a record or reader run.
pub struct AsciiIndexSlots<'a> {
    source: &'a [u8],
    raw_name_span: Span,
    raw_name: &'a [u8],
    window: &'a [u8],
    window_start: usize,
    cursor: usize,
    part: Option<usize>,
    next_index: usize,
    finished: bool,
}
impl<'a> AsciiIndexSlots<'a> {
    // Called only after the current item freshly proves ExactShape.
    pub(crate) fn new(source: &'a [u8], span: Span) -> Result<Self, ProjectionError> {
        let raw_name = span.get(source).ok_or(ProjectionError::OutOfBounds)?;
        let (begin, end) = crate::projection::name_bounds(raw_name)?;
        let window = raw_name
            .get(begin..end)
            .ok_or(ProjectionError::OutOfBounds)?;
        let window_start = span
            .start()
            .checked_add(begin)
            .ok_or(ProjectionError::OutOfBounds)?;
        Ok(Self {
            source,
            raw_name_span: span,
            raw_name,
            window,
            window_start,
            cursor: 0,
            part: None,
            next_index: 0,
            finished: false,
        })
    }
    pub fn raw_name_span(&self) -> Span {
        self.raw_name_span
    }
    pub fn raw_name_bytes(&self) -> &'a [u8] {
        self.raw_name
    }

    fn read_next(&mut self) -> Result<Option<AsciiIndexSlot<'a>>, ProjectionError> {
        while let Some(&byte) = self.window.get(self.cursor) {
            self.cursor = self
                .cursor
                .checked_add(1)
                .ok_or(ProjectionError::OutOfBounds)?;
            match byte {
                b'\\' => {
                    self.part = Some(match self.part {
                        None => 0,
                        Some(part) => part.checked_add(1).ok_or(ProjectionError::OutOfBounds)?,
                    });
                    self.next_index = 0;
                }
                b'-' => {
                    let begin = self.cursor;
                    while self
                        .window
                        .get(self.cursor)
                        .is_some_and(|b| !matches!(b, b'-' | b'\\'))
                    {
                        self.cursor = self
                            .cursor
                            .checked_add(1)
                            .ok_or(ProjectionError::OutOfBounds)?;
                    }
                    let start = self
                        .window_start
                        .checked_add(begin)
                        .ok_or(ProjectionError::OutOfBounds)?;
                    let len = self
                        .cursor
                        .checked_sub(begin)
                        .ok_or(ProjectionError::OutOfBounds)?;
                    let raw_span = Span::new(start, len, self.source.len())
                        .ok_or(ProjectionError::OutOfBounds)?;
                    let raw = raw_span
                        .get(self.source)
                        .ok_or(ProjectionError::OutOfBounds)?;
                    let position = match self.part {
                        None => AsciiIndexPosition::Occurrence,
                        Some(part) => AsciiIndexPosition::PartIndex {
                            part,
                            index: self.next_index,
                        },
                    };
                    self.next_index = self
                        .next_index
                        .checked_add(1)
                        .ok_or(ProjectionError::OutOfBounds)?;
                    let value = match IndexToken::new(self.source, raw_span)? {
                        Some(token) => AsciiIndexValue::Readable(token),
                        None => AsciiIndexValue::Unusable,
                    };
                    return Ok(Some(AsciiIndexSlot {
                        position,
                        raw_span,
                        raw,
                        value,
                    }));
                }
                _ => {}
            }
        }
        Ok(None)
    }
}
impl<'a> Iterator for AsciiIndexSlots<'a> {
    type Item = Result<AsciiIndexSlot<'a>, ProjectionError>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        match self.read_next() {
            Ok(Some(slot)) => Some(Ok(slot)),
            Ok(None) => {
                self.finished = true;
                None
            }
            Err(error) => {
                self.finished = true;
                Some(Err(error))
            }
        }
    }
}
impl FusedIterator for AsciiIndexSlots<'_> {}
impl fmt::Debug for AsciiIndexSlots<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AsciiIndexSlots")
            .field("raw_name_span", &self.raw_name_span)
            .field("cursor", &self.cursor)
            .field("part", &self.part)
            .field("next_index", &self.next_index)
            .field("finished", &self.finished)
            .finish_non_exhaustive()
    }
}
