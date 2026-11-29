# Channel-local setup stream and bounded owned source witnesses

Authority: owner setup copy A / ADR-0036, approved INT-011 and its #99
owner-accepted analysis, INT-045/049 phase/profile separation, L3-CH10-009
through 015 and L2-ROB-003's aggregate/atomic budget decisions. Source:
106-24R1 Ch11 section 11.2.7.2 / Figure 11-34 p. 11-50 and section
11.2.1.1 f p. 11-8. No new interpretation, decoder, dependency or wire type.

## State and ownership

One SetupStream represents one explicit channel/candidate, not a dispatcher
or a timeline. It owns the #149 text collection and fixed inline slots for
first/last admitted observations and the first stop/unavailable witnesses.
Observations contain only owned scalar recording/input keys, packet order and
offset, optional packet-relative text Span, raw scalar CSDW and the existing
join-field observations. Keys/origins are host assertions, not authenticated
file identities; None stays unavailable, including when real text is retained.
No raw packet owner, reference, generic metadata owner or core block is stored.

This is bounded scalar provenance, NOT the complete per-fragment source
history or core PacketInfo. Every returned event keeps its incoming observation
for an owning host to retain as needed. That history and actual core integrity/
trust sideband still need admission/pairing; retained external events/errors
must be charged. The stream does not silently invent source positions, decode
headers/CSDWs, choose a default channel/edition or infer a fixed header length.
The optional prefix/length checks catch reported input inconsistencies, not
authenticate packet/file identity or establish a range map.

## Transitions

A first routed type-01 fragment on the explicit channel may be copied as raw
candidate text; no complete/usable/governing claim follows. Later fragments use
#150's checks with host-proved binding/phase and STREAM-DERIVED interruption
knowledge. Only successful text admission advances first/last metadata. A known
stop is sticky, even after a full sequence wrap; a later unknown observation
cannot erase it. An unknown-channel or otherwise undecidable observation after
an admitted fragment makes future continuity unavailable, not falsely intact.
A later known false guard still decides NotJoinable, preserving both witnesses.
No automatic recovery proof or backward rejoin is introduced.

Other-channel observations are returned without changing this channel. The
host must supply same-channel observations routed to other consumers via
observe_intervening; a setup-only filtered stream cannot establish continuity.
Observations before the first admitted fragment do not break a nonexistent
joining interval or prove leading loss. No automatic restart, EOF, time seal,
Complete/Incomplete/Ambiguous classification, snapshot or governing adoption.
INT-045 time closure is still the separate host phase layer, including markers
on OTHER channels; treating traffic as OtherChannel is not a waiver of that layer.

## Admission

The aggregate ledger is caller-shared across ALL channels. Stream admission
charges its entire inline size, including inactive witness slots and the
embedded collection header, once. Fragment growth reuses the reviewed #149
transaction: slot/text capacity plus peak old/new backing overlap, followed by
retiring old slots. Inventory replaces the embedded collection inline subtotal
with the enclosing stream size; it never adds that header twice.

Reported prefix/length mismatch and every allocation/budget refusal leave
text, capacities, pointers, first/last/stop/unavailable state and ledger unchanged.
No refused input is buffered or recorded as an interruption/EOF. Caller retry
after relief needs source still available/reacquired. Drop is not a refund;
release inventory only after actual owner release. External shared-ledger locks
cover the entire call. Allocator overhead remains uncertainty, not RSS.

## Oracles and remaining acceptance

Tests interleave two independent channels, pin FF to 00, preserve the first
known interruption through a full wrap and later unknown channel, and distinguish
unknown continuity from known stopping. The actual #149 budget refusal proves
both owned text and stream state unchanged before explicit retry. Independent
inline/slot/text capacity sums, exact bounded Debug and native/i686 inline
admission pin embedding charges. Literal prefix/length mismatches, pre-start
observations, missing versus zero origins, source mutation/drop, Send/Sync,
SRCC-only raw-prefix differences and field/scope guard propagation are covered.

No full L3 acceptance marker: trace remains 26/487. Still owed: full original
per-fragment/span/packet range history and request mapping, core PacketInfo and
trust/integrity ownership/pass-through, real reader release/progress proof,
explicit start/EOF/INT-045 phase boundary histories, snapshots/retained errors
and all-channel inventory/publication. This is one reusable channel state, not
a completed recording assembler. Registry rows remain inactive; no all-table
comparison document build occurs here.
