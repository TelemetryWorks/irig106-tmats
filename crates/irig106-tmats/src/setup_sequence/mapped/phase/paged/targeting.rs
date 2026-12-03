//! Prepaid ordered A/Q/S target merge and generation-qualified output.
//! No owner-space scan, allocation, core capture or ledger operation.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Target {
    pub(super) next: Option<usize>,
    pub(super) active: bool,
    pub(super) generic: bool,
    pub(super) changed: bool,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct List {
    pub(super) head: Option<usize>,
    pub(super) tail: Option<usize>,
    pub(super) len: usize,
}
#[derive(Clone, Copy)]
pub(super) struct Cursor {
    next: Option<usize>,
    left: usize,
    previous: Option<usize>,
    tail: Option<usize>,
}
impl List {
    pub(super) fn cursor(self) -> Cursor {
        Cursor {
            next: self.head,
            left: self.len,
            previous: None,
            tail: self.tail,
        }
    }
}
impl Cursor {
    pub(super) fn next_with(
        &mut self,
        mut read: impl FnMut(usize) -> Result<Target, PhaseError>,
    ) -> Result<Option<(usize, Target)>, PhaseError> {
        if self.left == 0 {
            return if self.next.is_none() && self.previous == self.tail {
                Ok(None)
            } else {
                Err(PhaseError::Inconsistent)
            };
        }
        let id = self.next.ok_or(PhaseError::Inconsistent)?;
        if self.previous.is_some_and(|p| p >= id) {
            return Err(PhaseError::Inconsistent);
        }
        let t = read(id)?;
        self.next = t.next;
        self.previous = Some(id);
        self.left -= 1;
        Ok(Some((id, t)))
    }
    pub(super) fn next(
        &mut self,
        owners: &PagedSlots<Owner>,
    ) -> Result<Option<(usize, Target)>, PhaseError> {
        self.next_with(|id| get(owners, id)?.target.ok_or(PhaseError::Inconsistent))
    }
    pub(super) fn split(
        &mut self,
        id: usize,
        current: Option<Target>,
        rest: &Rest<'_, Owner>,
    ) -> Result<Option<(usize, Target)>, PhaseError> {
        self.next_with(|key| {
            if key == id {
                current.ok_or(PhaseError::Inconsistent)
            } else {
                let mut w = Tracked(PageWork::default());
                rest.get(key, &mut w)
                    .and_then(|o| o.target)
                    .ok_or(PhaseError::Inconsistent)
            }
        })
    }
}
pub(super) struct Stage<'a> {
    pub(super) owners: &'a mut PagedSlots<Owner>,
    pub(super) targets: List,
}
pub(super) struct Merge<'a> {
    active: crate::active_index::Iter<'a>,
    a: Option<crate::active_index::Coordinate>,
    qc: retirement::Cursor,
    q: Option<usize>,
    s: Option<usize>,
}
impl<'a> Stage<'a> {
    pub(super) fn new(
        owners: &'a mut PagedSlots<Owner>,
        index: &ActiveIndex,
        run: retirement::Run,
        summary: Option<usize>,
    ) -> Result<Self, PhaseError> {
        index
            .active_count()
            .checked_add(run.len())
            .and_then(|n| n.checked_add(1))
            .ok_or(PhaseError::Capacity)?;
        let mut stage = Self {
            owners,
            targets: List::default(),
        };
        let mut w = Tracked(PageWork::default());
        let mut active = index.iter(&mut w);
        let a = active.next().transpose().map_err(storage)?;
        let mut qc = run.cursor();
        let q = qc.next(stage.owners).map_err(storage)?;
        let mut merge = Merge {
            active,
            a,
            qc,
            q,
            s: summary,
        };
        loop {
            let id = [merge.a.map(|c| c.owner()), merge.q, merge.s]
                .into_iter()
                .flatten()
                .min();
            let Some(id) = id else {
                break;
            };
            let is_active = merge.a.is_some_and(|c| c.owner() == id);
            let changed = merge.q == Some(id);
            let generic = is_active || merge.s == Some(id);
            let owner = get(stage.owners, id)?;
            if owner.target.is_some()
                || owner.staged.is_some()
                || (is_active && owner.membership != merge.a)
            {
                return Err(PhaseError::Inconsistent);
            }
            let previous = stage
                .targets
                .tail
                .map(|key| {
                    get(stage.owners, key)?
                        .target
                        .ok_or(PhaseError::Inconsistent)
                })
                .transpose()?;
            let len = stage
                .targets
                .len
                .checked_add(1)
                .ok_or(PhaseError::Capacity)?;
            get_mut(stage.owners, id)?.target = Some(Target {
                next: None,
                active: is_active,
                generic,
                changed,
            });
            if let Some(tail) = stage.targets.tail {
                let mut t = previous.expect("validated previous target");
                t.next = Some(id);
                get_mut(stage.owners, tail)
                    .expect("validated target tail")
                    .target = Some(t);
            } else {
                stage.targets.head = Some(id);
            }
            stage.targets.tail = Some(id);
            stage.targets.len = len;
            if is_active {
                merge.a = merge.active.next().transpose().map_err(storage)?;
            }
            if changed {
                merge.q = merge.qc.next(stage.owners).map_err(storage)?;
            }
            if merge.s == Some(id) {
                merge.s = None;
            }
        }
        Ok(stage)
    }
}
impl Drop for Stage<'_> {
    fn drop(&mut self) {
        let mut current = self.targets.head;
        for _ in 0..self.targets.len {
            let id = current.expect("owned target scratch");
            let o = get_mut(self.owners, id).expect("owned target owner");
            current = o.target.take().expect("owned target cell").next;
            o.staged = None;
        }
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct OutputCell {
    pub(super) generation: u64,
    pub(super) next: Option<usize>,
    pub(super) generic: bool,
    pub(super) late: bool,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct Output {
    pub(super) generation: u64,
    pub(super) targets: List,
}
impl Output {
    pub(super) fn next_generation(self) -> Result<u64, PhaseError> {
        self.generation
            .checked_add(1)
            .ok_or(PhaseError::SourceOrder)
    }
    pub(super) fn clear(&mut self) -> Result<(), PhaseError> {
        *self = Self {
            generation: self.next_generation()?,
            targets: List::default(),
        };
        Ok(())
    }
    pub(super) fn iter(self, owners: &PagedSlots<Owner>) -> Changes<'_> {
        Changes {
            owners,
            generation: self.generation,
            next: self.targets.head,
            left: self.targets.len,
            previous: None,
            tail: self.targets.tail,
        }
    }
}
pub(super) struct Changes<'a> {
    owners: &'a PagedSlots<Owner>,
    generation: u64,
    next: Option<usize>,
    left: usize,
    previous: Option<usize>,
    tail: Option<usize>,
}
impl Iterator for Changes<'_> {
    type Item = (usize, Option<SetupStreamEvent>, bool);
    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            assert!(self.next.is_none() && self.previous == self.tail);
            return None;
        }
        let id = self.next.expect("published output link");
        let o = get(self.owners, id).expect("published output owner");
        assert_eq!(o.output.generation, self.generation);
        assert!(self.previous.is_none_or(|p| p < id));
        self.next = o.output.next;
        self.left -= 1;
        self.previous = Some(id);
        Some((
            id,
            if o.output.generic { o.event } else { None },
            o.output.late,
        ))
    }
}
impl std::iter::FusedIterator for Changes<'_> {}
