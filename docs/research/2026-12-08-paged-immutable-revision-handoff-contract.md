# R3c: immutable revision handoff from the paged producer

Status: ACCEPTED in #283 (APPROVE at `d9da5779`, merged `ec630c08`).
Originally docs only, based on main `2381b8aa84f6ed67cc7cd4033742275efeeacbbd`
(#282, APPROVE at `09c8638b`). The [implementation](2026-12-08-paged-immutable-revision-handoff.md)
was approved at `f254693e` and merged as `d219177e` (#284). This contract selects no public export, registry
activation, assessment or new owner-policy decision.

## 1. Why the existing contract needs this adaptation

The [#252 R3 contract](2026-12-01-immutable-byte-revision-framing-contract.md)
requires an actual producer-bound byte owner, original maps, immutable framing
and no invented identity/eligibility. Its flat region Vec, by-value transfer
and whole-source validation baseline do not describe the actual strict route.
[The construction order](2026-12-01-record-producer-construction-contract.md#6-independent-slices-and-decisive-oracles)
still places R3c before R4 structural and R5 versioned assessment.

The current producer keeps `Owner` in an append-only `PagedSlots` store.
`strict::Candidate` owns paged pairs/receipts and cached paged frames. Owner IDs
never reuse, even when ActiveIndex membership slots do. ADR-0043 summaries and
late continuity can change after text seals and membership retires. Moving the
whole owner out would break those recipients; freezing the entire owner would
misstate their mutability. The adaptation is **in-place byte-domain freezing
and a private borrowed handoff**, retaining all existing ownership and routing.
For this route it supersedes #252's flat-table/owning-transfer and full-rescan
mechanics, not its identity, lossless-source or qualification requirements.

Authority: [INT-034/035/037](../INTERPRETATIONS.md#int-034),
[INT-045/046/048](../INTERPRETATIONS.md#int-045),
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md),
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md),
[ADR-0042](../adr/0042-phase-trust-c.md) and
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md).
This adds no Chapter 9 field meaning, trust rule or completeness judgment.

## 2. Exact byte domain and its one-way boundary

Each retained text owner has one prepaid optional frozen descriptor, initially
absent, stored with the strict candidate's text stores so its lowest-level
append entry can enforce freezing. It binds the actual byte extent,
pair/text-receipt counts, terminated frame count and cached optional raw suffix
to that owner. The concrete layout and every enclosing/staged control are
inventoried before implementation.
There is no fresh global ID counter: the existing never-wrapping logical owner
locator and an actual owner borrow provide scope, not transferable authority.

A descriptor is installed once, in the SAME accepted producer transaction as:

| Actual input/transition | R3c result |
| --- | --- |
| A newly supported phase seal from the existing source-bound phase plan | Freeze this owner's current text extent; preserve the boundary and its qualifications |
| An accepted real context terminal, clean or non-clean | Freeze every still-open active text owner; retain the ONE qualified context terminal |
| Already frozen owner, including changed-Q or current summary recipient S | Keep its descriptor and byte identity unchanged |
| Started/Joined text, known stop/new-owner activation without a seal, pause, abandonment, refusal or fused terminal | No new frozen descriptor in that delivery |
| Terminal before any text | No fabricated empty owner or revision |

Known-stop/new-owner activation alone does not freeze the superseded owner
IN THAT DELIVERY. Activation changes newest-owner routing but does not remove
the old owner's ActiveIndex membership. A superseded unsealed owner remains
active and is frozen by a later qualifying seal or accepted real terminal,
alongside every other still-open active text owner. It is not permanently
revisionless. Until then, existing diagnostic borrows remain available; R4/R5
may assess provisional observations under their own reviewed design.
An admitted empty-text owner CAN freeze: preserve its actual empty pairs and
receipts, even with zero bytes/frames. Distinct empty owners stay distinct.

The frozen domain consists of the ORIGINAL text buffers, immutable per-pair
source maps, literal frame descriptors/cache, and immutable text-receipt facts
(event, scope, offsets, pair ordinal and owned PacketInfo). It is NOT the whole
receipt object: S interval counters/closed_by/pretext reporting, phase evidence,
Q resolution, late sources and output generation retain their existing rules.
No summary handoff, terminal, raw byte or map is invented by this descriptor.
A seal is not Complete/governing; non-clean terminal evidence is not clean EOF.
Integrity never becomes a cut or quarantine. Later role 31 never rejoins bytes.

## 3. Producer-only construction and borrowing

Private conceptual types are a frozen descriptor, a staged freeze plan, a
revision borrow and an item borrow. Names/signatures are implementation details;
none becomes a public trait, constructor, conversion or exposed Rust type.

Only the actual paged producer may publish the descriptor from its validated
phase/terminal plan. No public CoreSetupCandidate, caller bool, fabricated
source length, supplied frame table, record ID or equal bytes can construct it.
The low-level strict text-plan entry refuses append once frozen before any
factory; final append-ready validation also checks that precondition. Router
discipline and early validation are not the sole immutability guards.

After publication, a private producer accessor may lend a revision bound to the
ACTUAL retained owner and producer. Open owners yield no frozen revision.
Item views borrow the same domain plus a checked physical ordinal. Identity
checks use the actual simultaneously borrowed owner, not a reusable active slot,
empty-buffer dangling pointer, digest, label or serialized address. Logical
locators always resolve through the append-only owner store in this context.
A scoped number alone cannot bind another producer's revision or assessment.

The borrow excludes producer mutation, move and destruction while live. Moving
the producer BEFORE borrowing and page-root wrapping preserve access. There is
no self-reference, Pin, pointer fixup, leaked allocation, unsafe or Clone/Default/
from_parts/snapshot API. Stored staging identities remain Send+Sync scalars;
no raw-pointer field may reintroduce #280's auto-trait defect.
Revision/item/forward-cursor controls are prepaid in the enclosing operation
inventory; no wrapper header is omitted and borrowed payload is not charged
again. No caller-retained collection is hidden inside a borrow.

The handoff lends original fragment-backed raw/range/map/frame access. It does
not fabricate a contiguous RawItem, str or TmatsDocument, flatten text, clone a
frame Vec or migrate semantic counter APIs. Physical framing retains the first
colon, empty/raw-only regions and the unterminated raw suffix, including its
hidden colon. Reuse the shared continuation kernel and stored original maps.
Whole-source consumption must use a forward cursor, not restart text_range or
map traversal from zero for each item. Explicit output queries are separate
from dispatch; none may run inside freeze planning/publication.

Byte identity persists after the borrow ends even if S/Q evidence later changes.
A new borrow observes current evidence; it is NOT an immutable assessment
snapshot. R5 must separately bind assessment revision/invalidation to this byte
owner. No current-Complete cache, timeout finality, automatic takeover or usable
operand is added. R3c does not export the retained owner out of its producer.

## 4. One publication, no late scan or allocation

During ordinary setup admission, append's existing source/copy/frame validation
maintains the prospective metadata. Freezing reads only the actual receiver,
store identities/counts and validated frame extent/cache; it never reframes old
bytes or walks old pairs/maps/receipts/frames to rebuild or revalidate a table.
The inductive source-bearing append proof replaces #252's flat fresh scan here.

Reuse the existing source-derived membership-removal predicate and target
chain; do not add an A/Q/S scan to discover freezes. Stage a scalar freeze plan
only for newly freezing targets in their prepaid scratch alongside the existing
phase plan. Do not introduce another exclusive whole-store loan that cannot
compose with the catalog and retirement loans. Bind before/after frozen state,
receiver/context, exact extent/count/cache snapshot and the actual seal or
terminal source. Validate
EVERY target and all freeze plans before the existing catalog transaction seals,
ActiveIndex retirement validates and the ONE enclosing commit occurs. Freeze
and Q/S/phase/retirement/output/frontier publication are indivisible. Missing,
foreign, swapped, stale or inconsistent plans refuse before commit, with no
scratch residue on error, explicit abort or unwind.

After commit, apply only validated infallible scalar writes and existing moves:
publish each new descriptor with its phase result, preserve old descriptors,
then finish the existing retirement/recipient/output publication. Nothing
fallible or allocating is deferred until a consumer first asks for a revision.
No alternate direct-write route may bypass #277/#278's catalog capability.
A failed attempt keeps the same Pending/ordinal/actual Result and both cursors;
resource relief and retry hold no reservation or ledger borrow between calls.

Memory A: adding descriptors/plans changes the actual Owner/incoming/staged/
operation layouts. Charge all enclosing controls ONCE, including simultaneous
incoming and owner-page slots, within initialization/setup's existing full peak
BEFORE factories. Reconcile actual capacities with temporaries live; drop them;
commit_replacing(retained additions, 0). No text/map/frame backing is replaced
or retired. At a seal/terminal use the existing reserve(0)/commit_replacing(0,0)
publication: ledger B stays B at zero headroom. No new debit, refund, Drop release,
compaction, nested transaction, retained transient peak or second setup copy.
Pin revised K and enclosing controls on native/i686; independently check ledger
inventory and Q <= retained owners <= floor(charged/K). Never assume Q<=A.
The implementation PR's CHANGELOG must explain the inventoried increase in
#282 Host admission/owner controls: a caller at the previous exact headroom
may newly receive BudgetExhausted. Do not describe numeric private charges as
an unchanged ABI or claim this increase in the present docs-only PR.

For f newly frozen owners (f<=a), extra counted work is bounded by a DERIVED
C0 + Cf*f*(L+1), where L is the fixed radix depth. No old byte/pair/map/receipt/
frame/archive term, and no total-Q term. Existing producer and catalog-only
bounds stay in force; r=q_changed and unchanged Q is never visited. Pin the
coefficient from actual checked scalar/page accesses; attribute any added
selector scalar work to the existing target/phase subtotal. Do not use a
generous new allowance that can conceal a rescan. First freeze and repeated
access cannot defer work to the next zero-change delivery. Q9 no-text windows remain zero
alloc/alloc_zeroed/realloc; Q22 retains zero core credits after reader/pool drop.

## 5. Implementation acceptance, before claiming R3c closed

- Real Host/Scope/Pending traffic seals several owners atomically, freezes an
  unsealed owner on clean/non-clean terminal, and preserves empty-text receipts.
  Assert no freeze on known stop alone, pause, abandonment, budget/core refusal
  or fused terminal. Unsupported/untrusted markers cannot manufacture a freeze.
- Two unsealed owners on ONE channel, the old owner superseded by an actual
  known stop/new-owner activation, both keep membership before terminal. For
  clean AND non-clean terminal, both must acquire distinct frozen revisions,
  including zero-byte/empty-pair variants. Check exact owner IDs, descriptor
  readiness and immutable facts before borrowing either revision. Also mix in
  already sealed/retired owners to distinguish the active freeze set from Q.
- Last-target refusal, stale/foreign receiver, substituted count/cache/extent
  and unwind preserve complete private snapshots, original source pointers,
  frozen states, S/P/Q, membership/output and ledger. Retry the SAME projection
  once; replay refuses. Final freeze validation must be a must-kill guard.
- Shared-source and independent literal oracles across all partitions of
  A:b:c;;BROKEN;Z:, empty pairs and encoding-marker seams. Cross-fragment item
  bytes/maps/packet origins and suffix syntax remain exact before/after freeze.
- Distinct empty owners, equal bytes with different fragmentation, equal IDs
  in different producers, root/page boundaries, producer moves and actual slot
  reuse: correct original owner resolves, stale/foreign authority refuses.
  Actual-source compile controls include a positive path plus independent
  lifetime/alias/move/escape and unavailable-constructor failures with codes.
  A positive control must hold freeze, catalog and retirement staging together
  across the ONE commit; separate individually compiling loans do not suffice.
- After freeze, S handoff/counters, first uncertainty, positive/negative/
  unavailable Q resolution, terminal and the #275 reporting cut change ONLY
  their permitted evidence. Byte descriptors/pointers/maps/frames stay fixed;
  no old receipt is moved out or silently disconnected from its summary.
- Compare the pre-R3c #282 public route on independent real-reader traces.
  Public types/signatures, results, evidence, text/maps/frames and retirement
  output stay equivalent; #241 and #256 behavior/charges stay unchanged.
  #282's private control costs may increase ONLY by independently inventoried
  additions: compare refusals at equal headroom after those exact charges,
  not by hiding additions or promising unchanged numeric ABI/layout sizes.
- Count first multi-owner freeze after long text/receipt/frame histories and
  long open suffixes; retain >=65,536 successful tiny/empty append coverage,
  many-frame/root-wrap input and the 4,096-Q/65,536-delivery q>a flood. Include
  current public return handling and all three allocator entry points in the
  SAME existing integration gate; initialization must not warm up freeze work.
- Boundary counters must pin PUBLICATION as well as an upper work bound.
  Derive f and the expected logical-owner set independently from fixture facts
  or the pre-R3c reference's accepted lifecycle, never from the new descriptor
  state or freeze-plan length. Count actual descriptor writes at the store,
  not planned intentions: exactly f on the accepted boundary, zero on refusal,
  pause, abandonment or fused input. Every write must follow the ONE enclosing
  commit and all target validation. Check complete descriptors directly BEFORE
  the first revision borrow, with no getter warm-up; the boundary-delivery
  counter must reject lazy first-borrow construction. Subsequent zero-change
  deliveries and metadata borrows may not pay deferred freeze work.
- Under-freeze mutants MUST fail: a seal publishes its phase result without
  installing the descriptor; a terminal skips one or the LAST active owner;
  a terminal skips zero-byte/empty-pair owners; a terminal freezes only owners
  that were already sealed, omitting superseded or other unsealed active ones.
- Over-freeze mutants MUST fail: freeze on known stop/new-owner activation
  alone, pause, abandonment, fused terminal, budget/core refusal or an
  unsupported/untrusted marker. Append to frozen storage or overwrite an old
  descriptor must also fail.
- Atomicity mutants MUST fail: publish a descriptor before the LAST target's
  freeze/phase validation, or outside the one enclosing commit, leaving a
  partial freeze on last-target refusal/abort/unwind; compute the descriptor
  lazily at first revision borrow instead of in the seal/terminal delivery.
  The lazy mutant must fail the concrete boundary-delivery publication counter,
  not merely allocation counts. Actual-write/order instrumentation must also
  catch premature writes even if a guard later restores their old values.
- Remaining must-fail mutants: foreign/equal-byte receiver or reused slot;
  dropped final extent/cache validation; detached S or late evidence; old
  suffix reframing/map/archive walks; allocation at first handoff; double-charge
  of retained backing, refund of retained pages, or committing temporary peak.
  Rescan/archive mutants must fail concrete counters, not only output or
  allocator checks.

## 6. Scope and stop point

The docs-only approval/merge gate was satisfied by #283; implementation review
and merge were satisfied by #284 (`f254693e`, merged `d219177e`). All items stay
private; #241, #256 and #282 public surfaces and the
forbid(unsafe_code) policy remain unchanged. API exposure would need a separate
review; this contract authorizes none. R4/R5 classification and registry-gated
field/basis/usable-operand consumption remain later work. The owner's exported
731-row/733-card comparison, source/hash bindings and other 0.1 release gates
remain required. No new owner-policy question is selected by these mechanics;
if the private safe-Rust borrow/transaction shape cannot meet them, return to
interface review rather than adding self-reference, scans or weaker evidence.


## Documentation validation boundary

The original #283 changed only Markdown. Its source/public exports, Cargo
manifests/lock, workflows, registry source/comparison/export artifacts and
requirement markers were unchanged. Documentation links, trace freshness,
diff checks and all 16 exact-head checks passed. The oracles above were
requirements for the later implementation, not evidence supplied by #283.
