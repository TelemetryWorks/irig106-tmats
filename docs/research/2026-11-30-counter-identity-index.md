# Counter slice 3b: atomic physical evidence and governed-identity index

Authority: reviewed #194 plan and #196–198 source/managed evidence, INT-035–040,
#86 analysis. 106-24R1 Ch9 §9.4.2 p.9-2 / §9.5.1 a pp.9-5–6 give index context;
Table 9-7 p.9-117 supplies the existing WP syntax/signed malformed-parent tuple.
No new interpretation or active registry row. Memory A and the owner's aggregate
512 MiB configurable capacity budget, atomic refusal and explicit retry apply.

`admit_counter_identity_index` admits a complete fresh physical-entry Vec and a
Vec<usize> of original entry positions under ONE reservation. It does not upgrade
or re-copy a previously admitted owner, retire charges or build self-references.
Source and parent-role backing are borrowed and separately in the SAME aggregate
ledger; the query/pattern need not outlive the call. The 3a API stays available
for retention without an index. No double header charge: inline owner contains
both Vec headers, and entries already include their embedded source/token results.

A position is indexable iff its fresh #196 read is Aligned, parent_compatibility
is Compatible, unreadable_parent_count is zero and the explicitly selected
governed slot has a readable IndexToken. Zero and arbitrarily large governed
identities remain observed facts. Readable zero/excess parents are facts too;
only the explicit query comparison matters here. No last-slot/all-preceding
parent inference. These are scoped structural witnesses for the supplied roles,
not established rule members. Unreadable/contradictory parents, unusable governed
slots, wrong arity, damage, unrelated/no-name and error entries ALL remain in the
original physical Vec. They never become positives merely because their governed
number agrees. Exclusion/unknown/prefix facts remain inspectable there; index
exhaustion or equal counts never certifies coverage/readiness/pass. Unselected
positions do not acquire parent roles implicitly.

Marker then parent-query arity guards precede a complete allocation-free probe
count of actual entries and indexable positions, with checked arithmetic. Planned
charge is enclosing inline + entry_count×entry_size + index_count×usize_size.
Reserve before either private exact allocation. Guard every push and final count;
validate the unsorted positions equal the exact eligible source-position sequence
before sorting, so even a private inconsistent builder cannot duplicate, lose,
reorder or invent an entry reference. Any failure drops both private buffers and
restores the prior ledger. No partial owner is published; prior owners/source are
unchanged. Reconcile both actual CAPACITIES before publication. Drop does not
refund; release and retry are explicit. A shared ledger needs one external lock
for the complete transaction. No buffering, auto-retry or run termination.

Only the compact position index is sorted; physical entries/source stay ordered.
`sort_unstable_by` compares existing INT-038 `cmp_numeric` then physical source
position, a total tie-break preserving every canonical alias/repeat in source
order despite an unstable sort. Canonical-equal groups use existing IndexToken
Eq; every witness points to the original entry/token, and the first token is an
identity reference only, never a selected spelling/value. Empty/opaque/bad values
never select or suppress a witness. Numeric work follows actual token bytes,
not represented magnitude; there is no integer conversion or value-sized array.
Rust 1.85's slice documentation/source explicitly says sort_unstable_by is
in-place and non-allocating: [core slice](https://github.com/rust-lang/rust/blob/1.85.0/library/core/src/slice/mod.rs#L3019).
It has no heap scratch/old-new growth overlap; fixed temporary controls and the
sort's stack are not a retained buffer or an RSS bound. Allocator overhead remains
explicit uncertainty. Index storage and all enclosing control are charged.

The owner uses offsets into its own entries, so moving it is safe. Borrowed group
and witness iterators are fused and allocate nothing, cannot outlive the owner,
and expose all contributing source occurrences/spans. No full key, property-rule
union, usable counter, counter default/field/record association, readiness,
coverage or pass is established; those remain slices 4–6. Registry activation
and owner comparison/checkpoint hashes stay unchanged; no L3 marker is claimed.

Counter rewriting is out of scope; any future recompute follows owner-approved
INT-066 A exactly (complete members, contiguous 1..k, no unassigned evidence,
k within the counter's range, original kept on refusal). All signed unique-target,
applicability/scope/no-compatible-unassigned, no renumber/insertion/opaque X/private
and explicit refusal conditions still apply.

Tests first: original physical-order/pointer inventory, positive index oracle
including adjacent/nonadjacent aliases, controls, zero and >u64 values; all
unknown/contradictory/unassigned/error evidence retained outside the positive
index; explicit non-final governed role, permutations and long values; guarded
empty admission and no-query lifetime; prior-owner refusal/release/retry; bounded
owner/group/witness Debug. Private tests cover independent charge components,
all arithmetic stages on native/i686, either allocation failing, excess tripwire,
invalid index positions, retained error and spare capacity in either buffer.

## Verification

Initial source-oracle fixtures were committed before implementation. The final
Rust 1.85.0 workspace suite passes all 497 tests: seven new integration and five
new private unit tests. Native arithmetic output is pointer_bits=64,
entry_bytes=360, arithmetic_cases=4; the existing required i686 library job runs
those same bounded tests. The synthetic counts exercise integer stages, not
constructible huge source histories or a real allocator OOM.

Twenty-two compiled local mutations on 1.85.0 are killed: build before reserve;
commit planned; omit index/entry/inline charge; actual entry/index capacity from
length; index inventory from length; omit index push guard or sequence proof;
ignore contradictory or unknown parents; drop zero; group or sort raw spelling;
omit/reverse the physical tie-break; reserve zero; overflow as zero; deduplicate
canonical witnesses; omit either final count check. The 96-entry interleaving
kills omission of the source tie-break, not just its inversion. Probes were
restored before final tests. Sort non-allocation is independently audited from
the pinned standard-library contract/source; no allocator tracer or unsafe code
was added. These probes are local evidence, not an independent PR review.

Clippy/rustdoc with warnings denied, fmt, trace freshness and diff checks pass.
Requirement coverage stays 28/487, with no acceptance marker added. Owner review
artifacts/checkpoints/hashes, registry activation, dependencies and required
CI/CodeQL job names are unchanged.
