use super::*;
use crate::{
    ManagedBudget,
    paged_slots::tests::{fixture, inventory},
};

// Independent page inventory: count pages at each level of the final tree,
// never call counts(), plan_batch(), height_for(), or tree construction.
fn page_counts(mut items: usize) -> (usize, usize) {
    if items == 0 {
        return (0, 0);
    }
    items = (items - 1) / 16 + 1;
    let leaves = items;
    let mut branches = 0;
    while items > 1 {
        items = (items - 1) / 16 + 1;
        branches += items;
    }
    (leaves, branches)
}
fn expected<T>(old: usize, n: usize) -> usize {
    let (a, b) = page_counts(old);
    let (c, d) = page_counts(old + n);
    (c - a) * 16 * size_of::<T>() + (d - b) * 16 * size_of::<Node<T>>() + size_of::<Batch<T>>()
}
fn append_many(store: &mut PagedSlots<usize>, n: usize, budget: &mut ManagedBudget, w: &mut Work) {
    let old = store.len();
    let plan = store.plan_batch(n, w).unwrap();
    assert_eq!(plan.planned_peak(), expected::<usize>(old, n));
    let reservation = budget.reserve(plan.planned_peak()).unwrap();
    let ready = store.prepare_generated(plan, &reservation, w, Ok).unwrap();
    assert_eq!(ready.actual_peak().unwrap(), plan.planned_peak());
    ready.validate_receiver(store, w).unwrap();
    reservation
        .check_actual(ready.actual_peak().unwrap())
        .unwrap();
    reservation
        .commit_replacing(ready.retained_bytes(), 0)
        .unwrap();
    ready.apply(store, w);
    // Constant-time check on EVERY successful batch. Independent whole-tree
    // inventory checks stay outside counted work at the existing checkpoints.
    assert_eq!(
        store.heap_bytes() + size_of::<PagedSlots<usize>>(),
        budget.charged()
    );
}
#[test]
fn generated_batches_match_ordered_oracle_at_every_residue_and_multi_root_wrap() {
    for old in 0..=273 {
        for n in [0, 1, 2, 15, 16, 17, 31, 255, 256, 257, 513] {
            let (mut s, mut budget) = fixture();
            let mut w = Work::default();
            append_many(&mut s, old, &mut budget, &mut w);
            let pointers: Vec<_> = (0..old)
                .map(|i| std::ptr::from_ref(s.get(i).unwrap()))
                .collect();
            let before = w.steps;
            append_many(&mut s, n, &mut budget, &mut w);
            assert!(w.steps - before <= 96 * (n + LEVELS), "old {old} n {n}");
            for i in 0..old + n {
                assert_eq!(s.get(i), Some(&i));
            }
            for (i, ptr) in pointers.iter().enumerate() {
                assert_eq!(std::ptr::from_ref(s.get(i).unwrap()), *ptr);
            }
            assert_eq!(inventory(&s), budget.charged());
        }
    }
    // One packet's generated frame batch can cross SEVERAL root levels.
    let (mut s, mut budget) = fixture();
    let mut w = Work::default();
    append_many(&mut s, 3, &mut budget, &mut w);
    let ptr = std::ptr::from_ref(s.get(0).unwrap());
    append_many(&mut s, 65_537, &mut budget, &mut w);
    for i in 0..s.len() {
        assert_eq!(s.get(i), Some(&i));
    }
    assert_eq!(std::ptr::from_ref(s.get(0).unwrap()), ptr);
    assert_eq!(inventory(&s), budget.charged());
}
#[test]
fn tiny_generated_batches_have_no_old_item_term_and_preserve_retained_inventory() {
    let (mut s, mut budget) = fixture();
    let mut w = Work::default();
    for n in 0..65_537 {
        let before = w.steps;
        append_many(&mut s, 1, &mut budget, &mut w);
        assert!(w.steps - before <= 96 * (LEVELS + 1), "append {n}");
        if n % 4096 == 0 {
            assert_eq!(inventory(&s), budget.charged());
        }
    }
    assert_eq!(inventory(&s), budget.charged());
    for i in 0..s.len() {
        assert_eq!(s.get(i), Some(&i));
    }
    let before = budget.charged();
    drop(s);
    assert_eq!(budget.charged(), before);
    budget.try_release(before).unwrap();
    assert_eq!(budget.charged(), 0);
}
#[test]
fn full_peak_precedes_both_factories_and_actual_slack_is_not_hidden() {
    for (old, n) in [
        (0, 1),
        (15, 2),
        (16, 1),
        (255, 2),
        (256, 1),
        (272, 1),
        (3, 5000),
    ] {
        let (mut s, mut budget) = fixture();
        let mut w = Work::default();
        append_many(&mut s, old, &mut budget, &mut w);
        let snapshot = (s.identity(), budget.charged());
        let plan = s.plan_batch(n, &mut w).unwrap();
        assert_eq!(plan.planned_peak(), expected::<usize>(old, n));
        budget
            .try_set_limit(budget.charged() + expected::<usize>(old, n) - 1)
            .unwrap();
        let result = (|| {
            let reservation = budget.reserve(plan.planned_peak())?;
            let _ = s.prepare_generated_with(
                plan,
                &reservation,
                &mut w,
                |_| panic!("generation before full peak"),
                |_| panic!("leaf before full peak"),
                |_| panic!("branch before full peak"),
            );
            Ok::<_, crate::BudgetExhausted>(())
        })();
        assert!(result.is_err());
        assert_eq!((s.identity(), budget.charged()), snapshot);
        budget
            .try_set_limit(budget.charged() + expected::<usize>(old, n))
            .unwrap();
        for slack_branch in [false, true] {
            let reservation = budget.reserve(plan.planned_peak()).unwrap();
            let ready = s
                .prepare_generated_with(
                    plan,
                    &reservation,
                    &mut w,
                    Ok,
                    |n| empty(n + usize::from(!slack_branch)),
                    |n| empty(n + usize::from(slack_branch)),
                )
                .unwrap();
            let (old_l, old_b) = page_counts(old);
            let (new_l, new_b) = page_counts(old + n);
            let excess = if slack_branch {
                (new_b - old_b) * size_of::<Node<usize>>()
            } else {
                (new_l - old_l) * size_of::<usize>()
            };
            assert_eq!(
                ready.actual_peak().unwrap(),
                expected::<usize>(old, n) + excess
            );
            if excess > 0 {
                assert!(
                    reservation
                        .check_actual(ready.actual_peak().unwrap())
                        .is_err()
                );
            }
        }
        assert_eq!((s.identity(), budget.charged()), snapshot);
        append_many(&mut s, n, &mut budget, &mut w);
        assert_eq!(inventory(&s), budget.charged());
    }
}
#[test]
fn bad_factories_generated_error_unwind_and_foreign_or_stale_receivers_are_atomic() {
    let (mut s, mut budget) = fixture();
    let mut w = Work::default();
    append_many(&mut s, 17, &mut budget, &mut w);
    let before = (s.identity(), budget.charged());
    let plan = s.plan_batch(5000, &mut w).unwrap();
    for failure in 0..8 {
        let reservation = budget.reserve(plan.planned_peak()).unwrap();
        let mut generated = 0;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            s.prepare_generated_with(
                plan,
                &reservation,
                &mut w,
                |i| {
                    generated += 1;
                    if generated == 257 {
                        if failure == 0 {
                            return Err(Error::Inconsistent);
                        }
                        if failure == 1 {
                            panic!("generated metadata abort");
                        }
                    }
                    Ok(i)
                },
                |n| match failure {
                    2 => empty(usize::MAX),
                    3 => Ok(Vec::new()),
                    4 => Ok(vec![9; n]),
                    _ => empty(n),
                },
                |n| match failure {
                    5 => empty(usize::MAX),
                    6 => Ok(Vec::new()),
                    7 => {
                        let mut page = empty(n)?;
                        page.push(Node::Leaf(Vec::new()));
                        Ok(page)
                    }
                    _ => empty(n),
                },
            )
        }));
        match result {
            Err(_) => assert_eq!(failure, 1),
            Ok(result) => assert!(result.is_err()),
        }
        drop(reservation);
        assert_eq!((s.identity(), budget.charged()), before);
        for i in 0..s.len() {
            assert_eq!(s.get(i), Some(&i));
        }
    }
    let ready = {
        let reservation = budget.reserve(plan.planned_peak()).unwrap();
        s.prepare_generated(plan, &reservation, &mut w, Ok).unwrap()
    };
    let foreign = PagedSlots::new();
    assert!(matches!(
        ready.validate_receiver(&foreign, &mut w),
        Err(Error::Inconsistent)
    ));
    append_many(&mut s, 1, &mut budget, &mut w);
    assert_eq!(s.identity().0, before.0.0); // root shape unchanged, len guard matters.
    assert!(matches!(
        ready.validate_receiver(&s, &mut w),
        Err(Error::Inconsistent)
    ));
}
#[test]
fn actual_fixed_frontier_inventory_is_pinned_on_native_and_i686() {
    let layout = (
        size_of::<Batch<usize>>(),
        size_of::<[Edge<usize>; LEVELS]>(),
        size_of::<[Option<Vec<Node<usize>>>; LEVELS]>(),
        size_of::<[Option<usize>; FANOUT]>(),
        size_of::<crate::paged_slots::split::Split<'_, usize>>(),
    );
    println!(
        "strict paged operation controls {}-bit: Batch={}, edges={}, build={}, tail={}, Split={}",
        usize::BITS,
        layout.0,
        layout.1,
        layout.2,
        layout.3,
        layout.4
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(layout, (9512, 8704, 408, 256, 1816));
    #[cfg(target_pointer_width = "32")]
    assert_eq!(layout, (2612, 2304, 108, 128, 524));
    let frames = (
        size_of::<Batch<crate::FramedRegion>>(),
        size_of::<[Option<crate::FramedRegion>; FANOUT]>(),
    );
    println!(
        "actual FramedRegion batch controls {}-bit: Batch={}, tail={}",
        usize::BITS,
        frames.0,
        frames.1
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(frames, (9768, 512));
    #[cfg(target_pointer_width = "32")]
    assert_eq!(frames, (2740, 256));
    assert!(layout.0 >= layout.1 + layout.2 + layout.3);
    assert!(layout.1 <= (16 * size_of::<Option<Node<usize>>>() + size_of::<usize>()) * LEVELS);
}

#[test]
fn checked_batch_overflow_and_altered_plan_refuse_before_generation() {
    let (mut store, mut budget) = fixture();
    let mut w = Work::default();
    append_many(&mut store, 17, &mut budget, &mut w);
    assert!(matches!(
        store.plan_batch(usize::MAX, &mut w),
        Err(Error::Overflow)
    ));
    let mut plan = store.plan_batch(10, &mut w).unwrap();
    let reservation = budget.reserve(plan.planned_peak()).unwrap();
    plan.old_len += 1;
    assert!(matches!(
        store.prepare_generated(plan, &reservation, &mut w, |_| panic!(
            "foreign plan reached generation"
        )),
        Err(Error::Inconsistent)
    ));
}

#[test]
fn equal_empty_foreign_receiver_cannot_publish_a_generated_batch() {
    let (store, mut budget) = fixture();
    let foreign = PagedSlots::new();
    let mut w = Work::default();
    assert_eq!(store.identity(), foreign.identity());
    let plan = store.plan_batch(257, &mut w).unwrap();
    let reservation = budget.reserve(plan.planned_peak()).unwrap();
    let ready = store
        .prepare_generated(plan, &reservation, &mut w, Ok)
        .unwrap();
    assert!(matches!(
        ready.validate_receiver(&foreign, &mut w),
        Err(Error::Inconsistent)
    ));
    ready.validate_receiver(&store, &mut w).unwrap();
}

#[test]
fn store_retained_heap_tracks_independent_inventory_across_batch_boundaries() {
    let (mut store, mut budget) = fixture();
    let mut w = Work::default();
    for n in [1usize, 15, 1, 239, 1, 3840, 17, 0, 5000] {
        append_many(&mut store, n, &mut budget, &mut w);
        assert_eq!(
            store.heap_bytes() + size_of::<PagedSlots<usize>>(),
            inventory(&store),
            "n {n}"
        );
        assert_eq!(inventory(&store), budget.charged());
    }
}

// Corruption seams only: checked construction never publishes short old pages.
// These fixtures make the guards preventing post-commit reallocation load-bearing.
fn short_old_page_refuses_without_generation_or_mutation(branch: bool) {
    let (mut store, mut budget) = fixture();
    let mut w = Work::default();
    append_many(&mut store, if branch { 20 } else { 3 }, &mut budget, &mut w);
    match &mut store.root {
        Some(Node::Branch(children)) if branch => {
            children.shrink_to_fit();
            assert!(children.capacity() < FANOUT);
        }
        Some(Node::Leaf(values)) if !branch => {
            values.shrink_to_fit();
            assert!(values.capacity() < FANOUT);
        }
        _ => panic!("expected old-page fixture shape"),
    }
    // Snapshot AFTER intentional corruption: no ledger repair/refund is implied.
    let before = (
        store.identity(),
        budget.limit(),
        budget.charged(),
        inventory(&store),
    );
    let pointers: Vec<_> = (0..store.len())
        .map(|i| std::ptr::from_ref(store.get(i).unwrap()))
        .collect();
    let plan = store
        .plan_batch(if branch { 16 } else { 2 }, &mut w)
        .unwrap();
    {
        let reservation = budget.reserve(plan.planned_peak()).unwrap();
        assert!(matches!(
            store.prepare_generated(plan, &reservation, &mut w, |_| panic!(
                "short old page reached metadata generation"
            )),
            Err(Error::Inconsistent)
        ));
    }
    assert_eq!(
        (
            store.identity(),
            budget.limit(),
            budget.charged(),
            inventory(&store)
        ),
        before
    );
    for (index, pointer) in pointers.iter().enumerate() {
        assert_eq!(store.get(index), Some(&index));
        assert_eq!(std::ptr::from_ref(store.get(index).unwrap()), *pointer);
    }
}
#[test]
fn short_old_leaf_refuses_before_generation_and_keeps_state_exact() {
    short_old_page_refuses_without_generation_or_mutation(false);
}
#[test]
fn short_old_branch_refuses_before_generation_and_keeps_state_exact() {
    short_old_page_refuses_without_generation_or_mutation(true);
}
#[test]
fn generator_receives_only_new_indices_once_in_ascending_order() {
    for old in [0usize, 1, 15, 16, 17, 255, 256, 257, 272, 4095, 4096] {
        for n in [0usize, 1, 2, 16, 300] {
            let (mut store, mut budget) = fixture();
            let mut w = Work::default();
            append_many(&mut store, old, &mut budget, &mut w);
            let before = (store.identity(), budget.charged());
            let plan = store.plan_batch(n, &mut w).unwrap();
            let mut seen = Vec::new(); // Test audit only, outside work acceptance.
            {
                let reservation = budget.reserve(plan.planned_peak()).unwrap();
                let _ready = store
                    .prepare_generated(plan, &reservation, &mut w, |index| {
                        seen.push(index);
                        Ok(index)
                    })
                    .unwrap();
            }
            assert_eq!(seen, (old..old + n).collect::<Vec<_>>(), "old {old} n {n}");
            assert_eq!((store.identity(), budget.charged()), before);
        }
    }
}

#[test]
fn staged_generated_lookup_matches_every_new_item_without_touching_old_pages() {
    for old in 0..=273 {
        for n in [0, 1, 15, 16, 17, 257, 513] {
            let (mut store, mut budget) = fixture();
            let mut w = Work::default();
            append_many(&mut store, old, &mut budget, &mut w);
            let snapshot = store.identity();
            let plan = store.plan_batch(n, &mut w).unwrap();
            let reservation = budget.reserve(plan.planned_peak()).unwrap();
            let ready = store
                .prepare_generated(plan, &reservation, &mut w, Ok)
                .unwrap();
            for index in 0..old + n + 1 {
                let before = w.steps;
                assert_eq!(
                    ready.generated(index, &mut w).copied(),
                    (old..old + n).contains(&index).then_some(index)
                );
                assert!(w.steps - before <= 2 * LEVELS + 3);
            }
            assert_eq!(ready.generated(usize::MAX, &mut w), None);
            assert_eq!(store.identity(), snapshot);
        }
    }
}
