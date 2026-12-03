//! Private Copy-metadata batch. Not an adoption API: fallible generation
//! cannot consume a non-Copy caller payload; those move only at apply through
//! the one-item interface. No reservation/commit occurs in this module.
use super::*;

#[allow(clippy::large_enum_variant)] // D1: this prepaid frontier MUST stay inline.
enum Edge<T> {
    Empty,
    // Only the existing rightmost branch can receive these new subtrees.
    Existing([Option<Node<T>>; FANOUT]),
    // New root, missing only its old-root first child until apply.
    Wrap(Vec<Node<T>>),
}
/// Actual fixed control inventory, not an estimate of stack/RSS. At most
/// 16*L boundary nodes, L retained build-page headers and 16 boundary items.
/// Both edge and build frontiers coexist and are included in sizeof(Self).
pub(crate) struct Batch<T> {
    receiver: *const PagedSlots<T>,
    before: (RootId, usize, usize, usize),
    plan: BatchPlan,
    edges: [Edge<T>; LEVELS],
    building: [Option<Vec<Node<T>>>; LEVELS],
    tail: [Option<T>; FANOUT],
    tail_len: usize,
    fresh: Option<Node<T>>,
    retained: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct BatchPlan {
    old_len: usize,
    new_len: usize,
    height: usize,
    planned: usize,
}
impl BatchPlan {
    pub(crate) fn planned_peak(self) -> usize {
        self.planned
    }
}
// Saturation below clips a conceptual node end to a checked real extent;
// counts and allocation/ledger arithmetic always use checked operations.
fn height_for(len: usize, w: &mut Work) -> Result<usize, Error> {
    let mut height = 0;
    let mut pages = ceil_pages(len);
    while pages > 1 {
        w.step();
        pages = ceil_pages(pages);
        height += 1;
    }
    if height >= LEVELS {
        return Err(Error::Overflow);
    }
    Ok(height)
}
impl<T> PagedSlots<T> {
    pub(crate) fn plan_batch(&self, n: usize, w: &mut Work) -> Result<BatchPlan, Error> {
        w.step();
        let new_len = self.len.checked_add(n).ok_or(Error::Overflow)?;
        let (old_l, old_b) = counts(self.len, w).ok_or(Error::Overflow)?;
        let (new_l, new_b) = counts(new_len, w).ok_or(Error::Overflow)?;
        let planned = bytes::<T>((new_l - old_l).checked_mul(FANOUT).ok_or(Error::Overflow)?)
            .and_then(|v| v.checked_add(bytes::<Node<T>>((new_b - old_b).checked_mul(FANOUT)?)?))
            .and_then(|v| v.checked_add(size_of::<Batch<T>>()))
            .ok_or(Error::Overflow)?;
        Ok(BatchPlan {
            old_len: self.len,
            new_len,
            height: height_for(new_len, w)?,
            planned,
        })
    }
    pub(crate) fn prepare_generated(
        &self,
        plan: BatchPlan,
        reservation: &BudgetReservation<'_>,
        w: &mut Work,
        generate: impl FnMut(usize) -> Result<T, Error>,
    ) -> Result<Batch<T>, Error>
    where
        T: Copy,
    {
        self.prepare_generated_with(plan, reservation, w, generate, empty, empty)
    }
    fn prepare_generated_with(
        &self,
        plan: BatchPlan,
        _reservation: &BudgetReservation<'_>,
        w: &mut Work,
        mut generate: impl FnMut(usize) -> Result<T, Error>,
        mut leaf: impl FnMut(usize) -> Result<Vec<T>, Error>,
        mut branch: impl FnMut(usize) -> Result<Vec<Node<T>>, Error>,
    ) -> Result<Batch<T>, Error>
    where
        T: Copy,
    {
        let n = plan
            .new_len
            .checked_sub(plan.old_len)
            .ok_or(Error::Inconsistent)?;
        if plan != self.plan_batch(n, w)? {
            return Err(Error::Inconsistent);
        }
        let mut ready = Batch {
            receiver: self,
            before: self.identity(),
            plan,
            edges: std::array::from_fn(|_| {
                w.step();
                Edge::Empty
            }),
            building: std::array::from_fn(|_| {
                w.step();
                None
            }),
            tail: std::array::from_fn(|_| {
                w.step();
                None
            }),
            tail_len: 0,
            fresh: None,
            retained: 0,
        };
        let mut builder = Builder {
            ready: &mut ready,
            generate: &mut generate,
            leaf: &mut leaf,
            branch: &mut branch,
            w,
        };
        if n != 0 {
            if self.len == 0 {
                builder.ready.fresh = Some(builder.tree(plan.height, 0, plan.new_len)?);
            } else {
                // Grow within the actual old root first, then stage new roots.
                let end = capacity(self.height)
                    .unwrap_or(usize::MAX)
                    .min(plan.new_len);
                builder.existing(
                    self.root.as_ref().ok_or(Error::Inconsistent)?,
                    self.height,
                    0,
                    self.len,
                    end,
                )?;
                for height in self.height + 1..=plan.height {
                    builder.w.step();
                    let span = capacity(height - 1).ok_or(Error::Overflow)?;
                    let end = capacity(height).unwrap_or(usize::MAX).min(plan.new_len);
                    let mut children = builder.new_branch()?;
                    let mut start = span;
                    while start < end {
                        let child_end = start.saturating_add(span).min(end);
                        children.push(builder.tree(height - 1, start, child_end)?);
                        builder.w.step();
                        start = child_end;
                    }
                    builder.ready.edges[height] = Edge::Wrap(children);
                }
            }
        }
        self.heap
            .checked_add(ready.retained)
            .ok_or(Error::Overflow)?;
        ready.validate_receiver(self, w)?;
        Ok(ready)
    }
}
struct Builder<'a, T, G, F, B> {
    ready: &'a mut Batch<T>,
    generate: &'a mut G,
    leaf: &'a mut F,
    branch: &'a mut B,
    w: &'a mut Work,
}
impl<T, G, F, B> Builder<'_, T, G, F, B>
where
    T: Copy,
    G: FnMut(usize) -> Result<T, Error>,
    F: FnMut(usize) -> Result<Vec<T>, Error>,
    B: FnMut(usize) -> Result<Vec<Node<T>>, Error>,
{
    fn new_branch(&mut self) -> Result<Vec<Node<T>>, Error> {
        for _ in 0..FANOUT {
            self.w.step();
        }
        let page = (self.branch)(FANOUT)?;
        if !page.is_empty() || page.capacity() < FANOUT {
            return Err(Error::Inconsistent);
        }
        self.ready.retained = self
            .ready
            .retained
            .checked_add(bytes::<Node<T>>(page.capacity()).ok_or(Error::Overflow)?)
            .ok_or(Error::Overflow)?;
        Ok(page)
    }
    fn tree(&mut self, height: usize, start: usize, end: usize) -> Result<Node<T>, Error> {
        self.w.step();
        if height == 0 {
            for _ in 0..FANOUT {
                self.w.step();
            }
            let mut values = (self.leaf)(FANOUT)?;
            if !values.is_empty() || values.capacity() < FANOUT || end - start > FANOUT {
                return Err(Error::Inconsistent);
            }
            self.ready.retained = self
                .ready
                .retained
                .checked_add(bytes::<T>(values.capacity()).ok_or(Error::Overflow)?)
                .ok_or(Error::Overflow)?;
            for index in start..end {
                self.w.step();
                values.push((self.generate)(index)?);
            }
            Ok(Node::Leaf(values))
        } else {
            // The frontier holds actual new retained pages while children build;
            // no Vec of temporary node headers exists alongside these pages.
            let children = self.new_branch()?;
            assert!(self.ready.building[height].is_none());
            self.ready.building[height] = Some(children);
            let span = capacity(height - 1).ok_or(Error::Overflow)?;
            let mut pos = start;
            while pos < end {
                let next = pos.saturating_add(span).min(end);
                let child = self.tree(height - 1, pos, next)?;
                let children = self.ready.building[height].as_mut().unwrap();
                if children.len() == FANOUT {
                    return Err(Error::Inconsistent);
                }
                children.push(child);
                self.w.step();
                pos = next;
            }
            Ok(Node::Branch(self.ready.building[height].take().unwrap()))
        }
    }
    fn existing(
        &mut self,
        node: &Node<T>,
        height: usize,
        base: usize,
        old_end: usize,
        end: usize,
    ) -> Result<(), Error> {
        self.w.step();
        match node {
            Node::Leaf(values) if height == 0 => {
                if values.len() != old_end - base
                    || values.capacity() < FANOUT
                    || end - base > FANOUT
                {
                    return Err(Error::Inconsistent);
                }
                for index in old_end..end {
                    self.w.step();
                    self.ready.tail[self.ready.tail_len] = Some((self.generate)(index)?);
                    self.ready.tail_len += 1;
                }
            }
            Node::Branch(children) if height > 0 => {
                let span = capacity(height - 1).ok_or(Error::Overflow)?;
                let last = (old_end - 1 - base) / span;
                if children.len() != last + 1 || children.capacity() < FANOUT {
                    return Err(Error::Inconsistent);
                }
                let child_base = base
                    .checked_add(last.checked_mul(span).ok_or(Error::Overflow)?)
                    .ok_or(Error::Overflow)?;
                let child_end = child_base.saturating_add(span).min(end);
                self.existing(&children[last], height - 1, child_base, old_end, child_end)?;
                self.ready.edges[height] = Edge::Existing(std::array::from_fn(|_| {
                    self.w.step();
                    None
                }));
                let mut start = child_end;
                let mut count = 0;
                while start < end {
                    let next = start.saturating_add(span).min(end);
                    let node = self.tree(height - 1, start, next)?;
                    let Edge::Existing(additions) = &mut self.ready.edges[height] else {
                        unreachable!()
                    };
                    additions[count] = Some(node);
                    self.w.step();
                    count += 1;
                    start = next;
                }
            }
            _ => return Err(Error::Inconsistent),
        }
        Ok(())
    }
}
impl<T> Batch<T> {
    pub(crate) fn retained_bytes(&self) -> usize {
        self.retained
    }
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
        if !std::ptr::eq(self.receiver, receiver) || self.before != receiver.identity() {
            return Err(Error::Inconsistent);
        }
        // Construction owns all new pages exclusively. Only the actual old
        // right edge is read; no new/old full-tree traversal on validation.
        for slot in &self.building {
            w.step();
            if slot.is_some() {
                return Err(Error::Inconsistent);
            }
        }
        Ok(())
    }
    pub(crate) fn apply(mut self, receiver: &mut PagedSlots<T>, w: &mut Work) {
        assert!(std::ptr::eq(self.receiver, receiver));
        assert_eq!(self.before, receiver.identity());
        if let Some(root) = self.fresh.take() {
            receiver.root = Some(root);
        } else if self.plan.new_len != self.plan.old_len {
            install(
                receiver.root.as_mut().unwrap(),
                receiver.height,
                &mut self.edges,
                &mut self.tail,
                self.tail_len,
                w,
            );
            for height in receiver.height + 1..=self.plan.height {
                w.step();
                let Edge::Wrap(mut children) =
                    std::mem::replace(&mut self.edges[height], Edge::Empty)
                else {
                    unreachable!("validated wrap")
                };
                // Only NEW child headers shift. The old root moves once.
                for _ in 0..=children.len() {
                    w.step();
                }
                children.insert(0, receiver.root.take().unwrap());
                receiver.root = Some(Node::Branch(children));
            }
        }
        receiver.len = self.plan.new_len;
        receiver.height = self.plan.height;
        receiver.heap += self.retained;
    }
}
fn install<T>(
    node: &mut Node<T>,
    height: usize,
    edges: &mut [Edge<T>; LEVELS],
    tail: &mut [Option<T>; FANOUT],
    tail_len: usize,
    w: &mut Work,
) {
    w.step();
    match node {
        Node::Leaf(values) => {
            for item in tail.iter_mut().take(tail_len) {
                values.push(item.take().unwrap());
                w.step();
            }
        }
        Node::Branch(children) => {
            install(
                children.last_mut().unwrap(),
                height - 1,
                edges,
                tail,
                tail_len,
                w,
            );
            let Edge::Existing(mut additions) = std::mem::replace(&mut edges[height], Edge::Empty)
            else {
                unreachable!("validated edge")
            };
            for item in &mut additions {
                w.step();
                if let Some(node) = item.take() {
                    children.push(node);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests;

impl<T> Batch<T> {
    pub(crate) fn generated(&self, index: usize, w: &mut Work) -> Option<&T> {
        w.step();
        if index < self.plan.old_len || index >= self.plan.new_len {
            return None;
        }
        if let Some(root) = &self.fresh {
            return read(root, self.plan.height, index, w);
        }
        let tail_end = self.plan.old_len.checked_add(self.tail_len)?;
        if index < tail_end {
            return self.tail[index - self.plan.old_len].as_ref();
        }
        for (height, edge) in self.edges.iter().enumerate() {
            w.step();
            match edge {
                Edge::Empty => {}
                Edge::Existing(nodes) => {
                    let span = capacity(height.checked_sub(1)?)?;
                    let base =
                        capacity(height).map_or(0, |width| (self.plan.old_len - 1) / width * width);
                    let first = (self.plan.old_len - 1 - base) / span + 1;
                    let start = base.checked_add(first.checked_mul(span)?)?;
                    if let Some(offset) = index.checked_sub(start) {
                        if let Some(node) = nodes.get(offset / span).and_then(Option::as_ref) {
                            return read(node, height - 1, offset % span, w);
                        }
                    }
                }
                Edge::Wrap(nodes) => {
                    let span = capacity(height.checked_sub(1)?)?;
                    if let Some(offset) = index.checked_sub(span) {
                        if let Some(node) = nodes.get(offset / span) {
                            return read(node, height - 1, offset % span, w);
                        }
                    }
                }
            }
        }
        None
    }
}
fn read<'a, T>(
    mut node: &'a Node<T>,
    mut height: usize,
    mut index: usize,
    w: &mut Work,
) -> Option<&'a T> {
    loop {
        w.step();
        match node {
            Node::Leaf(v) if height == 0 => return v.get(index),
            Node::Branch(v) if height > 0 => {
                let span = capacity(height - 1)?;
                node = v.get(index / span)?;
                index %= span;
                height -= 1;
            }
            _ => return None,
        }
    }
}
