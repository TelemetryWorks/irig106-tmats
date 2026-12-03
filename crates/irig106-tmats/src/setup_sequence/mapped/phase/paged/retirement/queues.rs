//! Storage mechanics only: source reducers choose arm/resolve/uncertain/terminal.
//! No phase policy, owner eviction, archive scan or ledger operation lives here.
use super::locator::{List, Locator};
// Only this module can construct a production publication capability. The
// producer sees the composed ready, never raw mutable locator access.
pub(in super::super) struct Publication(());
impl Publication {
    #[cfg(test)]
    pub(in super::super) fn for_test() -> Self {
        Self(())
    }
}
use crate::paged_slots::{Error, PagedSlots, Work};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Edge {
    prev: Option<usize>,
    next: Option<usize>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in super::super) struct Links {
    channel: u16,
    pending: bool,
    fresh: bool,
    edges: [Edge; 3],
    staged_arm: Option<StagedArm>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StagedArm {
    next: Option<usize>,
    fresh: bool,
}
#[derive(Clone, Copy)]
struct ArmSpec {
    id: usize,
    fresh: bool,
}
impl Links {
    /// Inline with each retained owner. This initializes storage, not authority
    /// to arm a relation or infer a channel from unavailable source evidence.
    pub(in super::super) fn empty(channel: u16) -> Self {
        Self {
            channel,
            pending: false,
            fresh: false,
            edges: [Edge::default(); 3],
            staged_arm: None,
        }
    }
}
/// Implement this over the inline Links of the append-only logical owner store.
/// IDs must never be interpreted as reusable active-index slot coordinates.
pub(in super::super) trait Store: sealed::Identity {
    fn links(&self, id: usize) -> Result<Links, Error>;
    fn write(&mut self, id: usize, links: Links, permit: Publication);
}
// Only this module and its parent registration boundary can implement identity.
// A producer Store impl cannot override it or add an unreviewed adapter.
pub(super) mod sealed {
    pub trait Identity {
        fn identity(&self) -> *const ();
    }
}
impl sealed::Identity for PagedSlots<Links> {
    fn identity(&self) -> *const () {
        std::ptr::from_ref(self).cast()
    }
}
// Item-agnostic driver. The producer integration will supply its inline Owner
// implementation rather than retain a second mirror of these links.
impl Store for PagedSlots<Links> {
    fn links(&self, id: usize) -> Result<Links, Error> {
        #[cfg(test)]
        let _catalog_lookup = crate::work_counter::CatalogLookup::new();
        let mut w = Work::default();
        let result = self
            .get_counted(id, &mut w)
            .copied()
            .ok_or(Error::Inconsistent);
        #[cfg(test)]
        crate::work_counter::pages(w.steps);
        result
    }
    fn write(&mut self, id: usize, links: Links, _permit: Publication) {
        #[cfg(test)]
        let _catalog_lookup = crate::work_counter::CatalogLookup::new();
        let mut w = Work::default();
        *self
            .get_mut_counted(id, &mut w)
            .expect("validated logical owner") = links;
        #[cfg(test)]
        crate::work_counter::pages(w.steps);
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in super::super) struct Queues {
    all: List,
    fresh: List,
    last_armed: Option<usize>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in super::super) enum Selection {
    Channel(u16),
    Unknown,
    Terminal,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in super::super) struct Run {
    kind: Selection,
    list: List,
    queues: *const Queues,
    locator: *const Locator,
    store: *const (),
}
pub(in super::super) struct Cursor {
    run: Run,
    next: Option<usize>,
    left: usize,
    previous: Option<usize>,
}
const CHANNEL: usize = 0;
const ALL: usize = 1;
const FRESH: usize = 2;
fn step() {
    #[cfg(test)]
    crate::work_counter::catalog(1);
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
        s.write(tail, t, Publication(()));
    } else {
        list.head = Some(id);
    }
    list.tail = Some(id);
    list.len += 1;
    s.write(id, l, Publication(()));
}
fn remove(s: &mut impl Store, list: &mut List, which: usize, id: usize) {
    step();
    let mut l = s.links(id).expect("validated removed link");
    let e = l.edges[which];
    if let Some(prev) = e.prev {
        let mut t = s.links(prev).expect("validated previous neighbor");
        t.edges[which].next = e.next;
        s.write(prev, t, Publication(()));
    } else {
        list.head = e.next;
    }
    if let Some(next) = e.next {
        let mut t = s.links(next).expect("validated next neighbor");
        t.edges[which].prev = e.prev;
        s.write(next, t, Publication(()));
    } else {
        list.tail = e.prev;
    }
    list.len -= 1;
    l.edges[which] = Edge::default();
    s.write(id, l, Publication(()));
}
impl Queues {
    pub(in super::super) fn new() -> Self {
        Self::default()
    }
    pub(in super::super) fn len(&self) -> usize {
        self.all.len
    }
    pub(in super::super) fn select(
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
            store: store.identity(),
        })
    }
    /// The watermark is an invariant of the shared reducers (#275 section 3),
    /// not a new refusal policy. If real source traces disprove it, integration
    /// stops for interface review; it must not reject an otherwise valid file.
    #[cfg(test)]
    pub(in super::super) fn arm<'a, S: Store>(
        &'a mut self,
        locator: &'a mut Locator,
        store: &'a mut S,
        id: usize,
        first_unknown_absent: bool,
    ) -> Result<Arm<'a, S>, Error> {
        self.validate_arm(
            locator,
            store,
            ArmSpec {
                id,
                fresh: first_unknown_absent,
            },
            self.last_armed,
            None,
        )?;
        let cell = locator.channel(store.links(id)?.channel, Publication(()))?;
        Ok(Arm {
            queues: self,
            cell,
            store,
            id,
            fresh: first_unknown_absent,
        })
    }
    fn validate_arm(
        &self,
        locator: &Locator,
        store: &impl Store,
        spec: ArmSpec,
        previous: Option<usize>,
        install: Option<&(super::locator::Prepared, usize)>,
    ) -> Result<Links, Error> {
        let id = spec.id;
        let l = store.links(id)?;
        if previous.is_some_and(|last| last >= id)
            || l.pending
            || l.fresh
            || l.edges != [Edge::default(); 3]
        {
            return Err(Error::Inconsistent);
        }
        let cell = locator.cell(l.channel)?.copied().unwrap_or_default();
        let newest = install
            .filter(|(p, _)| p.channel() == l.channel)
            .map(|(_, n)| *n)
            .or(cell.newest);
        if newest.is_none_or(|n| n < id) {
            return Err(Error::Inconsistent);
        }
        if cell.pending.len > self.all.len || self.fresh.len > self.all.len {
            return Err(Error::Inconsistent);
        }
        validate_tail(store, CHANNEL, cell.pending, id)?;
        validate_tail(store, ALL, self.all, id)?;
        if spec.fresh {
            validate_tail(store, FRESH, self.fresh, id)?;
        }
        Ok(l)
    }
    fn validate_run(&self, locator: &Locator, store: &impl Store, run: Run) -> Result<(), Error> {
        if self.select(locator, store, run.kind)? != run {
            return Err(Error::Inconsistent);
        }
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
        Ok(())
    }
    /// One loan for ALL topology publication in a delivery. Source reducers
    /// stage their own outcomes first. This builder stages only arm link cells;
    /// every refusal/unwind clears them. Seal validates the entire composition.
    pub(in super::super) fn transaction<'a, S: Store>(
        &'a mut self,
        locator: &'a mut Locator,
        store: &'a mut S,
        changed: Option<Run>,
        install: Option<(super::locator::Prepared, usize)>,
    ) -> Transaction<'a, S> {
        Transaction {
            queues: self,
            locator,
            store,
            changed,
            install,
            arms: List::default(),
        }
    }
    /// Acquire only after reducer staging/validation. The exclusive loans seal
    /// the checked topology until the enclosing ONE commit and infallible apply.
    /// Error owns no caller item and changes no topology, scratch or ledger.
    #[cfg(test)]
    pub(in super::super) fn change<'a, S: Store>(
        &'a mut self,
        locator: &'a mut Locator,
        store: &'a mut S,
        run: Run,
    ) -> Result<Change<'a, S>, Error> {
        self.validate_run(locator, store, run)?;
        Ok(Change {
            queues: self,
            locator,
            store,
            run,
        })
    }
}
impl Run {
    pub(in super::super) fn len(self) -> usize {
        self.list.len
    }
    pub(in super::super) fn cursor(self) -> Cursor {
        Cursor {
            run: self,
            next: self.list.head,
            left: self.list.len,
            previous: None,
        }
    }
}
impl Cursor {
    pub(in super::super) fn next(&mut self, store: &impl Store) -> Result<Option<usize>, Error> {
        step();
        if self.run.store != store.identity() {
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
#[cfg(test)]
pub(in super::super) struct Arm<'a, S> {
    queues: &'a mut Queues,
    cell: &'a mut super::locator::Cell,
    store: &'a mut S,
    id: usize,
    fresh: bool,
}
#[cfg(test)]
impl<S: Store> Arm<'_, S> {
    /// Call ONLY after the enclosing source/phase/capture/peak validation and
    /// single budget commit. Arming never allocates, charges or frees anything.
    pub(in super::super) fn apply(self) {
        apply_arm(self.queues, self.cell, self.store, self.id, self.fresh);
    }
}
#[cfg(test)]
pub(in super::super) struct Change<'a, S> {
    queues: &'a mut Queues,
    locator: &'a mut Locator,
    store: &'a mut S,
    run: Run,
}
#[cfg(test)]
impl<S: Store> Change<'_, S> {
    /// No scratch/Drop cleanup: dropping this exclusive loan leaves everything
    /// unchanged. The caller stages relation outcomes separately before this
    /// final validation. This primitive does not publish source/phase evidence.
    pub(in super::super) fn apply(self) {
        apply_change(self.queues, self.locator, self.store, self.run);
    }
}

