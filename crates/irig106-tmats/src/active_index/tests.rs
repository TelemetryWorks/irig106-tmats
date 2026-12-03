use super::*;
use crate::{
    paged_slots::tests::{expected_plan, inventory as page_inventory},
    producer_index_design_tests::Model,
};
use std::{
    collections::BTreeSet,
    panic::{AssertUnwindSafe, catch_unwind},
};
const L: usize = usize::BITS as usize / 4 + 1;
fn fixture(maximum: usize) -> (ActiveIndex, ManagedBudget) {
    let mut b = ManagedBudget::new(1 << 28);
    let index = ActiveIndex::admit(maximum, &mut b).unwrap();
    (index, b)
}
pub(crate) fn inventory(index: &ActiveIndex) -> usize {
    size_of::<ActiveIndex>() + size_of::<Batch<'_>>() + page_inventory(&index.slots)
        - size_of::<PagedSlots<Slot>>()
}
fn snapshot(index: &ActiveIndex) -> (Snapshot, Vec<Slot>) {
    (
        index.snapshot(),
        (0..index.slot_count())
            .map(|i| *index.slots.get(i).unwrap())
            .collect(),
    )
}
pub(crate) fn snapshot_text(index: &ActiveIndex) -> String {
    format!("{:?}", snapshot(index))
}
pub(crate) fn planned(index: &ActiveIndex) -> usize {
    size_of::<Prepared>()
        + if index.free.is_some() {
            0
        } else {
            expected_plan::<Slot>(index.slot_count()) - size_of::<PageReady<Slot>>()
        }
}
fn append(
    index: &mut ActiveIndex,
    b: &mut ManagedBudget,
    w: &mut Work,
) -> Result<Coordinate, Error> {
    let plan = index.plan_append(w)?;
    assert_eq!(plan.planned_peak(), planned(index));
    let r = b.reserve(plan.planned_peak()).map_err(Error::Budget)?;
    let ready = index.prepare(plan, &r, w)?;
    r.check_actual(ready.actual_peak()?)
        .map_err(Error::Budget)?;
    ready.validate_receiver(index, w)?;
    r.commit(ready.retained_bytes()).map_err(Error::Budget)?;
    Ok(ready.apply(index, w))
}
fn remove(
    index: &mut ActiveIndex,
    b: &mut ManagedBudget,
    w: &mut Work,
    select: impl FnMut(Coordinate) -> Result<bool, Error>,
) -> Result<(), Error> {
    let mut ready = index.batch(w, select)?;
    ready.validate()?;
    b.reserve(0)
        .map_err(Error::Budget)?
        .commit(0)
        .map_err(Error::Budget)?;
    ready.apply();
    Ok(())
}
fn compare(index: &ActiveIndex, model: &Model, b: &ManagedBudget) {
    let expected = model.active();
    let wanted: BTreeSet<_> = expected.iter().map(|k| k.owner).collect();
    model.assert_partition(&wanted);
    let got = index
        .iter(&mut Work::default())
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        got.iter()
            .map(|c| (c.slot(), c.owner()))
            .collect::<Vec<_>>(),
        expected
            .iter()
            .map(|c| (c.slot, c.owner))
            .collect::<Vec<_>>()
    );
    assert_eq!(index.active_count(), expected.len());
    assert_eq!(index.slot_count(), model.slot_count());
    assert_eq!(index.free.is_some(), model.has_free());
    let mut seen = BTreeSet::new();
    let mut previous = None;
    for k in got {
        assert!(seen.insert(k.slot));
        let slot = index.slots.get(k.slot).unwrap();
        assert_eq!(slot.prev, previous);
        assert!(slot.free_next.is_none());
        assert!(slot.staged.is_none());
        assert!(index.current(k, &mut Work::default()));
        previous = Some(k.slot);
    }
    assert_eq!(previous, index.tail);
    let mut cursor = index.free;
    while let Some(i) = cursor {
        assert!(seen.insert(i));
        let slot = index.slots.get(i).unwrap();
        assert!(slot.owner.is_none());
        assert!(slot.prev.is_none() && slot.next.is_none() && slot.staged.is_none());
        cursor = slot.free_next;
    }
    assert_eq!(seen.len(), index.slot_count());
    assert_eq!(index.managed_bytes(), Some(inventory(index)));
    assert_eq!(b.charged(), inventory(index));
}
#[derive(Clone, Copy)]
enum Action {
    Append,
    RefuseAppend,
    Odd,
    Even,
    All,
    FailLast,
}
fn trace(actions: &[Action], maximum: usize) {
    let (mut index, mut b) = fixture(maximum);
    let mut model = Model::with_limit(maximum);
    let mut w = Work::default();
    let mut history = Vec::new();
    for action in actions {
        match action {
            Action::Append => {
                let slots = index.slot_count();
                let free = model.has_free();
                let old = snapshot(&index);
                let charged = b.charged();
                match model.try_append() {
                    Ok(k) => {
                        let actual = append(&mut index, &mut b, &mut w).unwrap();
                        assert_eq!((actual.slot, actual.owner), (k.slot, k.owner));
                        history.push(actual);
                        if free {
                            assert_eq!(index.slot_count(), slots, "must reuse free before growing");
                        }
                    }
                    Err(()) => {
                        assert!(matches!(
                            append(&mut index, &mut b, &mut w),
                            Err(Error::Full)
                        ));
                        assert_eq!(snapshot(&index), old);
                        assert_eq!(b.charged(), charged);
                    }
                }
            }
            Action::RefuseAppend => {
                let old = snapshot(&index);
                let before_model = model.clone();
                let charged = b.charged();
                let limit = b.limit();
                match model.plan_append() {
                    Ok(k) => {
                        let plan = index.plan_append(&mut w).unwrap();
                        assert_eq!((plan.key.slot, plan.key.owner), (k.slot, k.owner));
                        b.try_set_limit(charged + plan.planned_peak() - 1).unwrap();
                        assert!(matches!(
                            append(&mut index, &mut b, &mut w),
                            Err(Error::Budget(_))
                        ));
                        b.try_set_limit(limit).unwrap();
                    }
                    Err(()) => assert!(matches!(index.plan_append(&mut w), Err(Error::Full))),
                }
                assert_eq!(snapshot(&index), old);
                assert_eq!(model, before_model);
                assert_eq!(b.charged(), charged);
            }
            Action::Odd | Action::Even | Action::All => {
                let choose = |n: usize| match action {
                    Action::Odd => n % 2 == 1,
                    Action::Even => n % 2 == 0,
                    _ => true,
                };
                model.batch(|n| Ok(choose(n))).unwrap();
                remove(&mut index, &mut b, &mut w, |k| Ok(choose(k.owner))).unwrap();
            }
            Action::FailLast => {
                let old = snapshot(&index);
                let charged = b.charged();
                let count = index.active_count();
                let mut n = 0;
                let result = remove(&mut index, &mut b, &mut w, |_| {
                    n += 1;
                    if n == count {
                        Err(Error::Inconsistent)
                    } else {
                        Ok(true)
                    }
                });
                assert_eq!(result.is_err(), count != 0);
                assert_eq!(snapshot(&index), old);
                assert_eq!(b.charged(), charged);
            }
        }
        compare(&index, &model, &b);
        let active = model.active();
        for key in &history {
            assert_eq!(
                index.current(*key, &mut w),
                active
                    .iter()
                    .any(|k| (k.slot, k.owner) == (key.slot, key.owner))
            );
        }
    }
}
#[test]
fn real_paged_index_matches_extended_oracle_over_short_traces_and_fixed_maxima() {
    fn visit(path: &mut Vec<Action>, depth: usize) {
        for cap in [3, usize::MAX] {
            trace(path, cap);
        }
        if depth == 0 {
            return;
        }
        for a in [
            Action::Append,
            Action::RefuseAppend,
            Action::Odd,
            Action::Even,
            Action::All,
            Action::FailLast,
        ] {
            path.push(a);
            visit(path, depth - 1);
            path.pop();
        }
    }
    visit(&mut Vec::new(), 4);
}
#[test]
fn every_small_subset_preserves_order_reuses_free_slots_and_obeys_the_logical_maximum() {
    for count in 0..=8 {
        for mask in 0..(1usize << count) {
            let (mut index, mut b) = fixture(count);
            let mut model = Model::with_limit(count);
            let mut w = Work::default();
            for _ in 0..count {
                append(&mut index, &mut b, &mut w).unwrap();
                model.append();
            }
            let old = snapshot(&index);
            assert!(matches!(index.plan_append(&mut w), Err(Error::Full)));
            assert_eq!(snapshot(&index), old);
            let active = model.active();
            let selected: BTreeSet<_> = active
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, k)| k.owner)
                .collect();
            model.batch(|n| Ok(selected.contains(&n))).unwrap();
            remove(&mut index, &mut b, &mut w, |k| {
                Ok(selected.contains(&k.owner))
            })
            .unwrap();
            compare(&index, &model, &b);
            let old_slots = index.slot_count();
            if mask != 0 {
                let expected = model.append();
                let got = append(&mut index, &mut b, &mut w).unwrap();
                assert_eq!((got.slot, got.owner), (expected.slot, expected.owner));
                assert_eq!(index.slot_count(), old_slots);
                compare(&index, &model, &b);
            }
        }
    }
}
#[test]
fn actual_page_plans_moves_and_mutable_walks_are_bounded_across_four_radix_levels() {
    let (mut index, mut b) = fixture(usize::MAX);
    let mut w = Work::default();
    for i in 0..65_537 {
        let ptr = index.slots.get(0).map(std::ptr::from_ref);
        let before = w.steps;
        let key = append(&mut index, &mut b, &mut w).unwrap();
        assert_eq!(key, Coordinate { slot: i, owner: i });
        assert!(
            w.steps - before <= 256 * L,
            "unbounded real append at {i}: {}",
            w.steps - before
        );
        if let Some(ptr) = ptr {
            assert_eq!(index.slots.get(0).map(std::ptr::from_ref), Some(ptr));
        }
    }
    assert_eq!(index.slots.identity().2, 4);
    let before_lookup = w.steps;
    assert_eq!(
        index.slots.get_counted(65_536, &mut w).unwrap().owner,
        Some(65_536)
    );
    assert_eq!(w.steps - before_lookup, index.slots.identity().2 + 2);
    let before_lookup = w.steps;
    assert_eq!(
        index.slots.get_mut_counted(65_536, &mut w).unwrap().owner,
        Some(65_536)
    );
    assert_eq!(w.steps - before_lookup, index.slots.identity().2 + 2);
    assert_eq!(b.charged(), inventory(&index));
    let before = w.steps;
    let count = index.active_count();
    remove(&mut index, &mut b, &mut w, |k| Ok(k.owner % 2 == 0)).unwrap();
    assert!(w.steps - before <= 64 * (count + 1) * L);
    assert_eq!(b.charged(), inventory(&index));
    let keys = index
        .iter(&mut Work::default())
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        keys.iter().map(|k| k.owner).collect::<Vec<_>>(),
        (0..65_537).filter(|n| n % 2 == 1).collect::<Vec<_>>()
    );
}
#[test]
fn reuse_and_batch_cleanup_work_do_not_grow_with_retired_owner_history() {
    let (mut index, mut b) = fixture(1);
    let mut model = Model::with_limit(1);
    let mut w = Work::default();
    let mut history = Vec::new();
    for _ in 0..10_000 {
        let before = w.steps;
        let key = append(&mut index, &mut b, &mut w).unwrap();
        model.append();
        assert!(w.steps - before <= 256 * L);
        assert_eq!(index.slot_count(), 1);
        let before = w.steps;
        remove(&mut index, &mut b, &mut w, |_| Ok(true)).unwrap();
        model.batch(|_| Ok(true)).unwrap();
        assert!(w.steps - before <= 64 * 2 * L);
        history.push(key);
        compare(&index, &model, &b);
    }
    for key in history {
        assert!(!index.current(key, &mut w));
    }
}
#[test]
fn errors_last_target_abort_and_unwind_clear_all_scratch_at_zero_headroom() {
    let (mut index, mut b) = fixture(8);
    let mut w = Work::default();
    for _ in 0..5 {
        append(&mut index, &mut b, &mut w).unwrap();
    }
    remove(&mut index, &mut b, &mut w, |k| Ok(k.owner == 1)).unwrap();
    b.try_set_limit(b.charged()).unwrap();
    let paid = b.charged();
    let before = snapshot(&index);
    let count = index.active_count();
    for panic_on_last in [false, true] {
        let steps = w.steps;
        let mut calls = 0;
        let result = catch_unwind(AssertUnwindSafe(|| {
            let result = index.batch(&mut w, |_| {
                calls += 1;
                if calls == count {
                    if panic_on_last {
                        panic!("injected last target panic")
                    } else {
                        return Err(Error::Inconsistent);
                    }
                }
                Ok(true)
            });
            assert!(result.is_err());
        }));
        assert_eq!(result.is_err(), panic_on_last);
        assert_eq!(snapshot(&index), before);
        assert_eq!(b.charged(), paid);
        assert!(w.steps - steps <= 64 * (count + 1) * L);
    }
    // An enclosing last-target/source refusal AFTER complete storage staging.
    let cleanup_before;
    {
        let mut guard = index.batch(&mut w, |_| Ok(true)).unwrap();
        assert_eq!(guard.selected(), count);
        guard.validate().unwrap();
        cleanup_before = guard.work.steps;
    }
    assert_eq!(
        w.steps - cleanup_before,
        count * (1 + 2 * (index.slots.identity().2 + 2))
    );
    assert_eq!(snapshot(&index), before);
    assert_eq!(b.charged(), paid);
    remove(&mut index, &mut b, &mut w, |k| {
        Ok(k.owner == 0 || k.owner == 3)
    })
    .unwrap();
    assert_eq!(
        index
            .iter(&mut w)
            .map(|k| k.unwrap().owner)
            .collect::<Vec<_>>(),
        vec![2, 4]
    );
    assert_eq!(b.charged(), paid);
}
#[test]
fn full_peak_refuses_before_a_panicking_page_factory_and_actual_branch_slack_rolls_back() {
    let (mut index, mut b) = fixture(usize::MAX);
    let mut w = Work::default();
    for _ in 0..256 {
        append(&mut index, &mut b, &mut w).unwrap();
    }
    let before = snapshot(&index);
    let paid = b.charged();
    let expected = planned(&index);
    let plan = index.plan_append(&mut w).unwrap();
    assert_eq!(plan.planned_peak(), expected);
    b.try_set_limit(paid + expected - 1).unwrap();
    let attempt = (|| {
        let r = b.reserve(plan.planned_peak()).map_err(Error::Budget)?;
        index.prepare_with(plan, &r, &mut w, |_, _, _, _| {
            panic!("factory before full preflight")
        })
    })();
    assert!(matches!(attempt, Err(Error::Budget(_))));
    assert_eq!(b.charged(), paid);
    assert_eq!(snapshot(&index), before);
    b.try_set_limit(paid + expected).unwrap();
    let needed;
    {
        let r = b.reserve(expected).unwrap();
        let ready = index
            .prepare_with(plan, &r, &mut w, |s, p, r, w| {
                s.prepare_with_capacities_for_test(p, r, w, 16, 17)
            })
            .unwrap();
        needed = ready.actual_peak().unwrap();
        assert!(needed > expected);
        assert!(r.check_actual(needed).is_err());
    }
    assert_eq!(b.charged(), paid);
    assert_eq!(snapshot(&index), before);
    b.try_set_limit(paid + needed).unwrap();
    let r = b.reserve(expected).unwrap();
    let ready = index
        .prepare_with(plan, &r, &mut w, |s, p, r, w| {
            s.prepare_with_capacities_for_test(p, r, w, 16, 17)
        })
        .unwrap();
    r.check_actual(ready.actual_peak().unwrap()).unwrap();
    ready.validate_receiver(&index, &mut w).unwrap();
    let retained = ready.retained_bytes();
    r.commit(retained).unwrap();
    ready.apply(&mut index, &mut w);
    assert_eq!(b.charged(), paid + retained);
    assert_eq!(b.charged(), inventory(&index));
    assert!(needed > retained, "temporary control term must be nonzero");
}
#[test]
fn short_nonempty_and_allocation_failed_pages_leave_state_and_credit_for_explicit_retry() {
    let (mut index, mut b) = fixture(usize::MAX);
    let mut w = Work::default();
    for _ in 0..16 {
        append(&mut index, &mut b, &mut w).unwrap();
    }
    let before = snapshot(&index);
    let paid = b.charged();
    let plan = index.plan_append(&mut w).unwrap();
    for case in 0..5 {
        {
            let r = b.reserve(plan.planned_peak()).unwrap();
            let result = index.prepare_with(plan, &r, &mut w, |s, p, r, w| match case {
                0 => s.prepare_with_capacities_for_test(p, r, w, 15, 16),
                1 => s.prepare_with_capacities_for_test(p, r, w, 16, 15),
                2 => s.prepare_nonempty_for_test(p, r, w, true),
                3 => s.prepare_nonempty_for_test(p, r, w, false),
                _ => Err(paged_slots::Error::Allocation(
                    Vec::<u8>::new().try_reserve(usize::MAX).unwrap_err(),
                )),
            });
            assert!(matches!(result, Err(Error::Storage(_))));
        }
        assert_eq!(snapshot(&index), before);
        assert_eq!(b.charged(), paid);
    }
    append(&mut index, &mut b, &mut w).unwrap();
    assert_eq!(index.slot_count(), 17);
    assert_eq!(b.charged(), inventory(&index));
}
#[test]
fn foreign_swapped_and_stale_stage_receivers_refuse_even_with_equal_counts_and_reused_slots() {
    let (mut index, mut b) = fixture(8);
    let mut other = ActiveIndex::admit(8, &mut b).unwrap();
    let mut w = Work::default();
    for _ in 0..3 {
        append(&mut index, &mut b, &mut w).unwrap();
        append(&mut other, &mut b, &mut w).unwrap();
    }
    remove(&mut index, &mut b, &mut w, |k| Ok(k.owner == 1)).unwrap();
    remove(&mut other, &mut b, &mut w, |k| Ok(k.owner == 1)).unwrap();
    let plan = index.plan_append(&mut w).unwrap();
    assert!(plan.page.is_none());
    let paid = b.charged();
    {
        let r = b.reserve(plan.planned_peak()).unwrap();
        let ready = index.prepare(plan, &r, &mut w).unwrap();
        assert!(matches!(
            ready.validate_receiver(&other, &mut w),
            Err(Error::Inconsistent)
        ));
        std::mem::swap(&mut index, &mut other);
        assert!(matches!(
            ready.validate_receiver(&index, &mut w),
            Err(Error::Inconsistent)
        ));
        std::mem::swap(&mut index, &mut other);
    }
    assert_eq!(b.charged(), paid);
    let stale = index.plan_append(&mut w).unwrap();
    remove(&mut index, &mut b, &mut w, |k| Ok(k.owner == 0)).unwrap();
    let before = snapshot(&index);
    {
        let r = b.reserve(stale.planned_peak()).unwrap();
        assert!(matches!(
            index.prepare(stale, &r, &mut w),
            Err(Error::Inconsistent)
        ));
    }
    assert_eq!(snapshot(&index), before);
    assert_eq!(b.charged(), paid);
}
#[test]
fn count_overflow_and_iteration_corruption_refuse_without_wrapping_or_looping() {
    let (mut index, mut b) = fixture(8);
    let mut w = Work::default();
    append(&mut index, &mut b, &mut w).unwrap();
    index.next_owner = usize::MAX;
    assert!(matches!(index.plan_append(&mut w), Err(Error::Overflow)));
    index.next_owner = 1;
    // Test-only corruption, not an input/constructor path.
    index.slots.get_mut_counted(0, &mut w).unwrap().next = Some(0);
    let mut iter = index.iter(&mut w);
    assert!(iter.next().unwrap().is_ok());
    assert!(iter.next().unwrap().is_err());
    assert!(iter.next().is_none());
    assert!(iter.next().is_none());
    assert!(matches!(
        index.batch(&mut w, |_| Ok(false)),
        Err(Error::Inconsistent)
    ));
}
#[test]
fn prepaid_controls_drop_without_refund_and_released_storage_needs_explicit_accounting() {
    let expected = size_of::<ActiveIndex>() + size_of::<Batch<'_>>();
    assert_eq!(ActiveIndex::control_bytes(), Some(expected));
    let mut b = ManagedBudget::new(expected - 1);
    assert!(matches!(
        ActiveIndex::admit(4, &mut b),
        Err(Error::Budget(_))
    ));
    assert_eq!(b.charged(), 0);
    b.try_set_limit(1 << 20).unwrap();
    let mut index = ActiveIndex::admit(4, &mut b).unwrap();
    assert_eq!(b.charged(), expected);
    append(&mut index, &mut b, &mut Work::default()).unwrap();
    let paid = b.charged();
    assert_eq!(paid, inventory(&index));
    eprintln!(
        "active-index layout: pointer={} index={} slot={} batch={} prepared={}",
        usize::BITS,
        size_of::<ActiveIndex>(),
        size_of::<Slot>(),
        size_of::<Batch<'_>>(),
        size_of::<Prepared>()
    );
    drop(index);
    assert_eq!(b.charged(), paid);
    b.try_release(paid).unwrap();
    assert_eq!(b.charged(), 0);
}

