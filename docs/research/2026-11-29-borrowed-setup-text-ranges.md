# Borrowed raw ranges over owned setup text

Authority: ADR-0036 setup copy A and the reviewed setup-text-copy plan's
parser-handoff step; L3-CH10-012/013 retain assembled-text/source boundaries.
The per-packet split remains 106-24R1 Ch11 §11.2.7.2 / Figure 11-34 p. 11-50,
already applied before these owners are admitted. This slice adds no parsing,
interpretation, wire code, renderer, output-retry or storage decision.

`OwnedSetupSequence::text_range` rechecks the descriptor against the actual
checked sum of text lengths, then borrows nonempty intersections with each
existing text buffer. It preserves arbitrary bytes, original addresses and
fragment boundaries. Empty fragments remain owned/charged but yield no bytes.
A zero-length request yields no pieces even at the end; a request made for a
larger source refuses, never clamps. Empty sequence access follows the same
rule. Returned pieces do not include the per-packet CSDW; that split occurred
at copy admission, not in this accessor.

The iterator stores a borrowed pair cursor and scalar offsets, using checked
arithmetic and slice get. No text/map allocation, coalescing, ledger changes or
release occurs. The existing inventory/charge is unchanged; retained iterator/
result containers require their own declared accounting. Debug is bounded to
the type name. Traversal is linear in the number of retained pairs, with no
throughput guarantee. A raw range is coordinates, not a record/revision/item ID.

This supports later raw extraction without a hidden second full setup copy.
It does not write to a sink (WRT-007/008 retry-policy choice remains separate),
prove a valid join or authorize semantic use. Host-selected sequence order,
source maps, phase/completeness/qualification, core facts and actual adapter
proof remain separate obligations. #157's storage/human-review gate is untouched.

Tests enumerate all 512 internal partitions of a literal 10-byte fixture and
all 66 half-open ranges per partition, inserting empty owners at every seam.
Independent expectations are literal input slices and a per-byte address table
built before invoking the range accessor. Every result chunk must borrow a
single original text buffer. BOM, NUL, high bytes, delimiters and a cut-looking
suffix remain literal. Tests recheck larger/usize::MAX bounds, fused exhaustion,
empty sequences/ranges, inventory/ledger stability and exact Debug. No new L3
marker or full assembler/extraction coverage claim is added; trace stays 26/487.
