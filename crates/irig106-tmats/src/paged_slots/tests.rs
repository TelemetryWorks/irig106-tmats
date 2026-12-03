use super::*;
use crate::ManagedBudget;
// Independent retained inventory, never inside the counted insertion.
fn node_inventory<T>(node: &Node<T>) -> usize {
    match node {
        Node::Leaf(v) => v.capacity() * size_of::<T>(),
        Node::Branch(v) => {
            v.capacity() * size_of::<Node<T>>() + v.iter().map(node_inventory).sum::<usize>()
        }
    }
}
pub(crate) fn inventory<T>(s: &PagedSlots<T>) -> usize {
    size_of::<PagedSlots<T>>() + s.root.as_ref().map(node_inventory).unwrap_or(0)
}
// Independent boundary arithmetic, not counts() or plan_append().
pub(crate) fn expected_plan<T>(old_len: usize) -> usize {
    let leaf = usize::from(old_len % 16 == 0);
    let mut branches = 0usize;
    let mut period = 256usize;
    while old_len > 0 && period <= old_len {
        branches += usize::from(old_len % period == 0);
        let Some(next) = period.checked_mul(16) else {
            break;
        };
        period = next;
    }
    branches += usize::from(
        old_len >= 16 && old_len.is_power_of_two() && old_len.trailing_zeros() % 4 == 0,
    );
    leaf * 16 * size_of::<T>() + branches * 16 * size_of::<Node<T>>() + size_of::<Prepared<T>>()
}
// Enclosing storage driver, NOT a source/record producer. No heap temporaries.
pub(super) fn append(s: &mut PagedSlots<usize>, value: usize, b: &mut ManagedBudget, w: &mut Work) {
    let p = s.plan_append(w).unwrap();
    assert_eq!(p.planned_peak(), expected_plan::<usize>(s.len()));
    let reservation = b.reserve(p.planned_peak()).unwrap();
    let ready = s.prepare(p, &reservation, w).unwrap();
    reservation
        .check_actual(ready.actual_peak().unwrap())
        .unwrap();
    ready.validate_receiver(s, w).unwrap();
    if ready.leaf.as_ref().is_none_or(|v| v.capacity() == 16)
        && ready.branches.iter().flatten().all(|v| v.capacity() == 16)
    {
        assert_eq!(
            ready.retained_bytes() + size_of::<Prepared<usize>>(),
            p.planned_peak()
        );
    }
    reservation.commit(ready.retained_bytes()).unwrap();
    ready.apply(s, value, w);
}
pub(super) fn fixture() -> (PagedSlots<usize>, ManagedBudget) {
    let s = PagedSlots::new();
    let mut b = ManagedBudget::new(1 << 28);
    b.try_add(size_of::<PagedSlots<usize>>()).unwrap();
    (s, b)
}
#[test]
fn real_paged_insertions_are_bounded_across_multiple_radix_levels() {
    let (mut s, mut b) = fixture();
    let mut w = Work::default();
    for value in 0..65_537 {
        let before = w.steps;
        let first_ptr = s.get(0).map(std::ptr::from_ref);
        append(&mut s, value, &mut b, &mut w);
        assert!(
            w.steps - before <= 32 * LEVELS,
            "unbounded insertion {value}"
        );
        if let Some(ptr) = first_ptr {
            assert_eq!(s.get(0).map(std::ptr::from_ref), Some(ptr));
        }
    }
    // Independent ordered oracle, outside counted work.
    for i in 0..s.len() {
        assert_eq!(s.get(i), Some(&i));
    }
    assert!(s.get(s.len()).is_none());
    assert_eq!(inventory(&s), b.charged());
    assert_eq!(
        s.heap_bytes() + size_of::<PagedSlots<usize>>(),
        inventory(&s)
    );
    assert_eq!(s.height, 4); // Crossed 16, 256, 4096 and 65536.
}
#[test]
fn planned_and_actual_peaks_preserve_old_pages_and_retry_without_residue() {
    let (mut s, mut b) = fixture();
    let mut w = Work::default();
    for i in 0..16 {
        append(&mut s, i, &mut b, &mut w);
    }
    let old_ptr = std::ptr::from_ref(s.get(0).unwrap());
    let before = b.charged();
    let p = s.plan_append(&mut w).unwrap();
    b.try_set_limit(before + p.planned_peak() - 1).unwrap();
    assert!(b.reserve(p.planned_peak()).is_err());
    assert_eq!(b.charged(), before);
    assert_eq!(s.len(), 16);
    b.try_set_limit(before + p.planned_peak()).unwrap();
    {
        let reservation = b.reserve(p.planned_peak()).unwrap();
        let ready = s
            .prepare_with(p, &reservation, &mut w, |_| empty(FANOUT + 1), empty)
            .unwrap();
        assert!(ready.retained_bytes() <= p.planned_peak());
        assert!(
            reservation
                .check_actual(ready.actual_peak().unwrap())
                .is_err()
        );
    }
    assert_eq!(b.charged(), before);
    assert_eq!(std::ptr::from_ref(s.get(0).unwrap()), old_ptr);
    assert_eq!(s.len(), 16);
    b.try_set_limit(1 << 28).unwrap();
    append(&mut s, 16, &mut b, &mut w);
    assert_eq!(b.charged(), inventory(&s));
    assert_eq!(std::ptr::from_ref(s.get(0).unwrap()), old_ptr);
    let charge = b.charged();
    drop(s);
    assert_eq!(b.charged(), charge);
    b.try_release(charge).unwrap();
    assert_eq!(b.charged(), 0);
}
#[test]
fn equal_content_foreign_receiver_and_corrupt_page_shapes_refuse_before_commit() {
    let (mut original, mut b) = fixture();
    let (mut foreign, mut other) = fixture();
    let mut w = Work::default();
    // Both roots empty: object identity is the only differing association.
    {
        let plan = original.plan_append(&mut w).unwrap();
        let reservation = b.reserve(plan.planned_peak()).unwrap();
        let ready = original.prepare(plan, &reservation, &mut w).unwrap();
        assert!(matches!(
            ready.validate_receiver(&foreign, &mut w),
            Err(Error::Inconsistent)
        ));
    }
    append(&mut original, 1, &mut b, &mut w);
    append(&mut foreign, 1, &mut other, &mut w);
    let before = b.charged();
    let p = original.plan_append(&mut w).unwrap();
    {
        let reservation = b.reserve(p.planned_peak()).unwrap();
        let ready = original.prepare(p, &reservation, &mut w).unwrap();
        assert!(matches!(
            ready.validate_receiver(&foreign, &mut w),
            Err(Error::Inconsistent)
        ));
        // Same receiver address/count, equal-content replacement allocation.
        std::mem::swap(&mut original, &mut foreign);
        assert!(matches!(
            ready.validate_receiver(&original, &mut w),
            Err(Error::Inconsistent)
        ));
        std::mem::swap(&mut original, &mut foreign);
        ready.validate_receiver(&original, &mut w).unwrap();
    }
    assert_eq!(b.charged(), before);
    assert_eq!(original.get(0), Some(&1));
    for i in 2..=16 {
        append(&mut original, i, &mut b, &mut w);
    }
    let p = original.plan_append(&mut w).unwrap();
    let reservation = b.reserve(p.planned_peak()).unwrap();
    assert!(matches!(
        original.prepare_with(p, &reservation, &mut w, |_| Ok(Vec::new()), empty),
        Err(Error::Inconsistent)
    ));
    assert!(matches!(
        original.prepare_with(p, &reservation, &mut w, |_| Ok(vec![9; FANOUT]), empty),
        Err(Error::Inconsistent)
    ));
}
#[test]
fn checked_count_overflow_and_foreign_plan_refuse_without_large_allocation() {
    let (mut s, mut b) = fixture();
    let mut w = Work::default();
    s.len = usize::MAX; // Integer-only overflow seam, no fabricated huge owner.
    assert!(matches!(s.plan_append(&mut w), Err(Error::Overflow)));
    s.len = 0;
    let mut p = s.plan_append(&mut w).unwrap();
    let reservation = b.reserve(p.planned_peak()).unwrap();
    p.leaf = false;
    assert!(matches!(
        s.prepare(p, &reservation, &mut w),
        Err(Error::Inconsistent)
    ));
    let e = empty::<usize>(usize::MAX).unwrap_err();
    assert!(matches!(e, Error::Allocation(_)));
    assert!(e.to_string().starts_with("paged-slot allocation:"));
}

