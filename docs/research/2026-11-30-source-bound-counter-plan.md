# Source-bound counter evidence: implementation plan

The next milestone is connecting reviewed mathematical observations to actual
same-record member evidence, without turning partial input into a counter pass.
This is an implementation plan for the signed rules, not a new interpretation,
registry activation, source normalization or public semantic API contract.
API names below describe responsibilities; each slice supplies its own reviewed
concrete types, source analysis, tests and budget accounting before activation.

## Authority and current boundary

- ADR-0022/0026: active reviewed interpretations declare counter code pattern,
  governed index position, parent scope and cited contiguity exceptions. A
  convenient suffix or another group's shape is never this metadata.
- ADR-0023: the counters-and-indices pass uses effective values; raw syntax is
  not Explicit/defaulted/usable. Findings identify their pass.
- Approved INT-035/036/037 and #84: actual framing first, exact raw evidence,
  byte projection without repair, marker/high-byte refusal boundaries.
- Approved INT-038/039/040 and #86: canonical positional identity, every original
  witness, independent cardinality/domain/gaps, usable counter operands and
  compatible unassigned evidence that NEVER permits pass. Zero/excess parents
  remain explicit facts; an invalid/unavailable ancestor does not hide a child's
  independent usable count.
- INT-041/042 and #90: proved failures survive uncertainty. Presence's damaged-
  literal wildcard and raw-only EOF evidence do not create counter membership.
- INT-031/034/048: record-use qualification, retained-cut blocking and explicit
  labelled ambiguity access do not resolve an Ambiguous counter field.
- INT-066 owner-signed A: explicit counter recomputation is a separate operation,
  never authorized by observing distinct cardinality, a maximum index or gaps.
- L3-VAL-001–005 supply set/independent-check/compact-bound/uncertainty/provenance
  contracts. 106-24R1 Ch9 §9.4.2 p.9-2 and §9.5.1 a pp.9-5–6 provide context;
  Table 9-7 p.9-117 supplies the existing nested-counter fixtures. The recovery
  behavior is from the signed INTs, not invented from the printed tables.

#173–181 establish the shape/alignment, prefix exclusions and qualified-presence
boundaries. #187–193 establish canonical witness groups and independent count,
positive-domain and compact-gap observations. None binds a reviewed member rule,
proves complete membership, qualifies a counter operand or authorizes a pass.
Registry discovery and activation still wait for the owner's exported all-table
review and the separate freshness/interpretation/test gates. Explicit caller-
supplied reviewed metadata remains distinct from active registry discovery.

## Staged slices

| Slice | Concrete deliverable | What it cannot claim |
| --- | --- | --- |
| 1. One-pattern positional selection | A borrowed descriptor associates one explicit NamePattern with ordered parent positions and one governed position. Validate declared position existence and requested parent-tuple arity independently of item contents, after the document marker guard where applicable. Freshly probe each actual framed item and retain aligned usable/unusable slots, parent contradictions and selected governed evidence with original spans. | No scope from a guessed suffix, wrong arity or high-byte split; no usable full key from bad slots; no member set, semantic family coverage, usable N or counter verdict. Descriptor validation does not authenticate its review or semantic role mapping. |
| 2. Document-associated member evidence | A full physical-item scan for that descriptor, retaining original RawItem/ordinal and a classified result for every item. Known scoped witnesses and exact-family unassigned evidence stay distinguishable from unrelatedness and unfinished analysis. Apply proved readable-prefix exclusions before any readiness decision. | No silent error/no-name skipping, no field-value filtering and no automatic whole-rule completeness. Unfinished damage analysis is not a semantic cannot-evaluate result for every scope. |
| 3. Managed collection and identity index | Probe counts/actual source slots without allocation; reserve one aggregate transaction before privately building source/evidence slots and any reference index. Reconcile actual outer/nested capacities and temporary overlap; preserve every physical witness while grouping canonical governed identities. | No uncharged sort scratch, numeric-magnitude allocations, or first/last value winner. A refused build publishes nothing, keeps prior state/ledger identical and buffers no retry. Drop does not refund. |
| 4. Reviewed rule/property union | Extend from one member pattern only when the rule explicitly declares every property pattern, parent mapping and governed position. Union canonical identities across those property witnesses, preserving real physical occurrences, source order and independent field findings. | No inferred membership from any matching digit or unknown/private H/V/X grammar. Overlapping/ambiguous metadata must be resolved as a reviewed request/provenance contract before implementation; never silently pick a definition or fabricate another physical occurrence. |
| 5. Bound mathematical report | Attach same-record rule/citation, fixed parent tuple and source/counter provenance to the independent #190/#192/#193 observations. Preserve available original witnesses and expose compact missing bounds without inventing source spans for synthetic endpoints. | A raw DecimalInteger token or local Accepted result is not a usable effective counter. This report alone emits no pass or semantic absence and never upgrades rule/record/coverage readiness. |
| 6. Qualified counter evaluation | Compose only after active reviewed applicability/rules, same-record/revision binding, usable effective operand and record-use eligibility exist. Apply retained compatible unassigned evidence to each evaluated scope, and keep proved findings separate from the evaluation/readiness status. | No pass from partial membership, unavailable analysis, cut text, invalid N or raw digit syntax. No whole-reader completion until registry-driven discovery and all report obligations exist. |

