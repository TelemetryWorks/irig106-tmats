# E3b private atomic core-input preparation

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Implement [the approved lifecycle](2026-12-01-atomic-core-input-preparation-contract.md)
after #236 APPROVE `e467d013`, merged `8228af27`. Tests/design first. Private
source-to-input preparation only; supplied observation/format/version/scope
remains unqualified. No host policy, public API or real record producer.

Count original DATA slices and nonempty prefix-stripped text spans without
allocation, validate raw prefix/ranges and supplied observation, then reserve
one full temporary/retained peak. Construct the temporary reference/piece Vecs
beneath that token; build/validate through E3a, check actual simultaneous peak
while both temporary buffers live, drop inputs, then commit retained bytes once.
No standalone span-list debit, nested reservation, coalescing or second text copy.
Use actual core ranges/unaltered subslices with unknown block labels as None.

Non-text routing precedes counting/preparation. Existing unchanged events and
prepaid witnesses return all events at zero growth; no resource refusal becomes
a fabricated stop, cut, source-less packet or EOF. No returned-event archive,
summary/discard policy or claim of complete host provenance is introduced.

In-validation geometry must be load-bearing on this new path: a private input
builder may yield two contiguous pieces with the same count/total but a shifted
split, which only the final original-span association must reject. Real-reader
oracles compare against the approved externally prepared path; full snapshots
pin refusal/retry and retained inventory excludes every temporary capacity.
The first-public B1c/E3 tests/-crate allocator counter stays HARD and pending.
No unsafe-policy change, hidden public hook, dependency or registry activation.

## Concrete implementation and validation

`mapped/inputs.rs` contains the private count/temporary-owner/exact-buffer
helpers and concrete core append path. Header association precedes preview;
no-text preview returns through the unchanged shared path before counting.
Text preflight checks original prefix/relative bounds and short DATA, and uses
the shared count charge for retained provenance. The single reservation covers
the two-Vec temporary inline/capacities and all retained/replacement backing.
There is no PairedDataSpans debit or nested admission. Generated pieces use
actual core DATA boundaries with block None. The existing source-bound capture,
pair builder, post-build validation, actual peak and retained commit are reused.
No source/input view escapes the temporary-owner scope before the final commit.

The private builder seams can substitute foreign inputs or fail allocations;
they are not public extension points. The new short-DATA error wraps the
existing Format1DataError privately, never a semantic invalid/cut verdict.
Counts do not authorize a source: final validation still checks receiving byte
pointers, exact descriptor count/geometry, scalar association and original core
payload. Contiguous wrong-split inputs reach this final check, giving #236's
requested geometry defence a non-redundant refusal fixture.

Tests/design first at `3c3851f1`; draft #237 opened before implementation
follow-ups. MSRV 1.85 workspace/all features: **714 passed**, including **171
library tests** and **14 doctests**. Stable Clippy across all targets/features,
rustdoc with warnings denied, formatting, trace freshness, diff whitespace and
379 relative Markdown links (seven anchors) pass. No local i686 or allocation
counter claim; ordinary count/overflow library seams remain on the CI target.

Fourteen compiled mutants were killed by separate full-library invocations,
without positional name filters: omitted header preflight, missing temporary
reservation/inline, actual capacity replaced by length for either temporary
Vec, planned instead of actual temporary peak, temporary residue committed,
wrong map shape, fixed-header geometry, omitted in-validation check_text,
missing final-count/first-excess buffer checks, accepting missing available raw
prefix before allocation, and truncating original DATA to the first span.
Removing check_text in validate_text_build fails the new wrong-split/foreign
fixture specifically. Sources were restored. Integration targets ran in the
full workspace, not as part of those mutant invocations. Some allocation and
corruption seams deliberately simulate failures unreachable for a validated
immutable packet; they pin defensive rollback rather than claim real-source
corruption. Untouched legacy pair/copy/map failure tests remain acceptance tests.

Real-reader comparison covers empty/small/two-span text, secondary headers,
source-less unknown observation, joined empty pair, hidden barrier and stop.
A separate at-least-three-span packet retains original control/high-byte text
and later grows slots without moving old body/maps; packet/reader/pool release
leaves retained owners intact. Forced spare capacity in either temporary Vec,
late slot failure with private output live, explicit relief/retry and retained
inventory equality pin the aggregate lifetime. Private buffer/ledger/tripwire
checks are not the HARD first-public integration allocation counter, and not
whole-host Q9 acceptance. No new requirement marker, dependency/lock/workflow,
public export, unsafe policy, review artifact/hash or registry activation.


## Independent review and host summary follow-up

#237 independently APPROVED at `9ef3a91f18a9367ce0bcf919cfb88a12ee6a2aa3`,
merged `ef030dcd`. Exact-head CI 46583968482 passed 12/12 and CodeQL
46583963274 passed 3/3. The reviewer confirmed actual-source/temporary/retained
lifecycle and re-killed the in-validation piece-geometry mutant. Owner
[provenance C](../adr/0041-bounded-host-provenance-summaries.md) is now recorded
by #238 APPROVE `a17f741a`, merged `a9f7f8a9`: CI 46587367016 12/12,
CodeQL 46587361288 3/3. The next [private host summary](2026-12-01-host-provenance-summary.md)
uses this same atomic core path and retains the separate first-public allocator,
whole-host and producer gates. No prior pending-answer text reopens that policy.