#[test]
fn branch_boundary_preflight_and_actual_spare_cover_both_page_factories() {
    let (mut s, mut b) = fixture();
    let mut w = Work::default();
    for i in 0..256 {
        append(&mut s, i, &mut b, &mut w);
    }
    let old = (root_id(&s.root), s.len(), s.heap_bytes(), b.charged());
    let plan = s.plan_append(&mut w).unwrap();
    assert_eq!(plan.planned_peak(), expected_plan::<usize>(256));
    assert_eq!(plan.branches, 2);
    b.try_set_limit(b.charged() + plan.planned_peak() - 1)
        .unwrap();
    let result = (|| {
        let reservation = b.reserve(plan.planned_peak())?;
        let _ = s.prepare_with(
            plan,
            &reservation,
            &mut w,
            |_| panic!("leaf allocated before full preflight credit"),
            |_| panic!("branch allocated before full preflight credit"),
        );
        Ok::<_, crate::BudgetExhausted>(())
    })();
    assert!(result.is_err());
    assert_eq!(
        (root_id(&s.root), s.len(), s.heap_bytes(), b.charged()),
        old
    );
    b.try_set_limit(b.charged() + plan.planned_peak()).unwrap();
    {
        let reservation = b.reserve(plan.planned_peak()).unwrap();
        let ready = s
            .prepare_with(plan, &reservation, &mut w, empty, |_| empty(FANOUT + 1))
            .unwrap();
        assert!(ready.retained_bytes() <= plan.planned_peak());
        assert!(
            reservation
                .check_actual(ready.actual_peak().unwrap())
                .is_err()
        );
    }
    assert_eq!(
        (root_id(&s.root), s.len(), s.heap_bytes(), b.charged()),
        old
    );
    // Exact planned credit is sufficient with exact-capacity factories.
    append(&mut s, 256, &mut b, &mut w);
    assert_eq!(b.charged(), inventory(&s));
}

