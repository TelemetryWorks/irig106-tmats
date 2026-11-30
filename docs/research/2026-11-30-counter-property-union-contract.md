# Counter slice 4: proposed property-union request and provenance contract

Status: **request/provenance contract independently APPROVED at #200
944ade94, merged; not a new owner-signed interpretation**. The reviewed
[source-bound plan](2026-11-30-source-bound-counter-plan.md) required this gate
BEFORE implementation. The support restrictions and costs below remain the
reviewed contract. [Slice 4a](2026-11-30-counter-property-set.md) implements only
the borrowed descriptor; [4b](2026-11-30-counter-property-assessments.md) adds
source/property assessments. [4c](2026-11-30-admitted-counter-property-union.md)
adds atomic retained structural union; bound/qualified reports remain later.
API names elsewhere still describe staged responsibilities, not active metadata.

## Authority and source boundary

- [INT-038/039/040](../INTERPRETATIONS.md#int-040), signed and independently
  reviewed: canonical identity; keep every actual occurrence; count each
  governed identity once across declared properties; bad/empty/ambiguous values
  do not erase structural evidence. Exact literal families and explicit index
  positions are required. Unknown parents cannot borrow a governed token.
- [ADR-0022](../adr/0022-registry-source-text-and-reviewed-interpretations.md)
  and [ADR-0026](../adr/0026-counter-scopes-link-namespaces-and-comparison.md):
  a reviewed rule declares the counter, each member property, governed position,
  ordered parent scope and cited exceptions. Syntactically valid metadata alone
  authenticates none of those semantics, source freshness or review.
- 106-24R1 Chapter 9 §9.4.2 p.9-2 and §9.5.1 a pp.9-5–6 give case/index context.
  Table 9-7 p.9-117: NUMBER OF FRAGMENTS `D-x\MNF\N-y-n-m`, WORD POSITION
  `D-x\WP-y-n-m-e`, WORD INTERVAL `D-x\WI-y-n-m-e`. These are the existing
  #86 / [INT-040 development-analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
  WP/WI fixtures, not a newly activated counter rule. Literal `TK1` below is
  from TRACK NUMBER/CHANNEL ID `R-x\TK1-n`, Table 9-4 p.9-48; its digit
  belongs to the literal, never a governed index. The source-cell code for
  MNF\N and WP wraps on the printed page; coordinates, not label truncation,
  retain the whole spelling. All comparison rows remain inactive.
- #196–199 supply one-pattern selections, complete physical evidence, negative
  prefix proofs and budgeted scoped governed-identity groups. They supply no
  cross-property rule, same-record authority, usable N, readiness or pass.

## Proposed first supported metadata domain

A borrowed property-set descriptor explicitly receives ONE literal group, an
ordered logical parent-scope arity, and a nonempty slice of existing
CounterIndexSelection descriptors. It performs no allocation. Each selection
already validates every syntactic parent/governed position against its pattern.
Validate the following independently of document contents:

1. Empty property sets refuse with a typed request error, never empty success.
2. Every property belongs to the explicitly supplied group and has exactly the
   supplied logical parent arity. Do not choose a group, arity or parent meaning
   from the first property. Each property's own ordered positions map the same
   logical tuple to that property's actual source slots; no all-preceding/last-
   index convention. Equal arity does NOT prove semantic role agreement.
3. Require pairwise DISTINCT literal families. A family is the exact group plus
   ordered whole path-literal sequence, compared ASCII-case-insensitively. Path
   length matters. Literal digits remain literal. Occurrence presence and index
   arities are deliberately NOT a way to distinguish families in this initial
   API. Identical metadata, case-only aliases, different role mappings and
   different occurrence/index shapes of the same literal family all refuse,
   with both supplied property ordinals in the typed error. Compare contents,
   not pointers, and perform no first-definition selection/deduplication.

These are proposed API-support restrictions, NOT declarations that a document,
attribute or standard vocabulary is Invalid. The cost is refusing otherwise
potentially usable overlapping/overloaded property sets. For example,
`C-d\CO` and `C-d\CO-n` are real separate rows (106-24R1 Table 9-11 p.9-166),
but a union request containing both is unsupported here; this says nothing
about their normal recognition or any real counter relationship. It is an
illustration of the restriction, not a proposed C-group member rule.

Same-group support deliberately does not establish cross-group membership:
X attachment must never create an original D member (INT-040). No private H/V/X
member grammar, X contiguity policy or undeclared property is inferred. A later
request contract can support more metadata only after its ambiguity/provenance
proof is independently reviewed. Any new standard/recovery choice goes through
ADR-0033 and the owner; no overlap is silently accepted as an implementation fix.

For deterministic request diagnostics, propose validating all per-property group/
parent-arity restrictions in slice order, then family pairs in lexicographic
ordinal order. Constructors have no document and therefore no marker precedence.
At document entry, reuse the existing marker-first, then query-arity guards;
invalid query requests refuse even for empty/layout/no-name text and before debit.
This proposes request-error ordering only, not data-verdict precedence.

## Why this prevents duplicate positives without losing diagnostics

A clean ExactShape can have only ONE group and ONE exact literal path. Pairwise
family distinction therefore gives at most one exact property association for
one actual physical item, regardless of index contents or arity. That proof
uses the #173 exact-literal/path-count rule, not zip alignment or a guessed split.
The implementation must still assert/validate its own association/index counts.

Damaged names and wrong-arity evidence can be relevant/unfinished for multiple
property assessments. Do not choose one assessment, invent one positive per
property, or call one property's exclusion a rule-wide exclusion. In particular,
a WI LiteralMismatch never erases WP's unknown-parent/unassigned evidence.
High bytes that could hide separators remain unfinished per property, with
existing proved prefix exclusions applied where available. INT-042 wildcard
completion and raw EOF names never become counter properties or positives.

Proposed retained representation has distinct concepts:

- **Physical items:** each actual RawItem and document-local ordinal occurs once
  in the source-order inventory, including empty, layout, unrelated, errors,
  malformed and EOF-only regions. This is not a global record/revision ID.
- **Property assessments:** associate that physical position with EACH supplied
  property ordinal and its original selector/prefix results. Several relations
  to one item are multiple assessments, never fabricated physical occurrences.
  A property ordinal identifies the supplied slice position only; it is not a
  registry definition ID, author approval, source citation or rule binding.
- **Positive structural witness index:** references only an assessment whose
  fresh read is Aligned, selected parents are known and canonically match the
  explicit query, and selected governed token is readable. Keep zero and huge
  indices as facts. Source values never select/suppress these witnesses.
  With the family proof, each physical item supplies at most one positive.

Group positives across properties by canonical GOVERNED identity for this one
logical parent tuple, not by property ID, raw spelling or full-name equality.
Sort compact references by cmp_numeric, then original physical position. Keep
EVERY contributing actual occurrence and its property association. Source and
physical inventory are never sorted. Group identity/count remains mathematical
structural observation, never verified rule membership or coverage.

Reordering descriptors must preserve the structural union after remapping
property ordinals to their input descriptors; reordering source changes evidence
order only. Duplicate source items remain separate. Repeated metadata refuses;
it is not repaired into a smaller property set and never creates source copies.

## Admission and observable failure

Keep raw-only/unaligned/error evidence, with complete item/property associations,
in ONE aggregate transaction with its positive reference index. Borrow source,
property metadata and parent-position backing under the SAME aggregate domain;
charge all owned physical/assessment/index CAPACITIES and enclosing control,
including every embedded header once. A borrowed control structure does not
prove source/metadata are free or that the correct ledger/rule was supplied.

Probe actual source regions and the supplied property slice without allocation;
checked-count associations as well as positives. Reserve the whole planned
charge BEFORE any private allocation, then exact-build with first-excess and
final count/association/index-consistency checks. Do not allocate a temporary
Vec per property, collect then reserve, or size any storage from represented
index values. Validate checked Cartesian/count arithmetic on both pointer widths
with tiny injected counts, not huge input. In-place sort adds no heap scratch;
any future change that does allocate scratch must pre-admit that peak too.

Reconcile EVERY actual capacity together before publication. Any allocation,
request/build inconsistency, arithmetic or actual-capacity refusal publishes
nothing, drops ALL private buffers and restores the exact prior ledger/source/
owner state. Drop never refunds; release and retry after relief are caller-
explicit. No buffering, auto-retry, run termination, hidden second source copy
or early retirement of prior-owner credits. The external shared-ledger lock
covers the full operation. No allocator/RSS bound is claimed.

## Planned implementation and independent oracles

First review this contract. Then use small PRs: (4a) allocation-free descriptor
validation/family-disjointness proof; (4b) source-associated physical/property
assessments; (4c) one-reservation retained union/index with actual-capacity and
failure/retry tests. No semantic evaluator ships with those prerequisites.

| Planned fixture | Independent expectation |
| --- | --- |
| Empty, wrong-group or wrong-parent-arity descriptor on empty input | Typed request refusal; no source, allocation or debit required. Every property is checked, including the last; no first-property authority. |
| Same family in separate allocations, lowercase aliases, changed arity/occurrence/roles | Typed overlap refusal naming both ordinals, even when source is empty; neither first/last-definition wins nor source deduplication. |
| Different groups/paths/path lengths and literal digits | Apply the explicit-group restriction first. Within the supported group, whole ordered literal paths distinguish families; `TK1` digits never become indices or a wildcard. No prefix matching. |
| WP/WI union in one fixed tuple | Source below: canonical groups 1:[(1,WP),(2,WI)], 2:[(3,WP),(4,WI),(5,WP),(6,WP)]. Distinct identities=2, ALL six physical property occurrences retained. Counter at ordinal 0 remains an ordinary physical item and supplies no property or usable N. |
| Bad/empty/duplicate values | FF, empty WI and repeated equal WP do not remove a source witness or resolve field ambiguity; findings remain independently inspectable. |
| Unknown WP parent with WI unrelated | WP unassigned evidence remains for its compatible scopes; WI LiteralMismatch cannot make the rule ready or absent. No scope enumeration and no borrowed governed e as parent m. |
| One damaged item, several assessments | One physical ordinal and all per-property unfinished/exclusion relations; no invented positive, no all-scopes cannot-evaluate shortcut, no first-definition assignment. |
| Source and descriptor permutations | Canonical union invariant; complete source witness order follows physical input, property provenance follows the explicit descriptor remapping. |
| Zero/above-u64/10,000-digit indices and parents | Canonical facts retained with no fixed-width conversion or magnitude-sized allocation; domain/ancestor validity remains separate. |
| Budget, all buffer failures and excess associations | Each planned charge component independently necessary before a panicking builder; overflow seams on native/i686; fail each private allocation, each short/excess/duplicate/invalid relation and actual capacity of each buffer. Source/prior pointers and ledger unchanged; explicit relief/retry succeeds, Drop never refunds. |

Literal WP/WI oracle (FF denotes ONE 0xFF byte, not four printable characters):

```text
0 D-1\MNF\N-1-1-1:2;
1 D-1\WP-1-1-1-1:<FF>;
2 D-1\WI-1-1-1-01:0;
3 D-1\WP-1-1-1-2:14;
4 D-1\WI-1-1-1-2:;
5 D-1\WP-1-1-1-2:14;
6 D-1\WP-1-1-1-2:14;
```

The displayed ordinal/space/newline labels are NOT input bytes. Query tuple is
(1,1,1,1); each WP/WI descriptor maps parents to Occurrence, Part0/Index0–2 and
governed to Part0/Index3. No range, WI default, applicability, effective-value
classification or counter usability is asserted by this raw-source fixture.
WP/WI are a union oracle, NOT a certification that they exhaust the real MNF
member-property rule. Activating a rule still requires the complete cited
property/applicability declaration and all existing review/freshness gates.

## Gates that still stand

No default, usable effective counter, linked/record/rule/citation/basis authority,
readiness/coverage, pass or semantic absence is inferred. The descriptor does not
authenticate review, activate any row or replace the future same-record bound
report. All registry rows remain inactive pending the owner's recorded export
plus freshness/interpretation/test gates; comparison/checkpoint hashes stay put.
Counter rewriting is out of scope; any future recompute follows owner-approved
INT-066 A exactly (complete members, contiguous 1..k, no unassigned evidence,
k within the counter's range, original kept on refusal), with all signed unique-
target/applicability/scope/opaque-X-private/refusal conditions preserved. No new
L3 marker, executed planned oracle, requirement completion, dependency, CI-name change,
core adapter, publishing or merge is claimed by this docs-only proposal.
