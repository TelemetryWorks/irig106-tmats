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
per-operation commit and infallible apply. These single-operation wrappers
are now cfg(test)-only and do not exist in production; deliveries combining operations use the builder
below. The wrappers have no staged scratch, so even forgetting one changes
nothing. No topology loan holds a budget reservation.

Unknown application removes only fresh memberships. Readable/terminal
application unlinks each changed entry from all indexes, remembering the old
selected-next before rewriting any links. Resolved cells and all page capacity
remain allocated and charged. The watermark never resets on an empty Q.
A run from another root, map or store refuses, even with equal IDs/counts.

The test-driver single-arm primitive checks monotone insertion and constant tail metadata,
then holds exclusive field loans until apply. It never scans existing Q.
It is storage-only: its `first_unknown_absent` argument must eventually come
from the actual post-seal JoinState. It is NOT a caller policy input. The shared
reducers' increasing-arm lemma still needs its real-source adversaries in the
integration PR. A counterexample requires interface review, not a new file
refusal or a global sort.

## R1: one staged delivery loan

`Queues::transaction` borrows queues, locator and store ONCE. It owns an optional
changed run, an optional prepared locator path/newest update, and an ascending
intrusive run of newly armed IDs. `arm` stores only a next-ID/fresh scratch cell
inline in each already-paid owner. There is no Vec, sort or Q-sized temporary.
The number of staged cells k is bounded by admitted owners, not a new fixed cap.
All validation precedes the first scratch write of each arm. Errors, explicit
abort and unwind clear exactly the staged cells, restoring the full snapshot.
The builder/ready are private local guards, not public caller-owned handles;
no scratch-cleanup guarantee is claimed for deliberately forgetting one.

`seal` checks the original run, prepared receiver/path and every staged arm,
including PRE-change channel/all/fresh tails and ascending watermark. It returns
ONE exclusive ready loan held across the single enclosing commit. Application
is strictly **change, install, arms**, with no fallible validation after commit.
Change only removes old members and the new arms were never pending, so their
prevalidated tails remain safe; inserts use the live tail after removals.
An existing-path install updates newest without restoring the pre-change
pending list. A missing-path install supplies its empty channel cell before
arms. No extra root validation, merge or cleanup pass is deferred.

The runtime fixture covers #275's ch7 seq0/seq2 -> ch9 seal of both -> ch7 seq3
resolve/update-newest sequence at the STORAGE level, plus a nonempty Change(9)
with two arms and a newly prepared locator path in the SAME loan/commit. The
compile-positive control holds all three parts together; targeted E0506/E0505/
E0499 controls forbid rebinding, moving or aliasing them. This is still not the
future source/phase producer differential or delivery-eligibility proof.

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
| Test-only locator install | 240 | 120 |
| Channel cell | 56 | 28 |
| Locator node / branch slot | 32 | 16 |
| Q roots plus watermark | 96 | 48 |
| Inline Links per owner (including arm scratch) | 128 | 64 |
| Selected run | 72 | 36 |
| Cursor | 112 | 56 |
| Test-only single-arm loan | 40 | 20 |
| Test-only change loan | 96 | 48 |
| Composed builder | 376 | 188 |
| Composed ready | 376 | 188 |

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
refuse CHANNEL/ALL/FRESH prev/next faults, each list neighbour's missing forward
link, a fresh flag without membership, nonterminal arm tails, newest<id and
inconsistent count roots before any write. Unwind/refusal leaves the entire
driver snapshot unchanged.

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
at most L+1. The static-Q flood now uses the COMPOSED loan, including its
final validation and cleanup. Single-arm wrappers retain `26*(L+1)+8`.
A composed k-arm run adds at most `k*(28*(L+1)+14)` (push <=7 lookups, seal
<=5, apply <=16, plus fixed link/directory steps), without a Q term. A 32-arm
batch among 4,096 old links is counted. A prepared install adds at most
eight counted fixed-path steps for final validation and application. These are component counters, not a whole-producer coefficient.