Implementation sequencing for slice 3: [3a](2026-11-30-admitted-counter-candidates.md)
adds the atomic all-physical-entry owner first, without an identity index or sort
storage. A separate 3b must reserve/reconcile any identity-index, nested or
scratch/overlap capacities and preserve every original witness before slice 3's
full grouped-index deliverable can be claimed. This split changes no relevance,
readiness or semantic gate.

[3b](2026-11-30-counter-identity-index.md) now supplies a combined admission
from the document: full physical entries plus a compact position index under
ONE reservation, with no self-references or payload copy. Only fresh readable
governed positions with known matching selected parents are indexed; every other
result remains in the complete entries. Canonical groups keep all source-order
witnesses via a total numeric/physical-position comparator. This is one-pattern
structural indexing only, not reviewed property-rule union or semantic coverage.

Slice 4's required overlap/provenance gate is now made concrete in the
[proposed property-union contract](2026-11-30-counter-property-union-contract.md).
That contract was independently APPROVED and merged as #200 at 944ade94.
It declares a deliberately limited metadata request domain, typed family-overlap
refusal independent of input, and
one physical inventory with multiple explicit property-assessment associations.
Its planned WP/WI union preserves all actual occurrences and unknown evidence;
it does not activate a rule or change INT-040. The proposed support restrictions
are API costs, not standard validity rules or owner-signed new interpretations.

[Slice 4a](2026-11-30-counter-property-set.md) supplies the allocation-free
borrowed descriptor and family-disjointness proof only. It preserves every
original selection/role, validates basic metadata before overlap, and exposes
no source/property assessments or rule union. Those are 4b/4c; no semantic
readiness, coverage or pass follows from descriptor construction.

[4b](2026-11-30-counter-property-assessments.md) adds lazy source-associated
physical rows and all per-property read/prefix results, without collecting or
reducing them. One property's exclusion cannot hide another's unassigned result;
errors and no-name rows remain visible. Query/pattern controls need not outlive
produced assessment values, while rows require them for lazy replay. Managed
physical/assessment/index retention and union remain 4c, with no new semantic
readiness/coverage claim.

[4c](2026-11-30-admitted-counter-property-union.md) retains the complete physical
inventory, every rectangular property association and canonical governed union
under one aggregate reservation, preserving original descriptor provenance.
Structural/source/index guards and actual capacities are reconciled before
publication. This finishes the planned one-group structural-union mechanism,
not active rule completeness, effective-counter eligibility, record readiness
or semantic coverage/pass; those remain the separately gated slices 5–6.

Slice 5's [approved observation/report contract](2026-11-30-counter-observation-report-contract.md)
separates source-preserving union mathematics (5a) from the later actual
source/scope/rule/basis/effective-operand report (5b). That contract was
independently APPROVED and merged as #204 at 371640bc.
The [first 5a implementation](2026-11-30-counter-union-count-domain.md) exposes
source-preserving count/domain observations. The [second 5a implementation](2026-11-30-counter-union-gaps.md)
adds compact inclusive union intervals with complete neighbour groups. Both are
mathematical views only; the concrete 5b provenance/operand gate still stands. Mathematical agreement alone never
supplies the missing bindings or a pass. #203 does not retain the requested
parent tuple, so it cannot reconstruct
that provenance from positive witnesses, especially on empty input.
The [reviewed fresh scoped-admission contract](2026-11-30-counter-scope-admission-contract.md)
now specifies original document/query borrowing and one enclosing-owner charge
as a prerequisite, independently APPROVED and merged as #207 at 63d0b101. The
[first private transaction slice](2026-11-30-counter-enclosing-admission.md)
prepares enclosing-inline accounting. The [fresh scoped owner](2026-11-30-scoped-counter-union.md)
now retains original document/query inputs and validates all receiving regions by
full framing and raw pointer before commit. This establishes construction origin,
not an effective counter, record qualification, reviewed rule authority or final
report; the remaining bindings are still required before 5b/6 can be completed.
The [reviewed counter operand source contract](2026-11-30-counter-operand-source-contract.md)
was content-APPROVED and merged as #210 at 87cc3682. The [first descriptor slice](2026-11-30-counter-operand-binding.md)
validates explicit complete metadata mappings only. Source selection, retained
inventory and local reads remain next; no Missing/default/Explicit or usable-N
shortcut is provided, and all candidate/record/rule/basis gates stand.

