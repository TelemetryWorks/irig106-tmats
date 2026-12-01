# Generic private receipt transaction implementation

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
