# Sequence-wide setup source geometry

Authority: ADR-0036 setup copy A, L3-CH10-013/014's retained source geometry,
and the reviewed #152–154 provenance/pair/ownership sequence contracts.
106-24R1 Ch11 section 11.2.7.2 / Figure 11-34 p. 11-50 defines the per-packet
CSDW/text split already handled before these owned pieces are admitted.
No new interpretation, vocabulary, joining or owner decision.

`OwnedSetupSequence::map_range` rechecks a raw Span against the sequence's
actual checked text-length sum. It intersects the requested half-open interval
with each retained source piece, rebasing local text positions by preceding
pair lengths. It returns the existing borrowed SetupMappedRange: assembled
coordinates are sequence-wide, fragment_ordinal is the pair position (empty
pairs still count), and piece_ordinal stays local. Packet offsets, opaque block
labels and every supplied observation/unknown field remain unchanged. Source
identity is a host assertion, not authenticated core evidence.

Zero-length requests yield no byte locations, including at the end. Requests
made for a larger source refuse rather than clamp. Empty fragments/pieces
contribute no bytes but are not removed from the owners or ordinal domain.
Duplicate observations never merge contributions. All arithmetic is checked;
private construction proves the piece spans tile each pair and that their sum
fits the sequence. Iteration borrows maps with fixed cursor state, no allocation,
text copy, metadata collection or budget change. Retaining results elsewhere
requires separate accounting. Debug is bounded to the iterator type name.
Traversal is linear in retained pieces; no throughput claim.

Tests use independent packet fixtures and a literal seven-byte per-byte oracle
for every half-open range, across block, fragment, empty-pair and duplicate-
identity boundaries. They reconstruct each requested slice from original packet
bytes, pin global offsets/local piece ordinals and source qualifiers, recheck
larger/usize::MAX bounds, exhaustion, empty input and exact Debug. Existing
adoption/budget semantics are unchanged.

This sequence remains caller-selected ownership grouping, NOT a joined record.
No framing or semantic use is authorized, and no stream recovery, EOF/phase,
completeness, core facts, unpublished types, registry activation or all-tables
comparison document is implemented. All owner holds remain. No L3 acceptance
marker is added; trace remains 26/487 until the integrated reader meets its
whole source/qualification contract.
