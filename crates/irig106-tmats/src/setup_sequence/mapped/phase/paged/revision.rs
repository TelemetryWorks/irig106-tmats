//! Private R3c consumer ports. Identity is a live owner/producer borrow, never
//! an active slot or serialized address. Assessment/semantic APIs remain gated.
mod checksum;
mod replay;
use super::*;
use crate::setup_sequence::mapped::producer_port::Read as _;
use crate::{FramedRegion, SetupMappedRange, SetupProvenanceRangeError, SetupTextRangeError, Span};
use std::iter::FusedIterator;

pub(super) struct Revision<'a, 'c> {
    producer: &'a Producer<'c>,
    owner: &'a Owner,
    id: usize,
}
pub(super) struct Item<'a, 'c> {
    revision: Revision<'a, 'c>,
    frame: FramedRegion,
    ordinal: usize,
}
pub(super) struct Cursor<'a> {
    source: &'a Payload,
    next: usize,
    offset: usize,
}
pub(super) struct Ranges<'a> {
    source: &'a Payload,
    next: usize,
    start: usize,
    end: usize,
}
pub(super) struct Maps<'a> {
    source: &'a Payload,
    next: usize,
    start: usize,
    end: usize,
    total: usize,
    inner: Option<crate::SetupMappedRanges<'a>>,
    base: usize,
    ordinal: usize,
}
// Infer the REAL opaque iterator headers without a receiver, view warm-up or
// factory. Prepay one query of each kind, as the public Host already does.
fn opaque_bytes<T>(_: Option<T>) -> usize {
    size_of::<T>()
}
pub(super) fn query_controls() -> Option<usize> {
    let shapes = [
        opaque_bytes(None::<Revision<'_, '_>>.map(|r| r.pairs())),
        opaque_bytes(None::<Revision<'_, '_>>.map(|r| r.items())),
    ];
    shapes
        .into_iter()
        .try_fold(std::mem::size_of_val(&shapes), usize::checked_add)
}
impl Producer<'_> {
    pub(super) fn revision(&self, id: usize) -> Result<Option<Revision<'_, '_>>, PhaseError> {
        let o = get(&self.owners, id)?;
        let Some(d) = o.mapped.frozen() else {
            return Ok(None);
        };
        if d.owner != id {
            return Err(PhaseError::Inconsistent);
        }
        // Descriptor already complete before publication. No lazy framing,
        // descriptor construction, source validation or allocation occurs here.
        Ok(Some(Revision {
            producer: self,
            owner: o,
            id,
        }))
    }
}
impl<'a, 'c> Revision<'a, 'c> {
    fn again(&self) -> Self {
        Self {
            producer: self.producer,
            owner: self.owner,
            id: self.id,
        }
    }
    pub(super) fn live_envelope(&self) -> (Option<ReceiptLink>, Option<Terminal>) {
        (
            self.producer.recipient.destination(),
            self.producer.terminal,
        )
    }
    pub(super) fn owner(&self) -> usize {
        self.id
    }
    pub(super) fn same_revision(&self, other: &Revision<'_, '_>) -> bool {
        self.id == other.id
            && std::ptr::eq(self.owner, other.owner)
            && std::ptr::eq(self.producer, other.producer)
    }
    pub(super) fn text_len(&self) -> usize {
        self.owner.mapped.frozen().unwrap().frames.extent()
    }
    pub(super) fn marker(&self) -> Option<crate::UnsupportedEncodingMarker> {
        self.owner.mapped.frames().marker()
    }
    pub(super) fn receipt(&self, n: usize) -> Option<&'a super::super::super::Receipt> {
        Some(&self.owner.mapped.entry(n)?.receipt)
    }
    pub(super) fn packet_info(&self, n: usize) -> Option<&'a irig106_core::PacketInfo> {
        match &self.owner.mapped.entry(n)?.payload.0 {
            CorePayload::Packet(p) => Some(p.info()),
            _ => None,
        }
    }
    pub(super) fn pair_count(&self) -> usize {
        self.owner.mapped.frozen().unwrap().pairs
    }
    pub(super) fn cursor(&self) -> Cursor<'a> {
        Cursor {
            source: &self.owner.mapped,
            next: 0,
            offset: 0,
        }
    }
    pub(super) fn pairs(
        &self,
    ) -> impl FusedIterator<Item = &'a ProvenancedSetupFragment> + use<'a, 'c> {
        let source = &self.owner.mapped;
        (0..self.pair_count()).map(move |n| source.pair(n).expect("frozen pair"))
    }
    pub(super) fn region_count(&self) -> usize {
        let f = self.owner.mapped.frozen().unwrap().frames;
        f.terminated() + usize::from(f.suffix().is_some())
    }
    pub(super) fn item(&self, n: usize) -> Option<Item<'a, 'c>> {
        let f = self.owner.mapped.frozen().unwrap().frames;
        let frame = if n < f.terminated() {
            let mut w = PageWork::default();
            let out = *self.owner.mapped.frames().frame(n, &mut w)?;
            strict::track(&w);
            out
        } else if n == f.terminated() {
            f.suffix()?
        } else {
            return None;
        };
        Some(Item {
            revision: self.again(),
            frame,
            ordinal: n,
        })
    }
    pub(super) fn items(&self) -> impl FusedIterator<Item = Item<'a, 'c>> + use<'a, 'c> {
        let r = self.again();
        (0..self.region_count()).map(move |n| r.item(n).expect("frozen region"))
    }
    fn first_pair(&self, start: usize) -> usize {
        let c = &self.owner.mapped;
        let (mut lo, mut hi) = (0, self.pair_count());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if c.entry(mid).unwrap().after <= start {
                lo = mid + 1
            } else {
                hi = mid
            }
        }
        lo
    }
    pub(super) fn text_range(&self, s: Span) -> Result<Ranges<'a>, SetupTextRangeError> {
        Span::new(s.start(), s.len(), self.text_len()).ok_or(SetupTextRangeError {
            requested: s,
            text_len: self.text_len(),
        })?;
        Ok(Ranges {
            source: &self.owner.mapped,
            next: if s.is_empty() {
                self.pair_count()
            } else {
                self.first_pair(s.start())
            },
            start: s.start(),
            end: s.start() + s.len(),
        })
    }
    pub(super) fn map_range(&self, s: Span) -> Result<Maps<'a>, SetupProvenanceRangeError> {
        Span::new(s.start(), s.len(), self.text_len()).ok_or(SetupProvenanceRangeError {
            requested: s,
            text_len: self.text_len(),
        })?;
        Ok(Maps {
            source: &self.owner.mapped,
            next: if s.is_empty() {
                self.pair_count()
            } else {
                self.first_pair(s.start())
            },
            start: s.start(),
            end: s.start() + s.len(),
            total: self.text_len(),
            inner: None,
            base: 0,
            ordinal: 0,
        })
    }
}
impl<'a> Iterator for Cursor<'a> {
    type Item = (usize, &'a [u8]);
    fn next(&mut self) -> Option<Self::Item> {
        while self.next < self.source.pair_count() {
            let p = self.source.pair(self.next).expect("frozen pair");
            self.next += 1;
            let b = p.fragment().text_bytes();
            let start = self.offset;
            self.offset += b.len();
            crate::work_counter::input(1 + b.len());
            if !b.is_empty() {
                return Some((start, b));
            }
        }
        None
    }
}
impl FusedIterator for Cursor<'_> {}
impl<'a> Iterator for Ranges<'a> {
    type Item = &'a [u8];
    fn next(&mut self) -> Option<Self::Item> {
        while self.next < self.source.pair_count() {
            let n = self.next;
            self.next += 1;
            let e = self.source.entry(n).unwrap();
            if e.before >= self.end {
                self.next = self.source.pair_count();
                return None;
            }
            let lo = self.start.max(e.before);
            let hi = self.end.min(e.after);
            if lo < hi {
                let b = self.source.pair(n).unwrap().fragment().text_bytes();
                crate::work_counter::input(hi - lo);
                return Some(&b[lo - e.before..hi - e.before]);
            }
        }
        None
    }
}
impl FusedIterator for Ranges<'_> {}
impl<'a> Iterator for Maps<'a> {
    type Item = SetupMappedRange<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(m) = self.inner.as_mut().and_then(Iterator::next) {
                let mut m = m;
                m.fragment_ordinal = self.ordinal;
                m.assembled = Span::new(
                    self.base + m.assembled.start(),
                    m.assembled.len(),
                    self.total,
                )
                .unwrap();
                return Some(m);
            }
            if self.next >= self.source.pair_count() {
                return None;
            }
            let n = self.next;
            self.next += 1;
            let e = self.source.entry(n).unwrap();
            if e.before >= self.end {
                self.next = self.source.pair_count();
                return None;
            }
            self.base = e.before;
            self.ordinal = n;
            let lo = self.start.max(e.before) - e.before;
            let hi = self.end.min(e.after) - e.before;
            self.inner = Some(
                self.source
                    .pair(n)
                    .unwrap()
                    .provenance()
                    .map_range(Span::new(lo, hi - lo, e.after - e.before).unwrap())
                    .unwrap(),
            );
        }
    }
}
impl FusedIterator for Maps<'_> {}
impl<'a, 'c> Item<'a, 'c> {
    pub(super) fn ordinal(&self) -> usize {
        self.ordinal
    }
    pub(super) fn region(&self) -> FramedRegion {
        self.frame
    }
    pub(super) fn raw(&self) -> Ranges<'a> {
        self.revision
            .text_range(self.frame.raw_span())
            .expect("frozen frame bounds")
    }
    pub(super) fn map_raw(&self) -> Maps<'a> {
        self.revision
            .map_range(self.frame.raw_span())
            .expect("frozen frame bounds")
    }
}
macro_rules! debug {($($t:ident),*)=>{$(impl std::fmt::Debug for $t<'_>{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.debug_struct(stringify!($t)).finish_non_exhaustive()}})*};}
debug!(Cursor, Ranges, Maps);
impl std::fmt::Debug for Revision<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Revision")
            .field("owner", &self.id)
            .field("bytes", &self.text_len())
            .finish_non_exhaustive()
    }
}
impl std::fmt::Debug for Item<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Item")
            .field("ordinal", &self.ordinal)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(super) mod fault {
    use super::*;
    thread_local! {static MODE:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};}
    pub(super) struct Guard;
    impl Guard {
        pub(super) fn set(mode: u8) -> Self {
            MODE.with(|m| assert_eq!(m.replace(mode), 0));
            Self
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            MODE.with(|m| m.set(0))
        }
    }
    pub(in crate::setup_sequence::mapped::phase::paged) fn active() -> bool {
        MODE.with(|m| m.get() != 0)
    }
    pub(in crate::setup_sequence::mapped::phase::paged) fn before_validate(
        id: usize,
        o: &mut Owner,
    ) {
        if id != 1 {
            return;
        }
        MODE.with(|m| match m.get() {
            1..=4 | 6 => {
                if let Some(f) = o.staged.as_mut().and_then(|s| s.freeze.as_mut()) {
                    f.tamper(m.get())
                }
            }
            5 => panic!("last freeze validation unwind"),
            _ => {}
        });
    }
}