#[test]
fn stale_stage_with_unchanged_root_shape_refuses_before_apply() {
    let (mut s, mut b) = fixture();
    let mut w = Work::default();
    for i in 0..17 {
        append(&mut s, i, &mut b, &mut w);
    }
    let plan = s.plan_append(&mut w).unwrap();
    let ready = {
        let reservation = b.reserve(plan.planned_peak()).unwrap();
        s.prepare(plan, &reservation, &mut w).unwrap()
    };
    let root = (root_id(&s.root), s.height, s.heap);
    append(&mut s, 17, &mut b, &mut w);
    assert_eq!((root_id(&s.root), s.height, s.heap), root);
    assert!(matches!(
        ready.validate_receiver(&s, &mut w),
        Err(Error::Inconsistent)
    ));
}

#[test]
fn noncopy_payload_stays_with_caller_through_every_refusal_then_moves_once() {
    struct Item {
        bytes: Vec<u8>,
    }
    let mut s = PagedSlots::<Item>::new();
    let mut b = ManagedBudget::new(1 << 20);
    b.try_add(size_of::<PagedSlots<Item>>()).unwrap();
    let mut w = Work::default();
    for _ in 0..16 {
        let bytes = vec![7; 8];
        b.try_add(bytes.capacity()).unwrap();
        let p = s.plan_append(&mut w).unwrap();
        let reservation = b.reserve(p.planned_peak()).unwrap();
        let ready = s.prepare(p, &reservation, &mut w).unwrap();
        reservation
            .check_actual(ready.actual_peak().unwrap())
            .unwrap();
        ready.validate_receiver(&s, &mut w).unwrap();
        reservation.commit(ready.retained_bytes()).unwrap();
        ready.apply(&mut s, Item { bytes }, &mut w);
    }
    let mut item = Some(Item { bytes: vec![42; 8] });
    b.try_add(item.as_ref().unwrap().bytes.capacity()).unwrap();
    let ptr = item.as_ref().unwrap().bytes.as_ptr();
    let before = b.charged();
    let p = s.plan_append(&mut w).unwrap();
    b.try_set_limit(before + p.planned_peak()).unwrap();
    for refusal in 0..5 {
        {
            let reservation = b.reserve(p.planned_peak()).unwrap();
            match refusal {
                0 => assert!(matches!(
                    s.prepare_with(p, &reservation, &mut w, |_| empty(usize::MAX), empty),
                    Err(Error::Allocation(_))
                )),
                1 => assert!(matches!(
                    s.prepare_with(p, &reservation, &mut w, empty, |_| empty(usize::MAX)),
                    Err(Error::Allocation(_))
                )),
                2 => assert!(matches!(
                    s.prepare_with(p, &reservation, &mut w, |_| Ok(Vec::new()), empty),
                    Err(Error::Inconsistent)
                )),
                3 => {
                    let ready = s
                        .prepare_with(p, &reservation, &mut w, empty, |_| empty(4096))
                        .unwrap();
                    assert!(ready.actual_peak().unwrap() > p.planned_peak());
                    // Actual-capacity refusal under the real tight limit.
                    assert!(
                        reservation
                            .check_actual(ready.actual_peak().unwrap())
                            .is_err()
                    );
                }
                _ => {
                    let foreign = PagedSlots::new();
                    let ready = s.prepare(p, &reservation, &mut w).unwrap();
                    assert!(matches!(
                        ready.validate_receiver(&foreign, &mut w),
                        Err(Error::Inconsistent)
                    ));
                }
            }
        }
        assert_eq!(item.as_ref().unwrap().bytes.as_ptr(), ptr);
        assert_eq!(item.as_ref().unwrap().bytes, [42; 8]);
        assert_eq!(s.len(), 16);
        assert_eq!(b.charged(), before);
    }
    b.try_set_limit(before + p.planned_peak() - 1).unwrap();
    assert!(b.reserve(p.planned_peak()).is_err());
    assert_eq!(item.as_ref().unwrap().bytes.as_ptr(), ptr);
    b.try_set_limit(1 << 20).unwrap();
    let reservation = b.reserve(p.planned_peak()).unwrap();
    let ready = s.prepare(p, &reservation, &mut w).unwrap();
    reservation
        .check_actual(ready.actual_peak().unwrap())
        .unwrap();
    ready.validate_receiver(&s, &mut w).unwrap();
    reservation.commit(ready.retained_bytes()).unwrap();
    ready.apply(&mut s, item.take().unwrap(), &mut w);
    assert!(item.is_none());
    assert_eq!(s.get(16).unwrap().bytes.as_ptr(), ptr);
    let nested: usize = (0..s.len())
        .map(|i| s.get(i).unwrap().bytes.capacity())
        .sum();
    assert_eq!(b.charged(), inventory(&s) + nested);
}

pub(crate) fn node_size<T>() -> usize {
    size_of::<Node<T>>()
}
