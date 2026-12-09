//! Actual-source non-test binary: no hidden library hook or replacement budget.
use std::{fs, process::Command};
#[test]
fn checksum_private_actual_source_has_zero_allocation_and_enforces_exclusive_live_loans() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("tmats-checksum-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    // Compile normal source, not --test: private budget and span unit fixtures
    // are intentionally excluded, and there are no budget/work stubs.
    let header = format!(
        r#"#![allow(dead_code)]
#[path={budget:?}] mod budget;
#[path={span:?}] mod span;
pub use budget::{{ManagedBudget,BudgetExhausted}};
pub use span::Span;
#[path={domain:?}] mod checksum_domain;
#[path={allocator:?}] mod allocator;
use checksum_domain::*;
"#,
        budget = root.join("src/budget.rs"),
        span = root.join("src/span.rs"),
        domain = root.join("src/checksum_domain.rs"),
        allocator = root.join("tests/public_core_host/allocator.rs")
    );
    let body = include_str!("checksum_domain/actual_source.rs");
    let probe = dir.join("probe.rs");
    let exe = dir.join(format!("probe{}", std::env::consts::EXE_SUFFIX));
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let compile = |text: &str| {
        fs::write(&probe, format!("{header}\n{text}")).unwrap();
        Command::new(&rustc)
            .args(["--edition=2024", "-Dwarnings"])
            .arg(&probe)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap()
    };
    let ok = compile(body);
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let result = Command::new(&exe).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let prefix = r#"fn main(){let chunks:[&[u8];1]=[b"A:b;"];let mut b=ManagedBudget::new(1<<20);let mut w=Workspace::admit_with(&mut b,||Raw::new(&chunks)).unwrap();let r=w.recipe(Carrier::RawText,None).unwrap();"#;
    for (name, action, code) in [
        (
            "alias",
            "let _=w.recipe(Carrier::RawText,None);let _=r.parts(&mut Work::default());",
            "E0499",
        ),
        (
            "parts_alias",
            "let mut work=Work::default();let p=r.parts(&mut work).unwrap();let _=w.recipe(Carrier::RawText,None);let _=p.count();",
            "E0499",
        ),
        (
            "parts_clone",
            "let mut work=Work::default();let p=r.parts(&mut work).unwrap();let _=p.clone();",
            "E0599",
        ),
        (
            "move",
            "drop(w);let _=r.parts(&mut Work::default());",
            "E0505",
        ),
        ("clone", "let _=r.clone();", "E0599"),
        ("authority", "let _=r.verified();", "E0599"),
        (
            "forge",
            "let _=Recipe{workspace:&mut w,receiver:0,identity:[0;3],extent:4,omit:None};",
            "E0451",
        ),
    ] {
        let bad = compile(&format!("{prefix}{action}}}"));
        assert!(!bad.status.success(), "{name}");
        assert!(
            String::from_utf8_lossy(&bad.stderr).contains(code),
            "{name} {}",
            String::from_utf8_lossy(&bad.stderr)
        );
    }
    fs::remove_dir_all(dir).unwrap();
}
