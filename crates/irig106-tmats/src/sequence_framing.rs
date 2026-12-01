//! Raw INT-035 framing of the actual borrowed owned sequence; no semantic use.
use crate::{FramedRegion, SetupTextBytes, SetupTextSource, Span};
use std::{fmt, iter::FusedIterator};

/// Operational scan refusal, never a malformed-text or completeness verdict.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SetupFramingError {
    ArithmeticOverflow,
    InconsistentSource,
}
impl fmt::Display for SetupFramingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ArithmeticOverflow => "setup framing arithmetic overflow",
            Self::InconsistentSource => "inconsistent setup framing source",
        })
    }
}
impl std::error::Error for SetupFramingError {}
/// One forward pass over original buffers, with fixed inline state only.
///
/// 106-24R1 Ch9 section 9.4.2 p.9-2 / INT-035: a literal semicolon ends a
/// region, its first colon separates name/value, and an unterminated suffix
/// stays raw-only. Fragment seams and empty buffers have no framing meaning.
/// No allocation, payload coalescing, encoding inference or ledger mutation.
/// Retained controls/backing remain in the caller's aggregate domain.
/// Errors terminate this cursor; a consumer must withhold its entire aggregate
/// on any error. Successful frames alone prove no record/session completeness.
pub struct SetupFramedRegions<'a> {
    bytes: SetupTextBytes<'a>,
    source_len: usize,
    cursor: usize,
    failed: bool,
}
impl<'a> SetupFramedRegions<'a> {
    pub(crate) fn new(source: SetupTextSource<'a>) -> Self {
        Self {
            bytes: source.located_bytes(),
            source_len: source.text_len(),
            cursor: 0,
            failed: false,
        }
    }
    fn scan(&mut self) -> Result<Option<FramedRegion>, SetupFramingError> {
        let start = self.cursor;
        let mut end = start;
        let mut colon = None;
        for (offset, byte) in self.bytes.by_ref() {
            end = advance(end, offset, self.source_len)?;
            if *byte == b';' {
                let region = region(start, end, colon, true, self.source_len)?;
                self.cursor = end;
                return Ok(Some(region));
            }
            if *byte == b':' && colon.is_none() {
                colon = Some(
                    offset
                        .checked_sub(start)
                        .ok_or(SetupFramingError::InconsistentSource)?,
                );
            }
        }
        if end != self.source_len {
            return Err(SetupFramingError::InconsistentSource);
        }
        if start == end {
            return Ok(None);
        }
        // A colon in an EOF suffix does not fabricate framed components.
        let region = region(start, end, None, false, self.source_len)?;
        self.cursor = end;
        Ok(Some(region))
    }
}
fn advance(
    expected: usize,
    observed: usize,
    source_len: usize,
) -> Result<usize, SetupFramingError> {
    if expected != observed {
        return Err(SetupFramingError::InconsistentSource);
    }
    let end = expected
        .checked_add(1)
        .ok_or(SetupFramingError::ArithmeticOverflow)?;
    if end > source_len {
        return Err(SetupFramingError::InconsistentSource);
    }
    Ok(end)
}

fn region(
    start: usize,
    end: usize,
    colon: Option<usize>,
    terminated: bool,
    source_len: usize,
) -> Result<FramedRegion, SetupFramingError> {
    let len = end
        .checked_sub(start)
        .ok_or(SetupFramingError::InconsistentSource)?;
    let raw = Span::new(start, len, source_len).ok_or(SetupFramingError::InconsistentSource)?;
    FramedRegion::scanned(raw, colon, terminated).ok_or(SetupFramingError::InconsistentSource)
}
impl Iterator for SetupFramedRegions<'_> {
    type Item = Result<FramedRegion, SetupFramingError>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.failed {
            return None;
        }
        match self.scan() {
            Ok(region) => region.map(Ok),
            Err(error) => {
                self.failed = true;
                Some(Err(error))
            }
        }
    }
}
impl FusedIterator for SetupFramedRegions<'_> {}
impl fmt::Debug for SetupFramedRegions<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SetupFramedRegions")
            .field("source_len", &self.source_len)
            .field("cursor", &self.cursor)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ManagedBudget, OwnedSetupSequence};
    #[test]
    fn checked_scan_bounds_refuse_without_large_allocation_on_both_widths() {
        assert_eq!(
            advance(usize::MAX, usize::MAX, usize::MAX),
            Err(SetupFramingError::ArithmeticOverflow)
        );
        assert_eq!(advance(1, 0, 3), Err(SetupFramingError::InconsistentSource));
        assert_eq!(advance(1, 1, 1), Err(SetupFramingError::InconsistentSource));
        assert_eq!(
            advance(usize::MAX - 1, usize::MAX - 1, usize::MAX),
            Ok(usize::MAX)
        );
        let r = region(usize::MAX - 2, usize::MAX, Some(0), true, usize::MAX).unwrap();
        assert_eq!(r.raw_span().len(), 2);
        assert_eq!(r.code_name_span().unwrap().len(), 0);
        assert_eq!(r.value_span().unwrap().len(), 0);
        assert_eq!(r.semicolon_span().unwrap().start(), usize::MAX - 1);
        println!("sequence framing pointer_bits={}", usize::BITS);
    }
    #[test]
    fn malformed_private_descriptors_never_publish_a_region() {
        for (start, end, colon, terminated, len) in [
            (3, 2, None, false, 4),
            (0, 5, None, false, 4),
            (0, 0, None, true, 0),
            (0, 2, Some(1), true, 2),
            (0, 2, Some(usize::MAX), true, 2),
            (0, 2, Some(0), false, 2),
            (0, 0, None, false, 0),
        ] {
            assert_eq!(
                region(start, end, colon, terminated, len),
                Err(SetupFramingError::InconsistentSource)
            );
        }
    }
    #[test]
    fn private_short_source_refuses_once_instead_of_successful_exhaustion() {
        let mut budget = ManagedBudget::default();
        let sequence = OwnedSetupSequence::admit_empty(&mut budget).unwrap();
        let mut frames = sequence.text_source().framed_regions();
        frames.source_len = 1;
        assert_eq!(
            frames.next(),
            Some(Err(SetupFramingError::InconsistentSource))
        );
        assert_eq!(frames.next(), None);
        assert_eq!(frames.next(), None);
    }
}
