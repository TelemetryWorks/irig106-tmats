# R2d: producer coupling, delivery ownership and atomic publication

Status: construction contract for independent review after #260 APPROVE at
`0f0673e8`, merged `97268a4c`. This is the next part of roadmap step 2.
No producer implementation, public API, new interpretation or acceptance claim
is supplied by this document. The configured R2c bank is not a dynamic host.

## 1. Authority and boundaries

Use the [record-producer construction contract](2026-12-01-record-producer-construction-contract.md),
[R2 traversal contract](2026-12-01-phase-closure-evidence-contract.md),
[reviewed phase inventory](2026-12-01-phase-role-inventory.md) and
[R2c implementation record](2026-12-01-phase-transition-kernel.md).
Rules remain [INT-011](../INTERPRETATIONS.md#int-011),
[INT-028](../INTERPRETATIONS.md#int-028),
[INT-034](../INTERPRETATIONS.md#int-034),
[INT-045](../INTERPRETATIONS.md#int-045),
[INT-048](../INTERPRETATIONS.md#int-048),
[INT-051](../INTERPRETATIONS.md#int-051) and
[INT-052](../INTERPRETATIONS.md#int-052).
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md),
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) and
[ADR-0042](../adr/0042-phase-trust-c.md) govern copy ownership, summaries
and trust respectively. No additional trust composition is selected here.

The tmats library stays I/O-free. The actual host owns the sole core reader,
PacketBuf, original Result and traversal sequencing. Library reduction consumes
borrowed source-associated evidence; it does not open/read/seek input or call a
reader through a hidden callback. A public caller's labels or Result are not an
unforgeable proof of past I/O. Actual host control flow and its tests must close
that association; no invented authenticated EOF token can replace them.
Source acquisition remains a host/CLI concern; in particular,
[Q23](../adr/0038-owner-lookup-streaming-and-cli-policies.md) permits stdin
only through an explicit `-` operand, never an implicit fallback.

This contract separates two implementation reviews: delivery/retry coupling
(R2d-a), then dynamic ownership/routing and aggregate admission (R2d-b).
Neither enables a public host or closes the whole-host allocator gate alone.

### Public surface / semver

R2d-a/b/c are private and leave #241's public CoreSetupCandidate, error and
view items byte-identical, with their existing signatures, behaviour and
compatibility commitments unchanged. The first public host surface is additive
unless its separate API review explicitly decides otherwise. Any removal,
rename or behaviour change of CoreSetupCandidate or those public error/views
must be decided before 0.1.0, with a CHANGELOG migration note. After 0.1.0,
such a breaking change requires a semver-major change (a 0.x minor release,
e.g. 0.1 to 0.2), not a patch. Core PacketInfo exposure and the exact core pin
retain [#241's API compatibility rule](2026-12-01-public-core-setup-candidate-contract.md#implementation-start-api-decisions-240-review).
This contract authorizes no replacement/removal or public-surface change.

## 2. One current delivery, two progress frontiers

R2a ingress assigns a packet ordinal and advances its packet floor when it
successfully projects a delivery. The R2c bank advances its accepted cursor only
after its aggregate operation succeeds. Those are different frontiers. A tmats
budget refusal after ingress publication must not trigger another ingress
observe or another reader call for that same packet.

Proposed private delivery protocol:

1. In the actual host, complete exactly one core call. Keep its original Result,
   PacketBuf and reader available for the entire delivery scope.
2. Project R2a once. A private pending-delivery guard borrows the actual result
   and current packet/evidence; it is neither Clone nor caller-constructible.
   It has no owned core block, PacketInfo snapshot or heap history. Its fixed
   control belongs in the complete enclosing host admission. It holds no
   ManagedBudget reservation across a return to the caller: a refused attempt
   rolls back/drops its uncommitted reservation before returning, so no ledger
   credit stays pinned between explicit retries.
3. Derive fresh R1a/R1b/R2b inputs and preview all producer targets. The guard's
   packet ordinal/source association stays fixed throughout explicit retries.
4. On refusal, preserve producer state and pending input. Return the original
   evidence with the refusal. Retry requires an explicit caller action using
   this same pending delivery; it does not re-observe ingress, increment the
   ordinal, rerun the reader or automatically lower a growth target.
5. On success, publish the producer cursor and all state together. Return the
   original event/evidence before ending its borrow and permitting PacketBuf
   reuse. The next reader call is outside that delivery's borrowing scope.

The guard's Rust lifetime/interface needs its own source review with real host
code: a stale or foreign Result-reader-buffer combination must not be made
legitimate by matching labels. Do not expose a public constructor or scalar
acknowledgement ID as authority. A retained closure/revision is fully owned;
it cannot retain the delivery guard, source borrow or core credit.

An unsupported projection is not a skipped packet. Preserve the actual result
and unavailable evidence; no automatic advance, fabricated setup text or clean
EOF. Likewise, ending a caller's processing scope does not establish EOF or
permit a later consumer to claim uninterrupted observation. Pause/cancel/refusal
remain distinct from source end. No automatic drain or retry is introduced.

| Pending outcome | Producer publication / next action |
| --- | --- |
| Projected packet, reduction refused | No producer mutation; same delivery remains the explicit retry source. |
| Projected packet, reduction committed | One accepted cursor advance; original event returned before reuse. |
| Core positioned refusal | No completed packet or text; preserve refused header/error and require core's explicit retry protocol. |
| Fresh terminal cause | Apply the actual R2a cause atomically to every affected target; never substitute a packet or time seal. |
| Fused result | Preserve the original terminal cause; no second clean source-end observation. |
| Projection/association failure | Refuse association and preserve the actual input; never manufacture an accepted ordinal or unavailable fragment membership. |

Core positioned retry and tmats admission retry are different operations. The
former follows R2a's permit_retry protocol and an actual subsequent core call;
the latter reuses a delivery already projected successfully. Test both without
conflating their cursors. Ordinal/count/offset exhaustion refuses before any
producer mutation and never wraps.

## 3. Dynamic targets and source-derived ownership

Replace the configured bank only through a reviewed producer-owned storage
interface. No adoption of an arbitrary public CoreSetupCandidate, external
phase Kind, trusted flag, same_record flag or caller target subset supplies
source/run authority. Phase selection follows the actual labelled session and
source history; SRCC eligibility still comes only from the actual first E3b
Started/ordinal-zero ready receipt, validated before its text commit.

A channel number is a routing key, not an invented source partition or governing
rule. Retain legacy candidates and raw fields; INT-028(d)'s governing hold
remains separate. Unknown join/scope evidence stays unknown. Do not infer a
membership, skip text, select a winner or allocate a second text copy to resolve
it. Concrete unavailable-membership retention must be reviewed before that
route is implemented; a missing semantic composition goes to the coordinator
under ADR-0033, never to a default branch in the router.

Required inventories are separate:

- Producer-owned candidate storage, including each complete 32-slot phase state,
  text/maps, receipts, summaries and first-contributing-fragment order.
- A prepaid active-target index with admitted bound A, counting initial and
  update controls separately; no assumed one-owner-per-channel cap.
- Prepaid aggregate plan, returned-event and retirement/handoff controls.
- Archived/sealed owners retained for later assessment without scanning that
  archive on every packet or marker. Archival does not refund prepaid slots.
- A bounded per-channel recent-seal relation for role 31, with its actual old/new
  source and binding association; a scalar +1 or byte equality alone is not proof.

Changing membership of the active index must not drop ADR-0041 summary work or
late INT-045 evidence. Before removing a target, specify the still-required
summary/continuity recipient and its bounded location. A marker cannot grow
this index, discover/admit a new owner or perform a fallible archive allocation.
Capacity needed at closure is paid by initialization/setup admission.

Use the [whole-append D1 rules](2026-12-01-bounded-suffix-framing-contract.md):
paged storage for the strict route; checked geometric growth only where the
reviewed total-linear flat-store bound applies. Charge actual capacity/slack
and the full old/new peak. No exact-by-one index growth or smaller/exact fallback
near the limit. Concrete index lookup, enumeration, removal and batch staging
need their own implementation/source-equivalence review before integration.

## 4. One transaction across text, new controls and every affected owner

A successful new text operation must reserve the complete simultaneous peak
before copying text or allocating owner/index/frame/receipt backing. Include
all newly admitted phase controls, active/order/output slots, current DATA/piece
lists, replacement backing and any live staging pages. Already charged text/map
owners are moved, not copied or charged again. No standalone phase admission or
second debit is allowed after E3b text publication.

The existing E3b ready stage remains load-bearing: actual receiving candidate,
original source/header/DATA association, post-build pair/source validation and
first-receipt linkage all precede commit. Extend this stage to the concrete
producer owner, not a callback that commits another ledger transaction.

Preview every affected owner from the producer's complete index. Validate
source/context, first proof, prospective store shape, all target generations,
output capacity and retirement before publication. Check the actual peak while
temporary owners are alive; drop those temporaries, then ONE
commit_replacing(retained additions, retired backing). Afterwards only
infallible moves/copies into proven slots remain. Success ledger is exactly
B - R + retained additions, never B - R + the transient peak.

New controls and text, all prior-owner stop/unknown/phase findings, routing and
first-fragment order publish together. A failure at the last target preserves
the first target, incoming owner, pointers, summaries, cursor and ledger exactly.
There is no Drop refund; relief/retry is explicit. Exhaustion is operational
BudgetExhausted, not malformed input, a cut, a seal or authority to drop a run.

No-text work uses prepaid storage and one zero-byte commit when required,
following R2c. Events with no retained transition do not capture/reserve. Every
original event still reaches the host with its original evidence; the summary
is labelled and possible-loss evidence stays separate. No export is added.

## 5. Delivery slices and executable gates

| Slice | Concrete gate before the next layer |
| --- | --- |
| R2d-a delivery scope | Borrowed actual-result association and explicit retry, with real-reader stale/foreign/reuse/terminal tests; no dynamic owner or EOF classification shortcut. |
| R2d-b ownership/index admission | Concrete source-bound target storage, complete peak and atomic text/new-owner/index publication; last-target failure and retained-ledger success. Unavailable membership cannot be silently decided. |
| R2d-c lifecycle/follower coupling | Actual old/new related-source proof, role 31, closure handoff and archive exclusion; no rejoin, governing or Complete result. |
| Public host surface | Separate API review plus the tests/-crate whole-host alloc/realloc gate in the same first exposure. No hidden hook, dependency or unsafe-policy weakening. |

Required tests include one ingress projection across multiple failed tmats
attempts, explicit relief/retry, original ordinal accepted exactly once, source
or context substitution, projection refusal, current packet reuse exclusion,
core positioned retry, each terminal cause and fused None. A real connector
fixture must execute the actual read/projection/reduction/return sequence;
manual Result replay alone does not certify the host boundary. On refusal,
assert the exact pre-attempt ledger and that the caller can apply explicit
budget relief before retry; no pending-delivery guard may retain a reservation
or its exclusive ledger borrow across that return.

For dynamic admission, test a full A index, checked growth/overflow, page/root
boundaries, first-fragment order despite out-of-order seals, empty fragments,
legacy/unavailable evidence, all-target rollback and source/credit survival.
Count actual routing, index/store moves, all scans and publication over tiny
fragments, receipt-only traffic and growing archived inventory. No old text or
archive term may hide inside the per-event bound; strict framed batching still
needs R3b's whole-append proof, not only index or scanner counters.

At first public host exposure, count alloc AND realloc in a tests/ crate over
initialization-separated sustained real-reader traffic: source creation,
projection, routing, closure/phase-transition dispatch, first phase transitions
at zero headroom, time/other-channel floods, pool/refill and event bookkeeping.
The counting allocator wraps the whole integration-test binary; scoped,
thread-local measurement separates initialization, setup, no-text traffic and
teardown without counting another test thread's work. Identify setup allocations
separately and check their allocation/deallocation pairs when those owners are
dropped in teardown. Do not require live retained setup allocations to balance
inside a no-text window, or treat deallocation as a ManagedBudget refund.
#241's public candidate gate and #260's private buffer/work tests do not certify
this gate. Q22 requires zero retained core credits beyond the current packet,
including retained setup larger than a small pool. Copy timing remains separate.

R3b/c immutable framing, R4 structural completeness, R5 versioned/follower
assessment, registry activation and the full 0.1 consumer/release checklist
remain open. No L-requirement marker, standard code meaning, registry artifact,
public surface or source policy is changed by this contract.

## Concrete owner/index review

After the merged R2d-a delivery scope, review
[R2d-b1's paged owner and active-index transaction design](2026-12-01-producer-owner-index-contract.md).
Its logical test model is not production storage or source/allocator/D1
acceptance. Source-coupled admission and the still-required summary/follower
recipient mapping remain integration gates; a storage removal is not a seal
or authority to stop provenance updates.

The [dynamic activation follow-on](2026-12-03-dynamic-owner-activation-contract.md) defines a concrete private
source/storage boundary after the recipient implementation, before any growing
producer/public host claim. The existing semver, allocator and complete-input/
source-factory gates in this contract remain unchanged.
