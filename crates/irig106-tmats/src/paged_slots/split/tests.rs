use super::*;
use crate::paged_slots::tests::{append, fixture, inventory};

#[test]
fn disjoint_target_and_rest_are_the_actual_items_across_every_boundary() {
    let (mut store, mut budget) = fixture();
    let mut w = Work::default();
    for value in 0..4097 {
        append(&mut store, value, &mut budget, &mut w);
    }
    for target in [0, 1, 15, 16, 17, 255, 256, 257, 4095, 4096] {
        let expected = (
            std::ptr::from_ref(&store),
            store.identity().0,
            store.len,
            store.height,
            store.heap,
        );
        let pointers: Vec<_> = (0..store.len())
            .map(|i| std::ptr::from_ref(store.get(i).unwrap()))
            .collect();
        let charged = budget.charged();
        let before = w.steps;
        {
            let Split {
                target: item,
                mut rest,
            } = store.split(target, &mut w).unwrap();
            assert!(w.steps - before <= 8 * LEVELS + 8);
            assert_eq!(std::ptr::from_ref(item), pointers[target]);
            assert_eq!(rest.association(), expected);
            assert!(rest.used <= 2 * LEVELS + 2);
            assert!(rest.get(target, &mut w).is_none());
            assert!(rest.get(pointers.len(), &mut w).is_none());
            assert!(rest.get_mut(target, &mut w).is_none());
            assert!(rest.get_mut(pointers.len(), &mut w).is_none());
            *item += 100_000;
            // The target stays borrowed while every other lookup occurs. Returned
            // references cannot be held across a second Rest::get_mut call.
            for index in (0..pointers.len()).rev().filter(|i| *i != target) {
                let before = w.steps;
                let other = rest.get(index, &mut w).unwrap();
                assert_eq!(std::ptr::from_ref(other), pointers[index]);
                assert_eq!(*other, index);
                assert!(w.steps - before <= 3 * LEVELS + 5);
                let before = w.steps;
                let other = rest.get_mut(index, &mut w).unwrap();
                assert_eq!(std::ptr::from_ref(other), pointers[index]);
                assert_eq!(*other, index);
                assert!(w.steps - before <= 3 * LEVELS + 5);
            }
            assert_eq!(*item, target + 100_000);
            *item = target;
            assert_eq!(rest.association(), expected);
        }
        assert_eq!(budget.charged(), charged);
        assert_eq!(inventory(&store), charged);
    }
    assert!(matches!(
        store.split(store.len(), &mut w),
        Err(Error::Inconsistent)
    ));
}
#[test]
fn rest_edits_and_unwind_do_not_move_or_replace_the_outer_directory() {
    let (mut store, mut budget) = fixture();
    let mut w = Work::default();
    for i in 0..257 {
        append(&mut store, i, &mut budget, &mut w);
    }
    let identity = store.identity();
    let before = budget.charged();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Split { target, mut rest } = store.split(16, &mut w).unwrap();
        *target = 900;
        *rest.get_mut(256, &mut w).unwrap() = 901;
        panic!("lease release, not a transaction rollback");
    }));
    assert!(result.is_err());
    assert_eq!(store.identity(), identity);
    assert_eq!(budget.charged(), before);
    assert_eq!(store.get(16), Some(&900));
    assert_eq!(store.get(256), Some(&901));
    // This raw substrate intentionally supplies no rollback for caller edits;
    // transaction staging guards must precede any publication into either loan.
    assert!(store.split(16, &mut w).is_ok());
}

#[test]
fn actual_lease_shape_compiles_but_aliasing_directory_replacement_and_escape_do_not() {
    // Compile the ACTUAL private modules, without publishing a test hook or
    // changing library unsafe policy. Only the unused budget token is stubbed.
    let module = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/paged_slots.rs");
    let directory = std::env::temp_dir().join(format!("tmats-split-borrow-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(directory.clone());
    // Copy bytes unchanged into conventional module paths; #[path] on a
    // standalone .rs changes Rust's child-module directory resolution.
    std::fs::create_dir_all(directory.join("paged_slots")).unwrap();
    std::fs::copy(&module, directory.join("paged_slots/mod.rs")).unwrap();
    for child in ["split.rs", "batch.rs"] {
        std::fs::copy(
            module.parent().unwrap().join("paged_slots").join(child),
            directory.join("paged_slots").join(child),
        )
        .unwrap();
    }
    let prelude = r#"#![allow(dead_code)]
mod budget { pub struct BudgetReservation<'a>(pub &'a ()); }
mod paged_slots;
use paged_slots::{{PagedSlots, Work}};
"#;
    let cases = [
        (
            "pass",
            "fn main() { let mut s = PagedSlots::<usize>::new(); let mut w = Work::default(); let split = s.split(0, &mut w).unwrap(); *split.target = 1; let mut rest = split.rest; if let Some(item) = rest.get_mut(1, &mut w) { *item = 2; } }",
            None,
        ),
        (
            "outer",
            "fn main() { let mut s = PagedSlots::<usize>::new(); let mut w = Work::default(); let split = s.split(0, &mut w).unwrap(); s = PagedSlots::new(); *split.target = 1; }",
            Some("E0506"),
        ),
        (
            "move",
            "fn main() { let mut s = PagedSlots::<usize>::new(); let mut w = Work::default(); let split = s.split(0, &mut w).unwrap(); drop(s); *split.target = 1; }",
            Some("E0505"),
        ),
        (
            "alias",
            "fn main() { let mut s = PagedSlots::<usize>::new(); let mut w = Work::default(); let split = s.split(0, &mut w).unwrap(); let mut rest = split.rest; let a = rest.get_mut(1, &mut w).unwrap(); let b = rest.get_mut(1, &mut w).unwrap(); *a += *b; }",
            Some("E0499"),
        ),
        (
            "payload",
            "fn main() { let s = PagedSlots::<Vec<u8>>::new(); let mut w = Work::default(); let plan = s.plan_batch(1, &mut w).unwrap(); let token = budget::BudgetReservation(&()); let _ = s.prepare_generated(plan, &token, &mut w, |_| Ok(Vec::new())); }",
            Some("E0277"),
        ),
        (
            "escape",
            "fn escape() -> &'static mut usize { let mut s = PagedSlots::<usize>::new(); s.split(0, &mut Work::default()).unwrap().target } fn main() {}",
            Some("E0515"),
        ),
    ];
    for (name, body, expected) in cases {
        let source = directory.join(format!("{name}.rs"));
        std::fs::write(&source, format!("{prelude}\n{body}")).unwrap();
        let compiler = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let output = std::process::Command::new(compiler)
            .args(["--edition=2024", "--emit=metadata", "--crate-type=bin"])
            .arg(&source)
            .arg("--out-dir")
            .arg(&directory)
            .output()
            .unwrap();
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        match expected {
            None => assert!(output.status.success(), "{name}: {diagnostics}"),
            Some(code) => {
                assert!(!output.status.success(), "{name} unexpectedly compiled");
                assert!(diagnostics.contains(code), "{name}: {diagnostics}");
            }
        }
    }
}
