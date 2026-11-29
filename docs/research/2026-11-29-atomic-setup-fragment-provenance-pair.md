# Atomic current-packet setup copy and source-geometry ownership

Authority: ADR-0036 owner setup copy A (2026-11-29), memory A / the 512 MiB
aggregate-atomic-explicit-retry decisions under L2-ROB-003/L3-ROB-004, and
L3-CH10-013/014. The source boundary is 106-24R1 Ch11 section 11.2.7.2 /
Figure 11-34 p. 11-50, implemented by the reviewed Format1Data primitive.
No new interpretation, stream transition, schema, dependency or owner choice.

## Enclosing transaction

ProvenancedSetupFragment publishes ONE OwnedSetupFragment and ONE
SetupProvenance map together. Use this instead of separate text/map admissions;
it never recopy-adopts an already admitted owner or silently refunds/transfers
charges. Current-packet spans are the copy source, with one CSDW removal and
exactly the existing single owned text copy. There is no second full text copy,
normalization, marker/padding removal, parser or checksum computation.

The optional reported CSDW must agree with the actual scalar prefix. Geometry
is validated using the actual Format1Data text length, never an independently
trusted reported length. A crate-private prepared-metadata facade reuses #152's
validation, exact fallible construction and count guards. It holds immutable
input metadata only, allocates nothing before reservation, and exposes no new
public unbudgeted constructor. The standalone map's behavior is unchanged.

Preflight charge = enclosing inline size + new text length + planned fragment/
piece metadata array bytes. Embedded map/fragment headers belong to the enclosing
inline size, not another standalone charge. Both private owners are built only
after ONE aggregate reservation. Before publication, the text length/prefix,
map text length and one-fragment membership must agree. Actual charge = enclosing
inline size + text CAPACITY + both metadata vector CAPACITIES. No planned+actual
sum or double header charge. A failure drops both private owners and restores
the exact prior ledger charge, without publishing a prefix or either half.

Use one aggregate ledger and external synchronization guard for the entire call.
Retry is explicit with source still available/reacquired. Drop does not refund;
release managed_bytes after actual last-owner release. Caller-owned inputs,
retained external results and payloads elsewhere still need their own accounting;
allocator-private overhead stays uncertainty, not RSS. No cap/number is changed.

## Scope and source availability

The owned result has no source/packet lifetime, generic metadata owner or core
lease. Original observations (including unknown fields), source-piece labels
and packet-relative spans remain unchanged. Geometry and prefix agreement do
not authenticate a file/packet identity or interpret supplied CSDW fields.

A missing packet coordinate is an explicit mapping capability gap, not a new
always-refuse bad-data class: existing qualified raw-only retention/extract
remains separate. Empty text still retains one metadata fragment; no byte
location, completeness, truncation, authority or record eligibility is invented.
Core PacketInfo/trust/integrity association and reader proof remain unimplemented.

The undecidable-stream owner question, all-tables document build and unpublished
types are HELD. This code reads no continuity/channel/phase state and changes
neither SetupStream nor SetupJoinCheck. Multi-fragment atomic stream/history
integration and ownership handoff remain later slices; no hold is bypassed.

## Independent tests

All 512 partitions of a ten-byte DATA input pin one prefix removal and literal
BOM/control-bearing text, with two original source-piece boundaries. Independent
inline/text/metadata capacity sums catch embedded-header double counting. Tests
cover all 256 raw text byte values, source mutation/drop, unknown metadata,
bounded exact Debug, Send/Sync, an exact preflight boundary, refusal preserving
an earlier pair and explicit relief/retry, and empty text plus input mismatch.

Private builders test each preflight component before either owner builds,
integer-only unknown/overflow charges on native/i686, real reserve failures in
both error paths, mismatched text/prefix/map/fragment count and spare text and
metadata capacities independently. Actual-capacity refusal rolls back and a
raised-limit retry reconciles exactly once. The metadata spare-capacity seam
exists only under cfg(test); no release/public mutator is introduced.

No new L3 acceptance marker: trace remains 26/487. This is a single-fragment
ownership transaction, not a completed recording/semantic interpretation path.
