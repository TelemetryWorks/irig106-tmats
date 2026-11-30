# Read-only canonical index witness inventory

Authority: approved INT-038 canonical decimal identity; #186's reviewed numeric
comparison; INT-040 / [approved index-counter development analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 3a1b590) and L3-VAL-001/003's future observed-set/retention contracts.
106-24R1 Ch9 §9.5.1 a pp.9-5–6 supplies indexed-entry context. This slice is
raw mathematical grouping of supplied tokens, not rule-bound counter membership.

SortedIndexWitnesses::new borrows a caller-supplied reference slice and checks
EVERY adjacent numeric identity for nondecreasing order. The first inversion
is a typed request error with its right-hand metadata position (not a source
byte offset or physical item ID). No sorting, copying, normalization or partial
view is published on failure. Empty/singleton and equal-key repeats are allowed.

A successful immutable view returns fresh fused groups of adjacent canonical-
equal tokens. Numeric monotonicity means each identity has one group. All input
occurrences, including repeated pointers and differently spelled equal tokens,
remain in the original reference order; witnesses() exposes the same full slice.
The distinct count counts groups, not fields or properties. Zero/huge/out-of-
domain identities stay observable, not silently deleted to manufacture success.

Uses the standard slice chunk_by borrowed iterator, stable since Rust 1.77
(within MSRV 1.85), with FusedIterator support: [official slice docs](https://doc.rust-lang.org/std/primitive.slice.html#method.chunk_by)
and [ChunkBy docs](https://doc.rust-lang.org/std/slice/struct.ChunkBy.html).
No Clone API is required. No owning result vector, retained digit copies, ledger
mutation or represented-value expansion; work follows the supplied witness
occurrences and token-byte comparisons. Metadata-only Debug. Caller-owned
reference storage, tokens, controls and backing still require same aggregate
retention accounting; this does NOT admit or budget an owned sorting index.

This API does not bind a document/record, definition, governed/parent position,
applicability or required damage/coverage evidence. Callers must establish those
before using observations in a counter rule. It creates no members from values,
unknown slots or hypothetical parents. It supplies no N, domain/gap check,
semantic absence/default, legal-range verdict or record eligibility. In
particular {1,3} has two groups but is not thereby a valid 1..2 or 1..3 set.
Unassigned evidence still blocks a future counter pass. L3-VAL-001/003 stay
unmarked until their full contracts exist. All registry/review gates remain.

Tests specified before code: literal canonical classes with all witnesses and
pointer identity; equal aliases and all six orders; first inversion positions;
empty/singleton/error input immutability; 0/zero aliases and above-u64/large
identities; fused independent groups outliving a temporary view; raw source/
notices/retention unchanged; independent bounded-set cardinality oracle.

## Local verification

Seven focused fixtures pass, including the independent 341-sequence bounded
integer oracle. All 424 workspace tests pass; formatting, Clippy and rustdoc
with warnings denied, trace drift and diff checks pass. Coverage remains 28/487;
no L3 acceptance is claimed for this prerequisite. No owner comparison file or
hash changed.

Eleven compiled mutation probes are killed by the focused tests: omit ordering,
use raw lexical order, reject equal identities, check only the first pair,
misreport the inversion position, group by raw spelling, merge all identities,
split equal identities, count occurrences rather than groups, omit the first
witness from the accessor, and print the witness array in Debug. The source was
restored after every probe; these are focused mechanism tests, not whole-reader
or allocator/RSS evidence.
