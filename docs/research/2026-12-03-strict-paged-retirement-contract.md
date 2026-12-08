# Strict paged retirement: recipient, reuse and accounting contract

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Status: **accepted in #275, merged as 42ae6ec0; implementation in progress**.
The [locator/Q prerequisite](2026-12-03-retirement-locator-queues.md) stops for
the concrete safe-Rust interface/layout review required below; whole-path
retirement acceptance remains open.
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

The reviewed conservative eligibility is an ACTUAL newly committed time seal,
with every remaining recipient below established in that SAME transaction;
or an actual terminal cause after all required terminal reductions. A seal
ALONE, without that complete recipient proof, permits no removal. A known stop
without a seal is not enough: an unsealed initial/update phase may still need
marker/source findings. Such owners remain active in this slice. Pause,
abandonment, positioned refusal and failed text admission never retire them.
Expanding this predicate requires separate review, not an implicit age limit.

These accepted observation/retention scopes are not a claim that #274
already implements them. If any requires a new interpretation rather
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
| Q: indexed pending late-evidence frontiers | Channel-selected unresolved links, first-unknown-eligible links, and terminal-only all-pending links; several owners may share a channel, but unchanged relation states are never visited |
| T: one actual context terminal | Returned/reported actual cause, available to archived views with an explicit context scope; not fabricated per-owner EOF or Complete |
| Channel locator | Newest logical text owner per ACTUAL readable header channel, whether active or retired, for source-derived continuation/new-run proof |

### Observation scope: coordinator derivation, not owner approval

COORDINATOR DERIVATION from ADR-0043, confirmed by the coordinator on
2026-12-03, reported to the owner, NOT owner-approved.

