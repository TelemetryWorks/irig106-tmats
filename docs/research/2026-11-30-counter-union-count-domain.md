# Counter slice 5a: union cardinality and domain observations

Authority: the independently approved [#204 contract](2026-11-30-counter-observation-report-contract.md)
at 371640bc and [#200 property contract](2026-11-30-counter-property-union-contract.md),
with signed INT-038/039/040/055. Index context: 106-24R1 Chapter 9 §9.4.2 p.9-2,
§9.5.1 a pp.9-5–6; WP/WI fixtures: Table 9-7 p.9-117. They remain a structural
union oracle, not a certified exhaustive MNF member rule or active registry.

## Design before implementation

Add three mathematical accessors to the existing admitted union:
`distinct_count`, `compare_distinct_count` and `positive_domain_groups`.
The first counts every canonical governed group (including zero/excess), the
second compares that actual count against raw DecimalInteger N, and the third
pairs each complete original CounterUnionGroup with Zero/Within/Above.
No copy, extra token array, retained index, source sort or allocation is needed.
The group accessor keeps its original physical/property links and all repeats.

Reuse the #190/#191 upper-tag guard and domain classification, and #193's
full-usize stack-digit comparison. Extract only the existing pure classification
expression into a crate-private helper, and share it with both original and
union views. No public generic cursor, arbitrary group constructor or alternate
source-proof path is introduced. Existing SortedIndexWitnesses behavior stays
unchanged and needs old-suite/mutant regression checks for the shared helper.

The guard runs before counting/cursor construction, even for empty/N=0. Groups
borrow the union only and may outlive the mathematical upper token; the cursor
borrows the upper while classifying. Cardinality results keep the existing Copy
metadata type. Neither result supplies source/rule/record/basis authority or a
usable effective counter. In particular a foreign N remains just a mathematical
input; raw bytes, warnings and coordinates are never replaced by union evidence.
The full unindexed unknown/unassigned/damage/error associations remain accessible.

Views allocate nothing and leave the ledger, owner capacities and source intact.
Caller-retained output/control and all borrowed source/metadata/backing remain
in the aggregate managed domain. No automatic refund or retry is added.
Compact union gaps are the next separately reviewed code slice. A bound report
still needs #204's concrete source/query/rule/basis/effective-operand bindings;
no tuple reconstruction, semantic false/pass or readiness reducer is added.
All registry rows stay inactive and owner comparison/checkpoint hashes stay fixed.
Counter rewriting remains out of scope under the complete signed INT-066 A
contract, including opaque X/private counts and preservation on refusal.

## Tests before code

The new integration tests were written first; the MSRV compile refuses because
the three new accessors do not exist. No implementation-derived expectations:

- Literal zero/alias/repeat/WP/WI ordinals and source pointers; bad/empty/opaque
  values keep every witness. Independent count includes zero and excess.
- All 128 subsets of 0..6, each identity with three physical witnesses, against
  nine integer upper bounds: canonical count, integer relation and all source/
  property associations. N=0 and empty input stay mathematical only.
- Full raw upper width, above-u64 and 10,000-digit observed indices without
  truncation/saturation; all original witnesses survive in numeric order.
- Equal positive mathematics leaves unknown-parent/wrong-shape/high-byte
  associations untouched; WI unrelatedness cannot erase WP evidence.
- Enum refusal for empty/layout/zero/nonzero inventories and upper values,
  preserving raw/canonical input and warnings. No retag or field Invalid.
- A domain group outlives its foreign upper source; exact metadata Debug over
  a 1 MiB opaque value stays bounded, fresh views are fused and charges unchanged.
- All six three-item source permutations with both property orders preserve
  canonical math and physical/property provenance after descriptor remapping.

No L3 marker, record qualification, effective-field state or gap implementation
is claimed by these tests. Validation/mutation results are recorded after code.


## Implementation and mutation evidence

`counter_union_observations.rs` exposes the three methods and the privately
constructed CounterUnionDomainGroup. Its group() accessor borrows the complete
original CounterUnionGroup; no witness or slot is rebuilt. Count/domain views
walk the existing canonical chunks with no added buffer. The upper and owner
borrow lifetimes are separate: the cursor needs both, while yielded groups
borrow only the owner and may outlive the upper document. The pre-existing
IndexCardinalityComparison remains Copy metadata, not a provenance report.

The shared change is limited to moving the existing classification expression
unchanged into classify_index_domain and making that helper, the existing upper
guard and existing from_count constructor crate-private. No public token/group
constructor, new proof path, altered legacy iterator or mathematical rule.
The existing two cardinality-unit tests still pin full usize formatting and
comparison on native and in the required i686 job. No new CI job/toolchain.

All 24 compiled mutations were killed on Rust 1.85 (restored afterwards):

| Scope | Mutations killed |
| --- | --- |
| Union count/guard (4) | occurrence count, zero excluded from count, count minus one, count guard removed |
| Union domain/provenance (6) | domain guard removed, first group skipped, first group only, all Within, first identity used for all groups, zero group dropped |
| Union Debug/result (2) | raw payload leaked through group Debug; Above reported Within |
| Shared domain/guard (8) | zero Within, exclusive upper, lexical-only compare, length-only compare, raw upper spelling, wrapping u32, wrapping u64, zero enum allowed |
| Shared cardinality (3) | usize narrowed to u32, undersized stack digits, raw upper spelling |
| Shared canonical zero (1) | raw zero test instead of canonical zero |

The mutation runs covered the new source-backed tests and the original domain,
cardinality and positive-domain-gap suites plus lib tests; the final two domain
mutations ran the new and legacy domain targets. They exercise both view
families after the shared-kernel extraction, rather than relying on byte equality
of code alone. No survivors or compile failures are counted as kills.
Allocation freedom follows the inspected borrowing/iterator/stack-only paths;
ledger/capacity checks are regression evidence, not an allocator or RSS proof.

Final validation: all 534 workspace tests pass on Rust 1.85.0. Clippy
(all targets/features) and rustdoc (all features, no dependencies) pass with
warnings denied; fmt, trace freshness and diff checks pass. Relative Markdown
links resolve. Trace adds interpretation-test references only; L3 acceptance
remains 28/487. Registry/source, the owner review HTML/checkpoints, Cargo files
and CI/CodeQL job names are unchanged.

Follow-up: the [second 5a code slice](2026-11-30-counter-union-gaps.md) adds
compact mathematical union intervals only. It does not complete the bound-report
provenance/operand gate or authorize semantic evaluation.
