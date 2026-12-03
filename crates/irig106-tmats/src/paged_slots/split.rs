//! Safe disjoint directory loan. No allocation, self-reference or erased loan.
use super::*;

// A range owns a disjoint mutable slice, not a mutable Vec handle. Its logical
// coverage never includes the selected item or another range.
enum Range<'a, T> {
    Items {
        start: usize,
        values: &'a mut [T],
    },
    Nodes {
        start: usize,
        span: usize,
        height: usize,
        nodes: &'a mut [Node<T>],
    },
}
pub(crate) struct Rest<'a, T> {
    ranges: [Option<Range<'a, T>>; 2 * LEVELS + 2],
    used: usize,
    selected: usize,
    len: &'a usize,
    height: &'a usize,
    heap: &'a usize,
    receiver: *const PagedSlots<T>,
    root: RootId,
}
/// No directory-mutating operation is available until BOTH loans end. The
/// metadata is borrowed from the actual receiver, not a copied stamp that can
/// be compared with itself. Child fields of T may be updated independently.
pub(crate) struct Split<'a, T> {
    pub(crate) target: &'a mut T,
    pub(crate) rest: Rest<'a, T>,
}
impl<T> PagedSlots<T> {
    pub(crate) fn split(&mut self, index: usize, w: &mut Work) -> Result<Split<'_, T>, Error> {
        w.step();
        if index >= self.len {
            return Err(Error::Inconsistent);
        }
        let receiver = std::ptr::from_ref(&*self);
        let root = root_id(&self.root);
        let mut rest = Rest {
            ranges: std::array::from_fn(|_| {
                w.step();
                None
            }),
            used: 0,
            selected: index,
            len: &self.len,
            height: &self.height,
            heap: &self.heap,
            receiver,
            root,
        };
        let target = divide(
            self.root.as_mut().ok_or(Error::Inconsistent)?,
            self.height,
            0,
            index,
            &mut rest,
            w,
        )?;
        Ok(Split { target, rest })
    }
}
fn divide<'a, T>(
    node: &'a mut Node<T>,
    height: usize,
    base: usize,
    index: usize,
    rest: &mut Rest<'a, T>,
    w: &mut Work,
) -> Result<&'a mut T, Error> {
    w.step();
    match node {
        Node::Leaf(v) if height == 0 => {
            if index >= v.len() {
                return Err(Error::Inconsistent);
            }
            let (before, tail) = v.split_at_mut(index);
            let (item, after) = tail.split_first_mut().ok_or(Error::Inconsistent)?;
            rest.push(
                Range::Items {
                    start: base,
                    values: before,
                },
                w,
            );
            rest.push(
                Range::Items {
                    start: base.checked_add(index + 1).ok_or(Error::Overflow)?,
                    values: after,
                },
                w,
            );
            Ok(item)
        }
        Node::Branch(v) if height > 0 => {
            let span = capacity(height - 1).ok_or(Error::Overflow)?;
            let selected = index / span;
            if selected >= v.len() {
                return Err(Error::Inconsistent);
            }
            let (before, tail) = v.split_at_mut(selected);
            let (child, after) = tail.split_first_mut().ok_or(Error::Inconsistent)?;
            rest.push(
                Range::Nodes {
                    start: base,
                    span,
                    height: height - 1,
                    nodes: before,
                },
                w,
            );
            let child_base = base
                .checked_add(selected.checked_mul(span).ok_or(Error::Overflow)?)
                .ok_or(Error::Overflow)?;
            if !after.is_empty() {
                rest.push(
                    Range::Nodes {
                        start: child_base.checked_add(span).ok_or(Error::Overflow)?,
                        span,
                        height: height - 1,
                        nodes: after,
                    },
                    w,
                );
            }
            divide(child, height - 1, child_base, index % span, rest, w)
        }
        _ => Err(Error::Inconsistent),
    }
}
impl<'a, T> Rest<'a, T> {
    fn push(&mut self, range: Range<'a, T>, w: &mut Work) {
        w.step();
        let empty = match &range {
            Range::Items { values, .. } => values.is_empty(),
            Range::Nodes { nodes, .. } => nodes.is_empty(),
        };
        if !empty {
            self.ranges[self.used] = Some(range);
            self.used += 1;
        }
    }
    pub(crate) fn association(&self) -> (*const PagedSlots<T>, RootId, usize, usize, usize) {
        (
            self.receiver,
            self.root,
            *self.len,
            *self.height,
            *self.heap,
        )
    }
    pub(crate) fn get_mut(&mut self, index: usize, w: &mut Work) -> Option<&mut T> {
        w.step();
        if index >= *self.len || index == self.selected {
            return None;
        }
        for range in self.ranges[..self.used].iter_mut().flatten() {
            w.step();
            match range {
                Range::Items { start, values } => {
                    if let Some(offset) = index.checked_sub(*start) {
                        if offset < values.len() {
                            return values.get_mut(offset);
                        }
                    }
                }
                Range::Nodes {
                    start,
                    span,
                    height,
                    nodes,
                } => {
                    if let Some(offset) = index.checked_sub(*start) {
                        if offset / *span < nodes.len() {
                            return descend(&mut nodes[offset / *span], *height, offset % *span, w);
                        }
                    }
                }
            }
        }
        None
    }
}
fn descend<'a, T>(
    mut node: &'a mut Node<T>,
    mut height: usize,
    mut index: usize,
    w: &mut Work,
) -> Option<&'a mut T> {
    loop {
        w.step();
        match node {
            Node::Leaf(v) if height == 0 => return v.get_mut(index),
            Node::Branch(v) if height > 0 => {
                let span = capacity(height - 1)?;
                node = v.get_mut(index / span)?;
                index %= span;
                height -= 1;
            }
            _ => return None,
        }
    }
}
#[cfg(test)]
mod tests;

impl<T> Rest<'_, T> {
    pub(crate) fn get(&self, index: usize, w: &mut Work) -> Option<&T> {
        w.step();
        if index >= *self.len || index == self.selected {
            return None;
        }
        for range in self.ranges[..self.used].iter().flatten() {
            w.step();
            match range {
                Range::Items { start, values } => {
                    if let Some(offset) = index.checked_sub(*start) {
                        if offset < values.len() {
                            return values.get(offset);
                        }
                    }
                }
                Range::Nodes {
                    start,
                    span,
                    height,
                    nodes,
                } => {
                    if let Some(offset) = index.checked_sub(*start) {
                        if let Some(node) = nodes.get(offset / *span) {
                            return read_rest(node, *height, offset % *span, w);
                        }
                    }
                }
            }
        }
        None
    }
}
fn read_rest<'a, T>(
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
                height -= 1
            }
            _ => return None,
        }
    }
}
