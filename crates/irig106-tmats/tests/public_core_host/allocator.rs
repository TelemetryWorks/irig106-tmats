//! Whole-binary allocator, fixed thread-local tracking; never called by the library.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::{Cell, RefCell},
};
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Counts {
    pub alloc: usize,
    pub zeroed: usize,
    pub realloc: usize,
    pub dealloc: usize,
}
#[derive(Clone, Copy)]
struct Slot {
    ptr: usize,
    size: usize,
    align: usize,
}
const EMPTY: Slot = Slot {
    ptr: 0,
    size: 0,
    align: 0,
};
struct Ledger {
    slots: [Slot; 16384],
    bad: bool,
}
thread_local! {
 static COUNT:Cell<(bool,Counts)>=const{Cell::new((false,Counts{alloc:0,zeroed:0,realloc:0,dealloc:0}))};
 static FAIL:Cell<Option<usize>>=const{Cell::new(None)};
 static TRACK:Cell<bool>=const{Cell::new(false)};
 static LEDGER:RefCell<Ledger>=const{RefCell::new(Ledger{slots:[EMPTY;16384],bad:false})};
}
fn event(kind: u8, old: *mut u8, new: *mut u8, layout: Layout, new_size: usize) {
    let _ = COUNT.try_with(|c| {
        let (on, mut n) = c.get();
        if on {
            match kind {
                0 => n.alloc += 1,
                1 => n.zeroed += 1,
                2 => n.realloc += 1,
                _ => n.dealloc += 1,
            };
            c.set((on, n));
        }
    });
    let _ = TRACK.try_with(|on| {
        if !on.get() {
            return;
        }
        let _ = LEDGER.try_with(|l| {
            let Ok(mut l) = l.try_borrow_mut() else {
                std::process::abort()
            };
            if kind == 3 || (kind == 2 && !new.is_null()) {
                match l.slots.iter_mut().find(|s| s.ptr == old.addr()) {
                    Some(s) => {
                        if s.size != layout.size() || s.align != layout.align() {
                            l.bad = true
                        } else {
                            *s = EMPTY
                        }
                    }
                    None => l.bad = true,
                }
            }
            // Failed realloc keeps the old allocation live. Successful realloc replaces
            // it, including when the allocator returns the SAME address.
            if kind != 3 && !new.is_null() {
                if let Some(s) = l.slots.iter_mut().find(|s| s.ptr == 0) {
                    *s = Slot {
                        ptr: new.addr(),
                        size: if kind == 2 { new_size } else { layout.size() },
                        align: layout.align(),
                    };
                } else {
                    l.bad = true;
                }
            }
        });
    });
}
pub fn clear_failure() {
    FAIL.with(|c| c.set(None));
}
pub fn fail_after(n: usize) {
    FAIL.with(|c| c.set(Some(n)));
}
fn fail() -> bool {
    FAIL.with(|c| match c.get() {
        Some(0) => {
            c.set(None);
            true
        }
        Some(n) => {
            c.set(Some(n - 1));
            false
        }
        None => false,
    })
}
struct Counting;
// SAFETY: each entry point forwards its exact pointer/layout arguments to System;
// fixed TLS bookkeeping never allocates, formats, or unwinds inside the allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = if fail() {
            std::ptr::null_mut()
        } else {
            unsafe { System.alloc(l) }
        };
        event(0, std::ptr::null_mut(), p, l, 0);
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = if fail() {
            std::ptr::null_mut()
        } else {
            unsafe { System.alloc_zeroed(l) }
        };
        event(1, std::ptr::null_mut(), p, l, 0);
        p
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let q = if fail() {
            std::ptr::null_mut()
        } else {
            unsafe { System.realloc(p, l, n) }
        };
        event(2, p, q, l, n);
        q
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        event(3, p, std::ptr::null_mut(), l, 0);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;
pub fn measured<T>(f: impl FnOnce() -> T) -> (T, Counts) {
    struct End;
    impl Drop for End {
        fn drop(&mut self) {
            COUNT.with(|c| {
                let (_, n) = c.get();
                c.set((false, n));
            });
        }
    }
    COUNT.with(|c| {
        assert!(!c.get().0);
        c.set((true, Counts::default()));
    });
    let end = End;
    let value = f();
    drop(end);
    (value, COUNT.with(|c| c.get().1))
}
pub fn start() {
    LEDGER.with(|l| {
        let mut l = l.borrow_mut();
        l.slots.fill(EMPTY);
        l.bad = false;
    });
    TRACK.with(|t| {
        assert!(!t.replace(true));
    });
}
pub fn finish() {
    TRACK.with(|t| t.set(false));
    let (bad, live) = LEDGER.with(|l| {
        let l = l.borrow();
        (l.bad, l.slots.iter().filter(|s| s.ptr != 0).count())
    });
    assert!(!bad, "allocator pairing/overflow failure");
    assert_eq!(
        live, 0,
        "initialization/setup allocations must pair at teardown"
    );
}
pub fn zero(c: Counts) {
    assert_eq!(
        (c.alloc, c.zeroed, c.realloc),
        (0, 0, 0),
        "whole-host no-text allocations: {c:?}"
    );
}
#[test]
fn all_allocator_entry_points_and_realloc_only_defects_are_visible() {
    start();
    let ((p, q), a) = measured(|| unsafe {
        let l = Layout::from_size_align(64, 8).unwrap();
        let p = std::alloc::alloc(l);
        let q = std::alloc::alloc_zeroed(l);
        assert!(!p.is_null() && !q.is_null());
        (p, q)
    });
    assert_eq!((a.alloc, a.zeroed, a.realloc), (1, 1, 0));
    let (p, r) = measured(|| unsafe {
        std::alloc::realloc(p, Layout::from_size_align(64, 8).unwrap(), 128)
    });
    assert!(!p.is_null());
    assert_eq!((r.alloc, r.zeroed, r.realloc), (0, 0, 1));
    assert_ne!(r.realloc, 0, "a realloc-only defect must fail zero()");
    unsafe {
        std::alloc::dealloc(p, Layout::from_size_align(128, 8).unwrap());
        std::alloc::dealloc(q, Layout::from_size_align(64, 8).unwrap());
    }
    finish();
    assert!(
        std::panic::catch_unwind(|| zero(r)).is_err(),
        "realloc-only activity must trip the zero-allocation assertion"
    );
}

#[test]
fn failed_realloc_preserves_the_original_allocation_pair() {
    start();
    let l = Layout::from_size_align(64, 8).unwrap();
    let p = unsafe { std::alloc::alloc(l) };
    assert!(!p.is_null());
    fail_after(0);
    let (q, c) = measured(|| unsafe { std::alloc::realloc(p, l, 128) });
    assert!(q.is_null());
    assert_eq!((c.alloc, c.zeroed, c.realloc), (0, 0, 1));
    unsafe { std::alloc::dealloc(p, l) };
    finish();
}