Each slice is a separate independently reviewed PR. The first implementation is
slice 1 only; it does not introduce the later evaluation/report APIs. Source-
alignment proof gaps are raised under ADR-0033 before using them semantically.
No new owner decision is needed for the existing one-pattern ASCII prerequisite.
Later rule activation is still gated on actual reviewed metadata and completed
proofs, not a promise that the plan settles every future alignment/overlap case.

## First slice: explicit positions, fresh proof, no guessed membership

Use existing AsciiIndexPosition, NamePattern and the freshly source-driven ASCII
shape/slot APIs. Query tokens supply identity only; an equal key from another
document never imports its evidence or eligibility. Validate every supplied
position even on empty, BROKEN;, missing-colon and EOF-layout inputs; a later
contradiction must not hide an invalid request. Do not allocate/iterate to a
metadata arity of usize::MAX. Role lists themselves are caller-retained metadata
that still need aggregate accounting.

Only fresh ExactShape yields positioned slots in the first selector; every
other shape preserves its unaligned result. Later prefix proofs must remain
separately justified and never turn that unaligned result into a full tuple.

The descriptor must distinguish syntactic position validity from semantic role
approval. Do not infer parent order, the governed index or treatment of other
positions from "all preceding"/"last numeric token". A cited reviewed rule must
supply those choices. Additional role/overlap restrictions, if needed, must be
stated in that slice's API contract and independently reviewed, not smuggled in
as standard semantics. The first selector handles one explicit pattern only.

- ExactShape: every slot retains its actual position, raw span and readable
  IndexToken or Unusable. A readable matching parent tuple plus readable governed
  identity can supply a scoped structural witness regardless of value validity
  or scalar ambiguity; parent/entry domain findings remain independent.
- A known parent contradiction excludes that requested scope. An unreadable
  parent imposes no restriction and cannot borrow a later token; a matching
  parent tuple with an unusable governed token blocks the scope's readiness.
- WrongShape: only the exact ASCII literal group/path with wrong index arity is
  rule-related unassigned evidence. Preserve it; infer no missing/extra position.
  Proven earlier parent contradictions may still exclude a requested scope.
