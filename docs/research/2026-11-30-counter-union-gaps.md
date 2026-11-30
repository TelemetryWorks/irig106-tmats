# Counter slice 5a: compact union gaps with original neighbours

Authority: independently APPROVED [#204 contract](2026-11-30-counter-observation-report-contract.md)
at 371640bc and [#205 count/domain implementation](2026-11-30-counter-union-count-domain.md)
at 1e6b7e5d. Signed INT-038/039/040/055 and #192's mathematical positive-domain
interval rules remain unchanged. Index context: 106-24R1 Chapter 9 §9.4.2 p.9-2,
§9.5.1 a pp.9-5–6; WP/WI fixtures Table 9-7 p.9-117, not an active/exhaustive
MNF member rule. No new interpretation, counter operand or registry activation.

## Design before code

Add positive_domain_gaps to AdmittedCounterPropertyUnion. Reuse its guarded
positive_domain_groups traversal twice, filtering ONLY Within as neighbours.
Pair (virtual lower edge, W1, ..., Wk) with (W1, ..., Wk, virtual upper edge).
Bounds are successor(before) or 1 through predecessor(after) or canonical N,
inclusive. Drop only numerically inverted intervals; singleton holes survive.
With no Within group this yields [1,N]; N=0 drops [1,0]. Zero/Above remain
available in the independent domain view and full union, never as neighbours.

Each privately constructed CounterUnionGap owns two optional borrowed group
views and two fixed-size lazy boundary controls. before_group/after_group expose
complete original CounterUnionGroups, retaining every physical/property witness,
spelling and source order. None denotes a domain edge, never a fabricated item.
Endpoint digits are mathematical bounds, never new IndexTokens/source spans.
The view borrows the union and mathematical upper token, which may come from a
foreign source without gaining any same-record/effective-counter authority.

Share #192's existing Boundary/digits and numeric inverted-interval comparison
as crate-private helpers. Keep the old SortedIndexWitnesses interval traversal
and public contract unchanged. The new wrapper consumes #205's domain group
through a crate-private into_group method, preserving the original group rather
than rebuilding witnesses or collecting references. No generic public factory,
extra token array, new retained index, heap cursor, payload copy or sorting.
Work follows source witnesses/token bytes and compact intervals, never N or the
missing-run magnitude. Fresh cursors and endpoint iterators are fused.

Empty output is not coverage, semantic absence or pass. Cardinality/domain and
all unknown/unassigned/unfinished/error assessments remain independent and
available. The guard still refuses enum-tagged upper operands before empty/N=0
shortcuts; it never retags or marks a field Invalid. Real effective operands,
source/query/rule/basis binding and qualification remain #204's later report
gates, not flags or conclusions derived from these mathematical intervals.

No allocation or ledger change is needed. Retained view/control/collected digits
and intervals, and all borrowed source/property/upper backing, remain in the
same aggregate managed-capacity domain. No automatic refund/retry is introduced.
Owner comparison/checkpoint hashes stay unchanged, all rows inactive. Counter
rewriting remains outside this API under all signed INT-066 A conditions.

## Tests before implementation

Eight integration tests were committed before the API existed; MSRV compilation
refuses the missing positive_domain_gaps method. Independent oracles include:

- Literal gaps 2/4/6 and explicit neighbour physical/property ordinals, original
  spans/pointers, aliases, adjacent identical repeats and FF/empty/bad values.
  Zero/Above groups stay separately visible and never fill a positive gap.
- All 256 subsets of 0..7 with three source witnesses per identity, against ten
  bounds: an independent bounded integer set-difference/run oracle checks all
  inclusive intervals, edges and every physical/property neighbour occurrence.
- Adjacent right groups headed by 03 or 0 CR LF 3; numeric digit-length changes
  across 9/10/11/19/20/99/100; no bogus/inverted holes or lexical-only comparisons.
- Empty and zero/2^64+1/10,000-digit excess inventories give [1,N] for positive
  N, including 9,999,999,999, without enumeration; N=0 gives none.
- No gaps for positive {1,2} does not erase zero/excess or unknown-parent,
  wrong-arity and high-byte assessments. No semantic reducer is called.
- Enum refusal for empty/layout/zero/nonzero inputs and N=0/0002/max, keeping
  tag/span/raw/canonical pointer/warning and charge intact.
- Six source permutations × both property orders keep complete neighbours after
  ordinal remapping; aliases and repeats never disappear.
- Exact bounded Debug and fused/replayable endpoint/cursor views over a 1 MiB
  opaque value, with unchanged source, owner capacities and ledger.

Old and new interval tests/mutants must both exercise the shared endpoint helpers.
No L3 marker or final bound/qualified report is claimed. Validation follows code.


## Implementation and mutation evidence

The new CounterUnionGap is privately constructed by the union method. Each
boundary group is moved from a domain wrapper into a fixed-size interval view;
no contributor is reselected or collected. The original Boundary digit logic
is unchanged, now crate-private. The original inclusive emptiness expression
is extracted unchanged into bounds_are_empty and called by both view families.
Legacy gap traversal and public signatures are unchanged. The original union
count/domain view gains only the crate-private consuming into_group accessor.

All 24 compiled Rust 1.85 mutations were killed and then restored:

| Scope | Mutations killed |
| --- | --- |
| Neighbours/edges (8) | before-only, after-only and both sides accept Zero/Above; lower/upper virtual edge removed; lower edge 0; raw-spelling N; fixed upper 0 |
| Union endpoints/provenance (5) | lower uses predecessor, upper uses successor; before returns after, after returns before; upper digit accessor returns lower |
| Union interval/guard/Debug (5) | inverted intervals kept, singleton gaps dropped, first pair only, domain-tag guard removed, Debug leaks raw neighbour payload |
| Shared canonical endpoints/emptiness (6) | successor becomes identity, predecessor becomes successor, lexical-only inversion, length-only inversion, singleton considered empty, fixed endpoint first digit dropped |

Mutation targets include the new source-backed and legacy positive/interior-gap
and union-count/domain tests. All six shared-helper mutations were additionally
run with --no-fail-fast against BOTH new and legacy positive-domain-gap suites;
each compiled mutant fails each suite independently. This confirms regression
sensitivity on both sides of the shared helper, not just an early failure in the
first Cargo target. No compile failure or equivalent survivor is counted as a kill.
Allocation freedom follows the inspected borrowed iterator/endpoint code; unchanged
ledger/capacity assertions are regression evidence, not an allocator/RSS bound.

Final validation: all 542 workspace tests pass on Rust 1.85.0. Clippy
(all targets/features) and rustdoc (all features, no dependencies) pass with
warnings denied. Fmt, trace freshness and diff checks pass; 356 relative
Markdown links resolve. Interpretation test references are regenerated with
no new L3 marker (28/487). Registry/source/comparison/checkpoint artifacts,
Cargo files and CI/CodeQL job names are unchanged; rows remain inactive.
