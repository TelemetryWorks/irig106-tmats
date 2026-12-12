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

## Evidence and remaining run acceptance

Local validation is UNTIMED: Python inventory/classifier controls, the separate
allocator positive control, four runtime copy-counter faults and small real
Rust route/view/refusal checks. No local benchmark or large synthetic timing
was run. Normal native/i686/WASM regressions remain in existing CI.

PR control run `48944247933` passed the inventory and initial untimed route
checks at `e8289cca9`; it is not timing evidence. Further refinements add
phase-counter attribution, strict observation/profile checks and a positive
multi-span assertion. Final matching-head CI validation is linked from the PR. Heavy timing is guarded
by main-push only, non-required. Consequently this PR cannot claim executed
36-cell baseline evidence before merge. After merge, inspect the exact-source
main run and cite its ID; incomplete, resolution-limited and NotRun outcomes
remain explicit. All time/rate observations are informational, including slow
completed runs. No claim about the historical 100 Mbit/s context is made.

The runner retains raw observations, paired allocation/copy/work counts,
independent fixture hashes, source/parent identity, compiler/profile/runner
identity and source/probe deltas. It uploads partial artifacts on failure.
The cfg(test) probe and disabled-but-compiled observer overhead are explicitly
NOT exact production-binary latency. No idmptmat or private sample was used.
