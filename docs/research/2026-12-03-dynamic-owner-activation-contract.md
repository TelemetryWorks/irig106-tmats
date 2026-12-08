# R2d: source-bound dynamic paged-owner activation

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Status: concrete integration contract for independent review after #267
APPROVE at 5f6de962, merged 1c146ceb. **No production implementation or public
exposure is supplied here.** #263 reviewed the owner/index mechanics; #264/265
implemented the active index; #267 coupled recipients to the configured bank.
Those reviews explicitly leave this source-bearing aggregate transaction open.

## 1. Authority and scope

Use the [owner/index contract](2026-12-01-producer-owner-index-contract.md),
[delivery coupling](2026-12-01-record-producer-coupling-contract.md),
[recipient contract](2026-12-03-recipient-integration-contract.md),
[production recipient implementation](2026-12-03-production-recipient-context.md),
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md),
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md),
[ADR-0042](../adr/0042-phase-trust-c.md) and
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md).
[INT-011](../INTERPRETATIONS.md#int-011),
[INT-028](../INTERPRETATIONS.md#int-028),
[INT-034](../INTERPRETATIONS.md#int-034),
[INT-045](../INTERPRETATIONS.md#int-045),
[INT-046](../INTERPRETATIONS.md#int-046),
[INT-048](../INTERPRETATIONS.md#int-048) and
[INT-051/052](../INTERPRETATIONS.md#int-051) retain their separate guards.
No new layout decoding, phase interpretation, source partition, governing
choice, Complete result, ambiguity override or registry activation is selected.

This slice admits a NEW text-owning entry and its active membership from the
actual current delivery, under one transaction. It is not adoption of a public
CoreSetupCandidate or an already independently committed text candidate.
Existing-owner text append, full routing/uncertain-membership retention,
semantic deactivation and public host exposure remain explicit follow-on gates.
The configured #267 bank remains the reference for recipient/phase behaviour;
its fixed Vec of all targets is not the new growing producer's target index.

## 2. Producer inventories and checked coordinates

Keep the following independent, privately owned inventories:

| Inventory | Required contents and lifetime |
| --- | --- |
| Append-only `PagedSlots<Owner>` | Owned text/maps, receipts, closed producer payload mode, 32-slot phase state, recent/resolution source, and prepaid per-owner plan/return scratch. First-contribution order; no physical owner reuse or archive scan. |
| Reviewed `ActiveIndex` | Live/free membership slots. Reuse the free head first and link new membership at the live tail; page slack does not raise the admitted logical ceiling. |
| Context recipient | ONE summary destination, P pending summary/pretext range and checked generation, as in #267. It can resolve an archived owner directly. |
| Pre-text/source controls P | Finite admitted prefix/session controls and source anchors; no ordinary-packet channel-owner allocation. Pending summary and initial-prefix evidence have distinct lifetimes. |
| Channel/continuity routing controls | Named bounded lookup to current channel obligations and pending recent seals, plus any prepaid update scratch. Never search all archived owners to find them. |
| Delivery control | The actual pending R2d delivery, ingress versus accepted cursors, source/context generation and original return evidence. |

Owner ordinal is the append-only owner's position, NOT a reusable active slot.
For activation, cross-check `owner_store.len == active_index.next_owner` before
allocation and final publication; both advance exactly once on success.
Existing-owner append and deactivation do not advance either owner counter.
Expose only crate-private storage-plan access needed for this check; numerical
agreement is not source identity. Archived receipt/phase links resolve through
the actual owner store even when `ActiveIndex::current` no longer accepts an
old membership coordinate. Never resolve an owner by its reused slot alone.

A private receipt coordinate names the actual producer/context generation,
owner ordinal and receipt ordinal/identity. The private resolver validates the
receiving store and entry, not recording/input label equality. No public scalar
constructor, mutable owner view, Clone/adoption shortcut or caller target set.
Generalise #267's slice-specific resolver privately; preserve the single shared
summary/classification implementation rather than add a second counter engine.

Initialization also prepays the singleton activation operation controls:
`sizeof(ActivationReady)` plus the actual incoming-slot layout when that slot
is borrowed rather than embedded. This is the same explicit control-payment
pattern as ActiveIndex's prepaid Batch guard. Count each embedded child header
and Option padding once, using the REAL types on native/i686. The producer's
exclusive operation borrow prevents two ready states from using that singleton
payment simultaneously. These controls remain charged while idle; they are
not retired/refunded at each text commit. This makes still-live ready/incoming
controls payable through the commit/apply interval without falsely pretending
they can all be dropped before moving the owner. Temporary BUFFER capacity is
still reserved/reconciled separately and dropped before the single commit.

P and routing controls have complete enclosing admission and actual capacity
accounting. If a channel/control slot first becomes necessary on setup work,
its paged growth belongs to THAT aggregate transaction. Markers and ordinary
unknown/new-channel traffic never create it. Exhaustion refuses operationally,
without evicting an old relation, inventing an age limit or dropping evidence.
The concrete implementation must state its finite P/routing inventory and
native/i686 byte cost; this design does not invent an as-yet-undefined layout.

## 3. Source-bearing activation plan, not a caller Boolean

Derive the plan inside the producer from the SAME pending delivery, fresh R1a/
R1b/R2b projection, current channel obligations and actual P/phase history.
Header type, channel, sequence, prefix/text span, binding and source order are
revalidated before routing. A filename, offset zero, SRCC=1, equality/digest,
external Spec/Kind, `force_new`, `same_record` or supplied owner ID cannot prove
that a new owner is required or that it is initial/update eligible.

The activation path is entered only for a producer-proved new text run. Known
first contribution, a producer-established known join stop and a separately
established no-backward-join seal are distinct evidence; retain their cause.
An existing joinable run goes to existing-owner append, not this activation
primitive. If membership, phase seed or complete target inventory is unavailable,
do NOT choose new versus old: publish nothing and preserve the original pending
delivery. This is the PRIVATE partial construction boundary, not the final
host's uncertain-membership retention policy. That policy needs its own review
before a complete/public host may advance past such input; missing semantic
composition goes to the coordinator under ADR-0033. No arbitrary unsupported
flag is allowed to stand in for a reviewed producer or lossless retention path.

A private source-bearing seed borrows the actual P/control receiver and its
PRE-current-delivery snapshot, context and accepted cursor. Its only factory is
the producer's source/routing reducer. Construction from a freestanding Spec,
caller phase kind or independently admitted candidate is forbidden. The
implementation review must show that factory and its actual input/history
provenance; a test-only seed constructor cannot enable production reachability.
Initial/mid-session selection remains INT-045; untrusted first-marker findings
and missing/cropped start never disappear by creating an update owner.

For an initial target, inherit only that context's existing initial-prefix
findings and their original source order, not another owner's first SRCC,
seal, follower or eligibility. Use immutable checked P-source coordinates (or
an explicitly accounted scalar copy), never borrowed pointers into a movable
local owner. P's fixed first-occurrence sources remain retained while links use
them; moving the pending SUMMARY to the first receipt does not discard them.
A new update does not inherit positive initial-prefix authority.

Take the P snapshot BEFORE the current packet. Merge current packet roles and
first-fragment readings against the actual new E3b ready receipt ONCE, so roles
from the same physical event share one combined witness per phase. The first
SRCC proof comes only from Started/ordinal zero/before zero on that new ready,
never a prior P reading or later fragment. Shared P may stage this event for
future targets independently, without making an initial seal absent text or
copying eligibility between records. Shared-prefix activation/source inheritance
is a named gate: no lazy replay of old input and no empty phase substituted for
unavailable history.

## 4. Stable preparation and shared E3b kernel

The current `append_core_staged` reserves and commits internally. It MUST NOT
be called and followed by a second page/index admission. Factor its existing
count/build/validate path into private preparation under an existing reservation;
standalone/supplied/core/public wrappers continue to use the same checks and
behaviour. Post-build pair/source/original-piece geometry and receiver validation
stay load-bearing. No new copy/map algorithm, standalone PairedDataSpans debit,
second setup-text copy, coalescing or retained core credit.

Use a caller-held incoming-owner SLOT borrowed exclusively by an aggregate
`ActivationReady` until publication. Preparation may return a ready borrowing
that slot, but must not return a by-value owner containing a ValidatedText or
phase-plan receiver pointer into itself: that move invalidates the pointer.
Do not introduce a separately allocated Box merely to stabilise an address.
The operation's source/body and slot borrows prevent movement/replacement while
receiver checks are outstanding. Keep new text and phase output in the ready,
not written into the incoming owner before commit; failure cannot consume or
partially rewrite the caller-held slot. Checked logical coordinates are assigned
prospectively; they do not authenticate the owner before commit.

The aggregate ready owns/stages optional owner pages, active-index preparation,
any routing pages, shared E3b validated text and temporary input owners, the
P/recipient/recent-seal previews, and a complete source/cursor snapshot. Old
owner plans occupy prepaid per-target scratch; there is no pending Vec, sort
index or copy of all old owners. Guards clear every staged slot on refusal,
explicit abort AND unwind while the original target links still exist.

The two old storage plans need small private composition interfaces:
`PagedSlots` must expose planned backing separately from its Prepared header;
`ActiveIndex` must expose its prospective coordinate/owner count and backing
term without revealing its slot/node internals. Each interface validates the
same actual roots, counts, free/tail links and receiver as today. Page preparation
still never consumes the incoming non-Copy owner. One factory seam for EACH
leaf/branch store must remain available in cfg(test) for preflight/slack tests.

## 5. Full peak, one reservation and one publication

Let B be the old charge; R the actual backing retired (normally ZERO for the
first activation of a new paged owner); O/I/C the NEW owner/index/routing page
backing; H the retained new text/map/pair/receipt backing; and T all live
operation controls and temporary buffer capacity not already prepaid.

| Point | Required action |
| --- | --- |
| Preflight | Check cursor/generation/count/coordinate arithmetic, route/seed, owner-index count agreement, page counts and new-owner text/input counts without allocation or capture. |
| Plan | Planned addition = O + I + C + H + T, with full new enclosing layout, old backing still charged. Reserve ONCE, before any owner/page/text/input factory. |
| Build | Under that same token, prepare pages and shared E3b text; keep the incoming owner available and original delivery borrowed. Staging is private. |
| Validate | Check every old target/P/recipient/relation, future first receipt, original receiver/source/context, roots/free/tail links, page shapes, source-piece geometry, output capacity and checked cursor before any publication. |
| Reconcile | While ALL temporaries/pages coexist, `check_actual(O_actual + I_actual + C_actual + H_actual + T_actual)` against B. Planned capacity is not an actual peak proxy. |
| Drop/commit | End DATA views and drop temporary input owners; ONE `commit_replacing(retained_additions, R)`, where retained additions are O_actual + I_actual + C_actual + H_actual and any actual newly retained controls, NEVER T_actual. |
| Publish | Only infallible prevalidated moves/copies and indexed writes, followed by accepted-cursor publication. No factory, user callback, reserve, scan, sort or fallible lookup remains. |

Replace raw child Prepared-header terms with the complete aggregate layout,
including Option padding, field headers, the borrowed incoming SLOT's actual
owner control layout and all distinct temporary ownership. The fixed ready/
slot control layout is prepaid at initialization as above, not debited again
on activation; its admission/inventory proof is part of this transaction's
implementation acceptance. For example, owner
page backing is `owner_plan.planned_peak - sizeof(PagePrepared<Owner>)`;
index backing is `index_plan.planned_peak - sizeof(IndexPrepared)` because
ActiveIndex already replaced its nested page header. Do NOT subtract that
nested page header a second time. New first-pair/receipt heap is counted once;
owner inline controls belong in retained owner-page capacity AND coexist in
the prepaid incoming slot before the move. Account both simultaneous places;
page slack does not pay for the separate slot. Existing producer/P/scratch and
singleton activation controls paid at initialization are not recharged.

Retain temporary input owners in the aggregate until the actual peak is checked,
or perform an equivalent combined check while they are still alive. Do not let
E3b's current inner input-drop boundary hide owner/index staging or temporary
spare capacity. `ValidatedText` contains no Format1Data/input-list loan after
source validation, so the temporary owners may be moved without retaining
self-references. Source-bound pending PacketInfo stays borrowed until commit.

Immediately after commit, apply the new text/phase to the STILL-STABLE incoming
slot and consume all receiver-bound plans for it. Then move the completed owner
into its prevalidated paged slot. Persist only owner/receipt/source coordinates,
not the operation-local mapped/state address. Publish index membership at the
live tail and resolve recipient/P/old-owner writes through the now-present
owner. Existing leaf buffers do not move when their radix roots wrap. All old
receiver-bound plans must likewise be consumed under the same exclusive root
borrow; root wrapping cannot become a receiver-substitution exception.

Success ledger MUST equal B - R + actual retained additions, including charged
page slack, with no temporary residue or retiring never-charged bytes. Root
wrap retires/recharges nothing. On ANY failure, original owners/text/pointers,
P, summaries, relations, roots, active/free chains, scratch and both acceptance
frontiers are exact; the incoming source is still available for explicit retry.
No Drop refund, commit-then-release workaround, nested reservation, automatic
retry, smaller/exact fallback or silent compaction near the limit.

## 6. Recipients, complete target inventory and removal boundary

Stage one ADR-0043 summary handoff from the actual new first receipt. Include
first-only P inheritance and the incoming packet's own loss on the NEW receipt;
seals/ordinary events/refusals never hand off it. A closed old summary can still
have an independently named late-evidence recipient in the archived owner.

The transaction must also stage every affected live phase, P control and pending
recent-seal relation in source order, including an old sealed owner not on the
phase-active chain. Use admitted indexes/direct coordinates, never an archive
walk or a caller-provided subset. An original-read result is returned before
packet reuse, and a refused attempt uses the same pending delivery and ordinal.
A last-target failure must undo even the first target's scratch/preview.

An actual first same-channel follower can resolve a recent seal, admit a new
owner and hand off the summary in this SAME publication. Preserve #267's
same-binding/Joined/actual-ready requirement and negative/unavailable resolution.
Known barriers stay sticky; unknown-channel evidence preserves uncertainty;
actual terminal closes, never age. No backward text rejoin or R5 classification.

This activation slice does not add semantic deactivation merely because a time
seal appeared. Source-derived removal must first prove all remaining obligations
have bounded named recipients. When later enabled, use #265's one-commit batch,
with cleanup and actual mutable lookup counters, not sequential partial removal.
Archive exclusion and full uncertain-membership routing remain explicit host
integration gates, not consequences of passing a storage test.

## 7. Required independent implementation acceptance

- Compare REAL source-driven activation/ordered owners/free reuse with #264's
  independent index model and compare summary intervals with #266's shared
  offline oracle/#267's real-reader origin audit, outside counted work. No
  successful boolean model seed stands in for the actual P/dispatch producer.
- Exercise empty/nonempty text, original multi-span geometry, first text versus
  later new owners, cross-channel handoff, recovered/unconfirmed source loss,
  source-less unknown evidence, missing/cropped prefix and terminal before text.
  Keep legacy/raw candidates and qualified unavailable evidence; no conformance
  or governing assertion from physical activation.
- Refuse at owner/index/routing page creation (including 16->17, 256->257 and
  reused membership slots) with limit B + full planned peak - 1 and PANICKING
  factories for ALL components. Demonstrate no allocation/copy before refusal.
  Refuse independent branch/leaf/input/slot slack at actual peak while live.
- Inject failure at the LAST target and unwind after earlier staging. Assert
  exact source/ledger/roots/free-live partition/scratch/recipient/P snapshots,
  explicit relief/retry and one success on the SAME ingress projection.
- Pin foreign/equal-content/stale root, context, source and incoming-slot
  substitutions. After activation, move the outer producer and grow/wrap pages;
  resolve first/late receipt sources and prove no persisted local receiver or
  stale membership slot is used as owner identity.
- Independently inventory actual retained capacities and new control fields on
  native/i686. Require exact SUCCESS ledger B - R + retained additions, not only
  refusal rollback. Drop refunds nothing; release is explicitly accounted.
- Count actual read/mutable radix walks, installs, root moves, target visits,
  source/data passes, text/map work and cleanup. With current m text bytes, d
  DATA pieces and admitted target inventories A/P/Q (Q = pending continuity/
  routing obligations), new-owner work is bounded by a fixed multiple of
  m + d + (A + P + Q + 1)*L, independent of archived owner count/old text.
  Prepay every bound; no hidden channel multiplier or old-archive scan.
- Keep the original #241 integration gate and #267 actual packet/phase tests
  green. New-copy, double-debit, early-commit, drop-input, old-owner-copy,
  wrong-header-size, omit-page, temporary-as-retained, partial-target and
  stale-local-pointer mutants must fail the appropriate actual tests.

## 8. Public and 0.1 gates stay explicit

This is private R2d work. #241 public CoreSetupCandidate/error/views remain
unchanged under [the semver plan](2026-12-01-record-producer-coupling-contract.md#public-surface--semver).
The future public host is additive unless its separate API review decides
otherwise before 0.1 with a migration note; after 0.1 a breaking change needs
a 0.x minor, never a patch. PacketInfo/core-pin coupling remains unchanged.

A new owner's initial pair/receipt does not certify later growing-owner append.
The strict framed [whole-append D1 gate](2026-12-01-bounded-suffix-framing-contract.md)
still requires paged pair/receipt/frame stores and cached scanning over the
WHOLE append, including recipient/P/route work and receipt-only floods. The
reviewed geometric flat-store bound is not that strict per-append proof.

The SAME first public host PR must include the tests/-crate whole-binary alloc
AND realloc counter, real read/refill/source projection/routing/closure dispatch/
return/bookkeeping, zero-headroom first transitions and sustained mixed traffic,
setup allocation/teardown pairs separated, with no unsafe-policy weakening,
dependency or hidden public hook. Private scalar/page counters and a configured
bank cannot substitute for that gate. Q22 is zero retained core credits, with
retained setup larger than a small core pool and survival after reader drop.

Routing/phase/P source factories, complete unavailable-membership retention,
semantic retirement/archive exclusion, strict framed D1, public API/whole-host
allocation, R3/R4/R5 and the owner's registry export remain separate named
gates. No publication or usable-record/requirement-marker claim is authorised.

## Implementation sequence after #268

The first private implementation slice is [shared text preparation](2026-12-03-activation-text-preparation.md):
factor E3b under the enclosing token before introducing source-bound growing
owners. It does not close this contract's source/P/recipient/delivery gates.

N1 acceptance requires numeric P/Q bounds and routing fanout, plus complete
native/i686 inventory assertions on the REAL producer controls. A component
layout or configured bank inventory cannot substitute for those values.

N2: at the private unavailable-membership/seed/inventory boundary, the caller's
only next action is explicit scope abandonment. The pending delivery cannot
be skipped, acknowledged, automatically drained or treated as EOF. Reviewed
resource relief/retry remains separate from missing semantic composition.

The [R2d-c2 implementation](2026-12-03-dynamic-owner-activation.md) supplies the
private NEW-run source factory and aggregate publication. P=1/32 sources,
Q<=A/one recent relation per live owner, fanout=16 and actual operation layouts
are inventoried on native/i686. Semantic retirement/reused-membership activation,
existing-owner append, complete unavailable retention and public host acceptance
remain explicitly separate; no component oracle closes those gates.
