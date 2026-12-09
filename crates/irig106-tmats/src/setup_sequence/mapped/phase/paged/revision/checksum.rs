//! Actual frozen R3c source port. The exclusive workspace loan prevents query
//! reuse across a changed source; no ActiveIndex coordinate is accepted.
use super::{Cursor, Revision};
use crate::checksum_domain::{Source, sealed};
impl sealed::Sealed for Revision<'_, '_> {}
impl Source for Revision<'_, '_> {
    type Cursor<'a>
        = Cursor<'a>
    where
        Self: 'a;
    fn extent(&self) -> usize {
        self.text_len()
    }
    fn identity(&self) -> [usize; 3] {
        [
            (self.producer as *const _ as *const ()).addr(),
            (self.owner as *const _ as *const ()).addr(),
            self.id,
        ]
    }
    fn cursor(&self) -> Self::Cursor<'_> {
        self.cursor()
    }
}
#[cfg(test)]
mod tests;
