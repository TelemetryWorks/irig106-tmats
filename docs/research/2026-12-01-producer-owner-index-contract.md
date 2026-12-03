# R2d-b1: paged owner storage and prepaid active-index transactions

Status: concrete storage/interface design for review after #262 APPROVE at
`599e1277`, merged `ab3a48d6`. This is a private R2d-b construction slice under
[the coupling contract](2026-12-01-record-producer-coupling-contract.md),
not a public host, routing policy or implementation of record classification.
The accompanying cfg(test) model checks list/order/rollback logic only;
it is not production paged storage, source proof or D1 acceptance.

## 1. Keep ownership and active membership separate

[R2d-a](2026-12-01-producer-delivery-scope.md) keeps one original delivery
borrowed across admission refusal. [R2c](2026-12-01-phase-transition-kernel.md)
currently owns a configured vector of controls. Moving to dynamic ownership
requires a concrete replacement that does not walk/copy all old controls at
every setup packet or walk the sealed archive on every marker.

Use two private stores based on the reviewed
[paged substrate](2026-12-01-paged-slot-staging.md):

- An append-only owner store, in first-contributing-fragment order. Each entry
  owns its text/maps, receipt/summary state and complete 32-slot phase control.
  Sealing does not move its text buffers, compact slots or refund its charge.
- An active-index slot store, with a live doubly linked chain and a free singly
  linked chain. A slot is either Live(owner coordinate, previous, next,
  prepaid scratch) or Free(next free). It owns no text or core block.

The index's live head/tail/free head and active count are fixed enclosing
controls. A is the admitted logical slot count, distinct from allocator page
capacity; active_count <= A. Setup work may initialize another logical slot
in already charged page slack, or reserve new pages. Markers never grow it.
Freed slots stay paid and are reused before any new slot is allocated.
The owner store retains archived entries; they are absent from live traversal.

This component indexes TEXT-OWNING entries. Pre-text session/prefix controls
and pending provenance summaries remain a separate prepaid inventory; they
cannot be discarded because an owner has not contributed text yet. Before
source integration, review their finite bound P, actual prefix inheritance and
pre-start summary assignment. They must participate in the complete producer
target inventory, without allocating a channel/phase owner on ordinary traffic.
The logical model below does not cover that source-lifecycle protocol.

New owner coordinates are checked monotonically increasing append ordinals.
Reusing a physical index slot must install the NEW owner coordinate and append
it at the LIVE TAIL, not at its old position. Thus active traversal preserves
first-contribution order despite out-of-order retirement and slot reuse.
The active/free chains partition all initialized slots, without cycles,
duplicates, hidden live nodes or a live slot also reachable from the free head.
The retained archive does not become a second live-target index.

