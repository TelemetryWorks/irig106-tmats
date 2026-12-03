//! Storage mechanics only: source reducers choose arm/resolve/uncertain/terminal.
//! No phase policy, owner eviction, archive scan or ledger operation lives here.
use super::locator::{List, Locator};
use crate::paged_slots::{Error, PagedSlots, Work};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Edge {
    prev: Option<usize>,
    next: Option<usize>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Links {
    channel: u16,
    pending: bool,
    fresh: bool,
    edges: [Edge; 3],
}
impl Links {
    /// Inline with each retained owner. This initializes storage, not authority
    /// to arm a relation or infer a channel from unavailable source evidence.
    pub(super) fn empty(channel: u16) -> Self {
        Self {
            channel,
            pending: false,
            fresh: false,
            edges: [Edge::default(); 3],
        }
    }
}
/// Implement this over the inline Links of the append-only logical owner store.
/// IDs must never be interpreted as reusable active-index slot coordinates.
pub(super) trait Store {
    fn links(&self, id: usize) -> Result<Links, Error>;
    fn write(&mut self, id: usize, links: Links);
}
// Item-agnostic driver. The producer integration will supply its inline Owner
// implementation rather than retain a second mirror of these links.
impl Store for PagedSlots<Links> {
    fn links(&self, id: usize) -> Result<Links, Error> {
        let mut w = Work::default();
        let result = self
            .get_counted(id, &mut w)
            .copied()
            .ok_or(Error::Inconsistent);
        #[cfg(test)]
        crate::work_counter::pages(w.steps);
        result
    }
    fn write(&mut self, id: usize, links: Links) {
        let mut w = Work::default();
        *self
            .get_mut_counted(id, &mut w)
            .expect("validated logical owner") = links;
        #[cfg(test)]
        crate::work_counter::pages(w.steps);
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct Queues {
    all: List,
    fresh: List,
    last_armed: Option<usize>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Selection {
    Channel(u16),
    Unknown,
    Terminal,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Run {
    kind: Selection,
    list: List,
    queues: *const Queues,
    locator: *const Locator,
    store: *const (),
}
pub(super) struct Cursor {
    run: Run,
    next: Option<usize>,
    left: usize,
    previous: Option<usize>,
}
const CHANNEL: usize = 0;
const ALL: usize = 1;
const FRESH: usize = 2;
fn step() {
    crate::work_counter::pages(1);
}
fn ordinal(s: Selection) -> usize {
    match s {
        Selection::Channel(_) => CHANNEL,
        Selection::Unknown => FRESH,
        Selection::Terminal => ALL,
    }
}
fn ends(list: List) -> Result<(), Error> {
    if (list.len == 0) != (list.head.is_none() && list.tail.is_none())
        || (list.len != 0 && (list.head.is_none() || list.tail.is_none()))
    {
        return Err(Error::Inconsistent);
    }
    Ok(())
}
fn membership(l: Links, which: usize) -> bool {
    l.pending && (which != FRESH || l.fresh)
}
fn validate_node(s: &impl Store, id: usize, which: usize, list: List) -> Result<Links, Error> {
    step();
    let l = s.links(id)?;
    if !membership(l, which) {
        return Err(Error::Inconsistent);
    }
    let e = l.edges[which];
    match e.prev {
        Some(prev) if prev < id => {
            let p = s.links(prev)?;
            if !membership(p, which) || p.edges[which].next != Some(id) {
                return Err(Error::Inconsistent);
            }
        }
        None if list.head == Some(id) => (),
        _ => return Err(Error::Inconsistent),
    }
    match e.next {
        Some(next) if next > id => {
            let p = s.links(next)?;
            if !membership(p, which) || p.edges[which].prev != Some(id) {
                return Err(Error::Inconsistent);
            }
        }
        None if list.tail == Some(id) => (),
        _ => return Err(Error::Inconsistent),
    }
    Ok(l)
}
fn validate_tail(s: &impl Store, which: usize, list: List, id: usize) -> Result<(), Error> {
    ends(list)?;
    list.len.checked_add(1).ok_or(Error::Overflow)?;
    if let Some(tail) = list.tail {
        let l = s.links(tail)?;
        if tail >= id || !membership(l, which) || l.edges[which].next.is_some() {
            return Err(Error::Inconsistent);
        }
    }
    Ok(())
}
fn insert(s: &mut impl Store, list: &mut List, which: usize, id: usize) {
    step();
    let mut l = s.links(id).expect("validated incoming link");
    l.edges[which] = Edge {
        prev: list.tail,
        next: None,
    };
    if let Some(tail) = list.tail {
        let mut t = s.links(tail).expect("validated tail");
        t.edges[which].next = Some(id);
        s.write(tail, t);
    } else {
        list.head = Some(id);
    }
    list.tail = Some(id);
    list.len += 1;
    s.write(id, l);
}
fn remove(s: &mut impl Store, list: &mut List, which: usize, id: usize) {
    step();
    let mut l = s.links(id).expect("validated removed link");
    let e = l.edges[which];
    if let Some(prev) = e.prev {
        let mut t = s.links(prev).expect("validated previous neighbor");
        t.edges[which].next = e.next;
        s.write(prev, t);
    } else {
        list.head = e.next;
    }
    if let Some(next) = e.next {
        let mut t = s.links(next).expect("validated next neighbor");
        t.edges[which].prev = e.prev;
        s.write(next, t);
    } else {
        list.tail = e.prev;
    }
    list.len -= 1;
    l.edges[which] = Edge::default();
    s.write(id, l);
}
impl Queues {
    pub(super) fn new() -> Self {
        Self::default()
    }
    pub(super) fn len(&self) -> usize {
        self.all.len
    }
    pub(super) fn select(
        &self,
        locator: &Locator,
        store: &impl Store,
        kind: Selection,
    ) -> Result<Run, Error> {
        step();
        let list = match kind {
            Selection::Channel(c) => locator
                .cell(c)?
                .map(|cell| cell.pending)
                .unwrap_or_default(),
            Selection::Unknown => self.fresh,
            Selection::Terminal => self.all,
        };
        ends(list)?;
        Ok(Run {
            kind,
            list,
            queues: self,
            locator,
            store: std::ptr::from_ref(store).cast(),
        })
    }
    /// The watermark is an invariant of the shared reducers (#275 section 3),
    /// not a new refusal policy. If real source traces disprove it, integration
    /// stops for interface review; it must not reject an otherwise valid file.
    pub(super) fn arm<'a, S: Store>(
        &'a mut self,
        locator: &'a mut Locator,
        store: &'a mut S,
        id: usize,
        first_unknown_absent: bool,
    ) -> Result<Arm<'a, S>, Error> {
        let l = store.links(id)?;
        if self.last_armed.is_some_and(|last| last >= id)
            || l.pending
            || l.fresh
            || l.edges != [Edge::default(); 3]
        {
            return Err(Error::Inconsistent);
        }
        let cell = locator.channel(l.channel)?;
        if cell.newest.is_none_or(|newest| newest < id) {
            return Err(Error::Inconsistent);
        }
        validate_tail(store, CHANNEL, cell.pending, id)?;
        validate_tail(store, ALL, self.all, id)?;
        if first_unknown_absent {
            validate_tail(store, FRESH, self.fresh, id)?;
        }
        Ok(Arm {
            queues: self,
            cell,
            store,
            id,
            fresh: first_unknown_absent,
        })
    }
    /// Acquire only after reducer staging/validation. The exclusive loans seal
    /// the checked topology until the enclosing ONE commit and infallible apply.
    /// Error owns no caller item and changes no topology, scratch or ledger.
    pub(super) fn change<'a, S: Store>(
        &'a mut self,
        locator: &'a mut Locator,
        store: &'a mut S,
        run: Run,
    ) -> Result<Change<'a, S>, Error> {
        if self.select(locator, store, run.kind)? != run {
            return Err(Error::Inconsistent);
        }
        // Validate ONLY this delivery's changed run and constant neighbor cells.
        // Never validate all-pending as a prerequisite for an unrelated packet.
        let mut cursor = run.cursor();
        while let Some(id) = cursor.next(store)? {
            let l = store.links(id)?;
            let channel = locator.cell(l.channel)?.ok_or(Error::Inconsistent)?;
            validate_node(store, id, CHANNEL, channel.pending)?;
            validate_node(store, id, ALL, self.all)?;
            if l.fresh {
                validate_node(store, id, FRESH, self.fresh)?;
            }
        }
        Ok(Change {
            queues: self,
            locator,
            store,
            run,
        })
    }
}
impl Run {
    pub(super) fn len(self) -> usize {
        self.list.len
    }
    pub(super) fn cursor(self) -> Cursor {
        Cursor {
            run: self,
            next: self.list.head,
            left: self.list.len,
            previous: None,
        }
    }
}
impl Cursor {
    pub(super) fn next(&mut self, store: &impl Store) -> Result<Option<usize>, Error> {
        step();
        if self.run.store != std::ptr::from_ref(store).cast() {
            return Err(Error::Inconsistent);
        }
        if self.left == 0 {
            if self.next.is_some() || self.previous != self.run.list.tail {
                return Err(Error::Inconsistent);
            }
            return Ok(None);
        }
        let id = self.next.ok_or(Error::Inconsistent)?;
        let which = ordinal(self.run.kind);
        let l = store.links(id)?;
        if !membership(l, which)
            || l.edges[which].prev != self.previous
            || self.previous.is_some_and(|p| p >= id)
            || matches!(self.run.kind, Selection::Channel(c) if c != l.channel)
        {
            return Err(Error::Inconsistent);
        }
        self.left -= 1;
        self.previous = Some(id);
        self.next = l.edges[which].next;
        Ok(Some(id))
    }
}
/// No item T is moved into a staged operation; refusal cannot destroy it.
/// These are exclusive split field loans, without self-reference or unsafe.
pub(super) struct Arm<'a, S> {
    queues: &'a mut Queues,
    cell: &'a mut super::locator::Cell,
    store: &'a mut S,
    id: usize,
    fresh: bool,
}
impl<S: Store> Arm<'_, S> {
    /// Call ONLY after the enclosing source/phase/capture/peak validation and
    /// single budget commit. Arming never allocates, charges or frees anything.
    pub(super) fn apply(self) {
        let mut l = self.store.links(self.id).expect("validated incoming link");
        l.pending = true;
        l.fresh = self.fresh;
        self.store.write(self.id, l);
        insert(self.store, &mut self.cell.pending, CHANNEL, self.id);
        insert(self.store, &mut self.queues.all, ALL, self.id);
        if self.fresh {
            insert(self.store, &mut self.queues.fresh, FRESH, self.id);
        }
        self.queues.last_armed = Some(self.id);
    }
}
pub(super) struct Change<'a, S> {
    queues: &'a mut Queues,
    locator: &'a mut Locator,
    store: &'a mut S,
    run: Run,
}
impl<S: Store> Change<'_, S> {
    /// No scratch/Drop cleanup: dropping this exclusive loan leaves everything
    /// unchanged. The caller stages relation outcomes separately before this
    /// final validation. This primitive does not publish source/phase evidence.
    pub(super) fn apply(self) {
        let mut id = self.run.list.head;
        for _ in 0..self.run.list.len {
            step();
            let current = id.expect("validated changed run");
            let old = self.store.links(current).expect("validated changed owner");
            // Remember the selected old next BEFORE unlinking any memberships.
            id = old.edges[ordinal(self.run.kind)].next;
            if old.fresh {
                remove(self.store, &mut self.queues.fresh, FRESH, current);
            }
            if !matches!(self.run.kind, Selection::Unknown) {
                remove(self.store, &mut self.queues.all, ALL, current);
                remove(
                    self.store,
                    &mut self
                        .locator
                        .channel(old.channel)
                        .expect("validated channel")
                        .pending,
                    CHANNEL,
                    current,
                );
            }
            let mut l = self.store.links(current).expect("validated changed owner");
            l.fresh = false;
            if !matches!(self.run.kind, Selection::Unknown) {
                l.pending = false;
            }
            self.store.write(current, l);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Deliberately corrupt private link cells: all valid paths maintain these
    // invariants. Refusal must happen before any producer commit/publication.
    #[test]
    fn cycle_wrong_channel_missing_membership_and_wrong_prev_refuse_without_writes() {
        for fault in 0..4 {
            let mut d = super::super::tests::Driver::new();
            d.add(7, true);
            d.add(7, true);
            d.add(8, true);
            let mut l = d.store.links(1).unwrap();
            match fault {
                0 => l.edges[CHANNEL].next = Some(0),
                1 => l.channel = 8,
                2 => l.pending = false,
                _ => l.edges[CHANNEL].prev = None,
            }
            d.store.write(1, l);
            let before = d.snapshot();
            let run = d.q.select(&d.map, &d.store, Selection::Channel(7)).unwrap();
            assert!(matches!(
                d.q.change(&mut d.map, &mut d.store, run),
                Err(Error::Inconsistent)
            ));
            assert_eq!(d.snapshot(), before);
        }
    }
}
