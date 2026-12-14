# Current-route copy and traversal measurement implementation

Base: main `b2bbfaaf` (#296). Implements the accepted
[measurement contract](2026-12-12-copy-traversal-measurement-contract.md).
No Rust library/public API, Cargo manifest, lockfile or dependency changes.
No measurement is substituted for the outstanding #256 repair, registry,
public replay, sample/reference comparisons or release acceptance.

## Implementation and contribution boundary

The [runner and contributor instructions](../../scripts/measurement/README.md)
define the deliberate reviewed inventory update. PR CI checks complete source
closure hashes and conservative per-file copy sites BEFORE a probe build.
Unknown/changed files, calls, fingerprints, counts and attribution refuse.
Inserted nonallocating copy, removed/substituted call and unknown generated
source controls prove this does not rely on allocation detection. Runtime
counter faults independently prove sensitivity AFTER valid source preflight.
A hash mismatch alone is never called a runtime copy-policy kill.

The 36-cell matrix fixes 4,097 static-Q owners (4,096 silent links plus 0xfffc),
8,190 interleaved fragments at the largest scale, and default core DATA policy.
Single-owner wires include an oversoft multi-span body corroborated by the
next header using core's seek-checked reader. The immutable synthetic slice
is explicitly stable; there is no stream opt-in or DATA-verification opt-out. The Python builder uses
literal schedules and struct-packed headers; it does not implement a reader
or derive expected text from production parsing. Both wire and original text
must match its independent bytes and the precommitted matrix hashes.

The copied source keeps its existing test-only work counters. A separate
allocator has prepaid pointer/size tracking and counts all three allocation
entry points, requests, live/peak storage and deallocation pairing. Hooks
at the two real payload sites count standalone and new setup TEXT separately.
The forwarding stable-source Read counts actual core transport transfers in
a separate dimension, including lookahead reads; it is never setup-copy work.
Returned reports and independent oracles run outside observed windows. Views
are checked after reader, buffer and pool destruction. Memory A checkpoints
use recursive live inventories; drop still never refunds.

Host work uses the reviewed raw/page/catalog/freeze bounds and an independent
current-fact version oracle, isolating changed snapshot work from unchanged
target checks. Static-Q zero-change oracle checks inspect current active/S
facts, not the archive. Heavy changes may inspect independent phase relations
OUTSIDE observation windows. Flat work is report-only, never excused as Host
Q9 work. Allocation, copy, work and oracle failures stay separate from
incomplete execution and invalid instrumentation.

## Current cadence (owner-authorized 2026-12-14)

Timing is now an explicit workflow_dispatch tool, not a main-push job.
[Commands and baseline comparison](../../scripts/measurement/README.md#on-demand-operation)
retain the same release flags, report/artifact, counter controls and acceptance
checks. Cheap inventory/untimed controls remain per change. The historical
accepted main-push run below is unchanged; manual branch evidence is not a
replacement baseline or full performance acceptance.

## Accepted synthetic baseline

The coordinator accepted the first main-push baseline from
[run 48951386539, attempt 1](https://github.com/TelemetryWorks/irig106-tmats/actions/runs/48951386539),
following #297's merge. Both Copy inventory and controls and the then-main-only
Copy traversal measurement job completed successfully.

- Source: `7ba220eb7a4fdcd4eff96d2d2e2d3d639e152cf8` (main).
- Parents: `b2bbfaafb58676b1dc5892f32f06ab81d2eb57a1` and
  `02e938ad9f5041f54a262a098d13896c11b0fa9d`.
- Artifact: `copy-traversal-measurement`, ID `16607396190`.
  Its `report.json` SHA-256 is
  `83b0e3325e32a3a74080fb3caf4a334138519f59e5ca5ed3435b01f144f0d76a`.
- Report: releaseMeasurement, outcome Complete, accepted_baseline true;
  exactly 36/36 cells Complete, in the fixed order, none NotRun or
  resolution-limited; eight observations per cell with the paired pass last.
- Gates: Host steady and observer allocations [0,0,0]; views allocate/copy
  zero; document copies equal D and Host/flat copies equal S; live ledger and
  inventory agree; fixture hashes match; Q22 and strict D1 checks pass.
  Flat ingest allocation/work remains report-only.
- Controls: counter faults 1–4 killed; assertion, observer, allocator,
  refusal/retry and signed-policy controls pass their expected outcomes.
- Build: Rust/Cargo 1.100.1, x86_64-unknown-linux-gnu, Ubuntu image
  20261129.29.1; opt-level 3, fat LTO, one codegen unit, unwind, debug
  assertions/overflow checks off, ambient compiler overrides null. The actual
  release compiler invocation is archived, not inferred from a profile name.

All durations/rates are **report-only**, with no approved throughput floor.
The largest individual timed observation was about 0.376 s. The longest
recorded libtest whole-cell elapsed time was 3.04 s (view:host:q:4097), well
inside the 300 s resource cap; these are different timing scopes. The release
build took 1m 16s against the 600 s build cap. The large 4 MiB, 8,192-fragment,
4,096-owner and 4,097-owner cells all completed within the bounded suite.

This accepts the synthetic current-route baseline only. Authorized
sample/reference and idmptmat comparisons, full L1-PERF-001 acceptance,
#256 repair and other release gates remain open. The cfg(test) probe and
disabled-but-compiled observers are NOT exact production-binary latency.
No private recording or local timing run was used. The raw source, parent,
compiler/profile/runner, probe-delta and paired observations remain tied to
this historical run; subsequent diagnostic/checker changes do not rewrite it.

## #297 review corrections (R1–R4)

The original `734ff4d01` smoke run did not pin three outcome distinctions or
checkout parents correctly. It also generated nonpayload approvals instead
of recording independent per-site review. Those claims are superseded here:

- Every measurement `assert!` and `assert_eq!`, including matches/caps/D1
  checks, now emits PolicyFailure. Existing signed-policy libtest controls
  have an explicit assertion-control classifier: a witnessed failure is
  PolicyFailure, never a counter/configuration error. Hook-needle mismatches
  are InvalidInstrumentation; timeouts, signals and missing results remain
  Incomplete. The smoke includes compiled plain-assert and unmarked-variant
  failures, not only Python log strings.
- `attributions.json` is separate, explicit review data keyed by file and
  scoped call fingerprint (including duplicate occurrence). Discovery writes
  UNREVIEWED for new/changed sites; updating the candidate hash inventory
  cannot approve them. Existing production sites were reviewed as scalar/
  descriptor work, bounded stack proofs, the two actual payload writes, or
  specifically excluded output/display operations. Inline test modules and
  test helpers are located as fixtures; classification still needs an entry.
- A nonallocating allocator-side observer guard records allocations made by
  measurement bookkeeping separately from library work. Actual injected
  observer allocations in an empty operation and in a Host no-text window
  both produce InvalidInstrumentation before a Q9 assertion. The production
  allocation gate remains independent. This supersedes the earlier reliance
  on Python flags alone for this false-alarm control.
- Both measurement checkouts use depth 2. An empty parent list now prevents
  measurement acceptance. The first completed main baseline must contain
  the actual merge/source SHA and its nonempty parents.

The primitive inventory also includes append, slice-internal copies,
read_exact/read_to_end, splice, resize and concat. Old-retained/other payload
zeros are **zero by reviewed inventory, not observed writes**; no runtime
hook exists in those categories today. Reporting-layer faults 3/4 prove the
zero gate, not detection of an uninstrumented new copy. New-site detection
belongs to the independent attribution/inventory boundary.

The pre-merge validation was untimed. The revised local smoke completed ten small
route/view cells, four reporting-counter faults, the two assertion classifier
controls, baseline and faulty observer windows, allocator entry points,
refusal/retry and the existing signed-policy variants. The accepted main
release/LTO run above now supplies the 36-cell timing evidence; it does not
turn these local controls into timing observations.

## Accepted-baseline follow-up

Expected-success TMATS calls inside cells now use
`.expect("PolicyFailure: ...")`, so a returned library error is a witnessed
policy failure. A deliberately refused document admission pins that path in
the untimed smoke. Core transport/deadline, artifact I/O and harness-argument
failures remain unexpected execution failures rather than invented Q9/D1
violations. No library implementation changes.

The inventory checker now rejects stale attribution keys, including entries
for removed files, even after candidate hashes are regenerated. Contributors
must explicitly prune approvals for removed/replaced calls before updating
the inventory; the updater never edits the review table. Two stale-entry
controls pin this refusal. These are measurement-script corrections requested
alongside the baseline documentation, not new measurement policy or a new
accepted timing run.
