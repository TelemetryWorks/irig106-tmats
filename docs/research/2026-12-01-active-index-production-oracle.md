# R2d-b1: active-index production/oracle comparison

Implementation boundary after #263 APPROVE `c267ad5a`, merged `85b053fe`,
under the [owner/index contract](2026-12-01-producer-owner-index-contract.md).
This slice supplies a private paged active-index substrate and independent
logical oracle. It does not supply the owner payload store, source-coupled
new-owner admission, retirement permission or a public host.

## Concrete boundary

The index owns paged Live/Free slots, live head/tail/free head, live count and
monotone owner coordinates. Coordinates are physical bookkeeping, not source,
record or governing identity. Activation stages at most one logical slot
under the enclosing reservation; free slots are reused first. The configured
maximum logical slot count is a resource ceiling, distinct from the admitted
logical count A and physical page capacity. A full maximum refuses before
allocation; charged page slack never silently increases that maximum.

A batch stages optional actions in prepaid slot fields. The exclusive guard
validates the original chain, stages all selections, validates before commit,
then rebuilds survivor links in original order and pushes removed slots to the
free chain. Error/unwind clears scratch without changing the chain or free
head. Mutable/read page walks and cleanup are counted in the real path.
Storage selection has no semantic retirement authority and is private.

Raw paged plan controls must be replaced by the actual enclosing activation
ready size, without omitted or duplicated stage bytes. Actual page capacity
and staged control peak are reconciled before ONE enclosing commit of retained
backing. The helper captures no core packet, owns no incoming text payload and
makes no nested reservation. Future integration supplies the original source,
owner payload and full all-target transaction under the same reservation.

## Oracle fold-ins N1–N4

- N1: every trace append asserts that admitted logical slot count does not grow
  while the free chain is nonempty. Production and model are compared too.
- N2: append planning/refusal, including free-head and new-slot cases, preserves
  snapshots; actual production preflight/page/shape/peak refusals need tests.
- N3: enumerate every subset of small live sets, not only parity/all; test
  head/tail/middle, empty/full, reused slots and explicit maximum refusal.
- N4: the named pre-text inheritance gate below remains open.

## Pre-text inheritance integration gate

This substrate handles text-owner coordinates only. It neither implements P
nor decides how initial session/prefix controls and pending provenance pass to
new text owners. Review their finite prepaid bound, original source/binding
association and summary inheritance before producer integration. They remain
part of the complete target inventory, with no ordinary-packet allocation.
No caller flag or test model supplies that missing proof. Semantic summary/
late-continuity recipients and role 31 remain separate gates as in #263.

## Acceptance limits

Compare the REAL paged index with the independent model outside counted work.
Required production evidence includes plan/actual capacity, reuse, maximum,
foreign/stale receiver, late failure/unwind rollback, full ledger equality,
no Drop refund and explicit retry; count actual indexed walks, stage cleanup
and page/root/item moves over growing history. Native/i686 layouts are measured,
not inferred. Model mutation checks are separate from production mutations.
No first-public whole-host allocator, strict framed whole-append D1, ownership/
source handoff, classification or release acceptance follows from this slice.
#241's public items, dependencies and forbid(unsafe_code) remain unchanged.

## Implemented storage interface

`active_index` is a private, unqualified membership store over PagedSlots<Slot>.
Activation plans/prepares without consuming an incoming owner, validates the
actual receiver/root/links, checks retained-plus-ready peak and publishes only
after the caller's commit. The helper's standalone init driver admits complete
index plus prepaid batch-control bytes; enclosing integration must count those
controls once in its own admission. A reservation token proves ordering, not
that the caller budgeted a sufficient amount.

A batch owns an exclusive index/work borrow, stages every live action and clears
scratch on error, explicit abort or unwind. It performs no reservation itself;
the enclosing caller validates all targets and supplies its single zero-byte
commit before apply. Rebuild preserves the original next link before mutation.
Read views are fused and borrow the index; yielded numeric coordinates remain
physical bookkeeping, never qualified record/source handles.

Paged lookup now has counted read AND mutable paths. Raw identity snapshots
include root allocation/shape and counts even when activation reuses a free
slot and needs no page. Test-only page factories inject short/nonempty/slack
and allocation failures without exposing a public API or allocator-test hook.
The configured maximum M is a private resource ceiling, distinct from admitted
logical slots A and physical page slack. Full M refuses before a factory; no
public 0.1 limit/default or malformed-input rule is selected.

The independent model now asserts free-first reuse on EVERY trace append,
models refused append plans, checks all small subset selections and explicit
maximum refusal. Production comparison runs short traces at both bounded and
unbounded maxima, every subset through eight live entries, four radix levels
and repeated one-slot reuse with growing retired coordinate history. This
history test does not pretend to own the not-yet-implemented archive payload
store. The named pre-text inheritance integration gate above remains open.

## Local evidence