N1 additionally pins exact application Store calls for r=1..4 same-channel
fresh terminal links: `8r-3` reads and `7r-3` writes, for BOTH wrapper and
composed apply. The count includes necessary neighbour accesses; an extra
selected-run application pass fails even though it is still O(r). N2's unused
Vec/pointer assertions were removed; no payload-ownership evidence is inferred
from a vector that was never passed to an operation.

Original-head validation: the full workspace suite passed (405 library tests
plus all integration/CLI/doc targets); Clippy with `-D warnings`, formatting, the trace
matrix and changed-document links pass. Separate restored-source runs execute
the unfiltered library, integration targets and doctests. The R1/R2 follow-up
adds the composed operation and isolated final-validation fault coverage.

At the original fa9f9c46 head, each of these 17 production mutants was compiled
and tested in a SEPARATE filtered `--lib phase::paged::retirement` invocation (16 nonzero tests). All
17 were killed; no compile failure is counted as a kill. Sources were restored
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

### R1/R2 delta validation

The revised workspace BASE has 415 library tests. A5 (ALL), A6 (FRESH), A7
(neighbour forward pointer), A8 (newest) and A9 (tail next) are each killed in
a SEPARATE unfiltered `--lib` run. Separate unfiltered runs also kill omitted
composed final run validation, omitted final install validation, omitted arm
scratch cleanup, and N1's extra selected-terminal pass: **9/9 compiled mutants
killed**, with 415 nonzero tests per invocation and sources restored each time.

The ALL/FRESH fixtures select a different index so that the corrupted relation
is not already rejected by the cursor. Neighbour faults are isolated in each
of the three lists. Every refusal checks the full corrupted-prestate snapshot,
with no scratch or ledger change. Newest<id is tested as an active validation
requirement, not excused as defence in depth. Final composed run/install tests
stage arms first and prove that a refused seal clears every staged cell.

Six further production mutants are killed by COUNTERS in separate filtered
`--lib phase::paged::retirement` runs (26 tests each): whole-Q work in final
change validation, global-Q arm merging, deferred Q cleanup, repeated unknown
rewriting over all Q, whole-directory lookup, and a walk added ONLY to the
composed arm builder (660,283 steps against its 16,588 bound). No output
mismatch or compile failure is counted as a counter kill.

Restored-source BASEs pass separately: unfiltered `--lib` (415 tests),
`--test '*'` (533 tests across 93 targets), and doctests (16: 2 compile-fail and 14 merged). The workspace suite, Clippy,
formatting, trace matrix and changed-document links are also checked.

The unchanged public integration and doc targets are regression BASEs, not
mutation coverage for an unreachable private component. Whole-path retirement
mutants and the producer's exact reporting differential remain required below.

## Expanded matrix and R3 install-channel guard

At production source head **7cfebf394927e83765ed827710a85142f235cf28**, the
original 17 mutants plus the reviewer's six survivors A5/A6/A7/A8/A9/A13 were
rerun as **23 separate three-invocation matrices**. Each mutation stayed applied
through its unfiltered library, all-integration and doc run, and was restored
before the next mutation. All 23 compiled library mutants are killed; each
integration/doc run passes. No compile error is counted as a kill. Separate
BASEs are 415 library tests, 533 integration tests/93 targets, and 16 doctests
(2 compile-fail plus 14 merged). Earlier local summaries that counted only the
last 14-test result are corrected here. Public BASEs are not private mutation
coverage.

```text
cargo test -p irig106-tmats --lib -- --test-threads=2
cargo test -p irig106-tmats --test '*' -- --test-threads=2
cargo test -p irig106-tmats --doc
```

