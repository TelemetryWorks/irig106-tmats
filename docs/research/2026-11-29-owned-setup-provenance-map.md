# Owned fragment/block provenance without stream decisions

Authority: L3-CH10-013/014/015, ADR-0003/0025/0036 and memory A / the owner
aggregate/atomic budget decisions. 106-24R1 Ch11 section 11.2.7.2 / Figure
11-34 p. 11-50 supplies the per-fragment CSDW/text boundary; original packet
DATA offsets come from the host/core, never a guessed fixed header length.

Coordinator hold after #151: unknown-channel recovery versus lasting
unavailability is PENDING OWNER. This work does not change SetupStream,
SetupJoinCheck, observations, continuity or handling of undecidable streams.
The map treats all join/qualification fields as opaque retained metadata.

## Owned geometry and admission

The input is an explicit ordered fragment list with original scalar observations,
retained text lengths and caller-supplied CSDW-stripped packet-relative source
pieces. Block IDs are optional opaque labels, never owners/leases. Two flat
owned vectors keep EVERY fragment descriptor and source piece, including middle,
duplicate and empty fragments and zero-length pieces. No payload copy, source
reference or core owner is retained; input metadata may be changed/dropped after
admission. No keyword, profile, completeness or record-use rule is evaluated.

Pieces must tile the supplied packet-relative text span exactly. Nonempty text
without that span returns UnavailableTextSpan; length disagreement, holes,
overlaps, reordering and prefix-inclusive spans refuse as input geometry errors.
Empty text may lack coordinates: its metadata stays, but creates no byte location.
Missing recording/input/packet identity fields are preserved as None, never
filled from a neighbouring fragment or zero. This is not source authentication.

The shared ledger is charged for map inline size + fragment vector CAPACITY *
fragment descriptor size + piece vector CAPACITY * piece descriptor size.
These are Copy scalars without nested allocations. Payload/backing storage is
separately owned/charged and never charged twice here. Admission validates and
counts without allocating, checks/reserves the whole metadata plan, then uses
fallible exact reservations; per-push count guards prevent uncharged growth.
Actual capacities are reconciled before publication; all construction failures
drop the private vectors and restore the exact prior charge. Retry is explicit
and source must remain available/reacquired. Drop does not refund. External
shared-ledger locks span the whole call; allocator overhead stays uncertainty,
not RSS. Caller-retained query results/history/input buffers need their own
verified aggregate accounting.

## Range mapping

A half-open raw assembled-text request is rechecked against THIS map's length.
Each nonempty intersection yields the original fragment identity/observation,
local source-piece ordinal, block label, assembled span and packet-relative
subspan. Intersections split at every supplied block/span/fragment boundary;
no coalescing, clamps, CSDW insertion, padding removal or character projection.
A boundary byte belongs to the following nonempty piece; the body end is not a
byte. Empty requests yield no locations, including at end. Invalid requests
return a typed error retaining the requested descriptor and actual body length.

Mapping is allocation-free and linear in the number of retained pieces, not
requested byte count. The fused iterator borrows owned metadata only. Checked
arithmetic and private validated spans/indexes bound every result. Source file
absolute-offset calculation is not invented from partial data; reported packet
origins stay separate. No semantic authorization, core checksum/trust upgrade,
classification or stream stop follows from a successful geometry query.

## Independent evidence and limits

The fixed 22-byte three-fragment oracle maps [5,9) to three literal source
subranges, including a block split inside the second packet. All raw intervals
are independently reconstructed from literal packet byte arrays (including
CR/LF, NUL, SUB and SP), without using production mapping as the oracle.
Tests keep empty/middle/duplicate metadata, unknown identities and block labels,
source mutation/drop, exact bounded Debug, shared-ledger refusal/relief and
capacity reconciliation. Private seams pin component-by-component preflight,
fallible allocation, inconsistent count/growth refusal, spare capacity and
integer-only overflow on native/i686; maximum coordinates allocate no payload.

No source rows are activated and no all-tables document is built. Trace stays
26/487: this is a standalone available-coordinate primitive, not full core
source authentication, atomic stream/text/history pairing, all-channel history
or finding integration. Missing mapping capability does not refuse/drop raw
text already retained elsewhere. Complete PacketInfo ownership/pass-through,
record qualification, undecidable-stream policy and phase/EOF handling remain
separate. In particular, this does not implement the pending owner answer.
