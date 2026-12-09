//! Actual private source, normal configuration, real ledger and global allocator.
use std::{fs, process::Command};
struct Cleanup(std::path::PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn replay_actual_source_zero_allocations_preserves_errors_and_progress() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("tmats-replay-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let _cleanup = Cleanup(dir.clone());
    let header = format!(
        r#"#![allow(dead_code)]
#[path={budget:?}]mod budget;#[path={span:?}]mod span;
pub use budget::{{ManagedBudget,BudgetExhausted}};pub use span::Span;
#[path={domain:?}]mod checksum_domain;#[path={replay:?}]mod replay;#[path={allocator:?}]mod allocator;
use checksum_domain::Raw;use replay::*;use std::io::{{self,Write,ErrorKind}};
"#,
        budget = root.join("src/budget.rs"),
        span = root.join("src/span.rs"),
        domain = root.join("src/checksum_domain.rs"),
        replay = root.join("src/replay.rs"),
        allocator = root.join("tests/public_core_host/allocator.rs")
    );
    let probe = dir.join("probe.rs");
    let exe = dir.join(format!("probe{}", std::env::consts::EXE_SUFFIX));
    fs::write(
        &probe,
        format!("{header}\n{}", include_str!("replay/actual_source.rs")),
    )
    .unwrap();
    let compiled = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .args(["--edition=2024", "-Dwarnings"])
        .arg(&probe)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let result = Command::new(&exe).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    fs::remove_dir_all(dir).unwrap();
}

/// Build the REAL normal library as a temporary binary. Only the probe is
/// appended inside the private module; nothing is exported from the real crate.
/// The global allocator is a separate test-only crate because the source crate
/// keeps forbid(unsafe_code). Its one runtime measures actual Revision replay.
#[test]
fn replay_whole_paged_adapter_has_zero_allocations_after_reader_teardown() {
    use std::path::Path;
    fn copy(a: &Path, b: &Path) {
        fs::create_dir_all(b).unwrap();
        for e in fs::read_dir(a).unwrap() {
            let e = e.unwrap();
            let to = b.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copy(&e.path(), &to);
            } else {
                fs::copy(e.path(), to).unwrap();
            }
        }
    }
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("tmats-paged-replay-{}", std::process::id()));
    let _cleanup = Cleanup(dir.clone());
    copy(&root.join("src"), &dir);
    fs::copy(root.join("../../Cargo.lock"), dir.join("Cargo.lock")).unwrap();
    fs::create_dir_all(dir.join("gate")).unwrap();
    fs::copy(
        root.join("tests/public_core_host/allocator.rs"),
        dir.join("gate/lib.rs"),
    )
    .unwrap();
    fs::write(dir.join("gate/Cargo.toml"), "[package]\nname=\"replay-gate\"\nversion=\"0.0.0\"\nedition=\"2024\"\n[lib]\npath=\"lib.rs\"\n").unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        r#"[package]
name="tmats-paged-replay-probe"
version="0.0.0"
edition="2024"
[workspace]
[[bin]]
name="probe"
path="lib.rs"
[features]
default=["std"]
std=["irig106-types/std"]
[dependencies]
irig106-core="=0.3.0"
irig106-types={version="=0.2.0",default-features=false}
replay-gate={path="gate"}
"#,
    )
    .unwrap();
    let module = dir.join("setup_sequence/mapped/phase/paged.rs");
    let original = fs::read_to_string(&module).unwrap();
    fs::write(
        &module,
        format!(
            "{original}\n{}",
            include_str!("replay/paged_actual_source.rs")
        ),
    )
    .unwrap();
    let lib = dir.join("lib.rs");
    let original = fs::read_to_string(&lib).unwrap();
    fs::write(lib, format!("{original}\nfn main(){{setup_sequence::mapped::phase::paged::replay_allocation_probe();}}\n")).unwrap();
    let out = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["run", "--offline", "--quiet", "-j1", "--manifest-path"])
        .arg(dir.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(dir.join("target"))
        .env("RUSTFLAGS", "-Dwarnings")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    fs::remove_dir_all(dir).unwrap();
}
