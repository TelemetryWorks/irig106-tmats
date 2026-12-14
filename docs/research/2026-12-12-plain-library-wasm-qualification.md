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

## WASI execution and explicit coverage gaps

Owner-authorized cadence change, 2026-12-14 (practicality audit E): the
per-change `Plain library (WASM)` job now performs only the four builds above.
A separate `Plain library (WASI tests, on demand)` job runs EVERY library integration target
(`--test '*'`), in both feature modes, under Wasmtime 48.0.11, serially
(`--test-threads=1`). No four-target sample or substring skip is used.
`--exact` applies to the six skip filters below; these are actual libtest names,
not names prefixed with the integration binary. Local execution confirms
**551 passed across all 96 integration binaries, with exactly 6 filtered out**
per feature mode. The initial 35-test subset was insufficient and is superseded. These are the
#295 qualified counts, not an assertion that future tests cannot grow.

| Integration binary | Exact libtest name skipped | Unsupported requirement |
| --- | --- | --- |
| checksum_domain | `checksum_private_actual_source_has_zero_allocation_and_enforces_exclusive_live_loans` | std::env::temp_dir for the actual-source/compiler harness |
| paged_replay | `replay_actual_source_zero_allocations_preserves_errors_and_progress` | std::env::temp_dir for the actual-source/compiler harness |
| paged_replay | `replay_whole_paged_adapter_has_zero_allocations_after_reader_teardown` | std::env::temp_dir for the actual-source/compiler harness |
| document_admission | `threads_share_one_ledger_with_one_lock_covering_each_whole_admission` | thread spawn, unsupported by wasip1 |
| public_setup_candidate | `allocation_oracle_observes_alloc_and_realloc_and_stays_thread_local` | thread spawn, unsupported by wasip1 |
| public_core_host | `public_core_host::allocator::all_allocator_entry_points_and_realloc_only_defects_are_visible` | catches an intentional panic with catch_unwind; this target aborts |

These are six coverage gaps, NOT passes. The test sources are unchanged; all
six remain enabled in native jobs. Binaries containing only skipped cases still
run and report their exclusions; they are not claimed as positive execution.
The remaining public-Host allocation windows and failed-realloc pairing run,
as do source replay, raw preservation and every other integration test.
Synthetic core-reader coverage does not certify every reader/platform operation.

Library UNIT tests stay native-only for two separate reasons: several controls
in active_index, retirement and revision replay deliberately unwind, which
aborts under WASI; and the 14 runtime inventory pins gated by
`#[cfg(target_pointer_width = "32")]` in src/**/tests.rs mean i686 layout, not
all 32-bit ABIs. For example,
`revision::tests::freeze_descriptor_staging_and_borrow_controls_have_native_and_i686_inventory_pins`
would assert the wrong WASM inventory. That is a unit-test portability gap,
not permission to weaken those pins or alter test/library behavior in this PR.
Compiler/subprocess harnesses and rustdoc execution are not claimed for WASI.
All existing native suites remain required. Bare unknown-unknown is compile-only.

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
The checker inspects the BODIES of only trusted-publishing.yml,
build-binaries.yml and build-binaries-core.yml. For ci.yml it checks only the
filename/regular-file inventory entry, NOT permissions, secrets or commands.
Human review and zizmor guard the ci.yml body; passing the release checker
must not be presented as a body-policy check of this WASM job.
No publishing capability or setup change is introduced.

Acceptance is the completed WASM job at the reviewed PR head, together with
native/i686 and security checks, not this candidate note alone. Keep exact
commands, runtime/compiler identities, skipped coverage and source head visible
in the job log; time-view consumer and other release gates remain separate.

## Remaining ruleset setup (owner/coordinator)

The review found that `Plain library (WASM)` is not among main's required
status contexts. After merge, the owner/coordinator must add that exact check
name to the main ruleset to make a failure block merging. Until then, running
the job on every PR/main push is not the same as enforced merge protection.
No repository settings are changed by this PR.

## Run the retained full suite on demand

```sh
gh workflow run ci.yml --ref main -f wasi_tests=true
gh run list --workflow ci.yml --event workflow_dispatch --limit 5
```

Use a reviewed branch in place of `main` to qualify its immutable event SHA.
The full test commands and six exclusions now live in
[scripts/wasm/run-wasi-tests.sh](../../scripts/wasm/run-wasi-tests.sh), shared by
CI and developer reproduction. The versioned download and hash-before-extract
pin above are retained. Nothing is enabled by a PR or push. To re-enable
per-change execution later requires a reviewed workflow guard change, not a
new test implementation.

In a Linux x86_64 development environment with bash, curl, tar, sha256sum, git
and rustup (outside the guest):

```sh
rustup toolchain install 1.100.1 --profile minimal
rustup target add --toolchain 1.100.1 wasm32-wasip1
bash scripts/wasm/run-wasi-tests.sh
```

The script fetches/verifies only the existing hash-pinned Linux x86_64 runtime,
prints identities, runs both modes and cleans its temporary runtime directory.
It does not grant the guest preopens, environment forwarding or network.
Other platforms can use a Linux x86_64 development VM; the aarch64 archive pin
above remains evidence, not a claim that this x86_64 script supports every host.
Recommend the full suite before every release and after portability/toolchain
changes. No cron is added: with no demonstrated WASM consumer, an intentional
release check keeps the retained runtime coverage available without recurring
per-change cost. Plain WASM compilation remains per change; consumer acceptance
still waits on time views.