857 MSRV workspace/all-features tests pass: 303 library tests, including ten
real-index tests and four extended model tests, plus 16 doctests. Formatting,
strict Clippy/rustdoc, trace/retransmission and relative-link checks pass.
Native layout on this 64-bit build: index 128 bytes, Slot 72, prepaid Batch
32, activation Prepared 880. The same compiled tests print/check actual i686
layout; no 32-bit number is inferred. Independent inventory walks actual page
capacities outside counted work; staged controls do not remain in the ledger.

Twenty compiled PRODUCTION mutations are killed in separate unfiltered
303-test library runs: ignore free reuse, stale-coordinate alias, missing
cleanup, ignore maximum, omit batch/ready/page charges, lose root identity,
fail/wrap owner count, preserve stale survivor links, lose free links, walk
retired coordinate history, lose selected/live counts, ignore selections,
under-count cleanup/mutable page walks and charge planned instead of actual
capacity. A separate coherent MODEL mutation ignoring free slots is killed
by N1's new per-trace reuse assertion. All source was restored after each run.
No integration-under-mutants, whole-host allocator or strict framed D1
acceptance is claimed; pre-text inheritance and source/recipient gates stay open.

## Follow-up: defensive corruption guards and recipient-policy stop

After #264 merged as 2109f71d, its non-blocking N1/N2 follow-up adds three
cfg(test) private-state corruption fixtures. A cycle, a missing owner, a
broken previous link and an owner-order violation must make batch refuse
BEFORE invoking the selection callback, with every physical slot's scratch
still None and the complete snapshot/ledger unchanged. Separate fixtures pin
iterator order-inversion refusal/fusing and free-head self-cycle refusal before
page preparation. These are internal bug defences, not input constructors.
The batch API comment now explicitly requires ONE enclosing zero-byte
reserve/commit before apply; the helper performs no ledger operation itself.

### Owner-removal recipient policy: unresolved, no implementation

The coordinator asked for a check against accepted authority before recipient
integration. [ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) requires
labelled receipt-associated summaries, separate possible-loss counts and
original event return. [The source/evidence contract host-provenance section](2026-12-01-owned-core-evidence-contract.md#host-provenance-adr-0033-owner-question-answered)
requires exhaustive ordinary accounting. Neither selects a successor receipt
across distinct owners or a routing subscription lifetime after a time seal.
[INT-045](../INTERPRETATIONS.md#int-045) requires retaining both sides of a
continuous-but-split follower and the seal link;
[INT-046](../INTERPRETATIONS.md#int-046) preserves the finding even with its
identity exception. Neither chooses when the producer may remove the old
recipient. The reviewed [coupling contract section 3](2026-12-01-record-producer-coupling-contract.md#3-dynamic-targets-and-source-derived-ownership)
and [index contract section 3](2026-12-01-producer-owner-index-contract.md#3-batch-deactivation-mechanics-are-not-retirement-authority)
explicitly leave this mapping to policy review. A seal does not close a summary
interval; an archive scan, silent counter freeze or lost late finding is not
an implementation default.

Owner question (options for review, NOT accepted policy): after a candidate is
sealed, should (A) its final receipt continue receiving the routed event summary
until the processing scope ends, even after newer candidates start, or (B) its
summary subscription pass to a successor at the next successfully committed
setup-text receipt in the same reviewed routing context? Under B the old
summary remains labelled and retained; a separate prepaid recent-seal link
continues delivering late continuity evidence to the old owner. The link must
survive uncertainty; its safe resolution/termination conditions need explicit
review under INT-011/045, never an age limit or scalar +1 shortcut.

Recommendation: B, subject to owner sign-off and a concrete routing/continuity
contract. It bounds ongoing subscriptions without scanning archived owners or
continually updating every sealed receipt. A preserves each old subscription,
but the active target inventory can grow until ordinary operational refusal.
B must state which routing context owns unknown-channel and other-channel
accounting, and precisely what closes the old summary. Neither option deletes
text/evidence, permits backward rejoining, selects governing status or adds a
lossless exporter. Pre-text inheritance remains its separately named gate.


Follow-up mutation evidence: X8 (remove pre-staging chain validation), X10
(remove iterator owner-order validation) and X11 (remove free self-cycle check)
are each KILLED in separate unfiltered 306-test library invocations by the
corresponding new fixture. Production source is restored; no algorithm or
public API change is made. A scope ending still does not establish EOF or
close a summary interval under either proposed policy.

Follow-up validation: all 860 MSRV workspace/all-features tests pass, including
306 library tests and 16 doctests; formatting, strict Clippy, trace and changed
relative-link checks pass. No recipient policy is implemented by this follow-up.

The recipient-policy stop above is historical: owner recipient 2 was relayed
on 2026-12-03 UTC and is recorded in [ADR-0043](../adr/0043-recording-receipt-summary-recipient.md).
The [new integration contract](2026-12-03-recipient-integration-contract.md) defines the coordinator context
mapping; production P inheritance and actual role-31 association remain gated.
