//! #287 option C: a mechanical RAW domain recipe, not G\SHA recognition,
//! eligibility, hashing or verification. Standard: RCC 106-24R1 Ch9 Table 9-2
//! p.9-13, Ch6 6.2.3.11 f p.6-22; INT-018/036/038 supply raw-location policy.
//! Owned Format-1 text excludes packet overhead (Ch11 11.2.7.2 pp.11-50–51,
//! 11.2.1.4 p.11-11). Caller annotations never become semantic authority.
use crate::{BudgetExhausted, ManagedBudget, Span};
use std::iter::FusedIterator;
use std::mem::size_of;
#[cfg(test)]
thread_local! { static QUERIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
#[cfg(test)]
pub(crate) fn query_count() -> usize {
    QUERIES.with(std::cell::Cell::get)
}
#[inline]
fn query_step() {
    #[cfg(test)]
    QUERIES.with(|c| c.set(c.get() + 1));
}

// Implementations are confined to this module and the actual paged revision
// adapter. No packet integrity, assessment or mutable core-evidence port exists.
pub(crate) mod sealed {
    pub trait Sealed {}
}
pub(crate) trait Source: sealed::Sealed {
    type Cursor<'a>: Iterator<Item = (usize, &'a [u8])>
    where
        Self: 'a;
    fn extent(&self) -> usize;
    fn identity(&self) -> [usize; 3];
    fn cursor(&self) -> Self::Cursor<'_>;
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Carrier {
    RawText,
    PacketData,
    SecondaryHeader,
    Format4,
    Flex,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Refusal {
    InvalidExclusion,
    SourceChanged,
    WrongDomain,
}
impl Refusal {
    pub(crate) fn label(self) -> &'static str {
        "Unavailable"
    }
    pub(crate) fn cause(self) -> &'static str {
        match self {
            Self::InvalidExclusion => "invalid raw exclusion",
            Self::SourceChanged => "raw source identity or extent changed",
            Self::WrongDomain => "carrier is not a raw TMATS text domain",
        }
    }
}
#[derive(Debug)]
pub(crate) enum Admission {
    Budget(BudgetExhausted),
    Source(Refusal),
    Inconsistent,
}
#[derive(Default, Debug, Eq, PartialEq)]
pub(crate) struct Work {
    pub(crate) chunks: usize,
    pub(crate) bytes: usize,
    pub(crate) transitions: usize,
}
/// Separate prepaid query controls. Source backing is borrowed and already
/// inventoried by its owner. No hash state or kernel is authorized in option C.
pub(crate) struct Workspace<S: Source> {
    source: S,
}
pub(crate) struct Recipe<'a, S: Source> {
    workspace: &'a mut Workspace<S>,
    receiver: usize,
    identity: [usize; 3],
    extent: usize,
    omit: Option<Span>,
}
pub(crate) struct Parts<'a, S: Source + 'a> {
    cursor: S::Cursor<'a>,
    omit: Option<Span>,
    rest: Option<(usize, &'a [u8])>,
    work: &'a mut Work,
    done: bool,
}
impl<S: Source> Workspace<S> {
    pub(crate) fn charge() -> usize {
        // Mutually exclusive Recipe/Parts still coexist at the conversion
        // boundary; charge both, Result and refusal/admission controls literally.
        size_of::<Self>()
            + size_of::<Recipe<'_, S>>()
            + size_of::<Parts<'_, S>>()
            + size_of::<Result<Parts<'_, S>, Refusal>>()
            + size_of::<Result<Recipe<'_, S>, Refusal>>()
            + size_of::<Work>()
            + size_of::<Admission>()
    }
    pub(crate) fn admit_with(
        budget: &mut ManagedBudget,
        factory: impl FnOnce() -> Result<S, Refusal>,
    ) -> Result<Self, Admission> {
        let charge = Self::charge();
        let reservation = budget.reserve(charge).map_err(Admission::Budget)?;
        let source = factory().map_err(Admission::Source)?;
        let ready = Self { source };
        reservation
            .check_actual(charge)
            .map_err(Admission::Budget)?;
        reservation
            .commit_replacing(charge, 0)
            .map_err(|e| match e {
                crate::budget::BudgetReplacementError::Budget(e) => Admission::Budget(e),
                _ => Admission::Inconsistent,
            })?;
        Ok(ready)
    }
    pub(crate) fn recipe(
        &mut self,
        carrier: Carrier,
        omit: Option<Span>,
    ) -> Result<Recipe<'_, S>, Refusal> {
        query_step();
        if carrier != Carrier::RawText {
            return Err(Refusal::WrongDomain);
        }
        let extent = self.source.extent();
        if let Some(s) = omit {
            if s.is_empty() || Span::new(s.start(), s.len(), extent).is_none() {
                return Err(Refusal::InvalidExclusion);
            }
        }
        let receiver = (self as *const Self).addr(); // scalar identity only
        let identity = self.source.identity();
        Ok(Recipe {
            workspace: self,
            receiver,
            identity,
            extent,
            omit,
        })
    }
}
impl<'a, S: Source> Recipe<'a, S> {
    pub(crate) fn parts(self, work: &'a mut Work) -> Result<Parts<'a, S>, Refusal> {
        if self.receiver != (self.workspace as *const Workspace<S>).addr()
            || self.identity != self.workspace.source.identity()
            || self.extent != self.workspace.source.extent()
        {
            return Err(Refusal::SourceChanged);
        }
        Ok(Parts {
            cursor: self.workspace.source.cursor(),
            omit: self.omit,
            rest: None,
            work,
            done: false,
        })
    }
}
impl<'a, S: Source + 'a> Iterator for Parts<'a, S> {
    type Item = (usize, &'a [u8]);
    fn next(&mut self) -> Option<Self::Item> {
        query_step();
        if self.done {
            return None;
        }
        loop {
            let (base, bytes) = if let Some(p) = self.rest.take() {
                p
            } else if let Some(p) = self.cursor.next() {
                self.work.chunks += 1;
                self.work.bytes += p.1.len();
                p
            } else {
                self.done = true;
                return None;
            };
            if bytes.is_empty() {
                continue;
            }
            self.work.transitions += 1;
            let Some(s) = self.omit else {
                return Some((base, bytes));
            };
            let end = base + bytes.len(); // sealed sources prove exact extent
            let lo = s.start().max(base);
            let hi = (s.start() + s.len()).min(end);
            if lo >= hi {
                return Some((base, bytes));
            }
            if hi < end {
                self.rest = Some((hi, &bytes[hi - base..]));
            }
            if base < lo {
                return Some((base, &bytes[..lo - base]));
            }
        }
    }
}
impl<S: Source> FusedIterator for Parts<'_, S> {}

/// Synthetic borrowed fixture, with no recording/provenance/eligibility claim.
pub(crate) struct Raw<'a> {
    chunks: &'a [&'a [u8]],
    extent: usize,
}
pub(crate) struct RawCursor<'a> {
    chunks: std::slice::Iter<'a, &'a [u8]>,
    offset: usize,
}
impl<'a> Raw<'a> {
    pub(crate) fn new(chunks: &'a [&'a [u8]]) -> Result<Self, Refusal> {
        let extent = chunks
            .iter()
            .try_fold(0usize, |n, b| n.checked_add(b.len()))
            .ok_or(Refusal::SourceChanged)?;
        Ok(Self { chunks, extent })
    }
}
impl sealed::Sealed for Raw<'_> {}
impl Source for Raw<'_> {
    type Cursor<'a>
        = RawCursor<'a>
    where
        Self: 'a;
    fn extent(&self) -> usize {
        self.extent
    }
    fn identity(&self) -> [usize; 3] {
        [self.chunks.as_ptr().addr(), self.chunks.len(), self.extent]
    }
    fn cursor(&self) -> Self::Cursor<'_> {
        RawCursor {
            chunks: self.chunks.iter(),
            offset: 0,
        }
    }
}
impl<'a> Iterator for RawCursor<'a> {
    type Item = (usize, &'a [u8]);
    fn next(&mut self) -> Option<Self::Item> {
        let bytes = *self.chunks.next()?;
        let base = self.offset;
        self.offset += bytes.len();
        Some((base, bytes))
    }
}

#[cfg(test)]
mod tests;