fn apply_arm(
    queues: &mut Queues,
    cell: &mut super::locator::Cell,
    store: &mut impl Store,
    id: usize,
    fresh: bool,
) {
    let mut l = store.links(id).expect("validated incoming link");
    l.pending = true;
    l.fresh = fresh;
    store.write(id, l, Publication(()));
    insert(store, &mut cell.pending, CHANNEL, id);
    insert(store, &mut queues.all, ALL, id);
    if fresh {
        insert(store, &mut queues.fresh, FRESH, id);
    }
    queues.last_armed = Some(id);
}
fn apply_change(queues: &mut Queues, locator: &mut Locator, store: &mut impl Store, run: Run) {
    let mut id = run.list.head;
    for _ in 0..run.list.len {
        step();
        let current = id.expect("validated changed run");
        let old = store.links(current).expect("validated changed owner");
        // Remember the selected old next BEFORE unlinking any memberships.
        id = old.edges[ordinal(run.kind)].next;
        if old.fresh {
            remove(store, &mut queues.fresh, FRESH, current);
        }
        if !matches!(run.kind, Selection::Unknown) {
            remove(store, &mut queues.all, ALL, current);
            remove(
                store,
                &mut locator
                    .channel(old.channel, Publication(()))
                    .expect("validated channel")
                    .pending,
                CHANNEL,
                current,
            );
        }
        let mut l = store.links(current).expect("validated changed owner");
        l.fresh = false;
        if !matches!(run.kind, Selection::Unknown) {
            l.pending = false;
        }
        store.write(current, l, Publication(()));
    }
}

