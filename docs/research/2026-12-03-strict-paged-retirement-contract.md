# Strict paged retirement: recipient, reuse and accounting contract

Status: **proposal for independent review; docs only; implement nothing yet**.
#274 was APPROVED at 4c3de03c and merged 19a24991. Its whole-path D1 evidence
covers a producer without retirement. [#271 §8](2026-12-03-strict-framed-append-integration-contract.md#8-remaining-r2d-sequence-and-first-public-gate)
explicitly requires this additional ownership/Q review before removal.
The [release gates](../RELEASE-0.1.md#delivery-and-release-gates) remain separate.

## 1. Authority and precise meaning of retirement

Use [ADR-0043](../adr/0043-recording-receipt-summary-recipient.md),
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md),
[ADR-0042](../adr/0042-phase-trust-c.md),
[INT-011](../INTERPRETATIONS.md#int-011),
[INT-045](../INTERPRETATIONS.md#int-045) and
[INT-046](../INTERPRETATIONS.md#int-046). The source/phase reducers and actual
ready proof stay shared. No caller retirement Boolean, owner subset, inferred
phase, new trust rule, source partition, Complete or governing status.

Retirement means removing PHASE-ACTIVE membership, not deleting an owner or
text. The append-only logical owner store retains original text/maps/frames,
receipts, all 32 phase slots, join witnesses and late sources. Free active slots
and all page slack stay allocated and charged. Logical IDs never get reused.
The first implementation does NOT compact archives, shrink pages or reclaim
owner payload. This distinction is essential to memory A, not an exemption.

The proposed conservative eligibility is an ACTUAL newly committed time seal,
with every remaining recipient below established in that SAME transaction;
or an actual terminal cause after all required terminal reductions. A seal
ALONE, without that complete recipient proof, permits no removal. A known stop
without a seal is not enough: an unsealed initial/update phase may still need
marker/source findings. Such owners remain active in this slice. Pause,
abandonment, positioned refusal and failed text admission never retire them.
Expanding this predicate requires separate review, not an implicit age limit.

These observation/retention scopes are proposals for this review, not a claim
that #274 already implements them. If any requires a new interpretation rather
than the signed rules, send the exact gap/options to the coordinator under
ADR-0033 before implementation; do not invent a terminal or drop findings.

## 2. Complete target inventory and routing after removal

Let a be the CURRENT live phase count and A_cap the admitted logical index-slot
ceiling. Let N be retained logical owners. Replace #274's equality by
`owners.len == index.next_owner == N` and
`a <= initialized_index_slots <= A_cap`. N may exceed A_cap by repeated reuse.
Every target link names the actual producer/context and logical owner/receipt;
a reused physical membership slot never resolves an archived receipt.

| Inventory | Remaining work and recipient |
| --- | --- |
| A: live phase index | Shared phase/join reductions for all still-active owners, in first-contribution order |
| P: one prepaid context prefix | Initial/session evidence persists even when a becomes zero; never reset it to manufacture another initial phase |
| S: one ADR-0043 summary destination (or P before text) | Checked logical owner/receipt, possibly retired; preserve its own bounded no-text join/classification/witness plan and exactly-once interval/loss updates |
| Q: intrusive pending late-evidence frontier | Every sealed owner whose FIRST readable same-channel follower remains unresolved; may include many owners on ONE channel |
| T: one actual context terminal | Returned/reported actual cause, available to archived views with an explicit context scope; not fabricated per-owner EOF or Complete |
| Channel locator | Newest logical text owner per ACTUAL readable header channel, whether active or retired, for source-derived continuation/new-run proof |

A sealed phase's ordinary packet reducer already stops adding marker/prefix
roles. Remove it from that traversal only with S/Q named. After S hands off,
its old receipt no longer receives ordinary summary/join updates. Q separately
retains its frozen post-seal JoinState and feeds the actual unknown/first
same-channel observations. Negative/unavailable resolution is final; no search
past it. Closed archived owners are not promised ongoing post-seal per-owner
ordinary-packet histories. Original events are still returned and counted under
ADR-0041/0043. Keep this observation scope explicit in future borrowed views.
No first-stop/uncertainty witness already retained is erased or rewritten.

A target present in multiple inventories receives one combined source plan,
not duplicate witnesses/captures or multiplied summary counts. S must keep the
existing classifier relative to its DESIGNATED receipt, including OtherChannel,
UnknownChannel, PostStop and separate loss. It is not a broadcast to A or Q.
Terminal closes pending Q with its real cause. Resolved/closed archive entries
need no per-event writes; T supplies their separately labelled context outcome.
No per-owner terminal field may pretend it was individually replayed.

The channel locator is a PRIVATE radix-16 map over the actual u16 header key:
four nibble selections, prepaid root, at most two new branch pages plus one
leaf page for a previously absent setup channel. Grow only under SETUP's full
reservation; reconcile actual capacities. Ordinary/new-channel/unknown/marker
traffic cannot allocate nodes. No scan of N, free slots or all channel keys.
The locator stores newest LOGICAL owner ID, never a reusable active coordinate;
validate its channel/owner association. Updating it on actual new-owner commit
is mandatory even when reusing a slot. This is routing, not a governing partition.
Review its concrete safe-Rust plan/loan and native/i686 layout before reliance.

## 3. Q bound, payment and event order

Reserve one inactive Q membership and staging slot INLINE with EVERY admitted
owner, alongside that owner's already paid recent/source/32-witness controls.
Root head/tail/count and cleanup controls are prepaid at producer admission.
Arming a relation at a marker uses those paid slots; no marker allocation.
Only unresolved relations are linked. Keep Q in logical-owner/source order;
stage a linear merge of its survivors and newly sealed A members, rather than
assuming seals always arrive in owner order or sorting an allocating list.
Do not retain resolved owners in Q or call every archive entry a pending
relation to disguise an archive scan.

The actual bound is `q <= sealed_retained_owners <= N`, NOT q<=a and NOT one
per channel. If K is the positive actual inline Owner size, charged owner-page
capacity implies `N*K <= charged` (all archive pages remain retained), hence
`q <= floor(charged/K)`. Implementation must state and test K on native/i686,
plus root/frontier/control and page slack costs; no invented byte count here.
This is a resource bound, not a semantic q cap. Never expire, evict or resolve
links to fit it. Exhausted setup credit refuses atomically with explicit retry.

Example required in the real-reader oracle: channel-7 setup sequence 0 then 2
creates TWO initial owners; a trusted channel-9 marker seals both. Then a=0,
q=2. Other-channel/unknown events preserve both. A channel-7 setup sequence 3
can resolve BOTH old relations and create a new owner in one publication:
retain the older known-stop negative and the newest eligible +1 proof; do not
collapse them to one channel link. A readable contrary first packet consumes
each opportunity even if a later packet would join. Terminal empties Q.

Plan all PRE-EVENT A/Q/S/P targets before mutation. Process pre-existing Q
against this delivery, then arm newly sealed relations for SUBSEQUENT deliveries;
the sealing marker must not resolve its own relation. Preserve source order,
validated old next links/head/tail/count and original source bounds. Unknown
channel updates uncertainty without consuming links. Use actual shared E3b
Started/Joined ready evidence for role 31, never scalar +1 or byte equality.
When an incoming text attempt fails, neither its Q resolution, S handoff,
retirement, locator, index nor either acceptance frontier is published.

## 4. Atomic membership reuse and memory A

Source-derived plans choose removal; ActiveIndex::batch's selection closure
remains storage mechanics, not authority. Stage EVERY target and link action
in prepaid per-owner/slot fields, guarded on error, explicit abort AND unwind.
Batch validates all targets/recipients/captures and the live/free chain before
ONE enclosing commit. Rebuild survivors in original order, remembering old
next links before rewrite; clear retired slots fully onto the free chain.

Admission MUST reuse the free head before creating another logical index slot,
linking the reused slot at the live TAIL with a fresh checked monotone owner ID.
N/owner overflow refuses before factories/mutation; never wrap an ID. Validate
(slot, logical owner, receiver/context) at every coordinate boundary. Saved old
coordinates/plans must fail after reuse, including equal counts/bytes/channels.
Receipt/summary/Q/locator links continue through the append-only owner store.

Plan the entire coexistence peak before ANY locator/owner/index/text factory.
Prepay actual enclosing plans, Q/split/frontier/cleanup controls and incoming
slot; count inline owner controls in both incoming and page slots while live.
Reconcile actual backing including slack while temporaries coexist; drop
transients; validate all original receivers and pending captures before ONE
`commit_replacing(actual_retained_additions, actual_retired_backing)`.
Then only infallible moves/indexed writes and cursor publication remain.

Success ledger MUST be `B - R + retained`, equal to an independent physical
inventory. Charge out only backing actually destroyed by this publication,
exactly ONCE through that commit. Membership removal in THIS slice has R=0:
archive payload/control pages and reusable index/Q storage are still allocated.
Do not refund sizeof(Owner), live-slot bytes, resolved Q or free capacity;
root wraps neither retire nor re-charge old pages. A future reclamation design
must name/check its exact actual capacity once before introducing nonzero R.
No try_release/Drop refund, nested debit, compaction, smaller fallback, implicit
retry or post-commit fallible operation. Keep #274's final ready check load-bearing.

## 5. Whole-path acceptance before enabling retirement

Derive concrete separate byte, radix/link and phase-operation coefficients
from the real loops, extending #274's bound to
`m + d + (t + a + q + P + S + 1)*L`, plus the fixed four-digit locator work.
L is the fixed usize radix bound; P=1 and S<=1. N, total old text/receipts/maps,
closed archive count and initialized-free capacity are NOT traversal terms.
At fixed a/q/P/S/current input, growing the CLOSED archive must not grow work.
A growing q is real unresolved work and must be printed/measured honestly,
including the a=0/q>0 case; do not advertise O(a) or archive-constant total work
while unresolved obligations grow. Count staging, validation, lookup, apply,
return bookkeeping and rollback/Drop cleanup, not merely outer iterations.
Return events through paid per-owner intrusive output slots plus a checked
per-delivery generation/root, ordered by logical owner. A/Q/S overlap is merged
without a Vec. The NEXT delivery resets the output root in O(1); it must not
walk a previous large result list to clear it after q has already drained.
Old generation slots are inaccessible through the current result, and borrowed
views prevent rebinding across publication. events() may not scan 0..N.

Required implementation evidence (all private, actual reader/ingress/Pending):

- Independent live/free/owner and S/Q/source oracle, exact free-first reuse at
  tail, new owner IDs, stale and foreign coordinates/plans, newest-owner routing
  after removal/reuse, both positive and negative/unavailable role-31 sources.
- Counted interleaved append/seal/retire/activate floods with TWO long receipt
  histories, small A_cap and at least 4,096 successful reuses; N>A_cap, multiple
  radix boundaries and a growing closed archive. Keep q fixed in one flood;
  separately grow/drain q>a, multiple links on a channel and unknown-channel
  uncertainty. No-text/marker/receipt-only floods allocate/grow no backing.
- Existing assembled framing/maps and ADR-0043 offline interval oracle,
  including Joined/empty receipts, P, retired S on another channel, simultaneous
  Q resolve/new text/S handoff, first contrary packet, terminal versus pause.
- Independent capacity inventory/ledger checks, zero-headroom first retirement,
  full-peak-minus-one panicking factories, actual slack and last-target failure/
  unwind with exact text/pointers/maps/roots/live/free/Q/S/P/T/locator/scratch/
  frontiers unchanged. Same Pending permits relief and ONE successful retry;
  holds no reservation between attempts. Retained evidence outlives a small
  reader pool; Q22 retains ZERO core credits. Q9 no-text paths allocate nothing.
- Separately compiled mutants: archive/history walks in routing, retirement,
  Q cleanup and S dispatch MUST fail counters; same-ID slot reuse and stale-
  coordinate acceptance MUST fail the source/owner oracle. Also kill Q<=a,
  one-link-per-channel, same-marker self-resolution, lost unknown/negative
  evidence, premature S close, dropped final validation and double/refund-of-
  retained-capacity bugs. Run nonzero lib/integration/doc BASEs separately.

## 6. Review boundary and public gate

This contract proposes the concrete recipient/catalog/locator/eligibility
composition missing from #271. STOP for its independent review before any
production/test-model implementation. Keep #256 flat public routes, #241 items,
lib.rs, manifests, lock, registry and workflows unchanged. The supplemental
post-approval tests at 629fe87d are not retirement evidence or part of this PR.
After retirement implementation is independently reviewed/merged, the NEXT
public-host API/implementation PR must carry the WHOLE-BINARY tests/ allocator
gate (alloc, alloc_zeroed, realloc; actual read/refill/projection/dispatch/return,
first transitions at zero headroom and setup/teardown pairs). This proposal
provides neither that public exposure nor allocator acceptance.
