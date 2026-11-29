# Explicit zero-copy adoption of admitted setup text/provenance owners

Authority: ADR-0036 setup copy A / the reviewed ownership-handoff plan,
L2-ROB-003's managed-capacity/atomic/explicit-retry decisions, and the existing
#153 atomic text/map owner. No new interpretation, source eligibility, stream
transition, schema, dependency or owner choice.

Framing an arbitrary packet fragment before assembled-text scope would treat
split names/values/markers at the wrong boundary (106-24R1 Ch11 section
11.2.7.2 p. 11-50; L3-CH10-012). This slice therefore groups ownership only;
it does not implement a fragment-level parser or claim an assembled record.

## Explicit transfer

OwnedSetupSequence owns an ordered Vec of ProvenancedSetupFragment values and
a checked text-length sum. The caller selects membership/order; the collection
does not test channels, profile, phase, continuity or source identity. It keeps
every pair, including duplicate/empty entries and all their existing maps/raw
prefixes. Text pieces stay separate without coalescing, separators or a second
body copy. Only ownership headers move; text and both source-map buffer pointers
stay unchanged, including during vector growth.

try_adopt takes a mutable Option holding an ALREADY ADMITTED source in the SAME
aggregate ledger. Refusal leaves Some and the whole collection/ledger identical.
Success moves Some to None once. This explicit operation, unlike #153's fresh
current-packet constructor, replaces standalone control charges; its receipt
reports before/after charge, peak additional bytes and retired source-inline/
old-slot bytes. Do not refund the consumed source's full charge: its payload
and map heaps remain live/charged in the collection. Ledger identity is the
host's contract, not authenticated by this counter. Retained caller Option,
receipt/history/error control needs its own verified domain accounting.

## Peak and final accounting

Collection inventory = collection inline + slot CAPACITY * pair inline size
+ each live pair's text/map heap bytes. Embedded pair/map headers are not counted
again. Spare unused slots remain charged. No new payload/map allocation occurs.

Before allocating a replacement slot vector, reserve its full planned backing
in addition to currently live storage. Reconcile actual capacity against that
simultaneous peak BEFORE retiring old backing and the source's standalone inline
charge. An exact final fit is insufficient when the construction peak would
exceed the limit. A private ledger commit_replacing validates before + actual
peak, verifies retired <= before (never spends new credits as old storage), then
commits before - retired + actual peak. Any failure restores before. Existing
public add/release/default policy is unchanged.

Only after every fallible step succeeds are headers moved and old slot backing
retired. With spare slots no new vector is allocated, and the retired standalone
inline charge reduces the aggregate counter. The receipt describes managed
ownership accounting, not RSS or a claim that inline stack addresses were freed.
Allocator-private overhead stays uncertainty. External ledger locks cover the
whole call; drop does not refund; release collection inventory after actual
last-owner release. Retry is explicit, with the original source still present.
Exact slot growth is intentionally simple (O(n) header moves per growth); no
throughput claim or new numeric policy.

## Independent oracles and remaining work

Tests retain byte/map pointers through adoption/growth, caller order, duplicates,
empty pairs, all source observations and exact raw pieces. Independent inline/
slot/nested-heap sums pin no double header charge. A peak refusal where the final
layout fits keeps both owners, then explicit relief retries once. Private builders
pin preflight-before-allocation, real CapacityOverflow, short/prefilled/unexpected
slot buffers, actual capacity overshoot and spare-slot credit retirement. Ledger
unit oracles pin decreasing charge, peak-before-retirement, over-retirement and
addition overflow on native/i686, without large allocations. Drop/refund and
bounded exact Debug are tested.

No L3 acceptance marker; trace 26/487. No SetupStream/SetupJoinCheck, undecidable
handling, unpublished types, all-tables document or parser is implemented here.
Complete stream/history association, global source-range convenience, raw
assembled-text views with qualification, core facts and reader proof remain
separate. The owner holds are unchanged.