| Mutant | Unfiltered lib (415 total) | Integration | Doc |
| --- | --- | --- | --- |
| L1 | Killed (22 failed) | 533 pass | 16 pass |
| L2 | Killed (3 failed) | 533 pass | 16 pass |
| L3 | Killed (1 failed) | 533 pass | 16 pass |
| L4 | Killed (1 failed) | 533 pass | 16 pass |
| L5 | Killed (1 failed) | 533 pass | 16 pass |
| L6 | Killed (19 failed) | 533 pass | 16 pass |
| L7 | Killed (4 failed) | 533 pass | 16 pass |
| Q1 | Killed (5 failed) | 533 pass | 16 pass |
| Q2 | Killed (2 failed) | 533 pass | 16 pass |
| Q3 | Killed (4 failed) | 533 pass | 16 pass |
| Q4 | Killed (4 failed) | 533 pass | 16 pass |
| Q5 | Killed (3 failed) | 533 pass | 16 pass |
| Q6 | Killed (4 failed) | 533 pass | 16 pass |
| Q7 | Killed (1 failed) | 533 pass | 16 pass |
| Q8 | Killed (1 failed) | 533 pass | 16 pass |
| Q9 | Killed (4 failed) | 533 pass | 16 pass |
| Q10 | Killed (5 failed) | 533 pass | 16 pass |
| A5 | Killed (2 failed) | 533 pass | 16 pass |
| A6 | Killed (3 failed) | 533 pass | 16 pass |
| A7 | Killed (1 failed) | 533 pass | 16 pass |
| A8 | Killed (1 failed) | 533 pass | 16 pass |
| A9 | Killed (1 failed) | 533 pass | 16 pass |
| A13 | Killed (1 failed) | 533 pass | 16 pass |

The R3 delta at 3636f862 added ONLY test code and this evidence: at that head,
non-test instructions and layouts remained byte-identical to 7cfebf39. One fixture gives channel Y=7 a
larger newest ID than an unarmed owner on X=0x5555. It covers both missing X
and an existing X cell with newest<id. Staging must refuse before any scratch
write; a separate cfg(test)-only scratch injection bypasses staging so FINAL
seal validation is independently exercised. Both refuse before commit and
restore the full snapshot, including scratch and ledger. No apply is attempted
on invalid metadata, so the fixture does not rely on a post-commit panic/abort.

The new library BASE has 417 tests. C6 (removing the install's same-channel
filter) is KILLED in a separate unfiltered library run: 415 pass, the two new
tests fail. Its separate integration run passes all 533 tests/93 targets and
its doc run passes all 16 tests. Sources were restored and the eight queue
guard tests then passed; Clippy also passes. This is storage binding evidence,
not a source/phase eligibility change or complete Owner K.

## Follow-up nits: apply unwind and production-only composition

`Ready::apply` now takes/clears its LOCAL staged-arm root before consuming the
first scratch cell. An unexpected apply panic therefore cannot make Drop take
an already-consumed cell and double-panic into an abort. The ordinary fallible
staging/seal/abort guards still clear all scratch before commit. This is NOT a
rollback or explicit-retry guarantee after an internal post-commit bug.

The child-process test injects a one-shot Store panic immediately after the
first scratch-clear write. Its catch_unwind succeeds; the parent requires a
successful child exit. The child isolates a regressed double panic, so its
SIGABRT fails ONE test rather than killing the whole library test binary. No
production fault hook, unsafe code, dependency or ledger refund is introduced.

The old `Queues::arm`, `Queues::change`, `Prepared::install` and their wrapper
types/impls are cfg(test)-only. Production callers have the composed builder /
ready API. The REAL-module compile harness builds without cfg(test): the
composed positive controls compile, while each former single-step constructor
is rejected with E0599. The standalone wrappers remain solely for component
and layout tests; their table rows are not production admission controls.

Validation at this follow-up: full workspace BASE 418 library tests; separate
unfiltered mutant runs kill C6 (416 pass / 2 fail), restored late scratch disarm
(417 pass / 1 fail), and re-enabled production single-step helpers (417 pass /
1 fail). All three compile and complete as ordinary library test runs; the
intentional child abort is contained. Source is restored after every mutant.
The restored component tests, all integration targets, doctests and Clippy are
checked before publication. Previous matrices remain labelled by source head.

The complete Owner K and aggregate source/phase/recipient integration remain
mandatory next gates, not acceptance conferred by these storage changes.

## Still required before enabling retirement

1. Review the [first producer integration](2026-12-03-producer-retirement-catalog.md),
   which wires the locator with actual source-derived newest-owner routing and
   strict owner/index/text peak planning, using the composed loan for ALL
   newly sealed arm proofs under ONE commit. Do not sequentially commit the
   per-operation wrappers or perform fallible validation after commit.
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
