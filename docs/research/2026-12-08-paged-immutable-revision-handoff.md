# R3c: private paged immutable revision handoff

Accepted implementation of the [#283 contract](2026-12-08-paged-immutable-revision-handoff-contract.md)
(merged `ec630c08`, APPROVE at `d9da5779`). #284 was approved at `f254693e`
and merged as `d219177e`, with all 16 exact-head checks green. The next proposed
gate is the [registry-independent R4/R5 adaptation](2026-12-08-paged-structural-assessment-contract.md).
No R4/R5, Complete, governing or usable-field claim follows from R3c.

## Publication and borrowing

The strict candidate retains one optional scalar descriptor with the original
paged pairs, receipts and frames. A producer-only permit binds the never-reused
logical owner ID and actual candidate receiver. The existing per-owner staged
slot now wraps the phase plan and optional freeze plan. No owning transfer,
extra store loan, frame Vec, text copy or caller-created revision is introduced.

Only newly sealed active owners and active owners at an accepted real terminal
prepare a freeze. Known stops and successor activations alone leave superseded
unsealed owners active. They freeze at the next eligible seal or terminal,
including empty contributors. Changed-Q and summary-S recipients preserve their
old descriptors. Real terminal before text creates no owner. Fused terminal,
pause, abandonment, refusal and unsupported markers create no descriptor.

Before the existing ONE commit, each freeze validates the actual receiver,
logical owner, store roots/counts/capacities, exact extent and cached framing
facts. All-target phase, recipient, catalog and retirement validation stays
before that commit. Publication is an infallible scalar write after it.
`plan_core` and final append-ready validation independently refuse frozen storage.

The private revision borrows the actual producer and append-only owner, never a
reusable membership coordinate. Item views, forward byte cursor, original pair
access, clipped byte ranges and immutable source-map ranges borrow that domain.
They preserve physical first-colon framing, raw-only regions and hidden-colon
suffixes. Forward consumption avoids restarting at each item. Consumer queries
are outside dispatch. The accessor neither constructs nor validates a descriptor
lazily. There is no Clone, Default, from_parts, public trait or new public item.
S/Q/phase evidence remains live and separately mutable after the borrow ends.

## Memory A and work

Historical R3c inventory: superseded on 2026-12-08 by the
[structural-assessment inventory](2026-12-08-paged-structural-assessments.md#memory-and-counter-inventory),
which includes the enlarged cache/staging, final Owner K and Host charges.
The R3c byte/borrow guarantees and regression tests remain unchanged.

All new controls are inventoried once, including the simultaneous incoming and
owner-page slots. Initialization/setup uses the existing reservation, full peak
check and commit_replacing(retained additions, 0). A boundary still publishes
with reserve(0)/commit_replacing(0, 0) at zero headroom. One query of each kind is prepaid; additional retained consumer views or
collections remain in the consumer's declared domain. No backing is freed,
refunded, recharged or moved. Each ledger is compared to its own recursive
inventory, including all retained pages and actual capacity slack.

| Bytes | native 64-bit | i686 |
| --- | ---: | ---: |
| Frozen descriptor | 88 | 44 |
| Freeze plan / extra staged control | 264 | 132 |
| Revision / item | 24 / 56 | 12 / 28 |
| Cursor / ranges / maps | 24 / 32 / 96 | 12 / 16 / 48 |
| Opaque pairs/items iterator controls, including shape header | 80 | 40 |
| Producer-only permit | 16 | 8 |
| Owner K | 29,552 | 21,032 |
| Producer root | 47,424 | 33,396 |
| Host inline | 47,432 | 33,400 |
| Operation controls | 103,968 | 67,992 |
| Initial Host charge, including its existing extra controls | 113,488 | 73,716 |

Numeric private charges are not an ABI promise. Native tests assert the table;
the i686 admission job must run its own pins. The memory-derived bound remains
Q <= retained owners <= floor(charged/K), independent of active membership.

For an accepted boundary, extra freeze work is exactly 26 checked metadata
operations per newly frozen owner: 12 prepare, 13 final validation, 1 publication. Thus C0=0 and
Cf=ceil(26/(L+1)) gives C0+Cf*f*(L+1) on each target platform. Delegated raw/radix
work is attributed too, so suffix/map/archive rescans cannot hide in an active
owner or catalog allowance. On refusal, work is bounded by the eligible targets of that attempted
boundary while committed descriptor writes stay zero. Existing whole-path and
q_changed counters remain.

The independent publication oracle derives f from fixture transitions or the
pre-existing phase lifecycle, not descriptor state or plan length. Actual store
writes must equal f, and occur after exactly one actual ledger commit. Failed
validation/unwind yields zero writes and zero commits. Direct store inspection
before the first revision borrow catches lazy publication. Subsequent queries
and zero-change deliveries cannot pay deferred boundary work.

## Validation evidence

Private tests cover multi-owner seals, clean/non-clean terminals, superseded and
empty owners, literal framing and original maps across every partition of
`A:b:c;;BROKEN;Z:`, long frame/receipt/suffix histories, foreign/stale/equal-empty
receivers, both low-level append guards, and final freeze-plan corruption.
Last-target corruption and unwind run through the SAME real Pending; full
snapshots and ledger stay exact, budget relief works between attempts, retry
commits once, replay refuses. Actual-source positive and error-code compile
controls pin borrow alias/move/escape and unavailable construction/Clone.

The existing #282 public/private differential, #274 tiny/empty append floods,
many-frame/root-wrap packet, #279 q>a flood, and all public Send+Sync controls
remain regressions. The SAME public-host integration binary adds first
multi-owner seal and superseded-empty clean/non-clean terminal windows; all
alloc, alloc_zeroed and realloc counts must be zero, without a freeze warm-up.
It returns public changes and drops reader/pool while retained sources survive.
No new allocator hook or public test surface is added.

The following mutation results and final suite counts were provided for #284. Production public signatures and #241/#256 routes stay
unchanged. Host admission/owner charges grow as noted in CHANGELOG.

## Mutation evidence

All 36 valid injected defects were rejected, restoring the sources between
runs. Each had a separate library invocation, public-host integration invocation
(16 tests, including the counting allocator), and doc invocation (29 tests).
Library runs select `freeze_` (11 tests, excluding the exhaustive partition and
compile harness) or the named pre-existing recipient/refusal test (one test).
These are filtered, nonzero library runs, not an unfiltered-lib claim. An earlier
28-mutant exploration also ran every library integration target (549 tests)
separately from library/doc invocations. The final clean suites are independent.

| Mutants | Injected defects | Detection |
| --- | --- | --- |
| U1–U4 | No seal descriptor; terminal skips last, empty or superseded/unsealed owners | Independent boundary write/set oracle and direct descriptor inspection before borrowing |
| V1–V5 | Drop final freeze validation, count/cache, receiver, store-root or logical-owner checks | Real-Pending final tampering, exact rollback and one retry |
| G1–G2 | Remove early append or final append-ready frozen guard | Independent low-level guards with otherwise joinable real input |
| D1–D6 | Walk old receipts/maps, replay suffix, walk frame prefix, walk archives on zero-change input, replay original map pieces | Concrete freeze-work counter (not output/allocator comparisons) |
| O1–O5 | Freeze untrusted marker, activation, core refusal, fused EOF or known-stop target | Boundary counters, immutable snapshots and source-qualified terminal/refusal fixtures |
| O6–O8 | Freeze when a dropped Pending refuses reading, when processing resumes after a pause, or before budget refusal | Real scope abandonment/pause and public explicit-retry fixtures |
| P1–P3 | Publish before final validation; defer publication; write prematurely then restore before validation | Actual write/commit-order counter, including restored snapshots |
| B1 | Resolve revision through reused physical slot | Original owner/source identity across actual reuse |
| M1–M3 | Double-charge retained data, refund retained pages, commit temporary control peak | Independent inventory and zero-headroom boundary checks |
| E1 | Drop logical S from append targets | Retired-summary-recipient regression and public mapping tests |
| A1–A3 | Allocate, zero-allocate or reallocate at first freeze | SAME whole-host integration binary's separate allocator counters |

For A1–A3 and O8 the integration run supplies the kill; passing private/doc runs
are retained, not represented as kills. Other private-only mutants can pass the
public/doc runs because the private descriptor is deliberately not exported.
Adding a destructor to the scope was also tried, but it failed compilation by
extending existing exclusive borrows; that is NOT counted as a behavioral kill.
O6 instead injects a compiling defect in the unfinished-delivery refusal after
abandonment, and the real scope fixture rejects it.

## Final clean validation

Separate unfiltered workspace invocations passed: 454 library tests, 554
integration tests (549 library targets plus five CLI checks), and 29 doc tests.
This includes the 65,536 tiny/empty append floods, many-frame/root-wrap packet,
4,096-Q/65,536-delivery retirement flood, public/private differentials and the
same-binary allocator gate. Every literal partition runs in the full suite;
mutation selection filters do not replace it.

Clippy (`--all-targets --all-features -D warnings`), the non-test workspace build,
i686 cross-check and 12 focused MSRV 1.85 tests pass. The actual-source compile
controls use the existing lockfile/dependencies offline, with a positive control
and E0502/E0505/E0515/E0599/E0451 negatives. The i686 CI job must execute the
width-specific inventory pins; cross-compilation alone is not that runtime
claim. Trace freshness, relative links/anchors and diff checks pass.

cargo-semver-checks 0.52.0 against main `ec630c08`, with patch release semantics:
235 passed, 44 skipped, no required semver update. This is unchanged-public-API
evidence, not completion of all 0.1 release gates. All 16 exact-head checks
passed at `f254693e`; independent re-review approved that head, merged as
`d219177e`. Later R4/R5 and release gates remain open.

## #284 review follow-up

Revision map tests now require every item's map and whole/clipped owner ranges
to tile the requested assembled span exactly. An independent oracle clips the
original per-pair provenance maps and rebases them using accumulated original
pair lengths; every returned field is compared piece for piece. Literal
partitions include empty contributors, and encoding-prefix seam cases cover
all clipped ranges. Cursor tests pin exact offsets and omission of empty byte
slices while preserving those pairs/receipts.

The test-only freeze attribution guard also covers post-commit publication,
so receipt rescans there fail the R3c freeze counter directly. It changes no
non-test instruction, layout, charge or public item. The historical #282 size
table now points to this inventory, including the Host inline successor.

Follow-up probes ran separately with sources restored afterward:

| Probe | Library result | Integration / doc results |
| --- | --- | --- |
| N07: omit owner base from assembled map coordinates | Unfiltered: 452 pass, 2 fail (both map seam tests) | 549 / 29 pass |
| N04: cursor yields empty contributors | Focused partition test fails | 549 / 29 pass |
| N12: post-commit receipt rescan | Focused freeze-work test fails: 34 steps versus 26 | 549 / 29 pass |

N07 is pinned by owner-coordinate tiling AND the original-map oracle; lengths
and origins alone cannot pass it. N12 now fails this slice's freeze subtotal,
without relying on the older whole-path allowance.

Clean follow-up reruns pass 454 library, 554 workspace integration and 29 doc
tests, plus Clippy, the non-test build, i686 cross-check and 12 focused MSRV
1.85 tests. All 16 exact-head checks passed at `f254693e` before the approving
re-review and merge `d219177e`.
