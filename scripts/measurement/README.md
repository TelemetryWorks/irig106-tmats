# Copy and traversal evidence

Implements the [reviewed #296 contract](../../docs/research/2026-12-12-copy-traversal-measurement-contract.md).
No production source, Cargo manifest/lock, public item or dependency changes.
The temporary Cargo workspace uses the existing core/types versions and a
separate counting allocator crate, like #291. It is not published.

## Contributor workflow: deliberate inventory review

1. Run `python3 scripts/measurement/inventory.py` BEFORE probes. PR CI does
   this too. A changed library file, copy site, fixture, measurement driver or
   reviewed CI body refuses with InvalidInstrumentation. Do not bypass it.
2. Review the changed source and its ownership/copy domain. Add attribution
   and a runtime hook for any new payload copy; identify nonpayload calls
   explicitly. Check aliases, macros, loops and generated inputs too. The
   conservative primitive inventory is not a Rust type inference engine;
   complete file hashes bind the remaining syntax. Dependencies remain bound
   by Cargo.lock, not claimed as internally copy-instrumented.
3. Run `python3 scripts/measurement/inventory.py --review-update` to write a
   CANDIDATE list. Review its complete file/site/count/hash diff with the code.
   The command never runs in CI. A new source file or uninstrumented copy into
   existing capacity must fail until this review is complete. Never approve an
   attribution merely because the generator produced it.
4. Run `python3 -m unittest discover -s scripts/measurement -p 'test_*.py' -v`.
   Small untimed Rust smoke controls: `python3 scripts/measurement/run.py
   --smoke --output /tmp/tmats-copy-controls` (one process, two build workers).
   These are correctness controls, not baseline timing evidence.
5. Submit code and inventory together. Changes to `matrix.json` require a
   reviewed run-plan change. The independent `fixtures.py` program creates
   literal bytes/schedules; it never imports/builds the crate or parses its
   output. Its wire/text hashes and dimensions are checked against the frozen
   matrix, and against the Rust fixture's dumped original inputs.

## CI and scope

`Copy inventory and controls` runs on PRs and main pushes, before compiling
any probe. The cheap Python preflight includes an inserted nonallocating
copy, removal/substitution and unknown-source controls. Runtime copy no-op,
double-count, old-retained and other-payload faults run in separate bounded
children AFTER a valid inventory; each must fail the real byte counter check.
The allocator positive control exercises alloc, alloc_zeroed, realloc and
paired deallocation. Refusal controls distinguish preflight zero copy from a
late discarded copy, then an explicit retry; the public same-Pending control
checks unchanged charge/owner state and AlreadyAccepted after one retry.

The optional `Copy traversal measurement (informational)` job runs ONLY on
main pushes. It is not added to required checks. PRs run no timings. It uses
Cargo release opt-level=3, codegen-units=1, fat LTO, unwind, debug assertions
off and overflow checks off; verbose compiler commands and effective settings
are artifacts. Both passes use the SAME cfg(test) build, with disabled hooks
for timing and enabled hooks for paired observations. Thus timings include
compiled-outcome branches, test-configuration and allocator-wrapper overhead:
they are NOT production-binary latency or a new throughput requirement.

`ci.yml` remains in #292's six-file workflow inventory; that checker guards
only the three inert release workflow bodies. The measurement inventory now
also pins the reviewed CI body. Human review and zizmor remain necessary; no
publication permission, secret, tool/action or registry dependency is added.

The runner admits exactly 36 cells, two warm-ups, five informational timing
observations and one paired pass. Each external child has a 300 s wall cap
and 2 GiB address-space ceiling; setup/build is bounded separately, with a
15-minute suite cap and 30-minute outer job. Only owned process groups are
killed. A timeout/crash/missing result is Incomplete (exit 2), never zero
work or a Q9/D1/copy failure. A witnessed oracle/policy failure exits 1;
invalid source/counters/profile/window exits 3. Missing cells remain NotRun.
No automatic retries or post-hoc removal of slow cells.

The gate/report mapping is the contract's normative table. Flat ingest
allocations/work (#256), setup/initialization allocations, core-only counts,
teardown and ALL timings are report-only. Host steady non-setup windows and
all explicit views require alloc=alloc_zeroed=realloc=0. Exact payload copies,
ledger/inventory checkpoints, post-reader views, current strict D1 bounds and
independent extent/byte oracles gate the corresponding routes. Oracle scans
and reports are outside timed and per-delivery allocation/work windows.
Copy counters describe tmats payload writes, not hardware bandwidth, core's
transport Read, allocator relocation or arbitrary dependency copies.

A successful PR smoke run is NOT a completed baseline. The first baseline
can exist only after merge; cite the matching main-push run ID and inspect
all 36 completed cells before accepting it. Sample/private recordings,
idmptmat comparisons and full L1-PERF-001 acceptance remain OPEN. No timing
run is authorized in an agent sandbox. Replay (#291/#293/#294), CLI rendering,
registry assessment and checksum computation are outside this read/find slice.
