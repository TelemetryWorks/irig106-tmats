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
