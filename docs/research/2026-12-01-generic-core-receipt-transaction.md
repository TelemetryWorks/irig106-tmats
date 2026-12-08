# Generic private receipt transaction implementation

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Coordinator authorizes this slice after #233 merge a9cd4e12. Implements the
[approved concrete transaction](2026-12-01-core-receipt-transaction-contract.md)
using [bound capture/header preflight](2026-12-01-bound-core-evidence-handoff.md).
Tests/design first. No public API, host provenance policy or allocator-gate waiver.

One closed engine stores Entry<E> (the unchanged scalar Receipt plus E), with
E=() for supplied mode and CorePayload for Packet(OwnedCoreEvidence)/NoPacketInfo.
Three Option witnesses store the same entry with pair count/edge bits. Supplied
layout is pinned to an independent legacy shadow on native/i686. Constructors
and operations are concrete; the private mode trait is sealed, not an extension
point. No parallel sideband Vec, wrapping/adoption or caller success receipt.

The shared transaction reserves the actual concrete full peak before capture
and map/text/slot builders. Pending core payload retains its bound source until
validation, actual-capacity peak-before-retirement commit and infallible final
move. A no-text change uses reserve(0)/commit(0) against prepaid fixed slots;
unchanged-state and OtherChannel events do no capture/reservation/retention.
All events still return. Unit mode takes the same zero-charge transition path;
its charge/layout/semantics are unchanged. Current-packet inputs already held
and charged externally remain input owners, not an atomic E3 temp-list claim.

Header preflight runs before preview, including unretained events. Core text
also requires exact original core text-slice pointers, four raw prefix bytes,
packet-relative observation bounds and one unlabeled source piece per nonempty
core text span. Some(raw CSDW) is required because those bytes are available;
empty text permits None text_span or the exact empty span, as existing geometry
allows. This is an API-support association restriction, not TMATS invalidity.
Current core supplies no stable block IDs, so labeled pieces refuse instead of
being invented or erased. Supplied mode's opaque labels/cuts remain unchanged.
Same-source foreign Format1Data objects refuse at the existing builder seam;
equal-byte foreign core packets/captures refuse via the bound receiver.

NoPacketInfo is only for source-less supplied no-text observations, never text
or discarded actual sideband. Format/version/scope stay supplied/unqualified.
No real error producer, E3 temporary-peak construction, binding/record producer
or complete host provenance is introduced. The pending owner answer gates host
summary/discard/archive policy, not this private storage. The HARD first-public
B1c/E3 committed tests/-crate alloc/realloc counter and unsafe policy remain.


## Validation and remaining gates

Tests/design first at `b6fcfdac`; draft #234 opened before implementation
follow-ups. MSRV 1.85 workspace/all-features: **701 passed**, including **158
library tests**, all legacy integration targets and 14 doctests. Stable Clippy
(all targets/features) and rustdoc with warnings denied, formatting, trace
freshness and whitespace checks pass. No local i686 run is claimed; the inline
and arithmetic seams remain in the ordinary library tests for that CI target.

Nine compiled mutants were killed by separate full-library runs, without a
positional test-name filter: using supplied layout for planned, actual or
reported receipt capacities; using supplied enclosing inline; omitting bound
receiver validation; accepting equal foreign text pointers; permitting absent
available raw prefix; accepting NoPacketInfo for an actual packet; and accepting
invented block labels. Sources were restored. The workspace run separately
executes the unchanged legacy targets; integration targets were not claimed as
part of those mutant runs.

The no-retention tripwire covers actual core pre-start, OtherChannel and
post-stop events before capture or heap build. First transition capture remains
under reserve(0), with payload source validation before the infallible witness
move. Full snapshots cover state, scalar receipts, all audited PacketInfo
fields, owned pointers/capacities and the ledger around refusal. Late allocation
failure drops an already built pair and temporary slots. Actual spare-capacity
refusal tests the simultaneous peak before old entry-slot retirement, then an
explicit successful retry without recopying earlier bodies.

These are private buffer/ledger/tripwire tests, **not an alloc/realloc counter**
and not an L3-PERF-009 claim. The HARD first-public B1c/E3 integration counter
remains required, as does whole-host dispatch/pool/refill/bookkeeping validation.
The future atomic E3 temporary span/piece peak, real source-less event producer,
record/phase/revision qualification and pending host provenance answer remain
separate. Registry/checkpoint artifacts, exports, dependency pins, workflows,
requirement markers and the library unsafe policy are unchanged.


## Independent review and next storage prerequisite

#234 independently APPROVED at `8bb648a0c9b0c3e4788f966e946bdd19cd397d09`,
merged `e2fde72f`. Exact-head CI 46578759631 passed 12/12 and CodeQL
46578753829 passed 3/3. The test-only delta adds a real two-span refusal/retry
fixture: contiguous but misaligned split, extra zero-length trailing piece and
missing piece all preserve the full candidate/ledger snapshot. The unchanged
aligned inputs subsequently admit. Full MSRV library passed 159 tests; the
reviewer killed P17/P19 with this fixture and re-killed labeled-block P16.
Production was byte-unchanged in that delta; no new gate was waived.

The [atomic core-input preparation contract](2026-12-01-atomic-core-input-preparation-contract.md)
now proposes private counting/build/temporary-lifetime factoring. It reviews the
new simultaneous temporary peak before code; it does not expose the engine or
supply the missing projection/record/host-history producers.
