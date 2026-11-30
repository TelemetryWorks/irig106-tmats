# Counter slice 3a: atomic physical-evidence retention

Authority: reviewed #194 source-bound counter plan and #196/#197 selection/scan,
INT-035–040 and #86 analysis; framing/index context 106-24R1 Ch9 §9.4.2 p.9-2,
§9.5.1 a pp.9-5–6, WP syntax/signed tuple Table 9-7 p.9-117. Memory A and the
owner's 512 MiB configurable aggregate budget, per-operation atomic refusal and
explicit retry after relief govern admission. No new interpretation.

Split plan slice 3 into independently reviewed 3a (this owner) and 3b (identity
index). AdmittedCounterIndexCandidates retains every #197 physical candidate in
original order under ONE reservation. It allocates no parent/slot/capture/text
or sort-index buffers: CounterIndexCandidate contains only inline results,
RawItem headers, spans/scalars and borrowed source/parent metadata. Charge =
size_of owner + actual entry CAPACITY × size_of candidate. Embedded evidence
headers are included in slots; nothing nested is double-counted. Source/backing,
caller query and parent-role metadata remain separately in the SAME aggregate
managed domain; borrowing is not a claim that retention is free. Existing lazy
counter_index_candidates stays unadmitted. No automatic ledger identity proof.

The document marker and all query-shape guards run via #197 before even empty
success or debit. A complete allocation-free scan counts actual physical
regions with checked arithmetic; every selector error is an ENTRY, not an
operation-level refusal. Reserve inline + measured slots BEFORE the private
try_reserve_exact build. Re-run the immutable scan; guard before every push and
verify final length so a changing private test iterator cannot grow infallibly.
Reconcile actual entry capacity before publishing. Allocation, count disagreement,
post-reservation request/build failure or actual-capacity refusal drops all
private storage and restores the exact prior ledger charge. Prior collections,
source and their pointers are unchanged. Retrying needs explicit caller action
and capacity relief. Drop never refunds; release managed_bytes explicitly after
actual release. External shared ledgers require one lock across the transaction.
Allocator-private overhead stays uncertainty; no RSS/whole-reader bound.

Returned entries borrow source and parent-position metadata, not query tokens
or pattern literals. Every raw-only/unrelated/unaligned/error outcome, adjacent
and nonadjacent identical copy and original physical ordinal remains available;
no value is decoded, selected or used to infer membership. Prefix exclusions,
NoContradiction and source-derived slots stay precisely #197's evidence. Empty
collections still charge inline. No identity sorting/grouping, readiness,
complete membership, usable N, rule/record association, coverage or pass is
claimed. 3b will account any identity index/sort scratch before allocation.
Registry rows and owner comparison artifacts/hashes remain inactive/unchanged.
No L3 acceptance marker or dependency/CI-name change.

Counter rewriting is out of scope; any future recompute follows owner-approved
INT-066 A exactly (complete members, contiguous 1..k, no unassigned evidence,
k within the counter's range, original kept on refusal). The full signed
unique-target/applicability/scope/no-compatible-unassigned conditions, no
renumber/insertion/opaque X/private guessing and explicit refusal triggers stand.

Tests first: literal all-region spans/ordinals/source pointers and adjacent
copies; canonical and unknown selected parents; original negative-prefix results;
query/pattern lifetime independence; aggregate refusal preserving prior owner,
release/retry and Drop non-refund; empty/unaligned entries still charged;
marker/query errors before debit; bounded exact Debug. Private seams will pin
inline/slot preflight separately with panicking builders, integer-only overflow
on native/i686, real fallible reserve failure, retained per-item selector errors,
excess tripwire/short build, and actual spare-capacity reconciliation.

## Verification

Tests were committed before implementation. Rust 1.85.0 passes the complete
workspace suite: 485 tests (four new integration and four new private unit tests).
Native layout reports pointer_bits=64, entry_bytes=360; the integer seams also
run in the existing required i686 library job, with no workflow/job-name change.
The additive-overflow layout is explicitly synthetic, since the actual entry
stride may leave more than inline bytes below usize::MAX. No large allocation
is needed to exercise arithmetic or CapacityOverflow.

Fifteen compiled local mutations on 1.85.0 are killed: build before reserve;
commit planned instead of actual; omit inline; omit slots; omit per-push guard;
omit final count; inventory from len; actual from len; reserve zero; overflow
as zero; drop selector-error entries; Debug expands entries; ignore the reserve
request seam; wrapping multiply; wrapping add. These are local probes, not an
independent review or allocator/RSS proof. Mutations were restored before the
full workspace and final checks. Clippy/rustdoc pass with warnings denied; fmt,
trace freshness and diff checks pass. Requirement coverage stays 28/487.
Owner comparison files/hashes, runtime registry activation, Cargo dependencies
and required CI/CodeQL job names are unchanged.