/// Prepaid controls plus intrusive per-owner arm scratch: no Vec or bounded-by-Q
/// array. The capacity is the admitted owner store, with O(k) staged cells.
pub(in super::super) struct Transaction<'a, S: Store> {
    queues: &'a mut Queues,
    locator: &'a mut Locator,
    store: &'a mut S,
    changed: Option<Run>,
    install: Option<(super::locator::Prepared, usize)>,
    arms: List,
}
impl<'a, S: Store> Transaction<'a, S> {
    /// Read source-bound owner plans through the same exclusive store loan.
    /// No mutable source/metadata escape can invalidate final validation.
    pub(in super::super) fn source(&self) -> &S {
        self.store
    }

    pub(in super::super) fn arm(&mut self, id: usize, fresh: bool) -> Result<(), Error> {
        let count = self.arms.len.checked_add(1).ok_or(Error::Overflow)?;
        self.queues
            .all
            .len
            .checked_add(count)
            .ok_or(Error::Overflow)?;
        let mut l = self.queues.validate_arm(
            self.locator,
            self.store,
            ArmSpec { id, fresh },
            self.arms.tail.or(self.queues.last_armed),
            self.install.as_ref(),
        )?;
        if l.staged_arm.is_some() {
            return Err(Error::Inconsistent);
        }
        // Every fallible read precedes the first scratch write.
        let previous = self
            .arms
            .tail
            .map(|tail| {
                let mut p = self.store.links(tail)?;
                p.staged_arm.as_mut().ok_or(Error::Inconsistent)?.next = Some(id);
                Ok::<_, Error>((tail, p))
            })
            .transpose()?;
        l.staged_arm = Some(StagedArm { next: None, fresh });
        self.store.write(id, l, Publication(()));
        if let Some((tail, p)) = previous {
            self.store.write(tail, p, Publication(()));
        } else {
            self.arms.head = Some(id);
        }
        self.arms.tail = Some(id);
        self.arms.len = count;
        Ok(())
    }
    pub(in super::super) fn retained(&self) -> usize {
        self.install.as_ref().map_or(0, |(p, _)| p.retained())
    }
    /// FINAL validation before the enclosing commit. Existing list tails are
    /// checked against PRE-change state: change only removes, so live tails
    /// remain valid for subsequent insertions. No post-commit validation occurs.
    pub(in super::super) fn seal(self) -> Result<Ready<'a, S>, Error> {
        #[cfg(test)]
        let self_ = {
            let mut staged = self;
            match super::fault::mode() {
                1 => {
                    if let Some(run) = &mut staged.changed {
                        run.store = std::ptr::null();
                    }
                }
                2 => panic!("injected final catalog validation unwind"),
                _ => (),
            }
            staged
        };
        #[cfg(not(test))]
        let self_ = self;
        self_.seal_validated()
    }
    fn seal_validated(self) -> Result<Ready<'a, S>, Error> {
        if let Some(run) = self.changed {
            self.queues.validate_run(self.locator, self.store, run)?;
        }
        if let Some((p, _)) = &self.install {
            p.validate(self.locator)?;
        }
        let mut id = self.arms.head;
        let mut previous = self.queues.last_armed;
        for _ in 0..self.arms.len {
            step();
            let current = id.ok_or(Error::Inconsistent)?;
            let l = self.store.links(current)?;
            let arm = l.staged_arm.ok_or(Error::Inconsistent)?;
            self.queues.validate_arm(
                self.locator,
                self.store,
                ArmSpec {
                    id: current,
                    fresh: arm.fresh,
                },
                previous,
                self.install.as_ref(),
            )?;
            previous = Some(current);
            id = arm.next;
        }
        if id.is_some() || (self.arms.len != 0 && previous != self.arms.tail) {
            return Err(Error::Inconsistent);
        }
        Ok(Ready(self))
    }
}
impl<S: Store> Drop for Transaction<'_, S> {
    fn drop(&mut self) {
        let mut id = self.arms.head;
        for _ in 0..self.arms.len {
            step();
            let current = id.expect("owned arm scratch");
            let mut l = self.store.links(current).expect("owned scratch owner");
            id = l.staged_arm.take().expect("owned scratch cell").next;
            self.store.write(current, l, Publication(()));
        }
    }
}
pub(in super::super) struct Ready<'a, S: Store>(Transaction<'a, S>);
impl<S: Store> Ready<'_, S> {
    /// Change, then install, then ascending arms; ONE preceding enclosing
    /// commit. Only prevalidated indexed reads/writes and moves remain.
    pub(in super::super) fn apply(mut self) {
        let t = &mut self.0;
        if let Some(run) = t.changed.take() {
            apply_change(t.queues, t.locator, t.store, run);
        }
        if let Some((p, newest)) = t.install.take() {
            p.apply_validated(t.locator, newest, Publication(()));
        }
        // Scratch is consumed below. Disarm abort cleanup BEFORE taking any
        // cell, so an unexpected apply panic cannot make Drop take it twice.
        // A post-commit panic is not a retryable refusal or a rollback promise.
        let arms = std::mem::take(&mut t.arms);
        let mut id = arms.head;
        for _ in 0..arms.len {
            step();
            let current = id.expect("validated arm run");
            let mut l = t.store.links(current).expect("validated arm owner");
            let arm = l.staged_arm.take().expect("validated arm scratch");
            id = arm.next;
            t.store.write(current, l, Publication(()));
            apply_arm(
                t.queues,
                t.locator
                    .channel(l.channel, Publication(()))
                    .expect("validated arm channel"),
                t.store,
                current,
                arm.fresh,
            );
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
            d.store.write(1, l, Publication(()));
            let before = d.snapshot();
            let run = d.q.select(&d.map, &d.store, Selection::Channel(7)).unwrap();
            assert!(matches!(
                d.q.change(&mut d.map, &mut d.store, run),
                Err(Error::Inconsistent)
            ));
            assert_eq!(d.snapshot(), before);
        }
    }
    #[test]
    fn all_and_fresh_prev_next_guards_refuse_before_any_write() {
        for which in [ALL, FRESH] {
            for prev in [false, true] {
                let mut d = super::super::tests::Driver::new();
                d.add(7, true);
                d.add(8, true);
                d.add(7, true);
                let mut l = d.store.links(1).unwrap();
                if prev {
                    l.edges[which].prev = None;
                } else {
                    l.edges[which].next = None;
                }
                d.store.write(1, l, Publication(()));
                let before = d.snapshot();
                let run = d.q.select(&d.map, &d.store, Selection::Channel(8)).unwrap();
                assert!(
                    d.q.change(&mut d.map, &mut d.store, run).is_err(),
                    "which {which} prev {prev}"
                );
                assert_eq!(d.snapshot(), before);
            }
        }
    }
    #[test]
    fn neighbor_forward_pointer_is_checked_in_each_membership() {
        for which in [CHANNEL, ALL, FRESH] {
            let mut d = super::super::tests::Driver::new();
            if which == FRESH {
                d.add(7, true);
                d.add(8, true);
                d.add(7, true);
            } else {
                d.add(7, false);
                d.add(7, true);
                d.add(7, false);
            }
            let mut previous = d.store.links(0).unwrap();
            previous.edges[which].next = None;
            d.store.write(0, previous, Publication(()));
            let before = d.snapshot();
            let kind = if which == FRESH {
                Selection::Channel(8)
            } else {
                Selection::Unknown
            };
            let run = d.q.select(&d.map, &d.store, kind).unwrap();
            assert!(
                d.q.change(&mut d.map, &mut d.store, run).is_err(),
                "which {which}"
            );
            assert_eq!(d.snapshot(), before);
        }
    }
    #[test]
    fn fresh_flag_without_membership_refuses_before_any_write() {
        let mut d = super::super::tests::Driver::new();
        d.add(7, false);
        d.add(8, true);
        let mut l = d.store.links(0).unwrap();
        l.fresh = true;
        d.store.write(0, l, Publication(()));
        let before = d.snapshot();
        let run = d.q.select(&d.map, &d.store, Selection::Channel(7)).unwrap();
        assert!(d.q.change(&mut d.map, &mut d.store, run).is_err());
        assert_eq!(d.snapshot(), before);
    }
    #[test]
    fn every_arm_tail_and_newest_guard_refuses_without_writes() {
        for fault in 0..6 {
            let mut d = super::super::tests::Driver::new();
            d.add(7, true);
            d.add(7, true);
            let id = d.retain(7);
            if fault < 3 {
                let mut tail = d.store.links(1).unwrap();
                tail.edges[fault].next = Some(0);
                d.store.write(1, tail, Publication(()));
            } else if fault == 3 {
                d.map.channel(7, Publication::for_test()).unwrap().newest = Some(0);
            } else if fault == 4 {
                d.q.fresh.len = d.q.all.len + 1;
            } else {
                d.map
                    .channel(7, Publication::for_test())
                    .unwrap()
                    .pending
                    .len = d.q.all.len + 1;
            }

            let before = d.snapshot();
            assert!(
                d.q.arm(&mut d.map, &mut d.store, id, true).is_err(),
                "fault {fault}"
            );
            assert_eq!(d.snapshot(), before);
            let mut tx = d.q.transaction(&mut d.map, &mut d.store, None, None);
            assert!(tx.arm(id, true).is_err());
            drop(tx);
            assert_eq!(d.snapshot(), before);
        }
    }
    #[test]
    fn terminal_apply_reads_each_selected_link_once_without_a_second_pass() {
        use std::cell::Cell;
        struct Counted<'a> {
            store: &'a mut PagedSlots<Links>,
            reads: &'a Cell<usize>,
            writes: &'a Cell<usize>,
        }
        impl sealed::Identity for Counted<'_> {
            fn identity(&self) -> *const () {
                std::ptr::from_ref(self).cast()
            }
        }
        impl Store for Counted<'_> {
            fn links(&self, id: usize) -> Result<Links, Error> {
                self.reads.set(self.reads.get() + 1);
                self.store.links(id)
            }
            fn write(&mut self, id: usize, l: Links, permit: Publication) {
                self.writes.set(self.writes.get() + 1);
                self.store.write(id, l, permit);
            }
        }
        for composed in [false, true] {
            for n in 1..=4 {
                let mut d = super::super::tests::Driver::new();
                for _ in 0..n {
                    d.add(7, true);
                }
                let token = d.budget.reserve(0).unwrap();
                let reads = Cell::new(0);
                let writes = Cell::new(0);
                let mut s = Counted {
                    store: &mut d.store,
                    reads: &reads,
                    writes: &writes,
                };
                let run = d.q.select(&d.map, &s, Selection::Terminal).unwrap();
                if composed {
                    let ready =
                        d.q.transaction(&mut d.map, &mut s, Some(run), None)
                            .seal()
                            .unwrap();
                    reads.set(0);
                    writes.set(0);
                    token.commit_replacing(0, 0).unwrap();
                    ready.apply();
                } else {
                    let ready = d.q.change(&mut d.map, &mut s, run).unwrap();
                    reads.set(0);
                    writes.set(0);
                    token.commit_replacing(0, 0).unwrap();
                    ready.apply();
                }
                assert_eq!(reads.get(), 8 * n - 3, "n {n} composed {composed}");
                assert_eq!(writes.get(), 7 * n - 3, "n {n} composed {composed}");
            }
        }
    }
    // A prepared install is authority for its own channel only. Keep Y's
    // newest > victim so a lost channel filter would accept both bad X cases.
    fn other_channel_install_fixture(known: bool) -> (super::super::tests::Driver, usize, usize) {
        let mut d = super::super::tests::Driver::new();
        d.retain(7);
        if known {
            d.retain(0x5555);
        }
        let victim = d.retain_links(0x5555);
        let newest = d.retain(7);
        assert!(newest > victim);
        if known {
            assert!(d.map.cell(0x5555).unwrap().unwrap().newest.unwrap() < victim);
        } else {
            assert!(d.map.cell(0x5555).unwrap().is_none());
        }
        (d, victim, newest)
    }
    #[test]
    fn another_channel_install_cannot_authorize_an_arm_with_missing_or_stale_newest() {
        for known in [false, true] {
            let (mut d, victim, newest) = other_channel_install_fixture(known);
            let before = d.snapshot();
            let r = d.budget.reserve(0).unwrap();
            let path = d.map.prepare(d.map.plan(7).unwrap(), &r).unwrap();
            let mut tx =
                d.q.transaction(&mut d.map, &mut d.store, None, Some((path, newest)));
            assert!(
                matches!(tx.arm(victim, true), Err(Error::Inconsistent)),
                "known {known}"
            );
            drop(tx);
            drop(r);
            assert_eq!(d.snapshot(), before);
        }
    }
    #[test]
    fn final_seal_rechecks_the_arm_channel_and_clears_unpublished_scratch() {
        for known in [false, true] {
            let (mut d, victim, newest) = other_channel_install_fixture(known);
            let before = d.snapshot();
            let r = d.budget.reserve(0).unwrap();
            let path = d.map.prepare(d.map.plan(7).unwrap(), &r).unwrap();
            let mut tx =
                d.q.transaction(&mut d.map, &mut d.store, None, Some((path, newest)));
            // cfg(test)-only corruption seam: bypass staging validation to pin
            // the FINAL check independently. Only transient arm scratch changes;
            // the real locator/primary memberships remain exactly as observed.
            let mut l = tx.store.links(victim).unwrap();
            l.staged_arm = Some(StagedArm {
                next: None,
                fresh: true,
            });
            tx.store.write(victim, l, Publication(()));
            tx.arms = List {
                head: Some(victim),
                tail: Some(victim),
                len: 1,
            };
            assert!(
                matches!(tx.seal(), Err(Error::Inconsistent)),
                "known {known}"
            );
            drop(r);
            assert_eq!(d.snapshot(), before); // includes scratch and ledger
        }
    }
    #[test]
    fn unexpected_apply_panic_unwinds_without_a_second_cleanup_panic() {
        const CHILD: &str = "TMATS_RETIREMENT_APPLY_PANIC_CHILD";
        if std::env::var(CHILD).as_deref() != Ok("1") {
            // Isolate the negative control: restoring the old cleanup order
            // must fail this parent test, not abort the whole library suite.
            let name = concat!(
                module_path!(),
                "::unexpected_apply_panic_unwinds_without_a_second_cleanup_panic"
            );
            let name = name
                .strip_prefix(concat!(env!("CARGO_CRATE_NAME"), "::"))
                .unwrap();
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", name, "--test-threads=1", "--nocapture"])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(
                child.status.success(),
                "apply panic aborted child: {}",
                String::from_utf8_lossy(&child.stderr)
            );
            return;
        }
        struct PanicStore<'a> {
            inner: &'a mut PagedSlots<Links>,
            once: &'a std::cell::Cell<bool>,
        }
        impl sealed::Identity for PanicStore<'_> {
            fn identity(&self) -> *const () {
                std::ptr::from_ref(self).cast()
            }
        }
        impl Store for PanicStore<'_> {
            fn links(&self, id: usize) -> Result<Links, Error> {
                self.inner.links(id)
            }
            fn write(&mut self, id: usize, l: Links, permit: Publication) {
                self.inner.write(id, l, permit);
                if self.once.replace(false) {
                    panic!("injected after scratch consumption");
                }
            }
        }
        let mut d = super::super::tests::Driver::new();
        let first = d.retain(7);
        let second = d.retain(7);
        let once = std::cell::Cell::new(false);
        let mut store = PanicStore {
            inner: &mut d.store,
            once: &once,
        };
        let token = d.budget.reserve(0).unwrap();
        let mut tx = d.q.transaction(&mut d.map, &mut store, None, None);
        tx.arm(first, true).unwrap();
        tx.arm(second, true).unwrap();
        let ready = tx.seal().unwrap();
        token.commit_replacing(0, 0).unwrap();
        once.set(true);
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ready.apply()));
        assert!(panic.is_err());
        assert!(!once.get());
        // Deliberately no state/ledger rollback assertion after a committed
        // internal bug. This test promises unwind, never retryable recovery.
    }
}
