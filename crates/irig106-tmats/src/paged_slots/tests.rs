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
fn inventory<T>(s: &PagedSlots<T>) -> usize {
    size_of::<PagedSlots<T>>() + s.root.as_ref().map(node_inventory).unwrap_or(0)
}
// Enclosing storage driver, NOT a source/record producer. No heap temporaries.
fn append(s: &mut PagedSlots<usize>, value: usize, b: &mut ManagedBudget, w: &mut Work) {
    let p = s.plan_append(w).unwrap();
    let reservation = b.reserve(p.planned_peak()).unwrap();
    let ready = s.prepare(p, value, &reservation, w).unwrap();
    reservation
        .check_actual(ready.actual_peak().unwrap())
        .unwrap();
    ready.validate_receiver(s, w).unwrap();
    reservation.commit(ready.retained_bytes()).unwrap();
    ready.apply(s, w);
}
fn fixture() -> (PagedSlots<usize>, ManagedBudget) {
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
            .prepare_with(p, 16, &reservation, &mut w, |_| empty(FANOUT + 1))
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
        let ready = original.prepare(plan, 1, &reservation, &mut w).unwrap();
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
        let ready = original.prepare(p, 2, &reservation, &mut w).unwrap();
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
        original.prepare_with(p, 17, &reservation, &mut w, |_| Ok(Vec::new())),
        Err(Error::Inconsistent)
    ));
    assert!(matches!(
        original.prepare_with(p, 17, &reservation, &mut w, |_| Ok(vec![9; FANOUT])),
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
        s.prepare(p, 1, &reservation, &mut w),
        Err(Error::Inconsistent)
    ));
    let e = empty::<usize>(usize::MAX).unwrap_err();
    assert!(matches!(e, Error::Allocation(_)));
    assert!(e.to_string().starts_with("paged-slot allocation:"));
}
