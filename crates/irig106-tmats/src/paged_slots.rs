//! Private one-item paged insertion; no source/record proof or standalone owner admission.
use crate::budget::BudgetReservation;
use std::{collections::TryReserveError, mem::size_of};
const FANOUT: usize = 16;
const LEVELS: usize = usize::BITS as usize / 4 + 1;
#[derive(Debug)]
pub(crate) enum Error {
    Overflow,
    Allocation(TryReserveError),
    Inconsistent,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Overflow => f.write_str("paged-slot arithmetic overflow"),
            Self::Allocation(e) => write!(f, "paged-slot allocation: {e}"),
            Self::Inconsistent => f.write_str("inconsistent paged-slot staging"),
        }
    }
}
#[derive(Default)]
pub(crate) struct Work {
    #[cfg(test)]
    pub(crate) steps: usize,
}
impl Work {
    pub(crate) fn step(&mut self) {
        #[cfg(test)]
        {
            self.steps += 1;
        }
    }
}
enum Node<T> {
    Leaf(Vec<T>),
    Branch(Vec<Node<T>>),
}
pub(crate) struct PagedSlots<T> {
    root: Option<Node<T>>,
    len: usize,
    height: usize,
    heap: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Plan {
    old_len: usize,
    leaf: bool,
    branches: usize,
    planned: usize,
}
impl Plan {
    pub(crate) fn planned_peak(self) -> usize {
        self.planned
    }
}
pub(crate) type ScalarIdentity = (Option<(bool, usize, usize, usize)>, usize, usize, usize);
pub(crate) type RootId = Option<(bool, *const (), usize, usize)>;
fn root_id<T>(root: &Option<Node<T>>) -> RootId {
    root.as_ref().map(|node| match node {
        Node::Leaf(v) => (false, v.as_ptr().cast(), v.len(), v.capacity()),
        Node::Branch(v) => (true, v.as_ptr().cast(), v.len(), v.capacity()),
    })
}
pub(crate) struct Prepared<T> {
    root_id: RootId,
    height: usize,
    old_heap: usize,
    receiver: *const PagedSlots<T>,
    plan: Plan,
    leaf: Option<Vec<T>>,
    branches: [Option<Vec<Node<T>>>; LEVELS],
    retained: usize,
}
fn bytes<T>(n: usize) -> Option<usize> {
    n.checked_mul(size_of::<T>())
}
fn ceil_pages(n: usize) -> usize {
    n / FANOUT + usize::from(n % FANOUT != 0)
}
fn counts(len: usize, w: &mut Work) -> Option<(usize, usize)> {
    let leaves = ceil_pages(len);
    let mut n = leaves;
    let mut branches = 0usize;
    while n > 1 {
        w.step();
        n = ceil_pages(n);
        branches = branches.checked_add(n)?;
    }
    Some((leaves, branches))
}
fn capacity(height: usize) -> Option<usize> {
    FANOUT.checked_pow(u32::try_from(height.checked_add(1)?).ok()?)
}
fn empty<T>(n: usize) -> Result<Vec<T>, Error> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(Error::Allocation)?;
    Ok(v)
}
impl<T> PagedSlots<T> {
    pub(crate) fn new() -> Self {
        Self {
            root: None,
            len: 0,
            height: 0,
            heap: 0,
        }
    }
    pub(crate) fn len(&self) -> usize {
        self.len
    }
    pub(crate) fn heap_bytes(&self) -> usize {
        self.heap
    }
    pub(crate) fn plan_append(&self, w: &mut Work) -> Result<Plan, Error> {
        w.step();
        let new = self.len.checked_add(1).ok_or(Error::Overflow)?;
        let (old_l, old_b) = counts(self.len, w).ok_or(Error::Overflow)?;
        let (new_l, new_b) = counts(new, w).ok_or(Error::Overflow)?;
        let leaves = new_l.checked_sub(old_l).ok_or(Error::Inconsistent)?;
        let branches = new_b.checked_sub(old_b).ok_or(Error::Inconsistent)?;
        if leaves > 1 || branches > LEVELS {
            return Err(Error::Inconsistent);
        }
        let planned = bytes::<T>(leaves.checked_mul(FANOUT).ok_or(Error::Overflow)?)
            .and_then(|n| n.checked_add(bytes::<Node<T>>(branches.checked_mul(FANOUT)?)?))
            .and_then(|n| n.checked_add(size_of::<Prepared<T>>()))
            .ok_or(Error::Overflow)?;
        Ok(Plan {
            old_len: self.len,
            leaf: leaves == 1,
            branches,
            planned,
        })
    }
    /// Backing only; the enclosing ready replaces the raw Prepared header.
    /// Check against this actual receiver before composing aggregate storage.
    pub(crate) fn planned_backing(&self, plan: Plan, w: &mut Work) -> Result<usize, Error> {
        if plan != self.plan_append(w)? {
            return Err(Error::Inconsistent);
        }
        plan.planned
            .checked_sub(size_of::<Prepared<T>>())
            .ok_or(Error::Inconsistent)
    }
    /// Requires the enclosing full-peak reservation, never makes a nested debit.
    pub(crate) fn prepare(
        &self,
        plan: Plan,
        reservation: &BudgetReservation<'_>,
        w: &mut Work,
    ) -> Result<Prepared<T>, Error> {
        self.prepare_with(plan, reservation, w, empty, empty)
    }
    fn prepare_with(
        &self,
        plan: Plan,
        _reservation: &BudgetReservation<'_>,
        w: &mut Work,
        build_leaf: impl FnOnce(usize) -> Result<Vec<T>, Error>,
        mut build_branch: impl FnMut(usize) -> Result<Vec<Node<T>>, Error>,
    ) -> Result<Prepared<T>, Error> {
        let expected = self.plan_append(w)?;
        if plan.old_len != self.len
            || plan.leaf != expected.leaf
            || plan.branches != expected.branches
            || plan.planned != expected.planned
        {
            return Err(Error::Inconsistent);
        }
        let leaf = if plan.leaf {
            w.step();
            Some(build_leaf(FANOUT)?)
        } else {
            None
        };
        let mut branches = std::array::from_fn(|_| {
            w.step();
            None
        });
        let mut retained = leaf
            .as_ref()
            .map(|v| bytes::<T>(v.capacity()))
            .unwrap_or(Some(0))
            .ok_or(Error::Overflow)?;
        for slot in branches.iter_mut().take(plan.branches) {
            w.step();
            let page = build_branch(FANOUT)?;
            retained = retained
                .checked_add(bytes::<Node<T>>(page.capacity()).ok_or(Error::Overflow)?)
                .ok_or(Error::Overflow)?;
            *slot = Some(page);
        }
        self.heap.checked_add(retained).ok_or(Error::Overflow)?;
        let ready = Prepared {
            root_id: root_id(&self.root),
            height: self.height,
            old_heap: self.heap,
            receiver: self,
            plan,
            leaf,
            branches,
            retained,
        };
        ready.validate_receiver(self, w)?;
        Ok(ready)
    }
    pub(crate) fn identity(&self) -> (RootId, usize, usize, usize) {
        (root_id(&self.root), self.len, self.height, self.heap)
    }
    // Ephemeral staging equality only, never a portable owner/revision ID.
    pub(crate) fn scalar_identity(&self) -> ScalarIdentity {
        let (root, len, height, heap) = self.identity();
        (
            root.map(|(branch, ptr, len, cap)| (branch, ptr.addr(), len, cap)),
            len,
            height,
            heap,
        )
    }
    #[cfg(test)]
    pub(crate) fn prepare_with_capacities_for_test(
        &self,
        plan: Plan,
        reservation: &BudgetReservation<'_>,
        w: &mut Work,
        leaf: usize,
        branch: usize,
    ) -> Result<Prepared<T>, Error> {
        self.prepare_with(plan, reservation, w, |_| empty(leaf), |_| empty(branch))
    }
    #[cfg(test)]
    pub(crate) fn prepare_nonempty_for_test(
        &self,
        plan: Plan,
        reservation: &BudgetReservation<'_>,
        w: &mut Work,
        leaf: bool,
    ) -> Result<Prepared<T>, Error>
    where
        T: Default,
    {
        self.prepare_with(
            plan,
            reservation,
            w,
            |n| {
                let mut v = empty(n)?;
                if leaf {
                    v.push(T::default());
                }
                Ok(v)
            },
            |n| {
                let mut v = empty(n)?;
                if !leaf {
                    v.push(Node::Leaf(Vec::new()));
                }
                Ok(v)
            },
        )
    }
    pub(crate) fn get(&self, index: usize) -> Option<&T> {
        self.get_counted(index, &mut Work::default())
    }
    pub(crate) fn get_counted(&self, index: usize, w: &mut Work) -> Option<&T> {
        w.step();
        if index >= self.len {
            return None;
        }
        let mut node = self.root.as_ref()?;
        let mut height = self.height;
        let mut index = index;
        loop {
            w.step();
            match node {
                Node::Leaf(v) => return v.get(index),
                Node::Branch(v) => {
                    let span = capacity(height.checked_sub(1)?)?;
                    node = v.get(index / span)?;
                    index %= span;
                    height -= 1;
                }
            }
        }
    }
    pub(crate) fn get_mut_counted(&mut self, index: usize, w: &mut Work) -> Option<&mut T> {
        w.step();
        if index >= self.len {
            return None;
        }
        let mut node = self.root.as_mut()?;
        let mut height = self.height;
        let mut index = index;
        loop {
            w.step();
            match node {
                Node::Leaf(v) => return v.get_mut(index),
                Node::Branch(v) => {
                    let span = capacity(height.checked_sub(1)?)?;
                    node = v.get_mut(index / span)?;
                    index %= span;
                    height -= 1;
                }
            }
        }
    }
}
impl<T> Prepared<T> {
    pub(crate) fn retained_bytes(&self) -> usize {
        self.retained
    }
    // Fixed inline frontier only: no heap staging lists survive into commit.
    pub(crate) fn actual_peak(&self) -> Result<usize, Error> {
        self.retained
            .checked_add(size_of::<Self>())
            .ok_or(Error::Overflow)
    }
    pub(crate) fn validate_receiver(
        &self,
        receiver: &PagedSlots<T>,
        w: &mut Work,
    ) -> Result<(), Error> {
        w.step();
        if !std::ptr::eq(self.receiver, receiver)
            || receiver.len != self.plan.old_len
            || root_id(&receiver.root) != self.root_id
            || receiver.height != self.height
            || receiver.heap != self.old_heap
        {
            return Err(Error::Inconsistent);
        }
        if self.leaf.is_some() != self.plan.leaf {
            return Err(Error::Inconsistent);
        }
        if let Some(v) = &self.leaf {
            w.step();
            if !v.is_empty() || v.capacity() < FANOUT {
                return Err(Error::Inconsistent);
            }
        }
        for (i, page) in self.branches.iter().enumerate() {
            w.step();
            match page {
                Some(v) if i < self.plan.branches && v.is_empty() && v.capacity() >= FANOUT => {}
                None if i >= self.plan.branches => {}
                _ => return Err(Error::Inconsistent),
            }
        }
        Ok(())
    }
    /// Only after final validation and enclosing commit, within one exclusive
    /// operation. Private shape assertions are invariants, not fallible recovery.
    pub(crate) fn apply(mut self, receiver: &mut PagedSlots<T>, value: T, w: &mut Work) {
        assert!(std::ptr::eq(self.receiver, receiver));
        assert_eq!(receiver.len, self.plan.old_len);
        let mut used = 0;
        if receiver.root.is_none() {
            receiver.root = Some(Node::Leaf(self.leaf.take().expect("preplanned leaf")));
        } else if capacity(receiver.height) == Some(receiver.len) {
            let mut children = self.branches[used].take().expect("preplanned root");
            used += 1;
            w.step();
            children.push(receiver.root.take().unwrap());
            receiver.root = Some(Node::Branch(children));
            receiver.height += 1;
        }
        insert(
            receiver.root.as_mut().unwrap(),
            receiver.height,
            receiver.len,
            value,
            &mut self.leaf,
            &mut self.branches,
            &mut used,
            w,
        );
        assert!(self.leaf.is_none());
        for branch in &self.branches {
            w.step();
            assert!(branch.is_none());
        }
        receiver.len += 1;
        receiver.heap += self.retained;
    }
}
fn chain<T>(
    height: usize,
    leaf: &mut Option<Vec<T>>,
    branches: &mut [Option<Vec<Node<T>>>; LEVELS],
    used: &mut usize,
    w: &mut Work,
) -> Node<T> {
    w.step();
    if height == 0 {
        Node::Leaf(leaf.take().expect("preplanned leaf"))
    } else {
        let mut children = branches[*used].take().expect("preplanned branch");
        *used += 1;
        children.push(chain(height - 1, leaf, branches, used, w));
        Node::Branch(children)
    }
}
#[allow(clippy::too_many_arguments)]
fn insert<T>(
    node: &mut Node<T>,
    height: usize,
    index: usize,
    value: T,
    leaf: &mut Option<Vec<T>>,
    branches: &mut [Option<Vec<Node<T>>>; LEVELS],
    used: &mut usize,
    w: &mut Work,
) {
    w.step();
    match node {
        Node::Leaf(values) => {
            assert_eq!(values.len(), index);
            assert!(values.len() < FANOUT);
            values.push(value);
        }
        Node::Branch(children) => {
            let span = capacity(height - 1).expect("child span fits index width");
            let child = index / span;
            if child == children.len() {
                assert!(children.len() < FANOUT);
                children.push(chain(height - 1, leaf, branches, used, w));
            }
            insert(
                &mut children[child],
                height - 1,
                index % span,
                value,
                leaf,
                branches,
                used,
                w,
            );
        }
    }
}
#[cfg(test)]
pub(crate) mod tests;

pub(crate) mod batch;
pub(crate) mod split;
