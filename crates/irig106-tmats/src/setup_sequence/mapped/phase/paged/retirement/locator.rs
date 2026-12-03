//! Four actual u16 nibbles. Only setup admission may prepare a missing path.
//! One enclosing reservation; no debit, commit, payload ownership or Drop refund.
use crate::{budget::BudgetReservation, paged_slots::Error};
use std::mem::size_of;

const FANOUT: usize = 16;
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in super::super) struct List {
    pub(in super::super) head: Option<usize>,
    pub(in super::super) tail: Option<usize>,
    pub(in super::super) len: usize,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in super::super) struct Cell {
    pub(in super::super) newest: Option<usize>,
    pub(in super::super) pending: List,
}
#[derive(Debug)]
enum Node {
    Branch(Vec<Option<Node>>),
    Leaf(Vec<Cell>),
}
#[derive(Debug)]
pub(in super::super) struct Locator {
    root: [Option<Node>; FANOUT],
    heap: usize,
}
// These are identities only, never dereferenced. The shape is checked on every
// existing page BEFORE indexing, to forbid post-commit allocation or a panic.
type PageId = (*const (), usize, usize);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in super::super) struct Plan {
    receiver: *const Locator,
    channel: u16,
    path: [Option<PageId>; 3],
    before: Option<Cell>,
    missing: usize,
    heap: usize,
    backing: usize,
}
pub(in super::super) struct Prepared {
    plan: Plan,
    subtree: Option<Node>,
    retained: usize,
}
fn digits(c: u16) -> [usize; 4] {
    [12, 8, 4, 0].map(|shift| usize::from((c >> shift) & 15))
}
fn step() {
    #[cfg(test)]
    crate::work_counter::catalog(1);
    crate::work_counter::pages(1);
}
fn id<T>(v: &Vec<T>) -> PageId {
    (v.as_ptr().cast(), v.len(), v.capacity())
}
fn page<T>(mut build: impl FnMut(usize) -> Result<Vec<T>, Error>) -> Result<Vec<T>, Error> {
    let v = build(FANOUT)?;
    if !v.is_empty() || v.capacity() < FANOUT {
        return Err(Error::Inconsistent);
    }
    Ok(v)
}
fn empty<T>(n: usize) -> Result<Vec<T>, Error> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(Error::Allocation)?;
    Ok(v)
}
impl Locator {
    pub(in super::super) fn new() -> Self {
        Self {
            root: std::array::from_fn(|_| None),
            heap: 0,
        }
    }
    /// Backing is separate from Prepared: the enclosing ready replaces its
    /// header exactly once. The root is paid as part of the enclosing control.
    pub(in super::super) fn plan(&self, channel: u16) -> Result<Plan, Error> {
        let d = digits(channel);
        let mut node = self.root[d[0]].as_ref();
        let mut path = [None; 3];
        let mut before = None;
        let mut missing = 3;
        for depth in 0..3 {
            step();
            match (depth, node) {
                (_, None) => {
                    missing = 3 - depth;
                    break;
                }
                (0 | 1, Some(Node::Branch(v))) if v.len() == FANOUT && v.capacity() >= FANOUT => {
                    path[depth] = Some(id(v));
                    node = v[d[depth + 1]].as_ref();
                }
                (2, Some(Node::Leaf(v))) if v.len() == FANOUT && v.capacity() >= FANOUT => {
                    path[depth] = Some(id(v));
                    before = Some(v[d[3]]);
                    missing = 0;
                }
                _ => return Err(Error::Inconsistent),
            }
        }
        let backing = if missing == 0 {
            0
        } else {
            FANOUT
                .checked_mul(size_of::<Cell>())
                .and_then(|n| {
                    FANOUT
                        .checked_mul(size_of::<Option<Node>>())?
                        .checked_mul(missing - 1)?
                        .checked_add(n)
                })
                .ok_or(Error::Overflow)?
        };
        Ok(Plan {
            receiver: self,
            channel,
            path,
            before,
            missing,
            heap: self.heap,
            backing,
        })
    }
    pub(in super::super) fn prepare(
        &self,
        plan: Plan,
        r: &BudgetReservation<'_>,
    ) -> Result<Prepared, Error> {
        #[cfg(test)]
        if super::fault::mode() == 3 {
            return self.prepare_with(plan, r, empty, |n| empty(n * 2));
        }
        self.prepare_with(plan, r, empty, empty)
    }
    fn prepare_with(
        &self,
        plan: Plan,
        _r: &BudgetReservation<'_>,
        mut branch: impl FnMut(usize) -> Result<Vec<Option<Node>>, Error>,
        leaf: impl FnMut(usize) -> Result<Vec<Cell>, Error>,
    ) -> Result<Prepared, Error> {
        if self.plan(plan.channel)? != plan {
            return Err(Error::Inconsistent);
        }
        let mut retained = 0usize;
        let mut subtree = None;
        if plan.missing != 0 {
            let mut v = page(leaf)?;
            retained = v
                .capacity()
                .checked_mul(size_of::<Cell>())
                .ok_or(Error::Overflow)?;
            v.resize(FANOUT, Cell::default());
            subtree = Some(Node::Leaf(v));
            let d = digits(plan.channel);
            for depth in (0..plan.missing - 1).rev() {
                let mut v = page(&mut branch)?;
                retained = v
                    .capacity()
                    .checked_mul(size_of::<Option<Node>>())
                    .and_then(|n| n.checked_add(retained))
                    .ok_or(Error::Overflow)?;
                v.resize_with(FANOUT, || None);
                // Missing nodes are a suffix of the three-page path.
                v[d[4 - plan.missing + depth]] = subtree.take();
                subtree = Some(Node::Branch(v));
            }
        }
        self.heap.checked_add(retained).ok_or(Error::Overflow)?;
        Ok(Prepared {
            plan,
            subtree,
            retained,
        })
    }
    pub(in super::super) fn cell(&self, channel: u16) -> Result<Option<&Cell>, Error> {
        let d = digits(channel);
        let Some(mut node) = self.root[d[0]].as_ref() else {
            step();
            return Ok(None);
        };
        for depth in 0..2 {
            step();
            let Node::Branch(v) = node else {
                return Err(Error::Inconsistent);
            };
            if v.len() != FANOUT || v.capacity() < FANOUT {
                return Err(Error::Inconsistent);
            }
            let Some(child) = v[d[depth + 1]].as_ref() else {
                return Ok(None);
            };
            node = child;
        }
        step();
        let Node::Leaf(v) = node else {
            return Err(Error::Inconsistent);
        };
        if v.len() != FANOUT || v.capacity() < FANOUT {
            return Err(Error::Inconsistent);
        }
        Ok(Some(&v[d[3]]))
    }
    fn cell_mut(&mut self, channel: u16) -> Result<&mut Cell, Error> {
        let d = digits(channel);
        let mut node = self.root[d[0]].as_mut().ok_or(Error::Inconsistent)?;
        for depth in 0..2 {
            step();
            let Node::Branch(v) = node else {
                return Err(Error::Inconsistent);
            };
            if v.len() != FANOUT || v.capacity() < FANOUT {
                return Err(Error::Inconsistent);
            }
            node = v[d[depth + 1]].as_mut().ok_or(Error::Inconsistent)?;
        }
        step();
        let Node::Leaf(v) = node else {
            return Err(Error::Inconsistent);
        };
        if v.len() != FANOUT || v.capacity() < FANOUT {
            return Err(Error::Inconsistent);
        }
        Ok(&mut v[d[3]])
    }
    pub(in super::super) fn heap_bytes(&self) -> usize {
        self.heap
    }
    /// No topology mutation: the exclusive loan prevents reallocation/rebinding
    /// while the queue transaction reads and eventually updates this cell.
    pub(super) fn channel(
        &mut self,
        channel: u16,
        _permit: super::queues::Publication,
    ) -> Result<&mut Cell, Error> {
        self.cell_mut(channel)
    }
}
impl Plan {
    pub(in super::super) fn backing(self) -> usize {
        self.backing
    }
}
impl Prepared {
    pub(in super::super) fn channel(&self) -> u16 {
        self.plan.channel
    }
    pub(in super::super) fn retained(&self) -> usize {
        self.retained
    }
    pub(in super::super) fn validate(&self, receiver: &Locator) -> Result<(), Error> {
        if receiver.plan(self.plan.channel)? != self.plan {
            return Err(Error::Inconsistent);
        }
        Ok(())
    }
    /// Final validation seals an exclusive receiver loan across the enclosing
    /// commit. No caller can replace the locator between this check and apply.
    #[cfg(test)]
    pub(in super::super) fn install(self, receiver: &mut Locator) -> Result<Install<'_>, Error> {
        self.validate(receiver)?;
        Ok(Install {
            ready: self,
            receiver,
        })
    }
    /// Validate before the enclosing commit, then only fixed indexed moves.
    /// Existing pages and their capacity remain paid; retirement R is zero.
    pub(super) fn apply_validated(
        self,
        receiver: &mut Locator,
        newest: usize,
        _permit: super::queues::Publication,
    ) {
        let d = digits(self.plan.channel);
        let mut place = &mut receiver.root[d[0]];
        for depth in 0..if self.plan.missing == 0 {
            0
        } else {
            3 - self.plan.missing
        } {
            let Node::Branch(v) = place.as_mut().expect("validated locator page") else {
                // When no page is missing the final position is already a leaf.
                unreachable!("validated locator branch")
            };
            if depth == 2 {
                unreachable!("leaf is not descended");
            }
            step();
            place = &mut v[d[depth + 1]];
        }
        if self.plan.missing != 0 {
            *place = self.subtree;
        }
        receiver.heap += self.retained;
        receiver
            .cell_mut(self.plan.channel)
            .expect("validated leaf")
            .newest = Some(newest);
    }
}

#[cfg(test)]
pub(in super::super) struct Install<'a> {
    ready: Prepared,
    receiver: &'a mut Locator,
}
#[cfg(test)]
impl Install<'_> {
    pub(in super::super) fn apply(self, newest: usize) {
        self.ready.apply_validated(
            self.receiver,
            newest,
            super::queues::Publication::for_test(),
        );
    }
}

#[cfg(test)]
pub(in super::super) mod tests;
