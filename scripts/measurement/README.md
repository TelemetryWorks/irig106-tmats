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
   CANDIDATE list. New/changed calls remain **UNREVIEWED**, even after hashes
   are regenerated. Inspect the source and hand-edit the separate
   `attributions.json` entry keyed by file/fingerprint: category, rationale,
   and a real hook for a measured payload write. The generator never writes
   this table. Inline cfg(test) locations are fixture scope, not automatic
   approvals. Identical duplicate calls get separate occurrence fingerprints.
   Explicitly remove stale approvals for removed/replaced sites; check()
   refuses stale file/fingerprint keys even after hash regeneration.
   Re-run --review-update after explicit review to bind source AND approvals;
   check() refuses UNREVIEWED even when it matches the candidate hash file.
   These commands never run in CI. A new copy into reserved capacity cannot
   become approved just by regenerating hashes.
4. Run `python3 -m unittest discover -s scripts/measurement -p 'test_*.py' -v`.
   Small untimed Rust smoke controls: `python3 scripts/measurement/run.py
   --smoke --output /tmp/tmats-copy-controls` (one process, two build workers).
   The runner invokes `cargo +1.100.1` and `rustc +1.100.1` explicitly;
   install that exact toolchain first, rather than relying on rustup's default.
   These are correctness controls, not baseline timing evidence.
5. Submit code and inventory together. Changes to `matrix.json` require a
   reviewed run-plan change. The independent `fixtures.py` program creates
   literal bytes/schedules; it never imports/builds the crate or parses its
   output. Its wire/text hashes and dimensions are checked against the frozen
   matrix, and against the Rust fixture's dumped original inputs.

Dependabot Cargo.lock or action updates deliberately fail the pinned hash
check too. A maintainer must review the dependency/action change (including
its checksum/SHA and existing dependency-approval policy), check out the PR,
update any genuinely new/changed attributions explicitly, regenerate the
candidate hashes and commit the reviewed inventory update on that PR. A pure
lock/checksum or workflow pin change normally needs only reviewed file hashes.
There is no bot-name exception or automatic approval route.

## CI and scope

`Copy inventory and controls` runs on PRs and main pushes, before compiling
any probe. The cheap Python preflight includes an inserted nonallocating
copy, removal/substitution and unknown-source controls. Runtime copy no-op,
double-count, old-retained and other-payload faults run in separate bounded
children AFTER a valid inventory; each must fail the real byte counter check.
Plain assertion and unmarked signed-policy failures are compiled runtime
classifier controls. A real observer-allocation fault is exercised in both
an empty operation and a Host window: the allocator's observer guard records
it separately and refuses as InvalidInstrumentation BEFORE the Q9 check.
This is not inferred from a hand-set Python flag.
The allocator positive control exercises alloc, alloc_zeroed, realloc and
paired deallocation. Refusal controls distinguish preflight zero copy from a
late discarded copy, then an explicit retry; the public same-Pending control
checks unchanged charge/owner state and AlreadyAccepted after one retry.

Owner-authorized cadence change, 2026-12-14 (audit items D/E): the optional
`Copy traversal measurement (informational)` job runs ONLY on explicit
`workflow_dispatch` with `copy_measurement=true`, at the selected workflow ref.
It never runs on a PR or a push to main. Both probe checkouts fetch depth 2, and missing parents makes
the report incomplete. It is not added to required checks. PRs run no timings. It uses
Cargo release opt-level=3, codegen-units=1, fat LTO, unwind, debug assertions
off and overflow checks off; verbose compiler commands and effective settings
are artifacts. Both passes use the SAME cfg(test) build, with disabled hooks
for timing and enabled hooks for paired observations. Thus timings include
compiled-outcome branches, test-configuration and allocator-wrapper overhead:
they are NOT production-binary latency or a new throughput requirement.

`on-demand.yml` is a reviewed addition to #292's closed workflow inventory
(now seven files); that checker guards only the three inert release workflow
bodies. The measurement inventory pins both CI and on-demand workflow bodies.
Manual jobs have distinct non-required check names. `ci.yml` has no dispatch
trigger or dispatch-skip guards, so a manual run cannot post skipped successes
under its required check names. Human review and zizmor remain necessary; no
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
Only standalone and new setup TEXT have runtime write hooks today. Old
retained and other payload zeros mean **zero by reviewed inventory, not
observed writes**. Faults 3/4 alter the reporting layer and test the zero gate;
they do not detect a new uninstrumented payload write. The fail-closed
source/attribution boundary supplies that detection.

Copy counters describe tmats payload writes, not hardware bandwidth, core's
transport Read, allocator relocation or arbitrary dependency copies.

A successful PR smoke run is NOT a completed baseline. Cite the manual run
ID, exact source and parents, and inspect all 36 completed cells before
accepting a new baseline. A branch qualification does not replace the accepted
main baseline. Reports record `ref`/`ref_name`; `accepted_baseline` can be true
only for a Complete, full-matrix timed run on `refs/heads/main`. Branch runs
always report false even when Complete. Main eligibility still needs human
acceptance before superseding the historical baseline. Compare the same matrix, oracle hashes, release flags and
policy counters against the accepted baseline below; timing differences stay
report-only, never a speed threshold. Sample/private recordings,
idmptmat comparisons and full L1-PERF-001 acceptance remain OPEN. No timing
run is authorized in an agent sandbox. Replay (#291/#293/#294), CLI rendering,
registry assessment and checksum computation are outside this read/find slice.

The first accepted synthetic baseline is
[recorded with source and evidence hashes](../../docs/research/2026-12-12-copy-traversal-measurement-implementation.md#accepted-synthetic-baseline)
from main run 48951386539 at `7ba220eb`. Later diagnostic or attribution
changes do not replace those historical observations. Expected-success TMATS
cell calls use PolicyFailure-labelled expect messages, with a compiled Err
control; transport/deadline and harness I/O errors remain unexpected execution.

## On-demand operation

From a checkout with `gh` authenticated to this repository:

```sh
gh workflow run on-demand.yml --ref main -f copy_measurement=true
# To qualify a reviewed branch, replace main with that branch name.
gh run list --workflow on-demand.yml --event workflow_dispatch --limit 5
gh run download RUN_ID --name copy-traversal-measurement --dir /tmp/tmats-measurement
```

The workflow checks out the immutable event SHA at that ref (no shell ref
input), records parents and runner/tool identities, and retains the same
report/artifact and 36-cell release-profile checks. The exact script invocation
inside GitHub is `python3 scripts/measurement/run.py --timings --output
"$RUNNER_TEMP/copy-measurement"`. Locally use `python3
scripts/measurement/run.py --smoke --output /tmp/tmats-copy-controls` after the
inventory check. Full timing is deliberately refused outside GitHub Actions;
do not spoof its environment or run heavy timings in an agent sandbox.
Recommend a manual comparison before each release and after a deliberate
performance-affecting change. No cron: the tool needs an intentional source
selection and evidence review, and has no new recurring throughput gate.