- LiteralMismatch: unrelated to this member pattern. Different path lengths are
  mismatch (#173), including a partly matching path, never unassigned evidence
  merely because one component matches. Preserve other raw findings.
- NoFramedName: no counter member or counter-rule blocker is fabricated. EOF and
  missing-colon regions retain raw findings; INT-042's separate presence evidence
  does not change this INT-040 gate. Record/cut qualification remains separate.
- NeedsDamageAnalysis: do not silently count, drop, assign an exact literal family,
  infer separator alignment or label all scopes cannot-evaluate. Keep unfinished
  analysis separate, apply available proved exclusions first, and expose no
  semantic counter result until the required counter-specific proof is reviewed.
  Do not import INT-042's wildcard completion as counter relevance/membership.

## Scope uncertainty and evaluation gates

The signed D-1\WP-1-1-x-2 fixture maps parents to (1,1,1,unknown), not
(1,1,1,2); the governed e=2 never supplies missing m. Every evaluated compatible
scope remains partial/cannot-evaluate, even if its observed identities and N
already agree and its mathematical gaps are empty. A readable contradiction
(e.g. occurrence x=2) still excludes it. Keep unassigned evidence at rule level,
apply canonical parent compatibility to actual evaluated scopes, and never
enumerate hypothetical parents. Zero/excess parents remain facts, not unknowns.

Missing, Invalid, Ambiguous or unavailable counters cannot supply usable N.
INT-055 syntax, range/membership and representation checks remain before that
qualification; local Accepted alone is insufficient. Existing Table 9-7 p.9-117
examples MNF\N=9 (range 1–8) and MML\N=0 (range 1–9999) remain Invalid operands,
not successful zero/large mathematical domains. A child's independent usable
count is not suppressed by an unusable/out-of-domain ancestor.

Known errors and uncertainty are independent report dimensions. Do not erase a
proved domain/field failure by replacing all evidence with cannot-evaluate.
Conversely, known errors never certify that partial membership was fully checked.
Record completeness/cut and INT-031/048 access constraints still apply before
semantic use; ambiguity access never chooses among duplicate counter candidates
or cures a cut. Unresolved/ambiguous linked operands or scopes remain blocked;
neither an equal foreign key nor a convenient local raw token bypasses the
effective resolver or basis/link eligibility. No evaluation adapter ships before
its effective-field/binding/record prerequisites are concrete. The initial slices
remain observations only.

A final L3-VAL-005 report must identify the counters-and-indices pass, reviewed
rule/citation and basis, ordered fixed parent tuple, actual counter/default
provenance and every available source witness. Defaults need real reviewed
citations, not fabricated spans. Keep disjoint locations disjoint; do not clear
entry-value, duplicate, presence, link or assembly findings from a correct count.

Counter rewriting or recomputation is out of scope here. Any future recompute
follows [INT-066 owner-signed A](../INTERPRETATIONS.md#int-066) only: an existing,
uniquely identified, well-framed reviewed counter with established applicability,
parent scope and complete member evidence; contiguous distinct 1..k with no
compatible unassigned evidence; and canonical decimal k accepted by that
counter's own cited range. Never write distinct cardinality despite gaps or the
highest index, renumber children, insert counters/members or guess opaque X/private
counts. Unknown evidence, a duplicate target, gaps or an out-of-range result
refuse the rewrite and preserve the original. INT-066's explicit allowance to
replace a malformed old counter VALUE under those independent target/evidence conditions
is separate from successful validation of the old counter in this plan.

## Required independent oracles (planned, not executable evidence)

| Fixture | Required expectation |
| --- | --- |
| Role validation on no-name input | Bad parent/governed positions refuse independent of BROKEN;/layout/empty contents; hostile metadata arity never sizes a collection before source proof. |
| Parent/governed separation | D-1\WP-1-1-x-2 keeps m unknown and e=2; compatible scopes never pass, occurrence 2 is excluded without guessing later alignment. |
| Wrong slots versus different paths | Exact-path bad arity is unassigned; D-1\ID or D-1\MNF-2-3-4 is unrelated to MNF\N, consistent with #173. |
| Physical evidence and value independence | Equal/case/zero-padded/property witnesses keep all ordinals and source spans; empty/high-byte/Invalid values do not remove a readable governed identity. |
| No fabricated fields | Bare EOF names, value-contained code-like bytes and missing-colon regions never become members or exact-family unassigned fields. |
| Unfinished damage | High-byte/separator ambiguity stays unfinished until its counter-specific proof exists; no wildcard member or automatic unrelatedness/absence. |
| Independent mathematics | {1,3} vs 2, {1,3} vs 3, zero/excess and N=0 retain every independent cardinality/domain/gap observation; none alone authorizes pass. |
| Effective count usability | Invalid 9/0 for the cited MNF/MML ranges, duplicate counters and unavailable applicability never become usable N; no greatest-index/default guess. |
| Ancestor independence | Explicit child parent scopes at zero/excess remain evaluated against the child's own usable operand without inferring the ancestor bound. |
| Coverage and record cuts | A compatible unassigned item blocks pass despite matching N; proved prefix exclusions remain effective; cut/incomplete/unavailable record facts never acquire semantic completeness. |
| Budget refusal and retry | Outer/nested/sort-index/peak charges pre-admit; injected allocation/actual-capacity/overflow refusal restores state exactly, preserves earlier owners and supports explicit retry after relief. |
| Rule/property provenance | Multiple real properties of one governed identity count once and retain all actual occurrences; metadata overlap never creates duplicate source items or first-definition wins. |

These are required development oracles, not new test markers or completed L3
statements. The trace remains unchanged. Owner review-document/checkpoint hashes
must not move during this work; no row activation, dependency, core adapter,
CI/CodeQL job rename, publishing or merge is authorized by this plan.
