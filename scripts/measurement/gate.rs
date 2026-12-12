//! Separate measurement allocator crate; production library still forbids unsafe.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::{Cell, RefCell},
};
#[derive(Clone, Copy, Default, Debug)]
pub struct Counts {
    pub alloc: usize,
    pub zeroed: usize,
    pub realloc: usize,
    pub dealloc: usize,
    pub requested: usize,
    pub peak: usize,
    pub live: usize,
}
#[derive(Clone, Copy, Default)]
struct Slot {
    ptr: usize,
    size: usize,
}
const N: usize = 1 << 19;
thread_local! {
 static ON:Cell<bool>=const{Cell::new(false)};
 static WORK:Cell<bool>=const{Cell::new(true)};
 static FAULT:Cell<u8>=const{Cell::new(0)};
 static STEADY:Cell<[usize;3]>=const{Cell::new([0;3])};
 static PHASE:Cell<usize>=const{Cell::new(0)};
 static TRANSPORT:Cell<usize>=const{Cell::new(0)};
 static COUNT:Cell<Counts>=Cell::new(Counts::default());
 static COPY:Cell<[usize;4]>=const{Cell::new([0;4])};
 static SLOTS:RefCell<Vec<Slot>>=const{RefCell::new(Vec::new())};
 static BAD:Cell<bool>=const{Cell::new(false)};
 static OBSERVER:Cell<usize>=const{Cell::new(0)};
 static OBSERVED_ALLOCS:Cell<[usize;3]>=const{Cell::new([0;3])};
}
// Only measurement bookkeeping is attributed here. Library work/oracle
// assertions stay outside this guard, so their failures cannot be relabelled.
pub fn observer<T>(f: impl FnOnce() -> T) -> T {
    struct End;
    impl Drop for End {
        fn drop(&mut self) {
            OBSERVER.with(|c| c.set(c.get() - 1));
        }
    }
    OBSERVER.with(|c| c.set(c.get() + 1));
    let end = End;
    let value = f();
    drop(end);
    value
}
pub fn observer_allocations() -> [usize; 3] {
    OBSERVED_ALLOCS.with(Cell::get)
}
pub fn check_observer() {
    assert_eq!(
        observer_allocations(),
        [0; 3],
        "InvalidInstrumentation: observer/harness allocation inside measured window"
    );
}
pub fn inject_observer_fault() {
    if FAULT.with(Cell::get) == 5 {
        std::hint::black_box(vec![0u8; 64]);
    }
}
pub fn enabled() -> bool {
    WORK.with(Cell::get)
}
pub fn pause<T>(f: impl FnOnce() -> T) -> T {
    let on = ON.with(|c| c.replace(false));
    let work = WORK.with(|c| c.replace(false));
    let t = f();
    ON.with(|c| c.set(on));
    WORK.with(|c| c.set(work));
    t
}
pub fn copy(kind: usize, n: usize) {
    if enabled() {
        COPY.with(|c| {
            let mut a = c.get();
            a[kind] += n;
            c.set(a)
        })
    }
}
pub fn transport(n: usize) {
    if enabled() {
        TRANSPORT.with(|c| c.set(c.get() + n))
    }
}
pub fn transport_count() -> usize {
    TRANSPORT.with(Cell::get)
}
pub fn phase(n: usize) {
    if enabled() {
        PHASE.with(|c| c.set(c.get() + n))
    }
}
pub fn phase_count() -> usize {
    PHASE.with(Cell::get)
}
pub fn steady() -> [usize; 3] {
    STEADY.with(Cell::get)
}
pub fn note_steady(a: [usize; 3]) {
    STEADY.with(|c| {
        let old = c.get();
        c.set(std::array::from_fn(|i| old[i].max(a[i])))
    })
}
pub fn set_fault(n: u8) {
    FAULT.with(|c| c.set(n))
}
pub fn copies() -> [usize; 4] {
    let mut a = COPY.with(Cell::get);
    match FAULT.with(Cell::get) {
        1 => a = [0; 4],
        2 => a = a.map(|x| x * 2),
        3 => a[2] += 1,
        4 => a[3] += 1,
        _ => {}
    }
    a
}
pub fn counts() -> Counts {
    COUNT.with(Cell::get)
}
pub fn start(on: bool) {
    OBSERVED_ALLOCS.with(|c| c.set([0; 3]));
    TRANSPORT.with(|c| c.set(0));
    STEADY.with(|c| c.set([0; 3]));
    SLOTS.with(|s| {
        let mut s = s.borrow_mut();
        s.resize(N, Slot::default());
        s.fill(Slot::default())
    });
    COUNT.with(|c| c.set(Counts::default()));
    COPY.with(|c| c.set([0; 4]));
    BAD.with(|b| b.set(false));
    ON.with(|c| c.set(on));
    WORK.with(|c| c.set(on));
}
pub fn resume() {
    ON.with(|c| c.set(true));
    WORK.with(|c| c.set(true));
}
pub fn reset_window(on: bool) {
    OBSERVED_ALLOCS.with(|c| c.set([0; 3]));
    TRANSPORT.with(|c| c.set(0));
    let live = counts().live;
    COUNT.with(|c| {
        c.set(Counts {
            live,
            peak: live,
            ..Counts::default()
        })
    });
    COPY.with(|c| c.set([0; 4]));
    STEADY.with(|c| c.set([0; 3]));
    ON.with(|c| c.set(on));
    WORK.with(|c| c.set(on));
}
pub fn stop() {
    ON.with(|c| c.set(false));
    WORK.with(|c| c.set(false));
    check_observer();
    assert!(
        !BAD.with(Cell::get),
        "InvalidInstrumentation: allocation tracker pairing/overflow"
    );
}
fn remove(s: &mut [Slot], ptr: usize) -> Option<usize> {
    let mut i = (ptr >> 4).wrapping_mul(0x9e3779b1) & (N - 1);
    for _ in 0..N {
        if s[i].ptr == 0 {
            return None;
        }
        if s[i].ptr == ptr {
            let size = s[i].size;
            s[i].ptr = 1;
            return Some(size);
        }
        i = (i + 1) & (N - 1)
    }
    None
}
fn insert(s: &mut [Slot], ptr: usize, size: usize) -> bool {
    let mut i = (ptr >> 4).wrapping_mul(0x9e3779b1) & (N - 1);
    for _ in 0..N {
        if s[i].ptr <= 1 {
            s[i] = Slot { ptr, size };
            return true;
        }
        i = (i + 1) & (N - 1)
    }
    false
}
fn event(kind: u8, old: usize, new: usize, size: usize) {
    let _ = ON.try_with(|on| {
        if !on.get() {
            return;
        }
        if kind < 3 && OBSERVER.try_with(|c| c.get() > 0).unwrap_or(false) {
            let _ = OBSERVED_ALLOCS.try_with(|c| {
                let mut a = c.get();
                a[kind as usize] += 1;
                c.set(a)
            });
        }
        let _ = COUNT.try_with(|c| {
            let mut n = c.get();
            match kind {
                0 => n.alloc += 1,
                1 => n.zeroed += 1,
                2 => n.realloc += 1,
                _ => n.dealloc += 1,
            };
            if kind != 3 {
                n.requested += size
            }
            let _ = SLOTS.try_with(|s| {
                let mut s = s.borrow_mut();
                if kind == 3 || (kind == 2 && new != 0) {
                    if let Some(bytes) = remove(&mut s, old) {
                        n.live -= bytes
                    } else {
                        let _ = BAD.try_with(|b| b.set(true));
                    }
                }
                if kind != 3 && new != 0 {
                    if !insert(&mut s, new, size) {
                        let _ = BAD.try_with(|b| b.set(true));
                    }
                    n.live += size;
                    n.peak = n.peak.max(n.live)
                }
            });
            c.set(n)
        });
    });
}
struct Counter;
// SAFETY: unchanged System pointer/layout forwarding; fixed prepaid TLS, no allocation in event.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        event(0, 0, p as usize, l.size());
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(l) };
        event(1, 0, p as usize, l.size());
        p
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, l, n) };
        event(2, p as usize, q as usize, n);
        q
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        event(3, p as usize, 0, 0);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static ALLOCATOR: Counter = Counter;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_entry_points_and_pairing_are_live() {
        start(true);
        let l = Layout::from_size_align(32, 8).unwrap();
        unsafe {
            let p = std::alloc::alloc(l);
            let q = std::alloc::alloc_zeroed(l);
            let p = std::alloc::realloc(p, l, 64);
            std::alloc::dealloc(p, Layout::from_size_align(64, 8).unwrap());
            std::alloc::dealloc(q, l)
        }
        let n = counts();
        stop();
        assert_eq!(
            (n.alloc, n.zeroed, n.realloc, n.dealloc, n.live),
            (1, 1, 1, 2, 0)
        );
        assert!(n.requested > 0);
    }
}
