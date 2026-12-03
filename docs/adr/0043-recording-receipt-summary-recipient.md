---
status: accepted
date: 2026-12-02
date-basis: owner local time; recorded 2026-12-03 UTC; owner's UTC offset not confirmed
decision-makers: Joey (owner)
---

# 0043 — One receipt-summary recipient per routing context (recipient 2)

Owner decision **2026-12-02 (owner local time)**; recorded **2026-12-03 UTC**;
owner's UTC offset and the independent input's date are not separately
confirmed. Under [ADR-0033](0033-owner-signoff-and-independent-ai-interpretation-review.md),
the independent check is the reviewer's #265 view, sent directly to the
coordinator with no repository artifact. It recommended Option 2, stated as
Option 4: one accumulator per routing context, attached to every committed
text receipt. The #265 PR review is not that policy concurrence.
Record author: maintainer agent.

The coordinator supplied the following words as put to the owner, verbatim:

> Recommended ("recipient 2"): one running counter per recording, attached to whichever setup record was saved most recently. When the next setup record is saved, its summary takes over from that point. Each ordinary packet is counted exactly once, in exactly one summary. Packets whose channel can't be read go into the same counter, labelled "unknown channel", never dropped.

> In plain terms: each setup record's summary covers the stretch of recording from when it was saved until the next setup record was saved, so the summaries tile the file with no gaps and no double-counting.

The owner replied verbatim, including the quotation marks:

> "recipient 2"

Rejected options as relayed: closing the old summary at the time seal; an
arbitrary cap or age limit; one global summary for the whole file. Keeping
counting forever on every old receipt was presented as already excluded by
#261's per-event work bounds.

## Coordinator mapping: recording means reviewed routing context

This is the **coordinator's mapping of the owner's wording**, not a more
specific sentence quoted to the owner. A routing context is one admitted
producer observation domain: one ordered R2d delivery/acceptance stream over
an explicitly supplied input, with its retained source/session and layout
premises. Its identity is the actual producer/context binding, never equal
recording/input labels. All channels and initial/update owners dispatched
within that stream share ONE summary recipient. Channel, candidate, phase,
SRCC, time seal, unknown-channel traffic and ordinary read/refill do not create
another context. Independent input streams/producer instances do not share
an accumulator merely because labels or file names match. This is accounting
scope, not a new legacy source-partition or governing rule.

Mapping the owner's record-level wording to ADR-0041's receipt-level storage
means each committed fragment receipt (Joined and empty included) starts an
interval; a record's summary is the ordered concatenation of the intervals
attached to its receipts. This is part of the coordinator mapping above.

The [recipient integration contract](../research/2026-12-03-recipient-integration-contract.md)
specifies one recipient at each successful text-receipt commit, including
Joined and empty-text receipts, pending pre-text inheritance, explicit retry
and context-local unknown/other-channel routing. A time seal alone never hands
off the summary. This refines [ADR-0041](0041-bounded-host-provenance-summaries.md);
its summary label, separate possible-loss evidence, checked counts, returned
original events and future-export accounting/scope remain unchanged.

## Late continuity evidence: derivation, not owner approval

The owner was told that the separate continuity link was already settled by
signed rules. Record this as a **derivation**, not an owner-approved choice:
#259/#261 and [INT-045](../INTERPRETATIONS.md#int-045)/
[INT-046](../INTERPRETATIONS.md#int-046) retain a bounded recent-seal link. It
resolves at the first readable same-channel packet after the seal, stays
uncertain through unknown-channel packets, and closes on an actual terminal
cause, never an age limit. Resolution is not automatically a positive role-31
proof: the actual source/binding and INT-011 join evidence must support it.
Retain negative/unavailable resolution and original evidence; do not search
past a contrary first packet for a more favourable follower.

This link may write late evidence to an archived owner after its summary
recipient has changed. No backward text rejoin, governing decision, Complete
result, per-event archive scan or lossless export is authorised. Concrete
pre-text inheritance, role-31 source association, atomic publication and the
whole-host allocator/whole-append work gates still require review and tests.

## Retirement observation-scope coordinator derivation

COORDINATOR DERIVATION from ADR-0043, confirmed by the coordinator on 2026-12-03, reported to the owner, NOT owner-approved.

Coordination record (outside this repository): coordination-work/owner-decisions-2026-11-28.md.
The coordinator supplied this confirmation for #275 R2. No owner reply or
explicit approval was supplied or is inferred. The independent #275 review
at 173d0585 also judged the scope covered by this ADR.

After a sealed owner's late check resolves AND its summary hands off, stop
later per-record no-text join facets/witnesses. Retired non-summary recipients
also stop producing generic per-delivery join events. An archived owner still
receives its required late-link uncertainty/resolution evidence, preserving
positive, negative and unavailable results; it is not scanned on every event.
Preserve every already retained fact, the one context summary and qualified
actual terminal outcome.

The [retirement contract §2](../research/2026-12-03-strict-paged-retirement-contract.md#2-complete-target-inventory-and-routing-after-removal)
enumerates the exact observation scope and requires the non-retiring real-reader
differential. This is a derivation from the accepted late-link-only/no-per-event-
archive-scan rule, not another owner decision. Retirement implementation stays
stopped until the contract is independently approved and merged.

If the owner later rejects the derivation, return under ADR-0033 with the exact
question: "After a sealed setup record's continuity check has resolved and its
summary has handed off, should the library keep recording later per-record
observations for that old record, or stop?" Any replacement requires a reviewed
policy and work bound; do not silently reintroduce a per-event archive scan.