Coordinates are storage locations, never record/source/phase identity or
permission. Read views borrow the actual receiving store. A foreign store or
reused physical slot cannot satisfy a staged receiver/owner association merely
because numeric coordinates, bytes or counts match. No public scalar-key
constructor, Clone/snapshot API or arbitrary CoreSetupCandidate adoption.
R2d-a/b/c keep #241's public items unchanged under the coupling contract's
[compatibility rule](2026-12-01-record-producer-coupling-contract.md#public-surface--semver).

## 2. Admission plan: one incoming owner, one aggregate transaction

An activation plan chooses either the current free head or one new index slot,
plus one new owner-store entry. It checks owner/slot/count arithmetic, the old
head/tail/free links, receiver/store roots and the current tail owner before
allocation. No owner or payload is consumed by planning/preparation.

An enclosing source-bearing ready state must contain:

1. The prospective new private owner, built from the ACTUAL R2d-a delivery and
   E3b Started/ordinal-zero ready receipt, never an independently committed
   public candidate. Initial/update kind and run membership remain producer
   facts, not caller constructor arguments that qualify a record.
2. Optional new owner/index pages, prepared under the SAME reservation as the
   text/map/receipt work. Existing pages stay charged and their payload buffers
   keep their allocation identities. Index reuse allocates no index page.
3. Prepaid plans for EVERY affected current owner, plus source/context and
   first-receipt bindings, return slots and first-fragment order coordinates.
   No caller subset supplies the complete target inventory.

Plan the complete simultaneous peak before copying text or allocating pages:
new page capacities, enlarged enclosing controls, text/map heap, pair/receipt
backing, DATA/piece lists and all live staging controls. Count embedded control
headers once. Raw PagedSlots plans include their Prepared control size;
replace that term with the actual enclosing ready layout rather than silently
omitting or double charging it. Reconcile actual page capacities, including
allocator excess, while temporaries live.

Before ONE commit, validate original source, text/map association, actual ready
receiver, all old-owner previews, free/tail/root snapshots, page shapes,
prospective owner coordinate and output capacity. Drop transient DATA/list
owners; commit_replacing receives RETAINED additions, not the transient peak.
Then only infallible publication remains: apply text/phase to its validated
owner, move that owner into its proven page slot, link the live tail, update
old-owner observations and publish the accepted delivery cursor together.
The new owner's move cannot preserve an operation-local stack address as
published identity. No fallible admission may follow text publication.

Success ledger is B - R + retained additions. Retire only actual replaced
backing; existing paged roots/children moved during root wrap are neither
retired nor charged again. Failure, including the LAST old-owner validation,
keeps the incoming owner available, all old owners/links/scratch/order/cursor,
original packet and ledger unchanged. Drop refunds nothing; relief/retry is
explicit, using the SAME pending delivery, not another ingress projection.

## 3. Batch deactivation: mechanics are not retirement authority

A marker can affect many active owners. Individual snapshot-based removals
cannot simply be committed one at a time: the first removal changes links
that a later plan observed. Use one bounded batch, with a fixed optional
selection/transition scratch field PREPAID IN EACH INDEX SLOT.

The proposed protocol is:

1. Validate the original live chain, count and order with bounded indexed
   lookups. Preview every required source/owner transition. The storage
   predicate is unqualified bookkeeping; semantic retirement must come from
   the reviewed producer and cannot be supplied as a public caller Boolean.
2. Stage each live slot's selected/not-selected action. An exclusive guard
   owns this scratch operation and clears it on refusal or unwind. It owns no
   reservation across a return and has no allocating pending Vec/sort index.
   A failure at the last target restores even the first slot's scratch.
3. Validate every target/source and all staged actions before ONE enclosing
   zero-byte commit. Enclosing controls/operation capacity were prepaid at
   initialization/setup admission; no marker-time archive/page allocation.
4. Infallibly rebuild live links in old live order, clearing scratch as each
   slot is handled. Removed slots go to the existing free chain; survivor
   order is unchanged. Remember each original next link BEFORE overwriting
   it. Archive ownership/text/receipts stay in place and stay charged.

A mutable paged lookup must be bounded by the same fixed radix height as the
reviewed read lookup; it exposes no raw node/page mutation or mutable qualified
record view. Read, staging, validation, apply AND rollback/cleanup visits count.
Safe exclusive borrowing must prevent receiver movement/substitution between
last validation and apply; any remaining operation-local identity snapshots
need the same root/count/full-state checks as the paged substrate.

This storage operation DOES NOT decide when an owner can leave the live set.
Before producer integration, specify its ADR-0041 summary recipient and the
bounded recipient for late INT-045/role-31 evidence. A time seal alone does not
close a receipt-summary interval: the current summary closes only on a later
successful text receipt. Do not silently stop old counters, copy every future
event to the archive, or relabel an unreviewed interval as complete. The
recipient/lifecycle mapping needs its own source/policy review; missing policy
composition goes to the coordinator under ADR-0033, not a default removal rule.
No summary/archive/export policy is selected by this contract or its model.

## 4. Work, density and headroom

Let L be the reviewed fixed radix height bound, A the admitted active-index
slot count, m current text bytes and d current DATA pieces. One new logical
owner/index slot needs at most one leaf plus L new branch pages per store;
root wrap moves existing roots into pre-reserved storage, not all old entries.
Owner leaf pages contain 16 full controls, including all 32 phase slots, so
control slack can dominate small records. Charge it; do not claim a compact
archive or invent native/i686 byte counts before defining the actual types.

The index batch uses O(A * L) lookup/staging/validation/apply/cleanup visits;
all-target phase work adds the existing fixed role passes, including separately
prepaid pre-text controls P. The host's admitted target bound must account for
both inventories (at most A + P), not hide a channel-count term in P. No term
depends on archived owner count or old text length. The implementation must count the
actual paged walks and moves, including mutable lookups and guard Drop; it
cannot certify this by counting only list iterations or allocations.

These are required component bounds, NOT whole-append D1 acceptance. Framed
pair/receipt/frame paging, cached scanning and actual text/map copying must
also enter the [whole-append D1 oracle](2026-12-01-bounded-suffix-framing-contract.md).
The existing flat mapped path keeps its reviewed total-linear growth rule;
that is not a strict per-append proof for the new framed route.

A page-creating append may refuse even when one extra control would fit:
headroom includes the full new leaf/branch pages and live staging peak.
This is ordinary operational BudgetExhausted, not malformed input or a cut.
No exact/smaller fallback or silent compaction at the limit. No separate D2,
core-pool credit exemption, or per-marker positive ledger growth is introduced.

## 5. Review/implementation acceptance

The executable model checks logical live/free partition, survivor/new-owner
order, reused-slot stale-coordinate rejection and last-target rollback over
short exhaustive operation traces. Its Vec/BTreeSet operations are TEST MODEL
ONLY: no source ownership, fallible page construction, peak arithmetic,
allocation-free execution or production work bound follows from passing it.

The production substrate review must add native/i686 independent inventories,
exact planned versus actual page-capacity tests, page/height boundaries,
foreign/equal-content receiver and stale-plan substitution, non-Copy incoming
owner recovery, scratch cleanup on last-target error AND unwind, and exact
ledger/owner snapshots plus explicit retry. Independently compare ordered
live views with a flat oracle outside the counted path. Test many tiny owners,
full A, repeated free-slot reuse with a growing archive and receipt-only floods.
Inject exact-growth, old-archive walks, omitted page/slot slack and missing
cleanup into the actual implementation and require the counters/oracles to fail.

Then review source-coupled new-owner admission, unavailable-membership retention
and semantic summary/follower recipients before replacing R2c's configured
bank. The first public host still requires the SAME-PR tests/-crate whole-binary
alloc/realloc gate, scoped init/setup/no-text/teardown and deallocation pairs,
actual reader/refill/projection/closure dispatch/bookkeeping and Q22 progress.
No hidden public hook, dependency or unsafe-policy change. R3/R4/R5,
registry-owner export, usable-operand and full 0.1 gates remain open.

## Local design validation

All 846 MSRV workspace/all-features tests pass, including 292 library tests
and 16 doctests. The three new model tests include every trace of up to six
operations from append, remove odd/even/all and last-target refusal. Format,
strict Clippy/rustdoc, trace and relative-link checks pass. Nothing compiled
into the non-test library is added; lib.rs only adds a cfg(test) module.

Seven compiled MODEL mutations were killed in separate unfiltered 292-test
library runs: stale-coordinate acceptance, missing rollback cleanup, missing
tail or predecessor links, lost free-chain links, reusing an old coordinate
as the new owner, and forgetting the original next link before rewriting.
These show that the logical oracle discriminates; they are not production
mutation coverage, memory/allocator acceptance or a work-counter pass. Source
was restored after each invocation and before final verification.

## Recipient-policy resolution (2026-12-03 record)

[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md) resolves the owner question in section 3.
The [recipient integration contract](2026-12-03-recipient-integration-contract.md) defines one context-local
summary destination and independent recent-seal links. This does not turn the
storage selection closure into retirement authority; concrete P/role-31/source
and aggregate publication gates still apply.

## Concrete activation follow-on

After #267 merged 1c146ceb, the [activation integration contract](2026-12-03-dynamic-owner-activation-contract.md)
defines the still-unimplemented E3b prepare-under-token boundary, stable borrowed
incoming owner, prepaid operation layout, concrete coordinate checks and one
owner/index/recipient/P publication. The earlier storage/oracle approval does
not by itself supply that source/lifetime/peak proof.
