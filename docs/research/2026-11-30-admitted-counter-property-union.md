# Counter slice 4c: atomic managed physical/property union

Authority: independently approved #200 contract, #201 family proof, #202 source
assessments, #199 numeric/source-tie index, signed INT-035–040 and #86 analysis.
106-24R1 Ch9 §9.4.2 p.9-2 / §9.5.1 a pp.9-5–6 give index context; Table 9-7
p.9-117 supplies MNF\N/WP/WI fixtures. No new interpretation or active rule.
The WP/WI oracle is not a complete MNF member-property declaration or usable N.

AdmittedCounterPropertyUnion owns three FLAT buffers: original physical items
(one RawItem/header + ordinal each), every row-major CounterPropertyAssessment,
and a compact Vec<usize> of eligible assessment positions. It keeps a Copy
CounterPropertySet borrowing the original property metadata, so property ordinals
still map to that exact slice; source/metadata/roles remain separately charged in
the SAME aggregate ledger. Query tokens and the set CONTROL variable need not
outlive admission, but borrowed property/literal/parent backing must. No copied
payload, owned child Vec, self-reference, per-property temporary list or automatic
same-ledger/record/rule/review proof. Inline owner includes all three Vec headers
and the embedded descriptor exactly once.

Document marker then logical query arity refuse via #202 BEFORE counting or
allocation. Complete allocation-free probe counts actual physical rows, all
associations and positives with checked arithmetic. Verify checked rows×properties
against the observed association count. ONE reservation covers enclosing inline
plus all measured slots before any of the three exact private allocations.
Subsequent immutable passes move original RawItem headers and consume owning
assessment iterators into the flat buffers; those iterators own only borrowed
controls, not a temporary Vec. Multiple passes imply no throughput claim.

Guard every push before an excess item, final lengths, original physical ordinals,
rectangular property tags/raw spans, available Aligned source pointers, exact
eligible-index sequence, and at most one Aligned property per physical row (the
#201 proof). A private inconsistent builder must refuse before sorting/indexing,
never duplicate/drop/relabel a relation or select the first definition. This
validates source associations, not registry freshness or global record identity.
Only Aligned + known canonically matching selected parents + readable governed
token enters the index; zero/excess/huge indices remain facts. Unknown/contradictory
parents, bad governed tokens, wrong arity, damage, unrelated/no-name and selector
errors ALL remain in the complete associations/physical inventory. An exclusion
for one property never erases another's unassigned/unfinished evidence.

Sort ONLY the compact index in place by existing cmp_numeric, then original
physical order. Canonical governed identity groups union across property IDs and
retain EVERY original contributor, including aliases and adjacent/nonadjacent
copies, with direct original physical/assessment/token views. No full-name-key or
value grouping, renumbering, winner, gap-derived membership or pass. Reference
positions and immutable buffers make owner moves safe; views are fused and
borrow the owner. Missing physical-ordinal access is a request/view miss only,
never semantic absence. Group identity's first token is numerical identity only,
not a replacement or selected spelling/value.

Reconcile ALL actual capacities before publication. Any arithmetic, allocation,
request/build inconsistency or ActualCapacity refusal drops ALL private buffers
and restores the exact prior ledger; source/prior-owner pointers and state stay
unchanged. No partial owner, buffered/auto retry, run termination or early refund.
Drop does not refund; explicit release after actual release and retry after
relief remain the host's responsibility. Hold any external shared-ledger lock
through the transaction. Sort has no heap scratch under the audited #199 std
contract; allocator-private overhead stays uncertainty, no RSS claim.

Tests first: literal #200 seven-physical/fourteen-association/six-contributor
oracle; all unindexed errors/unknowns/no-name evidence; descriptor/source
permutations with different role maps; zero and arbitrary-length union identities;
query-only lifetime independence and exact metadata borrowing; prior-pointer
refusal/release/retry; empty/request-marker ordering; semicolon-only preflight;
exact bounded owner/group/witness Debug. Private seams must cover EACH budget
component and arithmetic stage on native/i686, failure of EACH allocation,
first-excess tripwires for all buffers, invalid association/index/source/Aligned
uniqueness, retained errors, and spare capacity in each/all buffers.

No usable effective counter/default, reviewed rule completeness, record/basis/
citation binding, semantic readiness/coverage/pass or L3 acceptance is supplied.
Those remain slices 5–6; source evidence is not eligibility. Rows stay inactive,
owner review/checkpoint hashes stay unchanged, and all owner-approved INT-066 A
recompute restrictions remain in force. No dependency or CI-name change.

## Verification

Initial literal/state oracles were committed before implementation. Rust 1.85.0
passes all 527 workspace tests, including seven new integration and seven new
private unit tests. Native layout prints pointer_bits=64, physical_bytes=96,
assessment_bytes=296, arithmetic_cases=7. The existing required i686 job runs
all bounded arithmetic/build tests; no large input or allocation is needed.
Synthetic counts are not claimed constructible source/metadata histories.

Twenty-seven compiled local mutations on 1.85.0 are killed: build before reserve;
commit planned; omit any of the four charge components; any actual capacity from
length; remove excess/final buffer guards; remove physical/association/property/
span/source-pointer/Aligned-uniqueness/index-sequence proof; ignore contradictory
or unreadable parents; raw grouping/sorting; property-ID tie instead of physical
order; zero reserve; overflow as zero; wrapping Cartesian product; canonical
witness deduplication. The initial wrapping-product probe was masked by a later
checked charge. The real production preflight helper now has an integer-only
property-count seam: two rows × (MAX/2+1) must overflow while downstream charges
would fit if the product wrapped to zero. That isolated probe kills the mutant.
Production always uses the actual validated metadata length. This helper exists
in release; only tests inject an unconstructible scalar, not an alternate public
admission path. All probes were restored before final checks.

Clippy/rustdoc with warnings denied, fmt, trace freshness and diff checks pass.
Coverage remains 28/487; no acceptance marker is added. No allocator tracer,
unsafe code, RSS/whole-parser claim, active registry row, owner checkpoint/hash,
dependency or required CI/CodeQL name changes. All private malformed-read/location
hooks are cfg(test) only. The 4b move/owning iterators reuse its fresh reader and
prefix construction without changing the public borrowed-assessment behavior.
