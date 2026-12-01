//! Logical TEST MODEL for the R2d-b1 contract. Vec growth/snapshots are NOT the
//! proposed paged implementation, source authority or work/allocation evidence.
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Coordinate {
    pub(crate) slot: usize,
    pub(crate) owner: usize,
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Slot {
    owner: Option<usize>,
    prev: Option<usize>,
    next: Option<usize>,
    free_next: Option<usize>,
    staged: Option<bool>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Model {
    slots: Vec<Slot>,
    head: Option<usize>,
    tail: Option<usize>,
    free: Option<usize>,
    live: usize,
    next_owner: usize,
    maximum: usize,
}
impl Default for Model {
    fn default() -> Self {
        Self::with_limit(usize::MAX)
    }
}
impl Model {
    pub(crate) fn with_limit(maximum: usize) -> Self {
        Self {
            slots: Vec::new(),
            head: None,
            tail: None,
            free: None,
            live: 0,
            next_owner: 0,
            maximum,
        }
    }
    pub(crate) fn slot_count(&self) -> usize {
        self.slots.len()
    }
    pub(crate) fn has_free(&self) -> bool {
        self.free.is_some()
    }
    pub(crate) fn active(&self) -> Vec<Coordinate> {
        self.live_slots()
            .into_iter()
            .map(|slot| Coordinate {
                slot,
                owner: self.slots[slot].owner.unwrap(),
            })
            .collect()
    }
    pub(crate) fn plan_append(&self) -> Result<Coordinate, ()> {
        self.next_owner.checked_add(1).ok_or(())?;
        if self.free.is_none() && self.slots.len() == self.maximum {
            return Err(());
        }
        Ok(Coordinate {
            slot: self.free.unwrap_or(self.slots.len()),
            owner: self.next_owner,
        })
    }
    pub(crate) fn try_append(&mut self) -> Result<Coordinate, ()> {
        let planned = self.plan_append()?;
        let owner = self.next_owner;
        self.next_owner = self.next_owner.checked_add(1).unwrap();
        let slot = if let Some(i) = self.free {
            assert!(self.slots[i].owner.is_none());
            self.free = self.slots[i].free_next;
            i
        } else {
            self.slots.push(Slot::default());
            self.slots.len() - 1
        };
        self.slots[slot] = Slot {
            owner: Some(owner),
            prev: self.tail,
            ..Slot::default()
        };
        if let Some(tail) = self.tail {
            self.slots[tail].next = Some(slot);
        } else {
            self.head = Some(slot);
        }
        self.tail = Some(slot);
        self.live += 1;
        let actual = Coordinate { slot, owner };
        assert_eq!(actual, planned);
        Ok(actual)
    }
    pub(crate) fn append(&mut self) -> Coordinate {
        self.try_append().unwrap()
    }
    // Physical coordinates only, not a record/source identity check.
    fn current(&self, key: Coordinate) -> bool {
        self.slots
            .get(key.slot)
            .is_some_and(|s| s.owner == Some(key.owner))
    }
    fn live_slots(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut next = self.head;
        while let Some(i) = next {
            assert!(out.len() < self.slots.len());
            assert!(i < self.slots.len());
            out.push(i);
            next = self.slots[i].next;
        }
        out
    }
    pub(crate) fn batch(
        &mut self,
        mut select: impl FnMut(usize) -> Result<bool, ()>,
    ) -> Result<(), ()> {
        let live = self.live_slots();
        for &i in &live {
            match select(self.slots[i].owner.unwrap()) {
                Ok(value) => self.slots[i].staged = Some(value),
                Err(()) => {
                    for &j in &live {
                        self.slots[j].staged = None;
                    }
                    return Err(());
                }
            }
        }
        let mut head = None;
        let mut tail: Option<usize> = None;
        let mut survivors = 0;
        let mut cursor = self.head;
        let mut remaining = live.len();
        while let Some(i) = cursor {
            assert!(remaining > 0);
            remaining -= 1;
            let old = self.slots[i].clone();
            // Preserve the original traversal link BEFORE either rewrite.
            cursor = old.next;
            if old.staged.unwrap() {
                self.slots[i] = Slot {
                    free_next: self.free,
                    ..Slot::default()
                };
                self.free = Some(i);
            } else {
                self.slots[i] = Slot {
                    owner: old.owner,
                    prev: tail,
                    ..Slot::default()
                };
                if let Some(last) = tail {
                    self.slots[last].next = Some(i);
                } else {
                    head = Some(i);
                }
                tail = Some(i);
                survivors += 1;
            }
        }
        assert_eq!(remaining, 0);
        self.head = head;
        self.tail = tail;
        self.live = survivors;
        Ok(())
    }
    pub(crate) fn assert_partition(&self, expected: &BTreeSet<usize>) {
        let live = self.live_slots();
        let mut seen = BTreeSet::new();
        let mut owners = Vec::new();
        let mut prev = None;
        assert_eq!(live.len(), self.live);
        for i in live {
            assert!(seen.insert(i));
            let s = &self.slots[i];
            let owner = s.owner.unwrap();
            assert!(owner < self.next_owner);
            owners.push(owner);
            assert_eq!(s.prev, prev);
            assert!(s.free_next.is_none());
            assert!(s.staged.is_none());
            prev = Some(i);
        }
        assert_eq!(prev, self.tail);
        assert_eq!(owners, expected.iter().copied().collect::<Vec<_>>());
        let mut free = self.free;
        while let Some(i) = free {
            assert!(i < self.slots.len());
            assert!(seen.insert(i));
            let s = &self.slots[i];
            assert!(s.owner.is_none());
            assert!(s.prev.is_none());
            assert!(s.next.is_none());
            assert!(s.staged.is_none());
            free = s.free_next;
        }
        assert_eq!(seen.len(), self.slots.len());
    }
}
#[derive(Clone, Copy)]
enum Action {
    Append,
    RemoveOdd,
    RemoveEven,
    RemoveAll,
    FailLast,
    RefuseAppend,
}
fn run_trace(trace: &[Action]) {
    let mut model = Model::default();
    let mut expected = BTreeSet::new();
    let mut next = 0;
    for action in trace {
        match action {
            Action::Append => {
                let old_slots = model.slot_count();
                let free = model.has_free();
                assert_eq!(model.append().owner, next);
                if free {
                    assert_eq!(
                        model.slot_count(),
                        old_slots,
                        "free slots must be reused first"
                    );
                }
                expected.insert(next);
                next += 1;
            }
            Action::RemoveOdd => {
                model.batch(|n| Ok(n % 2 == 1)).unwrap();
                expected.retain(|n| n % 2 == 0);
            }
            Action::RemoveEven => {
                model.batch(|n| Ok(n % 2 == 0)).unwrap();
                expected.retain(|n| n % 2 == 1);
            }
            Action::RemoveAll => {
                model.batch(|_| Ok(true)).unwrap();
                expected.clear();
            }
            Action::RefuseAppend => {
                let before = model.clone();
                let planned = model.plan_append().unwrap();
                assert_eq!(planned.owner, next);
                // Refusal after the choice, BEFORE admission/publication.
                assert_eq!(model, before);
            }
            Action::FailLast => {
                let before = model.clone();
                let len = expected.len();
                let mut calls = 0;
                let result = model.batch(|_| {
                    calls += 1;
                    if calls == len { Err(()) } else { Ok(true) }
                });
                assert_eq!(result.is_err(), len != 0);
                assert_eq!(model, before);
            }
        }
        model.assert_partition(&expected);
        assert_eq!(model.next_owner, next);
    }
}
#[test]
fn logical_index_exhaustive_short_traces_preserve_partition_order_and_rollback() {
    fn visit(trace: &mut Vec<Action>, remaining: usize) {
        run_trace(trace);
        if remaining == 0 {
            return;
        }
        for action in [
            Action::Append,
            Action::RemoveOdd,
            Action::RemoveEven,
            Action::RemoveAll,
            Action::FailLast,
            Action::RefuseAppend,
        ] {
            trace.push(action);
            visit(trace, remaining - 1);
            trace.pop();
        }
    }
    visit(&mut Vec::new(), 6);
}
#[test]
fn reused_slot_appends_at_live_tail_and_old_coordinate_does_not_resolve() {
    let mut model = Model::default();
    let first = model.append();
    let old = model.append();
    let third = model.append();
    model.batch(|n| Ok(n == old.owner)).unwrap();
    let new = model.append();
    assert_eq!(new.slot, old.slot);
    assert_ne!(new.owner, old.owner);
    assert!(model.current(first));
    assert!(model.current(third));
    assert!(model.current(new));
    assert!(!model.current(old));
    model.assert_partition(&BTreeSet::from([0, 2, 3]));
}
#[test]
fn last_target_failure_clears_every_staged_action_without_changing_links_or_free_head() {
    let mut model = Model::default();
    for _ in 0..5 {
        model.append();
    }
    model.batch(|n| Ok(n == 1)).unwrap();
    let before = model.clone();
    let mut calls = 0;
    assert!(
        model
            .batch(|_| {
                calls += 1;
                if calls == 4 { Err(()) } else { Ok(true) }
            })
            .is_err()
    );
    assert_eq!(model, before);
    model.assert_partition(&BTreeSet::from([0, 2, 3, 4]));
    model.batch(|n| Ok(n == 0 || n == 3)).unwrap();
    model.assert_partition(&BTreeSet::from([2, 4]));
    model.append();
    model.assert_partition(&BTreeSet::from([2, 4, 5]));
}

#[test]
fn every_subset_and_full_capacity_preserve_reuse_and_failed_admission_snapshots() {
    for count in 0..=8 {
        let mut base = Model::with_limit(count);
        for _ in 0..count {
            base.append();
        }
        let before = base.clone();
        assert!(base.plan_append().is_err());
        assert_eq!(base, before);
        assert!(base.try_append().is_err());
        assert_eq!(base, before);
        let live = base.active();
        for mask in 0..(1usize << count) {
            let mut model = base.clone();
            let selected: BTreeSet<_> = live
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, c)| c.owner)
                .collect();
            model.batch(|n| Ok(selected.contains(&n))).unwrap();
            let mut expected: BTreeSet<_> = (0..count).filter(|n| !selected.contains(n)).collect();
            model.assert_partition(&expected);
            let before = model.clone();
            let planned = model.plan_append();
            assert_eq!(model, before);
            if mask == 0 {
                assert!(planned.is_err());
            } else {
                assert!(planned.is_ok());
                let old_slots = model.slot_count();
                let coordinate = model.append();
                assert_eq!(model.slot_count(), old_slots);
                expected.insert(coordinate.owner);
                model.assert_partition(&expected);
            }
        }
    }
}
