# Counter operand source binding and local reads

Status: **content independently APPROVED as #210 at 87cc3682, merged**.
After merged #209's [fresh scoped union](2026-11-30-scoped-counter-union.md), the
next milestone is locating actual counter-field candidates in THAT document for
THAT retained parent query, then reading each raw value without choosing a winner.
This is a prerequisite for [#204's bound report](2026-11-30-counter-observation-report-contract.md),
not the effective resolver or a usable-N/semantic-pass API.

## Authority and present boundary

- [ADR-0022](../adr/0022-registry-source-text-and-reviewed-interpretations.md),
  [ADR-0023](../adr/0023-validation-passes-and-effective-values.md) and
  [ADR-0026](../adr/0026-counter-scopes-link-namespaces-and-comparison.md): reviewed
  definitions declare the actual counter and scope; validation consumes effective
  values. A convenient raw number, member count or highest index is not N.
- Signed [INT-035–040](../INTERPRETATIONS.md#int-040): framing before names,
  canonical positional identities, every physical occurrence, explicit roles,
  value-independent members and unknown/unassigned scope facts kept separately.
- [INT-041](../INTERPRETATIONS.md#int-041) and
  [INT-055](../INTERPRETATIONS.md#int-055): unavailable rules do not prove Missing
  or Invalid; leading blanks do not erase independent syntax failures. Decimal
  count values use the RAW one-to-ten-digit kernel, never index projection.
- [INT-039](../INTERPRETATIONS.md#int-039) keeps scalar multiplicity Ambiguous
  even for equal values. No first/last selection, invalid-candidate filtering or
  default substitution. The original candidates and local findings survive.
- 106-24R1 Chapter 9 §9.4.2 p.9-2 and §9.5.1 a pp.9-5–6 provide index/default
  context. Table 9-7 p.9-117 supplies `D-x\MNF\N-y-n-m` (range 1–8),
  `D-x\MML\N-y-n` (range 1–9999) and the existing WP/WI fixtures. This proposes
  no activation or certification of an exhaustive MNF member rule.
- [L3-VIEW-005–010](../L3-REQ.md#effective-value-batch-7-supported-field-states-and-unavailable-reads)
  and L3-VAL-004/005 retain effective-field, unavailable-read and provenance
  obligations. [ADR-0028](../adr/0028-edition-declarations-and-validation-basis.md)
  and [INT-044](../INTERPRETATIONS.md#int-044) still require the actual applied
  edition/basis; no string labelled reviewed supplies it.

#209 retains source/query origin and complete member-property assessments, but
never selects a counter field or binds one raw value to it. NameMatch-based
streaming lookup also allocates captures on existing unbudgeted paths. Do not
silently use that as a budgeted counter resolver or attach a foreign raw token
to a scoped union because its digits happen to agree.

## 1. Explicit complete counter-name binding (metadata only)

Propose a borrowed `CounterOperandBinding` descriptor with:

- An explicit existing NamePattern for the counter NAME, separate from every
  member-property pattern and governed position.
- An explicit logical parent-query arity, checked against the scoped owner's
  actual requested slice when a source scan is requested.
- A borrowed list of `(counter AsciiIndexPosition, logical query index)` pairs.
  Each pair names the exact syntactic counter slot and the exact retained query
  position supplying its canonical identity. Never infer either from a trailing
  index, the governed member slot, the first property or a shared raw spelling.

The supported request domain binds EVERY syntactic index slot of the counter
pattern exactly once. Count the pattern's occurrence plus all part arities with
checked arithmetic; never enumerate up to an arity such as usize::MAX. Validate
only actual metadata slices: each counter position exists, each query index is
in the declared logical arity, no counter position is repeated, and mapping count
equals the complete checked slot count. Declared/distinct positions plus equal
counts prove full binding without allocating a key/capture or hypothetical slots.
A zero-index pattern needs no pairs. It is an API-shape case, not permission to
invent an unindexed counter or private grammar.

Different counter slots MAY explicitly use the same logical query index; logical
query positions MAY be unused. No bijection or semantic role agreement is inferred.
For example, the actual MNF name uses Occurrence -> query[0], Part1/Index0 ->
query[1], Part1/Index1 -> query[2], Part1/Index2 -> query[3] for the existing
WP/WI tuple (x,y,n,m). The two literal parts MNF and N do not become indices.
This is the cited fixture, not a discovery algorithm or full member rule.

Partial/fixed-constant counter bindings outside that domain refuse with typed
request errors; they are not Invalid TMATS or repaired metadata. Their support
cost is explicit: a later contract may support additional binding forms, but
this implementation does not guess missing operands or allocate a default tuple.
NamePattern's existing group/grammar limits remain; no new H/V/X vocabulary,
X attachment membership, wildcard or unknown-group heuristic is introduced.
The counter's explicitly supplied group does not come from the first member.

Proposed deterministic metadata-error order: checked total slot arity; then all
pairs in input order (position existence, then query-index bound); then duplicate
counter-position pairs in lexicographic ordinal order; then total binding count.
This is request diagnostics only, not a standard data-verdict precedence. The
constructor has no document. At source entry, the document marker guard precedes
logical-query-arity validation and both precede even empty/no-name results.

## 2. Fresh all-physical source selection from the scoped owner

Propose `AdmittedScopedCounterUnion::counter_operand_candidates(binding)` as a
borrowed allocation-free traversal of every retained physical item, in original
order with its original ordinal/reference. The source/query inputs come ONLY
from the owner, never an extra caller-supplied tuple or document label. Retain
the original counter descriptor and its explicit mapping for replay/provenance;
that descriptor authenticates no review, applicability, basis or default.

Freshly probe each RawItem with the counter NamePattern and use the reviewed
ASCII slot iterator only after ExactShape. All slots must be readable and equal
by INT-038 identity to their mapped retained query token before the result can
say the NAME is exact. Value bytes never select, repair or suppress a name match.
Keep the original raw value/span and every source slot, including unusable ones;
no source field or full lookup key is fabricated from high bytes, wrong arity,
EOF suffixes, missing-colon regions or code-like value text.

Every physical item has an inspectable result: fresh exact-name evidence, a
proved readable contradiction, unaligned shape evidence or a located request/
projection error. Keep WrongShape, LiteralMismatch, NeedsDamageAnalysis and
NoFramedName distinct, never flatten them into unrelatedness or an empty scan.
Known readable contradictions must not be erased by another unknown slot.
An exact ASCII slot with unreadable bytes stays unresolved unless another
readable mapped slot excludes the target. Never shift later tokens or manufacture
a parent from the governed member index.

These are source/name observations, NOT Missing, Explicit, Defaulted, Invalid,
Ambiguous or a semantic cannot-evaluate outcome. An unaligned/unfinished result
is not a final scope verdict; later composition must use reviewed family/parent
prefix exclusions before claiming that a scope is blocked. Preserve all evidence
needed for those proofs; do not globally block scopes already proved excluded.
Do not import INT-042's wildcard/EOF evidence as a counter member or exact field.

An operand's absence is a separate question from member relevance. Raw-only EOF
never creates a field, but its potential INT-042 presence evidence is retained;
INT-040's rule that unframed names do not create MEMBERS is not permission to
call the COUNTER FIELD missing or apply a default. Zero exact matches is only
zero observed exact names, never an absence/default conclusion. Likewise one
exact accepted candidate never by itself proves a unique usable counter while
other candidate-name analysis/qualification is incomplete.

## 3. Managed retention, then raw local reads (separate code slices)

First implement the descriptor and lazy source proof. A later admission retains
ALL physical results under one reservation BEFORE private exact construction,
with actual slot-capacity/enclosing reconciliation, first-excess/final-count
checks and exact rollback. Borrow the scoped owner and descriptor/backing so
they outlive results; do not copy source/tuple, collect NameMatch captures or
build an uncharged key/index. Inspection remains lazy/borrowed. Source and all
metadata/output controls remain in the SAME aggregate domain; Drop does not
refund, full-owner release/retry stays explicit, and no automatic retry/buffering.

After source proof is reviewed, expose a fresh per-candidate local-value view
using the existing `read_decimal_local` with an explicit DecimalRange, i.e.
DecimalInteger representation selected by metadata. Do not infer representation
from digits or route numeric-enumeration, hexadecimal, binary or float fields
through it. The range object alone is not proof of the correct reviewed field
or edition; correct dispatch/basis remains a required later binding.

Only an EXACT name has a framed value to read; use THAT item’s original value
span in THAT owner’s receiving document. No convenient foreign token, repaired
index digits, value-contained field, absent-value synthesis or default is used.
Each actual exact candidate keeps its own Accepted/Unavailable/Invalid local
result and original raw/canonical pointers, warnings and locations. Read every
candidate independently, including identical/empty/bad repeats, and keep errors
located without silently stopping or publishing a partial singular answer.
Any optional summary counts must be checked and errors withhold that summary.

No selection is made when several exact names exist. Under actual reviewed
SingleEntry cardinality, those occurrences prove INT-039 scalar multiplicity,
regardless of equal or invalid values; a future resolver must retain the
Ambiguous singular outcome and every independent local failure. This stage
introduces no five-state field result or cardinality assumption for unreviewed
metadata. NoExact is not Missing; Accepted is not Explicit or usable N; empty
or damaged present values never become a default. Full effective resolution,
applicability/default/rule/basis and record gates need separate concrete review.

## Independent development oracles (planned before code)

| Fixture | Required independent result |
| --- | --- |
| MNF counter mapping for scoped (1,1,1,1), then (1,1,1,2) | Exact counter names from their own literal original ordinals only; member WP/WI lines never supply N. Equal candidate counts do not mask wrong-tuple/position wiring. |
| Missing/duplicate/undeclared counter position, bad query index or count | Typed data-independent request refusal; all positions checked before data, including empty/no-name source; no implicit last-index or role mapping. |
| Zero slots, repeated query index, unused logical query positions, huge arity | Respect the explicit supported metadata domain; zero-slot is API-shape only. No loop/allocation sized by represented metadata arity or invented private counter. |
| Exact adjacent/nonadjacent duplicate names, case/zero aliases, equal/mixed values | Keep every original physical candidate and full canonical target identity; no first/last/dedup or invalid-candidate filtering. |
| Other parent scope, bad slot plus a readable contradiction | Proved exclusion survives uncertainty; no shifting, value-based match or all-scopes cannot-evaluate label. |
| Wrong slots, high bytes, BROKEN;, EOF counter-looking suffix and value look-alike | All evidence remains inspectable, no fabricated exact field/member or Missing/default result. Later qualified absence must account for retained EOF/damage and source cuts. |
| Exact MNF value 9 against 1–8; MML value 0 against 1–9999 | Local Invalid with original token/warning; never usable N, and ancestor invalidity does not erase the child's own explicit candidates. |
| 02, 014, leading SP, SP+TAB/high byte, signs, empty and eleven digits | Reuse INT-041/055 raw grammar/precedence; retain complete evidence and warnings even on later local failure, no index projection or trimming. |
| Equal-byte foreign sources/keys, empty scopes, moves and metadata permutations | Candidate source/query stays the actual scoped owner, token identity imports no evidence, original references and physical ordinals remain exact. |
| Every managed component/overflow/allocation/short/excess/actual spare capacity | Reserve before allocation, preserve prior source/owner/charge on failure; explicit relief/retry/full release exact on both widths. |
| Large opaque values, tuple/tokens, Debug and replay | Metadata-only bounded formatting, no extra captures/source/index allocation or ledger mutation for borrowing; retained output/backing accounted. |

These are planned tests, not executed evidence or requirement markers. Implement
small independently reviewed slices: metadata descriptor; lazy fresh source
selection; aggregate retained inventory; per-candidate local value reads. A
final resolver/usable-operand adapter is NOT included in those four steps. Any
underivable alignment, candidate-completeness or field-resolution policy must
be raised under ADR-0033 before semantic composition, not hidden in a reducer.

## Gates that stand

The owner’s exported registry review and separate freshness/interpretation/test
gates remain prerequisites for row activation. Do not modify the comparison or
checkpoint hashes. Real reviewed rule identity and complete member declaration,
applied basis per ADR-0028/INT-044, effective/default origin, assembled-record
association and INT-031/034/048 eligibility remain required before counter use.
No cut/empty/padding text is promoted, no Ambiguous counter is selected by a
record ambiguity opt-in, and no known error is erased by another unavailable fact.
No new interpretation, L3 marker, dependency, CI/CodeQL rename or core adapter.

Counter rewriting stays outside this work under all [INT-066 A](../INTERPRETATIONS.md#int-066)
conditions: unique well-framed existing reviewed target, established applicability/
scope and complete members, contiguous distinct 1..k, no compatible unassigned
evidence and k within its cited range. No cardinality-despite-gaps, highest-index,
renumbering/insertion or guessed opaque X/private count. Unknown evidence,
duplicate target, gaps or out-of-range result refuses and preserves the original;
malformed-old-value replacement retains its separately conditioned allowance.

Implementation staging: the [first metadata descriptor slice](2026-11-30-counter-operand-binding.md)
supplies complete explicit mapping validation. The [second source slice](2026-11-30-counter-operand-candidates.md)
adds a lazy fresh all-physical scan from the actual scoped owner (#212 APPROVE
at 571226bf, merged). [Stage 3 managed retention](2026-11-30-admitted-counter-operands.md)
keeps that complete inventory under one enclosing reservation and actual-capacity
reconciliation, with input identities retained even when empty (#213 APPROVE
at f000120c, merged). [Stage 4 local reads](2026-11-30-counter-operand-local.md)
independently apply raw DecimalInteger/range checks only to exact candidates in
their actual document/value span. No actual field/resolver or usable N is claimed;
concrete applicability/default, rule/basis and record binding remain separate.

#214 stage 4 was independently APPROVED at 6a271e69 and merged. The proposed
[next coverage contract](2026-11-30-counter-operand-resolution-contract.md) extends
the existing diagnostic presence proofs to the bound counter target without
allocating a captured key, then keeps full candidate uncertainty alongside
presence/local counts. It requires independent review before code and adds no
effective-field, default, usable-N or record/rule/basis authority.
