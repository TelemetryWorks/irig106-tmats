# Strict framed append: concrete storage/source integration contract

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Status: independently APPROVED as #271 at 332bd84e, merged b22c749f,
after #270 APPROVE at e74b269b / merge 6a722370.
**Docs only; this is not D1 acceptance or public exposure.**
The [whole-append algorithm](2026-12-01-bounded-suffix-framing-contract.md)
reviews cached continuation and paged storage. It explicitly leaves the
concrete sealed storage/source abstraction and ownership interfaces to review.
This document supplies that next boundary, using
[#269's shared preparation](2026-12-03-activation-text-preparation.md) and
[#270's source-bound producer](2026-12-03-dynamic-owner-activation.md).

## 1. Authority, scope and unchanged public surface

Literal framing is [INT-035](../INTERPRETATIONS.md#int-035), IRIG 106-24R1
Chapter 9 §9.4.2 p.9-2. The first colon of a terminated region separates its
name/value; an unterminated suffix stays raw-only. Byte framing does not
supply field semantics, source EOF or completeness. Leading-marker handling
remains [INT-037](../INTERPRETATIONS.md#int-037).
Joining, phase/trust and summary policy stay
[INT-011](../INTERPRETATIONS.md#int-011),
[INT-045](../INTERPRETATIONS.md#int-045),
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md),
[ADR-0042](../adr/0042-phase-trust-c.md) and
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md).
One text copy/zero retained core credits and managed-capacity accounting stay
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md) and memory A.
No new interpretation, registry activation or requirement ID is proposed.

Do not turn public OwnedSetupSequence into a paged representation while it
promises its existing flat views. Keep public CoreSetupCandidate/error/view
items and their definitions in lib.rs/mapped/public.rs unchanged, with their
existing behaviour, native/i686 layouts, charges and tests. The public
borrowed AdmittedSetupFrames and SetupFramedRegions keep their interfaces too.
Any unavoidable public change goes through the separate
[compatibility review](2026-12-01-record-producer-coupling-contract.md#public-surface--semver),
before implementation; this contract authorises none.

Refine #254's mechanical sketch of an orthogonal framing parameter as follows:
keep the existing MappedCandidate fields/layout as the flat adapter. Introduce
a PRIVATE strict candidate with paged pair, receipt and frame storage. Both
use sealed private transaction/read ports into ONE factored join/copy/map/
validation kernel. A separate enclosure is not permission for a second
assembler. No public storage trait, import/adoption, from_parts, Clone or
caller-supplied proof factory. No parallel flat mirror of strict storage.

## 2. Authoritative strict storage and source views

| Retained component | Required representation |
| --- | --- |
| Pair owners | PagedSlots<ProvenancedSetupFragment>, fanout 16; each pair owns its one copied text buffer and immutable original-source map |
| Text receipts | PagedSlots<Entry<ProducerPayload>>, including empty-text receipts; one actual receipt ordinal per admitted text fragment |
| Transition witnesses | Existing finite prepaid full-observation slots; a no-text event does not append an unbounded receipt history |
| Completed frames | PagedSlots<FramedRegion>, terminated descriptors only |
| Current suffix/cache | Inline absolute suffix start/end, first-colon offset relative to suffix start, optional raw-only suffix, cached original prefix of at most four bytes and its length |
| Join/summary controls | One authoritative JoinState and the existing closed producer mode, checked receipt links, context recipient/P and phase controls |
| Source stamp | Private owner/receiver association plus actual pair/receipt/frame counts and extent; not an externally constructible revision number |

XML or unavailable FRMT stays qualified raw evidence, never a successful ASCII
result or a Q17 mixture conclusion from a non-Complete candidate. The seal/phase
state does not select framing or alter bytes. Every cache starts
empty with its actual empty strict owner; importing a nonempty public candidate
or reconstructing the cache lazily by reading old text remains forbidden.

Private paged text/range/map/frame readers borrow the actual strict candidate.
They traverse leaves with fixed-height inline cursors, expose original pieces
and logical coordinates, and are fused/allocation-free. They cannot fabricate
contiguous &str, RawItem or TmatsDocument for split buffers. A full traversal
requested for reporting may visit the source; it is NEVER a production append
fallback. Views exclude mutable append and cannot outlive/rebind to another
owner, even when assembled bytes/counts are identical.

The public host's later API review must choose additive paged-source views;
it cannot promise &OwnedSetupSequence and then secretly materialise a flat
copy. Equality of assembled bytes remains reportable evidence under
INT-029/046/053, never transfer of owner identity or eligibility.

## 3. Shared kernel and actual incoming-only continuation

Factor existing E3b mechanics into closed storage/source ports while preserving
its default wrapper behaviour. In both adapters use the SAME:

- JoinState preview and original event/scope;
- InputCounts and original DATA/CSDW/piece association checks;
- PreparedSetupFragment count/build, validate_pair and validate_source;
- Mode preflight, capture, original core text check and pending validation;
- receipt derivation, prepaid witness/no-text logic and one context summary engine.

Only storage planning, capacity inventory and infallible install differ. The
strict adapter must not call a flat text commit and then move/adopt its result
into pages. Keep native/i686 default-mode accounting tests and old/new real-
reader differentials as regression evidence for the factoring.

Factor the per-byte mechanics of sequence_framing into one private continuation
kernel. SetupFramedRegions remains its source-bound flat wrapper; strict append
uses the actual incoming source wrapper. Leave the contiguous FramedRegions
implementation unchanged as an independent test oracle. No public constructor
accepts asserted byte positions, length, cache or successful descriptors.

For each positive-text append, preflight reads ONLY the original incoming DATA
spans, checks their summed length and subtracts FOUR logical CSDW bytes once.
DATA < 4 is a typed refusal before text traversal. Count new semicolons from
new text seeded by the actual old cache. Build and fresh validation scan only
the privately copied NEW pair seeded by that SAME old cache. They must agree
on every new descriptor's full syntax and final cache, not merely raw spans.
The incoming pair must still pass original-pointer/geometry/core validation.

Never find the append start by walking old pairs/maps/frames. Cache generation,
old extent and counts must match the actual receiver before any factory and
again at final validation. An old first colon remains hidden in an interim
raw-only suffix, then becomes the first colon when a real semicolon arrives.
Do not rescan the old suffix, even for a one-byte unterminated append. The
<=4-byte marker prefix extends only from original incoming bytes while the
old extent is <4; after that it is frozen. It is fixed paid control, not a
per-query walk from the first fragment.

Zero text bytes leave frame descriptors/cache extent unchanged, because Span
contains only start/len. They still admit the actual empty pair/map/receipt
and hand off the ADR-0043 destination. No-text/other-channel/unknown/marker
reductions return through their prepaid route before framing preparation;
receipt-only witness floods must grow no pair/receipt/frame directory.
If future receipt semantics add a retained receipt, it uses the SAME paged
store and must pass this bound, not a hidden flat collection.

## 4. Batch pages without scaled temporary ownership at commit

The current PagedSlots::prepare supports ONE item. A packet may terminate many
regions; repeatedly reserving/committing one frame at a time is forbidden.
Review and implement a private batch layout/forest stage before integrating it.

Plan checked new_len = old_len + n. At each radix level count the difference
between ceil-divided old/new page counts, using overflow-safe arithmetic, not
old-tree traversal. Leaf occupancy and child fanout stay LOGICALLY 16 even
when the allocator supplies excess capacity. Excess capacity is still charged.
Count all new leaf/branch backing before allocation; actual capacities are
reconciled before publication. Full/short/nonempty/foreign page factories
must refuse with the old tree and caller item unchanged.

Concrete ownership proposal: TWO fixed inline frontiers, each with at most
16 node positions at each of L = usize::BITS/4+1 levels: the old right-edge
insertion frontier and the private new-forest build frontier. Both may be live
at once; do not pay for just one. Partial insertions into the OLD last leaf
remain in an additional fixed buffer of at most 16 item positions. Thus the
baseline bound is <=2*16*L node positions plus 16 item positions, with actual
Option/header padding charged from the real Rust types. All other newly
generated frame values are built directly into private NEW leaf/subtree
backing. Complete new groups collapse into private retained branches; only
these bounded frontiers remain outside those trees.
No old leaf item is copied to make room. Preparation borrows old storage
immutably; old mutable nodes are never lent to a fallible builder.

Every variable-size buffer still live at commit MUST become retained backing.
A temporary Vec of t descriptors or a Vec of new node headers cannot survive
commit uncharged while its elements are moved out later. Either finish those
moves into the private retained forest and drop that temporary before commit,
or use the prepaid fixed frontier. The latter is the baseline here. Slot/page
plans and fixed frontier controls belong to the REAL enclosing operation
layout, including Option padding, measured on native/i686.

After commit, attach the prevalidated boundary/forest to the actual rightmost
path. A root wrap moves the old root header into already reserved child space;
shifting at most 15 NEW child headers to put it first is bounded and counted.
Do not clone old subtrees or move their item prefixes. No allocation, mutable
user callback or fallible scan follows commit. Generic page preparation must
not consume/drop a caller's already-owned non-Copy value on refusal (#257);
source-generated frame metadata/private new pairs have their distinct staged
ownership, not a public adoption exemption.

Before use, the batch implementation needs a concrete Rust ownership review
and model/oracle over n=0/1/many, all boundary residues, leaf/root wraps, spare
capacity, original pointers, failure/unwind and exact peak/retained inventory.
A batch loop that is merely the standalone insertion driver is not accepted.

## 5. Exclusive current-owner loan plus all other targets

Existing append needs a mutable current candidate for the shared ready while
P/recipient/phase/recent-seal reduction still validates EVERY target. Do not
copy all owners, retain a heap Vec of A mutable references, use unsafe aliasing,
or walk archived owners to work around that borrow.

Propose a PRIVATE checked paged-store split lease. It yields the actual target
item and disjoint rest views, while retaining the root/count/height/heap
association. At each branch, safe slice splitting separates the selected child
from before/after sibling slices; the leaf splits before/target/after items.
The rest directory contains at most two sibling-slice ranges per level plus
two leaf ranges: <=2L+2 fixed descriptors, paid in the operation control.
Each descriptor carries checked logical coverage and the actual borrowed slice.
There is no pointer dereference, Box, selected-item Vec or persistent self loan.

The rest view permits repeated bounded lookup by actual live owner ordinal.
It examines only its fixed descriptors then the selected radix path, O(L),
and never descends an unselected archived subtree. It excludes the current
owner's ordinal. All old-target loops use the admitted active index and named
Q recipients, not a caller subset or an owner-store-wide iterator. The split
must preserve source order without allocating or sorting.

The typed lease prevents outer owner-store mutation/movement while target or
rest loans exist. The current candidate's CHILD pair/receipt/frame stores may
be installed only at the final commit, after receiver/source validation. Its
phase/control fields are split safely from its borrowed payload. The actual
shared text ready supplies the incoming receipt link; all phase/summary proofs
must validate against it, not against asserted future coordinates alone.

Final receiver/count/coverage validation runs on the lease's original borrowed
metadata and disjoint views, not by reborrowing the whole store while a mutable
item loan is live. Root identity is observed before splitting; the typed loan
and absence of any exposed mutable Vec handle prevent directory replacement
until release. Comparing a copied root ID with itself is NOT a validation.
The lease remains bound to that actual receiver, and cannot be applied to a
foreign receiver by supplying equal counts. This outer-directory immutability
proof does not waive fresh validation of staged child pages, bytes or cache.
Consume target-bound plans before moving any new owner; release the split only
after its infallible publication. A new-owner
activation can then grow the outer store under its prevalidated page plan.
If the proposed interface cannot be expressed safely without a self-reference,
return to interface review; do not erase a loan and bless a raw address instead.

## 6. One full peak and publication

Prepay complete enclosing owner/cache controls and the singleton ready/frontier/
split-lease capacity. No child header is both prepaid and counted again as
new backing; no real coexistence term is omitted. Planning includes new
pair/receipt/frame/outer-owner/index/routing pages, current text/maps and ALL
live DATA/piece/build/validation temporaries. Existing paid backing stays live.

ONE reservation precedes every factory/capture/copy. Build private output,
validate actual receiver and every source/cache/old-target association, then
check the COMBINED actual peak while all private backing and temporary buffers
coexist. Drop temporary buffers before ONE commit_replacing(retained, retired).
Success ledger is EXACTLY B_old - retired + actual retained additions, never
including dropped temporary capacity. Root wrapping retires/recharges nothing.
The new paged route normally retires zero backing on append.

Only validated moves, scalar copies and writes into proven spare capacity
follow commit. Finish receiver/pending validation remains load-bearing (#269
Z8/#270); the aggregate cannot rely on a later standalone wrapper. Preserve
original events, prefix sources, receipt handoff and role-31 actual-ready proof.
Scratch/lease guards clear on refusal, explicit abort AND unwind. No Drop refund,
second text copy, retained core credit, automatic retry, smaller/exact fallback
or post-commit SourceChanged error. Same pending delivery/ordinal is reused
for caller-explicit retry; no reservation is held between attempts.

## 7. Production D1 oracle and acceptance

The isolated strict append bound is a fixed multiple of
m + d + (t+1)*L: new text bytes, incoming source/map descriptors and newly
terminated frames. It has NO old byte/pair/map/receipt/frame count term.
The producer envelope additionally includes admitted active/prefix/continuity
targets A/P/Q as in #270: fixed multiples of
m + d + (t+A+P+Q+1)*L, with immutable layout-premise work explicit in the
coefficient. Pin concrete units/coefficients in implementation; neither
allocation counts nor amortized geometric slot bounds certify this route.

Required evidence is through the ACTUAL shared source-bound transaction:

- Compare every published extent with unchanged contiguous FramedRegions and
  an independent assembled-source/map oracle, outside counted work. Cover all
  short partitions over colon/semicolon/high bytes, literal `A:b`+`:c;` and
  `BROKEN`+`:v;`, marker/CSDW/data seams and empty fragments.
- Run >=65,536 successful tiny appends: long semicolon-free and colon-rich
  suffixes, many terminated regions, empty text and receipt-only/no-text floods.
  Traverse multiple pair/receipt/frame leaf/root levels. Fixed-size incoming
  work must stay bounded as OLD inventories grow; stopping at refusal is not
  that proof. Include one packet with many new frames/root wraps.
- Count actual byte/source/map passes, radix reads/writes, requested slots,
  node installs/root/header/item moves, split lookup, target visits, summary
  updates and cleanup. Whole-source rescan, suffix replay, frame-prefix copy,
  exact-one pair/receipt growth and old-map replay mutants must fail counters.
- At each store's boundary set limit = B + INDEPENDENT planned peak - 1 with
  panicking factories for every component. Independently inject leaf/branch/
  input/descriptor slack, retained-fit/combined-peak-refused cases, geometry and
  foreign/equal-content receiver/cache/source/lease substitutions.
- Fail/unwind at the LAST target, check full roots/buffer pointers/capacities/
  bytes/maps/cache/frames/receipt/summary/P/relation/scratch/frontier snapshots,
  then explicitly retry the SAME projection once. Pin exact success inventory
  on native/i686 and no Drop refund. No lost non-Copy caller item.
- Compile-fail borrowing tests and directed moves prove views/readies cannot
  rebind to another source or survive mutable publication. Existing #241 views,
  allocation tests, old flat/candidate layouts and default behaviour stay green.

D1 closes ONLY after independent review and merge of production WHOLE-path
counter evidence. A design model, batch-only page test or this docs approval
cannot close it. No public reachability is authorised by this PR.

## 8. Remaining R2d sequence and first-public gate

1. Review this concrete interface, then implement/review batch and split
   substrates, shared continuation, strict payload integration and actual
   producer Joined append. Land the complete production D1 proof privately.
2. Review retirement/source-recipient/routing ownership before enabling it.
   ADR-0043's one summary destination and separately derived late continuity
   still apply. A time seal alone is not retirement permission. Name bounded
   recipients for EVERY remaining phase/P/summary/late-source obligation; do
   not scan archives. Q's bound/catalog/payment after removal needs concrete
   review rather than assuming #270's Q<=A still holds after A shrinks. Missing
   policy goes to the coordinator under ADR-0033, never an age/cap default.
   **Re-pin actual slot reuse when retirement lands:** source-driven removal,
   free-first reuse at tail, NEW logical owner ID, stale-coordinate rejection,
   summary/late-source lookup through the append-only owner store, last-target
   rollback and actual work independent of archive size. Storage-only #264/
   #269 reuse tests are insufficient.
3. Review the PUBLIC host surface separately before exposure: additive opaque
   producer/source-scope and paged borrowed views, explicit exact layout/session
   premises, try_ fallible names, non-exhaustive new public enums/errors,
   lifetimes/auto-trait promises, release/retry/abandonment and core-pin coupling.
   Preserve #241 unless that API review explicitly decides a pre-0.1 change with
   a CHANGELOG migration note; after 0.1 a break is a 0.x minor, never a patch.
4. The SAME first-public-host IMPLEMENTATION PR MUST include its tests/ crate
   whole-binary counting allocator: alloc, alloc_zeroed and realloc; scoped
   thread-local windows; initialization/setup/teardown pairs separated; actual
   real-reader read/refill/source projection/routing/closure dispatch/events/
   return/bookkeeping measured, including FIRST transitions at zero headroom,
   mixed channel/unknown/time/post-stop traffic, wrap and sustained floods.
   Count/report setup copies separately, check stable buffers/ledger and every
   original event, and prove the counter detects injected allocations. Q22 is
   zero retained core credits with retained setup larger than a small pool and
   survival after reader drop. No dependency, library unsafe-policy weakening
   or hidden public hook. The library stays I/O-free; Q23 source acquisition
   remains the host/CLI's concern. Do not split exposure from this test.

R3c/R4/R5, field/registry export, usable operands and publication/release are
separate gates. This sequence supplies no Complete/governing/time-view claim.


## Implementation follow-up: interfaces first

The [batch/split substrate slice](2026-12-03-paged-batch-and-split.md) supplies
review N1's early safe-Rust loan prototype with actual-module compile-fail tests
and N2's numeric native/i686 fixed-frontier inventory. Review it before building
the shared append transaction on these interfaces. This is not the required
whole-path source/transaction work-counter acceptance.

## Retirement interface review

#274 was APPROVED at 4c3de03c and merged 19a24991. The [retirement contract](2026-12-03-strict-paged-retirement-contract.md)
proposes the source/recipient/Q/locator/reuse ownership left open in §8. Review
it before enabling retirement; the public host and same-PR allocator gate
remain separate. No storage-only batch predicate decides that policy.
