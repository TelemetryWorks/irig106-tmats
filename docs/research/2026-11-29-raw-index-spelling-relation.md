# Raw index-spelling relation for canonical keys

Approved INT-038 / L3-READ-029 requires a normalization-only collision finding
when one complete canonical key has distinct ORIGINAL index-spelling tuples.
Code-letter case or value changes alone do not make a different tuple; every
original, including exact repeats, must eventually remain in the group finding.
The source is 106-24R1 Chapter 9 §9.4.2 p. 9-2 with the owner's 2026-11-22
INT-038 sign-off and accepted development analysis.

This slice supplies the allocation-free comparison prerequisite, not that
whole-group finding. `NameMatch::raw_index_spellings` visits the occurrence
(if present), then indices attached to each ordered path segment. Each slice
is exactly the existing IndexToken raw span, including redundant zeros and
omitted controls within that token. It never synthesizes a digit string or
changes bytes/locations. Name-edge layout, literal bytes and values are not
index tuple members. Literal digits (for example G\106) are not indices.

`compare_index_spellings` first requires existing COMPLETE canonical NameMatch
identity (group, occurrence presence/identity, ordered literal parts/arity and
every index). Different keys yield `DifferentCanonicalKeys`, not equality of
unrelated empty or coincidentally identical tuples. Equal keys yield either
`SameTuple` or `DistinctTuples` by ordered raw slice equality, with no integer
conversion, hashing shortcut, concatenation, pointer equality or allocation.

This relation does NOT select/merge candidates, imply uniqueness, upgrade
Ambiguous/cut records or classify single-entry duplicates. It can compare
names from different documents as data, just like existing canonical key
comparison, but does not group those documents into a duplicate scope.
The later L3-READ-029 finding must list every original in one document, preserve
all diagnostics and charge retained grouping/capture metadata under memory A.
No report code/severity or private grammar is selected; the eventual collision
information level is already fixed by INT-038. No new L3 marker is claimed.

Independent tests use literal key/tuple class labels for a full pairwise
matrix: code case/value changes, repeated zero spellings, index-local controls,
different occurrences/tuple positions/groups/paths and no-index keys. Raw
spans and byte sequences are pinned directly. Arbitrary-length and >u64
indices remain canonical string identities; comparison never converts them.
All original bytes, per-token spelling notices and character findings stay
available. No core, registry wildcard, qualified-record or scalar-state work
is introduced; trace remains 25/487.
