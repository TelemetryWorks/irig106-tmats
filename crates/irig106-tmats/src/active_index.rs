//! Private storage substrate under producer-owner-index-contract, not source or
//! retirement authority. P/pre-text inheritance and recipient gates remain open.
use crate::{
    BudgetExhausted, ManagedBudget,
    budget::BudgetReservation,
    paged_slots::{self, PagedSlots, Plan as PagePlan, Prepared as PageReady, RootId, Work},
};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Coordinate {
    slot: usize,
    owner: usize,
}
impl Coordinate {
    pub(crate) fn slot(self) -> usize {
        self.slot
    }
    pub(crate) fn owner(self) -> usize {
        self.owner
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Slot {
    owner: Option<usize>,
    prev: Option<usize>,
    next: Option<usize>,
    free_next: Option<usize>,
    staged: Option<bool>,
}
#[derive(Debug)]
pub(crate) enum Error {
    Storage(paged_slots::Error),
    Budget(BudgetExhausted),
    Overflow,
    Full,
    Inconsistent,
}
impl From<paged_slots::Error> for Error {
    fn from(e: paged_slots::Error) -> Self {
        Self::Storage(e)
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Storage(e) => write!(f, "index pages: {e}"),
            Self::Budget(e) => write!(f, "index budget: {e:?}"),
            e => write!(f, "index: {e:?}"),
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Snapshot {
    root: (RootId, usize, usize, usize),
    head: Option<usize>,
    tail: Option<usize>,
    free: Option<usize>,
    live: usize,
    next_owner: usize,
    maximum: usize,
}
pub(crate) struct ActiveIndex {
    slots: PagedSlots<Slot>,
    head: Option<usize>,
    tail: Option<usize>,
    free: Option<usize>,
    live: usize,
    next_owner: usize,
    maximum: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Plan {
    receiver: *const ActiveIndex,
    before: Snapshot,
    page: Option<PagePlan>,
    tail: Option<Slot>,
    free: Option<Slot>,
    key: Coordinate,
    next_owner: usize,
    live: usize,
    planned: usize,
}
impl Plan {
    pub(crate) fn planned_peak(self) -> usize {
        self.planned
    }
    /// Already replaces the nested page header. Subtract ONLY this header.
    pub(crate) fn planned_backing(self) -> Result<usize, Error> {
        self.planned
            .checked_sub(size_of::<Prepared>())
            .ok_or(Error::Inconsistent)
    }
    pub(crate) fn coordinate(self) -> Coordinate {
        self.key
    }
    pub(crate) fn owner_count_before(self) -> usize {
        self.before.next_owner
    }
}
pub(crate) struct Prepared {
    plan: Plan,
    page: Option<PageReady<Slot>>,
}
impl ActiveIndex {
    pub(crate) fn control_bytes() -> Option<usize> {
        size_of::<Self>().checked_add(size_of::<Batch<'_>>())
    }
    pub(crate) fn new(_r: &BudgetReservation<'_>, maximum: usize) -> Self {
        Self {
            slots: PagedSlots::new(),
            head: None,
            tail: None,
            free: None,
            live: 0,
            next_owner: 0,
            maximum,
        }
    }
    // Standalone private driver; enclosing host must include controls once in
    // its own admission, not call this nested under a text transaction.
    pub(crate) fn admit(maximum: usize, b: &mut ManagedBudget) -> Result<Self, Error> {
        let n = Self::control_bytes().ok_or(Error::Overflow)?;
        let r = b.reserve(n).map_err(Error::Budget)?;
        let out = Self::new(&r, maximum);
        r.commit(n).map_err(Error::Budget)?;
        Ok(out)
    }
    pub(crate) fn managed_bytes(&self) -> Option<usize> {
        Self::control_bytes()?.checked_add(self.slots.heap_bytes())
    }
    pub(crate) fn slot_count(&self) -> usize {
        self.slots.len()
    }
    pub(crate) fn next_owner(&self) -> usize {
        self.next_owner
    }
    pub(crate) fn active_count(&self) -> usize {
        self.live
    }
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            root: self.slots.identity(),
            head: self.head,
            tail: self.tail,
            free: self.free,
            live: self.live,
            next_owner: self.next_owner,
            maximum: self.maximum,
        }
    }
    fn node(&self, i: usize, w: &mut Work) -> Result<Slot, Error> {
        self.slots
            .get_counted(i, w)
            .copied()
            .ok_or(Error::Inconsistent)
    }
    fn spot(&self, w: &mut Work) -> Result<(Option<Slot>, Option<Slot>), Error> {
        w.step();
        if self.head.is_none() != self.tail.is_none()
            || self.slots.len() > self.maximum
            || self.live > self.slots.len()
            || (self.live == 0) != (self.head.is_none() && self.tail.is_none())
        {
            return Err(Error::Inconsistent);
        }
        if let Some(h) = self.head {
            let s = self.node(h, w)?;
            if s.owner.is_none_or(|n| n >= self.next_owner)
                || s.prev.is_some()
                || s.free_next.is_some()
                || s.staged.is_some()
            {
                return Err(Error::Inconsistent);
            }
        }
        let tail = self.tail.map(|i| self.node(i, w)).transpose()?;
        if tail.is_some_and(|s| {
            s.owner.is_none_or(|n| n >= self.next_owner)
                || s.next.is_some()
                || s.free_next.is_some()
                || s.staged.is_some()
        }) {
            return Err(Error::Inconsistent);
        }
        let free = self.free.map(|i| self.node(i, w)).transpose()?;
        if let Some(s) = free {
            if s.owner.is_some()
                || s.prev.is_some()
                || s.next.is_some()
                || s.staged.is_some()
                || s.free_next == self.free
            {
                return Err(Error::Inconsistent);
            }
            if let Some(n) = s.free_next {
                if self.node(n, w)?.owner.is_some() {
                    return Err(Error::Inconsistent);
                }
            }
        }
        Ok((tail, free))
    }
    pub(crate) fn plan_append(&self, w: &mut Work) -> Result<Plan, Error> {
        let (tail, free) = self.spot(w)?;
        let next_owner = self.next_owner.checked_add(1).ok_or(Error::Overflow)?;
        let live = self.live.checked_add(1).ok_or(Error::Overflow)?;
        if self.free.is_none() && self.slots.len() == self.maximum {
            return Err(Error::Full);
        }
        let page = if self.free.is_none() {
            Some(self.slots.plan_append(w)?)
        } else {
            None
        };
        let backing = page
            .map(|p| p.planned_peak().checked_sub(size_of::<PageReady<Slot>>()))
            .unwrap_or(Some(0))
            .ok_or(Error::Overflow)?;
        let planned = backing
            .checked_add(size_of::<Prepared>())
            .ok_or(Error::Overflow)?;
        Ok(Plan {
            receiver: self,
            before: self.snapshot(),
            page,
            tail,
            free,
            key: Coordinate {
                slot: self.free.unwrap_or(self.slots.len()),
                owner: self.next_owner,
            },
            next_owner,
            live,
            planned,
        })
    }
    pub(crate) fn prepare(
        &self,
        p: Plan,
        r: &BudgetReservation<'_>,
        w: &mut Work,
    ) -> Result<Prepared, Error> {
        self.prepare_with(p, r, w, |s, p, r, w| s.prepare(p, r, w))
    }
    #[cfg(test)]
    pub(crate) fn prepare_with_capacities_for_test(
        &self,
        p: Plan,
        r: &BudgetReservation<'_>,
        w: &mut Work,
        leaf: usize,
        branch: usize,
    ) -> Result<Prepared, Error> {
        self.prepare_with(p, r, w, |s, p, r, w| {
            s.prepare_with_capacities_for_test(p, r, w, leaf, branch)
        })
    }
    fn prepare_with(
        &self,
        p: Plan,
        r: &BudgetReservation<'_>,
        w: &mut Work,
        build: impl FnOnce(
            &PagedSlots<Slot>,
            PagePlan,
            &BudgetReservation<'_>,
            &mut Work,
        ) -> Result<PageReady<Slot>, paged_slots::Error>,
    ) -> Result<Prepared, Error> {
        if p != self.plan_append(w)? {
            return Err(Error::Inconsistent);
        }
        let page = p.page.map(|p| build(&self.slots, p, r, w)).transpose()?;
        let ready = Prepared { plan: p, page };
        ready.validate_receiver(self, w)?;
        Ok(ready)
    }
    // Unqualified storage views. Numeric coordinates never prove source identity.
    pub(crate) fn iter<'a>(&'a self, w: &'a mut Work) -> Iter<'a> {
        Iter {
            index: self,
            work: w,
            current: self.head,
            previous: None,
            previous_owner: None,
            remaining: self.live,
            done: false,
        }
    }
    pub(crate) fn current(&self, key: Coordinate, w: &mut Work) -> bool {
        self.slots
            .get_counted(key.slot, w)
            .is_some_and(|s| s.owner == Some(key.owner))
    }
    /// Storage-only staging; this operation performs no ledger debit or commit.
    /// The enclosing deactivation must validate all targets and wrap publication
    /// in the ONE zero-byte reserve/commit required by the owner/index contract
    /// section 3, before calling `Batch::apply`.
    pub(crate) fn batch<'a>(
        &'a mut self,
        w: &'a mut Work,
        mut select: impl FnMut(Coordinate) -> Result<bool, Error>,
    ) -> Result<Batch<'a>, Error> {
        // No scratch has changed if validation refuses.
        self.validate_chain(false, w)?;
        let mut batch = Batch {
            index: self,
            work: w,
            selected: 0,
            cleanup: true,
        };
        let mut current = batch.index.head;
        for _ in 0..batch.index.live {
            let i = current.ok_or(Error::Inconsistent)?;
            let old = batch.index.node(i, batch.work)?;
            let selected = select(Coordinate {
                slot: i,
                owner: old.owner.ok_or(Error::Inconsistent)?,
            })?;
            batch
                .index
                .slots
                .get_mut_counted(i, batch.work)
                .ok_or(Error::Inconsistent)?
                .staged = Some(selected);
            batch.selected += usize::from(selected);
            current = old.next;
        }
        batch.validate()?;
        Ok(batch)
    }
    fn validate_chain(&self, staged: bool, w: &mut Work) -> Result<usize, Error> {
        if self.live > self.slots.len() {
            return Err(Error::Inconsistent);
        }
        let mut current = self.head;
        let mut previous = None;
        let mut owner = None;
        let mut selected = 0;
        for _ in 0..self.live {
            w.step();
            let i = current.ok_or(Error::Inconsistent)?;
            let s = self.node(i, w)?;
            let id = s.owner.ok_or(Error::Inconsistent)?;
            if id >= self.next_owner
                || owner.is_some_and(|p| p >= id)
                || s.prev != previous
                || s.free_next.is_some()
                || s.staged.is_some() != staged
            {
                return Err(Error::Inconsistent);
            }
            selected += usize::from(s.staged == Some(true));
            previous = Some(i);
            owner = Some(id);
            current = s.next;
        }
        if current.is_some() || previous != self.tail || (self.live == 0 && self.head.is_some()) {
            return Err(Error::Inconsistent);
        }
        Ok(selected)
    }
}
impl Prepared {
    pub(crate) fn retained_bytes(&self) -> usize {
        self.page.as_ref().map_or(0, |p| p.retained_bytes())
    }
    pub(crate) fn actual_peak(&self) -> Result<usize, Error> {
        size_of::<Self>()
            .checked_add(self.retained_bytes())
            .ok_or(Error::Overflow)
    }
    pub(crate) fn validate_receiver(&self, index: &ActiveIndex, w: &mut Work) -> Result<(), Error> {
        if !std::ptr::eq(self.plan.receiver, index)
            || self.plan.before != index.snapshot()
            || self.plan != index.plan_append(w)?
        {
            return Err(Error::Inconsistent);
        }
        if self.page.is_some() != self.plan.page.is_some() {
            return Err(Error::Inconsistent);
        }
        if let Some(p) = &self.page {
            p.validate_receiver(&index.slots, w)?;
        }
        Ok(())
    }
    // Only after enclosing final validation, peak reconciliation and ONE commit.
    pub(crate) fn apply(self, index: &mut ActiveIndex, w: &mut Work) -> Coordinate {
        assert!(std::ptr::eq(self.plan.receiver, index));
        assert_eq!(self.plan.before, index.snapshot());
        let key = self.plan.key;
        let slot = Slot {
            owner: Some(key.owner),
            prev: index.tail,
            ..Slot::default()
        };
        if let Some(p) = self.page {
            p.apply(&mut index.slots, slot, w);
        } else {
            index.free = self.plan.free.expect("validated free slot").free_next;
            *index
                .slots
                .get_mut_counted(key.slot, w)
                .expect("validated free slot") = slot;
        }
        if let Some(tail) = index.tail {
            index
                .slots
                .get_mut_counted(tail, w)
                .expect("validated tail")
                .next = Some(key.slot);
        } else {
            index.head = Some(key.slot);
        }
        index.tail = Some(key.slot);
        index.live = self.plan.live;
        index.next_owner = self.plan.next_owner;
        key
    }
}
pub(crate) struct Iter<'a> {
    index: &'a ActiveIndex,
    work: &'a mut Work,
    current: Option<usize>,
    previous: Option<usize>,
    previous_owner: Option<usize>,
    remaining: usize,
    done: bool,
}
impl Iterator for Iter<'_> {
    type Item = Result<Coordinate, Error>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        self.work.step();
        if self.remaining == 0 {
            self.done = true;
            return if self.current.is_none() && self.previous == self.index.tail {
                None
            } else {
                Some(Err(Error::Inconsistent))
            };
        }
        let result = (|| {
            let i = self.current.ok_or(Error::Inconsistent)?;
            let s = self.index.node(i, self.work)?;
            let owner = s.owner.ok_or(Error::Inconsistent)?;
            if s.prev != self.previous
                || s.free_next.is_some()
                || owner >= self.index.next_owner
                || self.previous_owner.is_some_and(|p| p >= owner)
            {
                return Err(Error::Inconsistent);
            }
            self.previous = Some(i);
            self.previous_owner = Some(owner);
            self.current = s.next;
            self.remaining -= 1;
            Ok(Coordinate { slot: i, owner })
        })();
        if result.is_err() {
            self.done = true;
        }
        Some(result)
    }
}
impl std::iter::FusedIterator for Iter<'_> {}
/// Prepaid scratch guard; no ledger borrow, heap list or source/retirement proof.
pub(crate) struct Batch<'a> {
    index: &'a mut ActiveIndex,
    work: &'a mut Work,
    selected: usize,
    cleanup: bool,
}
impl Batch<'_> {
    pub(crate) fn selected(&self) -> usize {
        self.selected
    }
    pub(crate) fn validate(&mut self) -> Result<(), Error> {
        if self.index.validate_chain(true, self.work)? != self.selected {
            return Err(Error::Inconsistent);
        }
        Ok(())
    }
    pub(crate) fn apply(mut self) {
        let mut current = self.index.head;
        let mut head = None;
        let mut tail = None;
        let old_count = self.index.live;
        let mut free = self.index.free;
        for _ in 0..old_count {
            self.work.step();
            let i = current.expect("validated original chain");
            let old = self.index.node(i, self.work).expect("validated slot");
            current = old.next;
            if old.staged.expect("validated stage") {
                *self
                    .index
                    .slots
                    .get_mut_counted(i, self.work)
                    .expect("validated slot") = Slot {
                    free_next: free,
                    ..Slot::default()
                };
                free = Some(i);
            } else {
                *self
                    .index
                    .slots
                    .get_mut_counted(i, self.work)
                    .expect("validated slot") = Slot {
                    owner: old.owner,
                    prev: tail,
                    ..Slot::default()
                };
                if let Some(last) = tail {
                    self.index
                        .slots
                        .get_mut_counted(last, self.work)
                        .expect("validated survivor")
                        .next = Some(i);
                } else {
                    head = Some(i);
                }
                tail = Some(i);
            }
        }
        assert!(current.is_none());
        self.index.head = head;
        self.index.tail = tail;
        self.index.free = free;
        self.index.live = old_count - self.selected;
        self.cleanup = false;
    }
}
impl Drop for Batch<'_> {
    fn drop(&mut self) {
        if self.cleanup {
            let mut current = self.index.head;
            for _ in 0..self.index.live {
                self.work.step();
                let i = current.expect("unchanged original chain");
                let old = self.index.node(i, self.work).expect("unchanged slot");
                current = old.next;
                self.index
                    .slots
                    .get_mut_counted(i, self.work)
                    .expect("unchanged slot")
                    .staged = None;
            }
        }
    }
}
#[cfg(test)]
pub(crate) mod tests;
