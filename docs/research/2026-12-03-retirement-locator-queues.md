# Retirement prerequisite: channel locator and changed-only Q storage

Status: private production storage, submitted for the concrete interface/layout
review required by [the accepted #275 contract](2026-12-03-strict-paged-retirement-contract.md#2-complete-target-inventory-and-routing-after-removal).
Based on main 42ae6ec0 (#275). This is the first retirement implementation slice;
it does not enable retirement in the strict producer.

## Review boundary

The contract says: "Review its concrete safe-Rust plan/loan and native/i686
layout before reliance." This PR stops at that boundary. The producer has only
a private module declaration; no dispatch instruction, field, layout, accounting
term or event behaviour changes. There is no public addition, unsafe code,
dependency, manifest, workflow or #241/#256 change.

The locator and queue primitives are production code exercised directly by
private tests. They are not yet called by the producer. The driver owns paged
`Links` only to exercise storage; integration must put those cells INLINE in
each retained Owner, with no second mirrored Q store. Neither storage methods
nor their tests confer authority to seal, retire, resolve continuity or classify
source bytes. Those decisions remain with the shared source/phase reducers.

## Locator and exclusive installation loan

Four u16 nibbles select a channel. A prepaid 16-entry root points through two
16-entry branch pages to a 16-cell leaf. A newly encountered setup channel
needs at most two branches and one leaf. An existing leaf may pay for adjacent
channel keys as slack; that does not create owners or relations. Each cell
contains the newest LOGICAL owner and its channel-pending head/tail/count.
Updating newest preserves that list, even if its previous owner is retired.

`plan` reads at most three existing page descriptors and checks shape/capacity.
Its backing plan excludes transient headers: the future enclosing ready must
count its actual headers once. `prepare` takes the EXISTING reservation, builds
only the missing suffix and reports actual capacity, including allocator slack.
It neither reserves nor commits. `install` rechecks the receiver, exact path,
cell and heap snapshot, then holds an exclusive receiver loan through the
caller's single commit. `Install::apply` performs fixed indexed moves and adds
only new actual capacity. Root/page replacement while the loan lives fails to
compile. No item is moved into a refused plan or lost by dropping it.

The driver pays its named controls once, reserves the complete backing peak
before either page factory, checks actual capacity, then uses ONE
`commit_replacing(retained, 0)` before apply. Its success charge equals an
independent recursive capacity inventory. Existing paths need zero backing;
page slack is charged, not silently trimmed or replaced by smaller retries.
The producer integration must include ALL simultaneous owner/index/text/input
and locator terms in that same transaction. This driver is not that proof.

## Q topology and checked loans

Each inline `Links` has a channel, pending/fresh flags and three prev/next pairs:
channel-pending, all-pending and first-unknown-eligible (fresh). `Queues` owns
only all/fresh roots and a last-armed watermark. No per-delivery vector, sort,
tombstone cleanup or archive enumeration is present.

Selection reads exactly one of:

- a channel cell's list for a readable packet;
- the fresh list for unknown-channel evidence;
- all-pending for a real terminal.

An empty channel or fresh list selects no owners even when all-pending is large.
The cursor checks source identity, channel, membership and ascending IDs on the
SELECTED run. Final `change` validation visits that run and fixed neighbor LINK
cells only. It never reduces or reads a neighbor's phase/receipt evidence.
Its exclusive loans prevent changes to queues, locator or store until the
single enclosing commit and infallible apply. Drop, explicit abort, unwind and
even forgetting a loan publish nothing and hold no budget reservation.

Unknown application removes only fresh memberships. Readable/terminal
application unlinks each changed entry from all indexes, remembering the old
selected-next before rewriting any links. Resolved cells and all page capacity
remain allocated and charged. The watermark never resets on an empty Q.
A run from another root, map or store refuses, even with equal IDs/counts.

The single-arm primitive checks monotone insertion and constant tail metadata,
then holds exclusive field loans until apply. It never scans existing Q.
It is storage-only: its `first_unknown_absent` argument must eventually come
from the actual post-seal JoinState. It is NOT a caller policy input. The shared
reducers' increasing-arm lemma still needs its real-source adversaries in the
integration PR. A counterexample requires interface review, not a new file
refusal or a global sort.

## Measured layouts

All sizes are bytes, actual `size_of` pins in the tests. Native tests execute
the 64-bit pins. The i686 LLVM layout was also inspected locally; CI executes
the 32-bit pins and prints them. These are storage/component layouts, NOT the
future complete Owner K or whole-producer admission charge.

| Control | 64-bit | i686 |
| --- | ---: | ---: |
| Locator root | 520 | 260 |
| Locator plan | 192 | 96 |
| Locator prepared backing | 232 | 116 |
| Locator exclusive install | 240 | 120 |
| Channel cell | 56 | 28 |
| Locator node / branch slot | 32 | 16 |
| Q roots plus watermark | 96 | 48 |
| Inline Links per owner | 104 | 52 |
| Selected run | 72 | 36 |
| Cursor | 112 | 56 |
| Exclusive single-arm loan | 40 | 20 |
| Exclusive change loan | 96 | 48 |

The integration must pin its complete new Owner K, include these inline links
inside that K and derive `q <= sealed retained <= N <= floor(charged/K)` from
its OWN independent inventory. This slice neither assumes Q<=A nor implements
a Q cap, expiry, compaction or refund.

## Evidence and concrete counters

The all-key test admits all 65,536 u16 keys, checks newest on every insert/read,
and independently computes planned branch/leaf bytes from nibble boundaries.
Every path operation stays constant as the directory fills. Tests cover exact
peak minus one before PANICKING factories, short pages, stale/foreign plans,
branch and leaf capacity slack, explicit retry and unchanged pending lists.
The compile harness compiles the REAL source modules with positive controls
and specific E0506/E0505/E0499 failures for replacing, moving or aliasing loans.

An independent set-based oracle enumerates every length-five trace over six
arm/channel/unknown/terminal actions (7,776 traces). It compares all channel,
fresh and terminal memberships after every step. Each changed-loan drop is
checked for byte-exact topology/ledger rollback. Separate corruption tests
refuse cycles, wrong channel, missing membership and bad previous links before
any write. Unwind/refusal leaves the entire driver snapshot unchanged.

The static-Q test arms 4,096 distinct silent channels, makes each uncertain once,
then executes 65,536 alternating other-channel/unknown deliveries with
q_changed=0. Every delivery, INCLUDING selection, return enumeration, final
validation and apply, costs at most 12 fixed steps, independent of Q. It then
arms three fresh links among that large Q, changes only those three on unknown,
resolves exactly the four links on their channel, and terminal-drains the rest
once. Each large change is immediately followed by a zero-change delivery.
No old output list or deferred cleanup is walked.

For r changed entries, the closed-form page/link bound used by the driver is
`12 + r * (29*(L+1) + 16)`, L=`ceil(usize::BITS/4)+1`. It comes from at most one
store read in result enumeration, eleven in validation, seventeen read/write
lookups in application, plus fixed directory/link steps. One paged lookup costs
at most L+1. Arming is separately bounded by `26*(L+1)+8`, without a Q term.
These are component counters, not a claimed whole-producer coefficient.

Validation: the full workspace suite passes (405 library tests plus all
integration/CLI/doc targets); Clippy with `-D warnings`, formatting, the trace
matrix and changed-document links pass. Separate restored-source runs execute
the unfiltered library, six integration targets (41 tests) and doctests (14).

Each of these 17 production mutants was compiled and tested in a SEPARATE
filtered `--lib phase::paged::retirement` invocation (16 nonzero tests). All
17 are killed; no compile failure is counted as a kill. Sources were restored
after each run. No test-model mutation is called production coverage.

| Mutant | Result / discriminating check |
| --- | --- |
| L1: omit locator retained ledger update | Killed: own ledger and physical inventory |
| L2: omit branch bytes from preflight | Killed: independent nibble/page arithmetic |
| L3: charge branch request instead of capacity | Killed: branch slack |
| L4: charge leaf request instead of capacity | Killed: leaf slack |
| L5: skip final install receiver validation | Killed: foreign receiver |
| L6: lose newest owner on install | Killed: all-key/newest oracle |
| L7: walk the entire directory on lookup | Killed by COUNTERS |
| Q1: walk all pending during every selection | Killed by COUNTERS (zero-change bound) |
| Q2: merge/walk all pending while arming | Killed by COUNTERS (arm bound) |
| Q3: defer an all-pending cleanup walk to apply | Killed by COUNTERS (zero-change bound) |
| Q4: select already uncertain links on unknown | Killed: independent changed membership |
| Q5: leave fresh membership after unknown | Killed: membership oracle |
| Q6: resolve only one pending link on a channel | Killed: multi-link oracle |
| Q7: rearm a consumed old logical ID | Killed: watermark/stale-ID fixture |
| Q8: accept a foreign store in a cursor | Killed: equal-content foreign fixture |
| Q9: discard pending evidence on unknown | Killed: pending/channel oracle |
| Q10: omit neighbor previous-link splice | Killed: ordered membership oracle |

The unchanged public integration and doc targets are regression BASEs, not
mutation coverage for an unreachable private component. Whole-path retirement
mutants and the producer's exact reporting differential remain required below.

## Still required before enabling retirement

1. Integrate the locator with actual source-derived newest-owner routing and
   strict owner/index/text peak planning. Batch ALL newly sealed arm proofs
   under ONE commit; do not sequentially commit single-arm loans or perform
   fallible validation after commit.
2. Merge A, changed Q, S and text-owner targets in logical order using prepaid
   cursors. Publish generation-qualified output without a prior-result walk.
   Integrate actual seal/terminal eligibility, index removal/reuse and fresh IDs.
3. Prove complete Owner K/layout and aggregate accounting on native/i686; keep
   every retained capacity charged (R=0), with the same Pending retry/unwind
   oracle and no reservation between attempts.
4. Run the exact #274 non-retiring real-reader observation-scope differential,
   ADR-0043 intervals and all contract whole-path counters/mutants, including
   4,096 successful active-slot reuses and long multi-owner histories.

The present static-Q/storage oracle is NOT a substitute for the required
real-reader producer flood or the exact differential. Q9/Q22 and zero-allocation
whole-host acceptance are not inferred from a storage test. The public host
and its whole-binary allocator gate remain a later separate PR.