Coordination record (outside this repository):
coordination-work/owner-decisions-2026-11-28.md.
ADR-0043 authorizes late-link evidence after summary handoff and explicitly
forbids per-event archive scans. No owner reply or approval is inferred.
The #275 review at 173d0585 independently judged the scope covered. See the
[ADR-0043 provenance note](../adr/0043-recording-receipt-summary-recipient.md#retirement-observation-scope-coordinator-derivation).

Use PRE-EVENT membership/destination to define the scope exactly:

1. Retired, non-S owners no longer get generic per-delivery no-text join events,
   including OtherChannel/Unavailable events that a non-retiring #274 producer
   would emit on every delivery. An archived last event must not masquerade as
   a current one. Q-only changes may produce a qualified late-change notification
   with NO generic join event; retain its actual relation/source facts below.
2. While Q is unresolved, apply the SAME bounded no-text join/witness mechanics
   on its CHANGED events (first uncertainty and first readable same-channel
   resolution). Unchanged events cannot change those facets either. After Q
   resolves AND S has handed off, stop later no-text updates to that owner's
   first_stop/first_unavailable/unavailable_join and three transition-witness
   slots. For example, a later unknown after a known stop need not create a new
   per-record first_unavailable. Nothing recorded before this observation cut
   may be lost, cleared, replaced or relabelled; first/last TEXT never change.
3. Do not broadcast terminal replicas into retired owners outside actual A/Q/S
   terminal targets. T keeps the exact context outcome for qualified archived
   views; an untouched per-owner field must not claim individual replay/EOF.

There are NO other exclusions. Text/maps/frames, every receipt and source,
S intervals/loss and designated-receipt classification, P, actual context T,
Q uncertainty/resolutions/witnesses (positive, negative AND unavailable), and
active owners' events/witnesses remain unchanged. Retirement supplies neither
Complete/governing status nor a new trust reading. Original events are returned
once under ADR-0041/0043. A/Q/S overlap uses one combined source plan/capture;
summary accounting stays at ONE destination, not a broadcast to A or Q.

If the owner later rejects the derivation, return under ADR-0033 with the exact
question: "After a sealed setup record's continuity check has resolved and its
summary has handed off, should the library keep recording later per-record
observations for that old record, or stop?" Do not silently restore an archive
walk. Implementation remains stopped until #275 is approved and merged; no
additional provenance-confirmation gate remains.

The channel locator is a PRIVATE radix-16 map over the actual u16 header key:
four nibble selections, prepaid root, at most two new branch pages plus one
leaf page for a previously absent setup channel. Grow only under SETUP's full
reservation; reconcile actual capacities. Ordinary/new-channel/unknown/marker
traffic cannot allocate nodes. No scan of N, free slots or all channel keys.
The locator stores newest LOGICAL owner ID, never a reusable active coordinate;
validate its channel/owner association. Updating it on actual new-owner commit
is mandatory even when reusing a slot. This is routing, not a governing partition.
Review its concrete safe-Rust plan/loan and native/i686 layout before reliance.

## 3. Indexed Q storage, changed-only work and event order

Reserve channel/all-pending/fresh intrusive membership and scratch cells INLINE
with EVERY admitted owner, alongside its paid recent/source/32-witness controls.
Each existing channel locator leaf owns pending head/tail/count; root all-pending
and fresh heads/tails/counts and operation controls are prepaid. A first setup
on that channel already paid for the locator path, so arming at a marker needs
no node allocation. Unlink resolved relations from EVERY index; no tombstone
walk or lazy cleanup on later deliveries. Only unresolved relations are linked.

Storage bound remains `q <= sealed_retained_owners <= N <= floor(charged/K)`,
where K is the positive actual inline Owner size and all archive capacity stays
charged. Pin K and all added links/root controls on native/i686. This is NOT a
per-delivery work allowance or semantic cap: no eviction, expiry or dropped
pending link. q can exceed a, and more than one link can share a channel.

Let r=`q_changed`: the DISTINCT pre-existing Q relations whose state actually
changes on THIS accepted delivery. Select them without walking unchanged Q:

| Delivery | Exact selected Q run |
| --- | --- |
| Readable header channel c | Only locator[c]'s unresolved channel list; EVERY one resolves at this first same-channel packet, including negative/unavailable outcomes |
| Unknown channel | Only the fresh list: unresolved links whose post-seal JoinState still has first_unavailable=None; update that first evidence and unlink from fresh, while preserving channel/all-pending membership |
| Actual terminal | All-pending list: EVERY remaining relation closes with that exact cause |
| Pause, refusal, fused terminal | No new Q transition; r=0 |

This selection follows the shared reducers, not an added trust predicate:
`follow` is a no-op on other channels; unknown-channel `record_event` changes
only first_unavailable via get_or_insert (never unavailable_join). A link
already uncertain when armed is never put in fresh. After one unknown, repeat
unknowns must inspect NO already-uncertain relation. Newly armed links alone
can become fresh again; they never reset earlier evidence on existing links.
Readable resolution removes its link from fresh too, if present, in O(1).
Selection/state preview/validation/output may visit ONLY changed Q entries.
Constant neighbor LINK-CELL accesses for intrusive splices are charged per
changed entry; they may not inspect/reduce those neighbors' evidence. No
whole-Q pre-validation, seal-time merge, cleanup or reporting fallback.

Keep each run in logical-owner order with tail insertion, using this required
source-order proof for the reviewed fixed-context reducers: initial owners can
seal only at their FIRST recognized candidate; an update's first-SRCC support
is immutable, and ALL eligible update owners seal at the next shared supported
marker. Thus newly sealed owners follow previously armed IDs, in A's order.
Persist a checked last-armed watermark and test this lemma against adversarial
initial/update/support histories. The check is an internal invariant, NOT a
new conformance/refusal rule. If the proof fails, return for an indexed-order
interface review BEFORE implementation; never scan unchanged Q or reject a
valid recording as an undocumented ordering restriction. Inserting only newly
sealed owners into their channel/all-pending/fresh tails costs O(a), not O(q).

Changed channel/fresh/all-pending runs are already ordered. Merge the selected
run with ordered A, singleton S and the actual new/current text owner using
prepaid cursors/slots; deduplicate overlaps without Vec, sort or ID-space scan.
Only A/S get generic join events; Q-only output is tagged late evidence.
Preserve original events separately. Stage/validate all PRE-EVENT targets and
links, then resolve old Q before arming new seals for SUBSEQUENT deliveries;
a sealing marker cannot resolve its own relation. Failed text publishes no Q,
S, P, retirement, locator/index, output or acceptance-frontier change.

Required real-reader example: channel-7 setup sequence 0 then 2 creates TWO
initial owners; trusted channel-9 time seals both: a=0, q=2. Other-channel
packets select neither. The FIRST unknown selects both; repeats select neither.
Channel-7 setup sequence 3 resolves both and admits a new owner atomically:
retain the older known-stop negative and newest eligible +1 proof. Do not
collapse to one channel link or search past a contrary first packet.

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
from the actual loops, extending #274's bound to
`m + d + (t + a + q_changed + P + S + 1)*L`, plus fixed four-digit locator work.
L is the fixed usize radix bound; P=1, S<=1. q is STORAGE ONLY: unchanged
pending relations, N, old text/receipts/maps, closed archive count and free
capacity are NEVER per-delivery traversal terms. New arms number at most a.
Compute q_changed in the INDEPENDENT source/state oracle, not from an
implementation's visited count. An unchanged relation cannot be called changed
to buy counter headroom. A terminal or FIRST unknown may legitimately change
all pending relations once; no work from that event can be deferred into the
next r=0 delivery. Count selection, bounded link metadata, staging, validation,
apply, return enumeration and abort/unwind cleanup inside the same window.

Use generation-qualified per-owner output cells/root, sorted by the constant-
cursor merge above. The next delivery resets the output root in O(1); it may
not walk a previous large result list after q_changed becomes zero. Old
slots/generations are inaccessible via current results; borrowed views prevent
rebind. Neither events() nor late-changes() may scan 0..N or unchanged Q.

Required implementation evidence (all private, actual reader/ingress/Pending):

- Independent live/free/owner and S/Q/source oracle, exact free-first reuse at
  tail, new owner IDs, stale and foreign coordinates/plans, newest-owner routing
  after removal/reuse, both positive and negative/unavailable role-31 sources.
- Counted interleaved append/seal/retire/activate floods with TWO long receipt
  histories, small A_cap and at least 4,096 successful reuses; N>A_cap, multiple
  radix boundaries and a growing closed archive. Keep q fixed in one flood;
  separately grow/drain q>a, multiple links on a channel and first uncertainty.
  No-text/marker/receipt-only floods allocate/grow no backing.
- LARGE STATIC-Q gate: arm at least 4,096 links on silent channels (a=0..small),
  mark first uncertainty once, then run >=65,536 other-channel ordinary/unknown
  deliveries. q stays large but q_changed=0 and all counters are independent of
  q. Then arm a small fresh batch among that large q and prove the next unknown
  visits ONLY that batch; a readable c visits ONLY c; terminal visits all ONCE.
  Include first-unknown/drain events followed immediately by r=0 traffic, so
  output clearing/cleanup cannot hide a deferred full-Q pass.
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
  Q selection/cleanup (including walk-all-Q every ordinary/unknown delivery),
  seal-time global-Q merge and S dispatch MUST fail counters; same-ID slot reuse and stale-
  coordinate acceptance MUST fail the source/owner oracle. Also kill Q<=a,
  one-link-per-channel, same-marker self-resolution, lost unknown/negative
  evidence, premature S close, dropped final validation and double/refund-of-
  retained-capacity bugs. Run nonzero lib/integration/doc BASEs separately.

### Exact observation-scope differential (required, not planned test names alone)

Drive identical real-reader streams and aligned accepted deliveries through
retirement and #274's NON-retiring strict producer. Give the reference enough
active capacity/credit for all N, avoiding artificial reference-only Full;
check each ledger against its OWN independent physical inventory, not equality
of different storage/control layouts. Refused attempts advance neither side;
retry commits once. Reporting/oracle walks stay outside counted windows.

Compare canonical logical-owner IDs/assignment/new-run cause and binding,
raw text/CSDW, original maps, frame extents/syntax/cache, EVERY receipt and owned
PacketInfo, S intervals/classes/loss/closure/P inheritance, P and actual context
T, and active owners' event/witness traces identically. Compare ALL unresolved
Q states and original uncertainty locations after every accepted event and
EVERY final resolution, scope, role-31 witness and source (negative/unavailable
included), even when S moved elsewhere or its active slot was reused.

The ONLY normalization is §2's enumerated scope change: omit generic current-
event slots for pre-event retired non-S owners; freeze their mapped no-text
facets after BOTH Q resolution and S handoff; expose shared T with a context
label instead of pretending every closed archive received a terminal write.
Expected frozen facets are the reference prefix at that exact observation cut,
not arbitrary ignored fields. Q-changed join/witness effects before the cut,
all previously retained witnesses and first/last text facts still compare.

Pin the cutoff with known first stop -> Q resolution/S handoff -> later unknown:
only the non-retiring reference adds the later per-record unavailable facet;
S still records it once and all unaffected facets match. Also test unknown
BEFORE resolution, where losing its original Q uncertainty MUST FAIL, and
first negative/unavailable resolution followed by a favourable packet, where
rewriting/searching past that first resolution MUST FAIL. There is no blanket
exclusion for retired owners or permission to drop uncertainty/negative proof.

## 6. Review boundary and public gate

This contract supplies the reviewed recipient/catalog/locator/eligibility
composition missing from #271. Its independent review is complete (#275).
The concrete locator interface/layout review required in section 2 and the
whole-path implementation acceptance in section 5 remain prerequisites to
enabling retirement. Keep #256 flat public routes, #241 items,
lib.rs, manifests, lock, registry and workflows unchanged. The supplemental
post-approval tests at 629fe87d are not retirement evidence or part of this PR.
After retirement implementation is independently reviewed/merged, review the
public host surface separately; the FIRST PUBLIC HOST IMPLEMENTATION PR must carry the WHOLE-BINARY tests/ allocator
gate (alloc, alloc_zeroed, realloc; actual read/refill/projection/dispatch/return,
first transitions at zero headroom and setup/teardown pairs). This contract
provides neither that public exposure nor allocator acceptance.
