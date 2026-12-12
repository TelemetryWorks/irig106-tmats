# Plain-library WASM build qualification

Implementation candidate on main `a0687a62` (#294 merge). Authority:
L1-REL-003, L3-REL-004/007/008, ADR-0015 and the owner-required std policy.
This work does not implement public replay or use the unreviewed enum draft.

## Scope and commands

CI's `Plain library (WASM)` job builds only `irig106-tmats --lib`, with
`--locked`, for **wasm32-unknown-unknown** and **wasm32-wasip1**. Each target
builds in both supported configurations: default std and
`--no-default-features --features std`. Rust 1.100.1 is selected explicitly
through the existing SHA-pinned toolchain action; the log records source HEAD,
rustc -Vv and cargo -V. A failed build fails the job; native success cannot
substitute for it. Existing native/MSRV jobs remain unchanged.

No bindings, wasm-bindgen, new Rust dependency, manifest or Cargo.lock change.
No public signature or runtime instruction changes. This is not no_std,
browser/JavaScript execution, CLI portability, general core-reader I/O support,
complete WASM test coverage or release acceptance. The exact isolated irigtime
consumer declaration/API acceptance remains blocked on bounded time views
(L3-REL-006); a workspace target build is not that consumer.

## Reproduction and minimal correction

The unmodified library failed both targets with E0080 at host.rs's 32-bit
`Host == 37884` assertion. A temporary array-size compiler diagnostic,
restored after measurement, independently reported these target sizes:

| Private control | Existing i686 pin | Both wasm32 targets |
| --- | ---: | ---: |
| Host | 37,884 | 44,808 |
| Scope with Cursor<&[u8]> | 136 | 152 |
| Pending with Cursor<&[u8]> | 120 | 144 |

These are target aggregate-layout differences, not a public ABI guarantee.
The correction excludes wasm32 from the existing 32-bit assertion block and
adds its own three compile-time pins. Native/i686 assertions, all accounting
formulas (which use actual sizes), source layout and behavior stay unchanged.
Both targets then build in both feature modes. No assertion is deleted or
replaced with a permissive inequality; a wrong WASM pin still refuses a build.

## WASI execution and the explicit gap

After the four builds, the same job runs existing library integration targets
`spans`, `raw_items`, `replay` and `public_core_host`, in both feature modes,
under Wasmtime 48.0.11, serially (`--test-threads=1`). Locally each mode passes
**35 tests**: 3 spans, 7 raw-item, 9 replay and 16 public-host tests. The host
suite uses actual core readers over synthetic in-memory bytes, checks typed
refusals/retirement and executes first-boundary zero-allocation windows.
This exercises those specific paths; it is not a blanket core/WASI certificate.

Exactly one test is filtered out by its full name:
`public_core_host::allocator::all_allocator_entry_points_and_realloc_only_defects_are_visible`.
Its sensitivity control deliberately panics and expects catch_unwind to catch
that panic. The first unfiltered WASI attempt aborted at that control; the
WASI panic strategy does not unwind. The test source is unchanged and the
control remains unfiltered in all native jobs. WASI allocation windows and
failed-realloc pairing still run; the missing WASI panic-catching sensitivity
is a coverage gap, not a passed control. No private unit/compiler-subprocess
harness or rustdoc execution is claimed for WASI. All existing native suites
remain required. The bare unknown-unknown target is compile-only.

Rust documents the target boundaries separately:
[unknown-unknown](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html),
[wasip1](https://doc.rust-lang.org/rustc/platform-support/wasm32-wasip1.html).
In particular, std availability does not imply every OS operation or unwinding
is supported. No library code or test is changed to hide such a limitation.

## Runtime pin and workflow policy

Wasmtime is a CI/developer executable, not a Cargo dependency. Download the
versioned archive, check SHA-256 BEFORE extraction or execution, then extract
only its executable. The upstream release asset API digest and the downloaded
bytes were compared locally on 2026-12-12:

| Archive under the [v48.0.11 release](https://github.com/bytecodealliance/wasmtime/releases/tag/v48.0.11) | SHA-256 |
| --- | --- |
| wasmtime-v48.0.11-x86_64-linux.tar.xz (CI) | `662d75719d9619feb70f4b365592c195dc9f62adf9707d4c7f10b0feac938192` |
| wasmtime-v48.0.11-aarch64-linux.tar.xz (local) | `b849d6f371f4affed3e2ad81183dfa0ce15db71e6fdf5f1c0c65f46cd0854ec7` |

Runtime identity: `wasmtime 48.0.11 (4a166e807 2026-12-04)`.
No install-script pipe, floating runtime download or new action is used.
The runner grants no filesystem preopens, guest environment forwarding or
network. The Ubuntu 24.04 job has read-only repository rights, nonpersisted
checkout credentials, two build workers and a 15-minute deadline.

This deliberately reviews a new job INSIDE the existing ci.yml entry in
#292's six-file inventory. No workflow file is added, and the three release
workflow bodies/allowlists, authority checks and filename inventory are
unchanged. The release policy command and all 21 Python regression tests pass.
No publishing capability or setup change is introduced.

Acceptance is the completed WASM job at the reviewed PR head, together with
native/i686 and security checks, not this candidate note alone. Keep exact
commands, runtime/compiler identities, skipped coverage and source head visible
in the job log; time-view consumer and other release gates remain separate.
