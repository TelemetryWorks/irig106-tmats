//! Shared INT-035 byte transition. 106-24R1 Ch9 §9.4.2 p.9-2.
//! A delimiter describes raw bytes, never EOF/phase/completeness or eligibility.
use super::{advance, region};
use crate::{FramedRegion, SetupFramingError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct State {
    start: usize,
    end: usize,
    colon: Option<usize>,
}
impl State {
    pub(crate) const fn empty() -> Self {
        Self::at(0)
    }
    // Only the flat wrapper can start a fresh region at its actual cursor.
    pub(super) const fn at(start: usize) -> Self {
        Self {
            start,
            end: start,
            colon: None,
        }
    }
    pub(crate) fn end(self) -> usize {
        self.end
    }
    pub(crate) fn feed(
        &mut self,
        offset: usize,
        byte: u8,
        limit: usize,
    ) -> Result<Option<FramedRegion>, SetupFramingError> {
        crate::work_counter::input(1);
        self.end = advance(self.end, offset, limit)?;
        if byte == b';' {
            let frame = region(self.start, self.end, self.colon, true, limit)?;
            self.start = self.end;
            self.colon = None;
            Ok(Some(frame))
        } else {
            if byte == b':' && self.colon.is_none() {
                self.colon = Some(
                    offset
                        .checked_sub(self.start)
                        .ok_or(SetupFramingError::InconsistentSource)?,
                );
            }
            Ok(None)
        }
    }
    pub(crate) fn suffix(self, limit: usize) -> Result<Option<FramedRegion>, SetupFramingError> {
        if self.end != limit {
            return Err(SetupFramingError::InconsistentSource);
        }
        if self.start == self.end {
            return Ok(None);
        }
        // Keep the first colon PRIVATE until a real semicolon arrives.
        region(self.start, self.end, None, false, limit).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Interpretations: INT-035
    #[test]
    fn shared_step_preserves_checked_error_order_and_hidden_first_colon() {
        let mut state = State::empty();
        for (offset, byte) in b"A:b".iter().enumerate() {
            assert_eq!(state.feed(offset, *byte, 6).unwrap(), None);
        }
        assert_eq!(state.suffix(3).unwrap().unwrap().colon_span(), None);
        assert_eq!(state.feed(3, b':', 6).unwrap(), None);
        assert_eq!(state.feed(4, b'c', 6).unwrap(), None);
        let frame = state.feed(5, b';', 6).unwrap().unwrap();
        assert_eq!(frame.colon_span().unwrap().start(), 1);
        assert_eq!(frame.value_span().unwrap().len(), 3);
        assert_eq!(state.suffix(6).unwrap(), None);
        let mut max = State::at(usize::MAX);
        assert_eq!(
            max.feed(0, b';', usize::MAX),
            Err(SetupFramingError::InconsistentSource)
        );
        assert_eq!(
            max.feed(usize::MAX, b';', usize::MAX),
            Err(SetupFramingError::ArithmeticOverflow)
        );
        let mut near = State::at(usize::MAX - 1);
        assert!(
            near.feed(usize::MAX - 1, b';', usize::MAX)
                .unwrap()
                .is_some()
        );
    }
}
