# Private host provenance C summary implementation

After #238 APPROVE `a17f741a`, merged `a9f7f8a9`, implement
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md). Tests/design first.
This is private fixed-storage bookkeeping; no public API, export, qualified
projection/record producer or first-public allocator acceptance is introduced.

Add one closed host payload mode alongside the unchanged supplied/core modes.
Only the host mode has a nonempty summary type. Its pending pre-start counters,
text-entry summaries and fixed witnesses are all included in actual inline/slot
charges. No parallel summary Vec, standalone underlying-candidate debit,
post-commit allocation or lossless history. Both existing modes retain their
layout/behavior and use zero-sized no-op summary state.

Receipt interval: the first successfully admitted text receipt takes pre-start
counts. Each text receipt then accumulates observations until another text
receipt successfully commits; a refused text request neither closes the interval
nor moves/resets counts. The final interval stays live for post-stop traffic.
This is an explicitly labelled receipt-associated summary, not a historical
snapshot or complete per-packet history. Physical pair ordinals associate the
three full transition witnesses with their receipt interval, including empty
pairs; the witnesses are borrowed from their original fixed slots, not cloned.

Routing counters are other channel, unknown channel, pre-start and post-stop
repeats. Separate possible-loss counters retain skipped-before-packet,
unconfirmed size, unreadable channel and unreadable sequence observations.
Routing and loss are independent dimensions, not an additive packet total:
an unknown-channel observation must still carry its separate unreadable-field
loss evidence. Recovery byte amount is also tallied separately. Core facts
come from the actual current PacketInfo; source-less inputs stay explicitly
unavailable. Endpoint origins preserve first/last observation order, source keys
and optional original byte offsets; None is never fabricated as zero or
replaced by the first known location.

Fixed u64 metadata counters use checked arithmetic. Overflow makes the exact
count unavailable, with an explicit flag; it never wraps or reports a saturated
value as exact, and original events still return. This is diagnostic aggregate
representation, not TMATS numeric identity or a cut/record classification.

Summary updates are infallible scalar operations after successful commit, or
on already validated returned no-text events. Refusals leave pending and stored
summaries intact. All current source binding, full-peak reservation, temporary
release, post-build pair validation and actual retained commit remain shared.
Setup admission pays the actual host inline/entry capacity; no non-setup call
allocates, reserves positive bytes or grows the ledger, including first facets.

The HARD first-public B1c/E3 committed tests/-crate allocation counter remains
required, without changing forbid(unsafe_code) or adding a hidden hook/dependency.
Private pointer/ledger/tripwire tests are not that counter. Whole-host Q9 still
includes dispatch, event handling, pool/refill and bookkeeping. The summary
records observed evidence only, never proves absence of unobservable loss,
record completeness, governance, usable N or active registry metadata.
