# Counter slice 5: observation views and the bound-report gate

Status: **independently APPROVED as #204 at 371640bc, merged**.
This refines slice 5 of the [source-bound counter plan](2026-11-30-source-bound-counter-plan.md)
after #203's retained property union. It selects API responsibilities and limits,
not a new interpretation, effective-field implementation or registry activation.
Names below describe responsibilities. The [first 5a code slice](2026-11-30-counter-union-count-domain.md)
implements count/domain views. The [second 5a code slice](2026-11-30-counter-union-gaps.md)
adds compact union intervals; actual bound reports remain later.

## Authority and the missing bindings

- Signed [INT-038/039/040](../INTERPRETATIONS.md#int-040): canonical governed
  identities, every physical occurrence, independent cardinality/domain/gaps,
  and compatible unassigned evidence that never permits pass. Unknown parents
  cannot borrow the governed token; invalid member values do not erase identities.
- [ADR-0023](../adr/0023-validation-passes-and-effective-values.md): pass 3 reads
  effective values, not convenient raw digits. [ADR-0026](../adr/0026-counter-scopes-link-namespaces-and-comparison.md)
  requires declared counter/member roles and parent scopes. [ADR-0028](../adr/0028-edition-declarations-and-validation-basis.md)
  and [INT-044](../INTERPRETATIONS.md#int-044) keep the applied rules basis
  distinct from the document's edition declaration and its ambiguity.
- 106-24R1 Chapter 9 §9.4.2 p.9-2 and §9.5.1 a pp.9-5–6 provide case/index
  context. Table 9-7 p.9-117 supplies the existing MNF\N, MML\N, WP and WI
  fixtures; recovery and membership handling follow the signed interpretations.
- [L3-VAL-001–005](../L3-REQ.md#counter-batch-6-member-sets-and-evaluation-evidence) describe the
  final scoped-set, independent-check, compact-bound, uncertainty and provenance
  obligations. This contract alone completes none of them.

#203 proves source identity for retained physical/assessment references and keeps
original property descriptors. It deliberately releases the requested query
controls after admission. Its property ordinal is not a reviewed rule ID, its
physical ordinal is not a record/revision ID, and its indexed subset is not
complete semantic membership. In particular, an empty union cannot reconstruct
its requested parent tuple from positive witnesses. A token from another
source can supply equal numeric identity without supplying same-record authority.

Neither a raw DecimalInteger token nor `DecimalLocalRead::Accepted` establishes
an Explicit/defaulted usable counter: applicability, scalar multiplicity,
allowed range/default, linked operands and record-use gates remain separate.
Therefore implement the mathematical views first; do not ship a purported bound
validation report by filling these missing facts with arbitrary labels or flags.

## 5a: source-preserving mathematical observations

Expose observations directly from ONE `AdmittedCounterPropertyUnion`. Borrow
that immutable owner throughout each view; do not require callers to collect a
second array of tokens and thereby lose property/physical witness associations.
Keep the complete physical inventory and all assessments accessible alongside
observations; never reduce them to the positive index or discard uncertainty.

Proposed responsibilities:

1. A distinct-count observation counts canonical identity groups, including
   zero/excess, once each. Compare that actual usize count with a supplied raw
   DecimalInteger mathematical upper bound N, using #193's checked stack-digit
   approach. No greatest-index proxy, occurrence count or fixed-width conversion
   of index/N is allowed. Equal is a mathematical relation, never success.
2. A domain view classifies EVERY canonical group as Zero, Within or Above for
   mathematical 1..N, preserving all witnesses of that group. N=0 describes an
   empty mathematical domain; it never makes a zero counter legal.
3. A compact gap view covers 1..N using only Within groups as neighbours. Each
   interval has explicit inclusive lazy canonical digits, full neighbouring
   `CounterUnionGroup` evidence or an explicit virtual edge, and no invented
   source span for either endpoint. Zero/Above groups remain in the separate
   domain view and complete union; they never suppress an edge gap.

Reuse the reviewed #190/#192/#193 comparison and interval rules. A private
shared implementation may generalize traversal, but may not add a heap-backed
adapter, another retained index, sorting or source/value repair. Existing
`SortedIndexWitnesses` APIs must preserve their current refusal/iteration
contracts; any shared-kernel change needs both old and new tests and mutants.

For every bound-taking entry point, reject a non-DecimalInteger tag BEFORE
constructing a cursor or evaluating empty/N=0 shortcuts. This is a typed request
error, not Invalid data or a representation retag. Preserve the supplied upper
token's raw bytes, canonical bytes, warning and original coordinates; these
coordinates identify its own input only, not an authenticated counter location
in the union's source. An equal or foreign upper token is a mathematical operand
only. No rule, scope, effective-counter or record eligibility is conferred.

All views are fresh, fused and borrowed, with metadata-only Debug. Endpoint
iteration may traverse existing digits; do not enumerate missing identities or
allocate from their magnitude. Work follows supplied witness/token bytes and
compact intervals, independent of represented N. Indexing duplicates must retain
all original physical/property contributors in source order within each group.
No tuple/key ordering or preferred spelling is introduced.

No allocation or ledger mutation is needed for these observations. The existing
owner's charge remains unchanged. Any caller-retained view/control, upper token,
backing metadata/source, collected digits or collected intervals still belong
to the same aggregate managed-capacity domain; borrowing does not make backing
free. A future retained report must admit its own control/capacities and peak
before allocation, with actual-capacity reconciliation and atomic rollback,
explicit release/retry and no automatic refund on Drop.

Implement 5a in separately reviewed code PRs: count/domain views first, then
compact gaps and their endpoint provenance. Neither sub-slice adds a reducer
for readiness or completion. This keeps any shared-kernel refactor and its
regression evidence reviewable before the interval composition.

## 5b: a bound report needs concrete provenance, not a caller claim

The 5a result is NOT the final slice-5 bound report. Before implementing that
report, review a concrete construction path that preserves and checks:

- The original document/record revision and fixed ordered requested parent tuple,
  including empty/no-positive cases. Keep query identity provenance separate
  from member evidence; canonical equality of a foreign key is not binding.
- The original property/role descriptor, complete cited member declaration and
  reviewed rule identity/freshness. A supported family-disjoint set is not proof
  of applicability, exhaustive properties or an active registry rule.
- The applied rules edition and its structured override/declared/fallback basis,
  including reason and ambiguity evidence where applicable, without conflating
  it with G\106/RCCVER or choosing one duplicate declaration.
- The actual effective operand origin: every relevant explicit source candidate
  or a real reviewed default citation, with no fabricated span for a default.
  Missing, Invalid, Ambiguous and unavailable operands remain blocking evidence;
  an ambiguity opt-in never chooses a duplicate counter candidate.
- Counters-and-indices pass identity and every available physical/property
  witness, disjoint original locations and all unassigned/unfinished/error
  assessments. An exclusion for WI cannot clear WP's compatible unknown parent.

The #203 owner alone cannot authenticate those facts. Do not infer its original
query from its positives, compare document contents to claim identity, accept a
bare `same_record` boolean, or treat a string labelled “reviewed” as authority.
The concrete source/scope binding must be established at an appropriate fresh
construction/admission boundary, including empty inputs, with its ownership and
accounting reviewed before code. A real resolver/basis/record integration is
still missing; do not invent placeholder effective-field states to bypass it.

Reporting independently proved facts must not erase uncertainty. Conversely,
mathematical agreement never makes retained uncertain evidence disappear. No
semantic pass, semantic absent/false accessor or qualified evaluation is added
in 5a or inferred from collecting its output. Slice 6 remains gated on concrete
effective operands, applicability/basis, same-record/rule/scope binding,
record-use eligibility and required counter-specific damage/coverage proofs.
INT-031/034/048 cut/completeness/ambiguity constraints remain mandatory; neither
cut text nor empty/padding-only text is upgraded by mathematical agreement.
A child's own explicit scope/count is independent of an unusable ancestor;
zero/excess parent identities remain facts rather than unknowns.

## Independent development oracles for 5a (planned)

These are literal or independent set-oracle expectations, not derived from the
new traversal. Source-backed tests must use real #203 admission and check every
neighbour group's original item/property ordinals, spans and pointers.

| Supplied observed identities; mathematical N | Required independent observations |
| --- | --- |
| {1,3}; 2 | Count Equal; 1 Within, 3 Above; one gap [2,2] with before=1 and virtual upper edge. |
| {1,3}; 3 | Count Less; both Within; one gap [2,2] with neighbours 1 and 3. |
| {0,1}; 2 | Count Equal; 0 Zero, 1 Within; [2,2]; zero never hides the missing identity. |
| Empty; 0 | Equal, no domain groups or gaps; still no pass, usable-counter or semantic coverage assertion. |
| {0}; 0 | Greater, one Zero group, no positive-domain gaps; no zero-counter permission. |
| Empty; 9999999999 | Less and exactly [1,9999999999], without expanded missing members or magnitude-sized storage. |
| {0,18446744073709551617}; 2 | Equal; Zero and Above; exactly [1,2] with two virtual edges, no wrapping adjacency or truncation. |
| Adjacent {2,03} and {2,0\r\n3,3}; 3 | Only the leading [1,1]; no bogus interior interval. The right group retains the first noncanonical spelling and all contributors. |
| WP/WI aliases, repeats, FF/empty values | One identity per canonical governed value, every real contributor kept, no value filtering or fabricated property occurrence. |
| Same positives plus D-1\WP-1-1-x-2 | Identical positive mathematics; complete retained WP unknown-parent evidence remains, never erased by WI unrelatedness or empty gaps. |
| Zero/excess/huge and 10,000-digit source indices | Numeric group order/domain exact; all witnesses retained; no machine conversion, saturation or magnitude-sized work. |
| Enum-tagged N with empty/nonempty input, including 0 | The same typed request refusal before any cursor/shortcut. No token is retagged. |
| Zero-prefixed and foreign-document N | Canonical mathematical comparisons with unchanged warning/raw pointers; never upgraded to same-record usable counter provenance. |
| Source/property permutations and owner moves | Same mathematical identities, provenance follows supplied property descriptors and physical source order; fresh/fused views remain valid. |

Also compare small source-backed unions against an independent integer set oracle
across missing/extra/zero identities and small N, and pin bounded Debug, unchanged
ledger/capacities and exact boundary evidence. Mutants must exercise raw-spelling
adjacency, wrapping conversion, dropped witness groups/edges, domain filtering,
cardinality proxies and empty-input representation guards. Checked count-format
seams must continue to run on native and the existing required i686 job without
renaming it. Planned oracles are not executed evidence or acceptance markers.

## Unchanged gates

Counter rewriting is out of scope. Any future recompute follows owner-approved
[INT-066 A](../INTERPRETATIONS.md#int-066) exactly: uniquely identified well-framed
existing reviewed target; established applicability, scope and complete members;
contiguous distinct 1..k, no compatible unassigned evidence, and k within the
counter's own cited range. Never use distinct count despite gaps, highest index,
renumbering/insertion or guessed opaque X/private counts. Unknown evidence,
duplicate target, gaps or out-of-range result refuse and preserve the original;
malformed-old-value replacement remains its separately conditioned operation.

All registry rows stay inactive until the owner's exported comparison review is
recorded and the separate freshness/interpretation/test gates pass. The current
single document and checkpoint hashes stay unchanged. No new interpretation,
L3 marker, dependency, CI/CodeQL rename, core adapter, publishing or merge is
part of this contract. Each implementation sub-slice needs independent review.