#[test]
fn corrupt_live_chains_refuse_before_selection_or_any_scratch_write() {
    for case in 0..4 {
        let (mut index, mut budget) = fixture(8);
        let mut w = Work::default();
        for _ in 0..4 {
            append(&mut index, &mut budget, &mut w).unwrap();
        }
        // Deliberate private-state corruption, never a production constructor.
        match case {
            0 => index.slots.get_mut_counted(2, &mut w).unwrap().next = Some(1),
            1 => index.slots.get_mut_counted(2, &mut w).unwrap().owner = None,
            2 => index.slots.get_mut_counted(2, &mut w).unwrap().prev = Some(0),
            _ => index.slots.get_mut_counted(2, &mut w).unwrap().owner = Some(0),
        }
        let before = snapshot(&index);
        let paid = budget.charged();
        let mut selections = 0;
        assert!(matches!(
            index.batch(&mut w, |_| {
                selections += 1;
                Ok(true)
            }),
            Err(Error::Inconsistent)
        ));
        assert_eq!(selections, 0, "corruption must refuse before staging");
        assert_eq!(snapshot(&index), before);
        assert!((0..index.slot_count()).all(|i| index.slots.get(i).unwrap().staged.is_none()));
        assert_eq!(budget.charged(), paid);
    }
}
#[test]
fn iteration_rejects_owner_order_inversion_even_with_valid_links() {
    let (mut index, mut budget) = fixture(8);
    let mut w = Work::default();
    for _ in 0..3 {
        append(&mut index, &mut budget, &mut w).unwrap();
    }
    index.slots.get_mut_counted(0, &mut w).unwrap().owner = Some(1);
    index.slots.get_mut_counted(1, &mut w).unwrap().owner = Some(0);
    let before = snapshot(&index);
    let mut iter = index.iter(&mut w);
    assert_eq!(iter.next().unwrap().unwrap().owner(), 1);
    assert!(matches!(iter.next(), Some(Err(Error::Inconsistent))));
    assert!(iter.next().is_none());
    assert!(iter.next().is_none());
    assert_eq!(snapshot(&index), before);
    assert_eq!(budget.charged(), inventory(&index));
}
#[test]
fn free_head_self_cycle_refuses_before_page_preparation() {
    let (mut index, mut budget) = fixture(8);
    let mut w = Work::default();
    for _ in 0..3 {
        append(&mut index, &mut budget, &mut w).unwrap();
    }
    remove(&mut index, &mut budget, &mut w, |k| Ok(k.owner() == 1)).unwrap();
    let free = index.free.unwrap();
    index.slots.get_mut_counted(free, &mut w).unwrap().free_next = Some(free);
    let before = snapshot(&index);
    assert!(matches!(
        index.plan_append(&mut w),
        Err(Error::Inconsistent)
    ));
    assert_eq!(snapshot(&index), before);
    assert_eq!(budget.charged(), inventory(&index));
}
