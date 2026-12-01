# Counter operand candidate coverage and the effective-resolution gate

Status: **independently APPROVED as #215 at 2fdec3b3, merged**.
This follows [#210's source contract](2026-11-30-counter-operand-source-contract.md),
whose four stages are merged: #211 binding, #212 fresh scan, #213 managed
retention and #214 independent raw local reads. #214 was APPROVED at 6a271e69.
The next milestone is source-bound **diagnostic candidate coverage**, not a
five-state effective resolver, usable N, semantic counter report or row activation.
Names below describe responsibilities, not a fixed public Rust representation.

## Authority and the specific gap

- [ADR-0022](../adr/0022-registry-source-text-and-reviewed-interpretations.md),
  [ADR-0023](../adr/0023-validation-passes-and-effective-values.md) and
  [ADR-0026](../adr/0026-counter-scopes-link-namespaces-and-comparison.md): actual
  reviewed field/member rules, effective values, declared scopes and condition
  visibility are prerequisites for counter validation, not consequences of digits.
- [INT-035–040](../INTERPRETATIONS.md#int-040): original framing and canonical
  positional identities, all duplicates and unknown scope evidence retained.
  Counter MEMBER relevance remains exact-literal/framed only; presence damage
  evidence never creates a member, parsed key or repaired field.
- [INT-041](../INTERPRETATIONS.md#int-041), [INT-042](../INTERPRETATIONS.md#int-042)
  and [INT-055](../INTERPRETATIONS.md#int-055): unavailable interpretation never
  proves Missing/Invalid; presence is distinct from usable singular value;
  raw decimal spelling, leading-blank/failure precedence and warnings stand.
- 106-24R1 Chapter 9 §9.4.2 p.9-2 and §9.5.1 a pp.9-5–6 supply index/default
  context. Table 9-7 p.9-117 supplies the reviewed MNF/MML and WP/WI fixtures:
  `D-x\MNF\N-y-n-m` range 1–8; `D-x\MML\N-y-n` range 1–9999. No complete
  counter/member rule or default is certified by these fixtures.
- [L3-VIEW-005–011](../L3-REQ.md#effective-value-batch-7-supported-field-states-and-unavailable-reads),
  [#204](2026-11-30-counter-observation-report-contract.md) and
  [#207](2026-11-30-counter-scope-admission-contract.md) require original
  source/query origin plus real rule, applied-basis, effective-operand and record
  construction before a semantic report. [ADR-0028](../adr/0028-edition-declarations-and-validation-basis.md)
  / [INT-044](../INTERPRETATIONS.md#int-044) keep declarations and applied basis separate.

#214 gives each exact name its own local result. It deliberately says nothing
about whether another unfinished name could name the same counter. INT-042 lets
one exact occurrence prove diagnostic presence despite additional damage; that
is NOT proof that a scalar counter has exactly one candidate. Conversely zero
exact names is NOT absence, Missing or permission to default. The existing
#179–181 presence path takes a NameMatch full key. Constructing that through the
old unbudgeted capture path would add hidden heap/tuple work to these APIs.

## 1. Private fully bound target adapter, with no captured key

Use the actual scoped owner and its complete CounterOperandBinding to provide
expected IndexTokens by **exact AsciiIndexPosition**, via each pair's declared
query_index into the original retained query. Repeated/unused query positions
and non-identity mapping order keep #211/#212 semantics. Never use the pair's
ordinal as query_index, flatten tokens, infer a trailing parent, or reconstruct
scope from positive members. Keep the original binding/query/doc references,
including empty scans. Marker then actual logical-query-arity guards precede
all data/no-name outcomes and before any debit.

Factor a private borrowed expected-position lookup/iterator as needed so the
reviewed presence machinery can read either its existing NameMatch target or
this complete bound target. No public custom target/reader or from_parts proof
factory. No key rendering, temporary document, NameMatch capture, second token
array, sort, partial/constant binding support or metadata-magnitude loops.
Iteration follows actual supplied metadata/source slots. Lookups may scan the
actual binding list; state the cost without a throughput claim.

Preserve the existing public NameMatch-based requests, marker/request ordering,
evidence and error behavior exactly. Tests/mutants must run the existing #177–181
suites AND new bound-target suites without cargo test-name filters hiding either.
The adapter alone supplies no new presence answer, review authority or field state.
Counter group/path come from the counter binding, never the first member
property. Zero/excess/>u64 query identities remain canonical facts, not unknowns
or a reason to narrow/filter a structural query; domain findings stay separate.

## 2. Fresh per-physical counter-field presence evidence

For each original candidate, expose borrowed diagnostic evidence for THAT fully
bound counter field. Keep original ordinal/header/document/query/binding and
#212/#214 name/local evidence accessible. A failed/error/unrelated item never
filters another physical item. Use the reviewed #179 proof classes and rules:

- Exact only for terminated framed ASCII names with the entire literal path,
  exact syntactic arity and all canonical indices readable/equal. Values do
  not affect presence and cannot remove a duplicate occurrence. EOF never Exact.
- Apply independently proved family and completed-prefix index exclusions
  before unfinished/witness status. A later damaged separator cannot invalidate
  an earlier anchored readable contradiction. Unusable positions impose no
  restriction; never shift or resume alignment after an inexact component.
- CompatibleIndexDamage and CompatibleNameCompletion remain relevance witnesses
  only. Reuse the reviewed zero-or-more high-byte literal/EOF completion kernel;
  no arbitrary gaps or implicit unread tail for a Complete literal. A failed
  chosen witness stays AnalysisRequired, never exclusion/absence.
- Separator-hiding high bytes keep unfinished alignment unless an independent
  proof excludes the target. Do not guess a split, enumerate possible parents,
  or declare every scope cannot-evaluate when a readable prefix excludes one.
- NoDiagnosticName remains distinct. Missing-colon/raw-only substantive material
  is not silently unrelated. The existing conservative unfinished-analysis
  treatment is retained; this slice invents no recovery rule for it.

These are COUNTER-FIELD presence diagnostics. They do not change INT-040's exact
family/framed eligibility for counter MEMBERS or add anything to the union's
positive index. Wrong path lengths stay unrelated for membership per #173;
wrong slot arity in the exact family stays rule-level unassigned evidence.

For the new adapter's aligned name contradictions, retain #212's first-mapping
witness; for independent prefix checks visit actual binding pairs in their
supplied order. This is diagnostic witness selection only. Multiple valid
exclusions may yield a different first witness from the legacy key's syntactic
order; legacy behavior remains unchanged, and both must name a proved position.
Do not change legacy ordering to make the two traversals look identical.

## 3. Complete diagnostic reduction on one retained inventory

Propose a borrowed summary/query on ONE AdmittedCounterOperandCandidates,
retaining the actual inventory reference, binding/tuple/document provenance and
supplied DecimalRange even for empty/no-exact results. Rescan its complete
immutable entries; no second inventory or retained local-result array. A lazy
per-item view can expose both presence evidence and independent local result.
No public summary constructor/default/adoption or externally supplied counts.

Keep separately inspectable checked counts of physical entries, exact names,
compatible damage, unfinished analysis, proven exclusions and layout. Exact
names also retain independent local Accepted, Unavailable and Invalid counts;
all original per-candidate results/findings remain replayable. A local/refusal
error stays located in the item view and withholds the ENTIRE successful summary.
An Exact presence proof and the candidate's #212 exact-name/#214 local-read gate
must agree on the same binding/positions; an internal mismatch is a typed refusal,
never a selected value or dropped candidate. No early exit after Exact, a second
Exact or a bad value. Counter updates must be
atomic and checked; no partial success after count overflow or another error.

The diagnostic presence reduction is the reviewed #180 rule: any Exact gives
Present; otherwise a confirmed compatible witness gives CannotEvaluate;
otherwise unfinished analysis gives AnalysisRequired; Absent only after a full
successful scan of proved exclusions/layout. Only the actual terminator may be
removed for layout classification; use exactly INT-035 SP/00–1F/7F, never high
bytes. Substantive NoDiagnosticName remains unfinished analysis. No defaults,
semantic booleans, field states or record completeness are inferred.

**Keep candidate coverage separate from that presence status.** Retain the
compatible/analysis counts even when presence is Present. One exact name with
remaining compatible or unfinished evidence does not establish uniqueness.
“No remaining unexcluded name evidence in this supplied input” is only a bounded
coverage observation, never proof of complete record/session/rule coverage.
Two exact names are two physical occurrences regardless of values; report the
count without assuming reviewed SingleEntry or choosing either. Once actual
reviewed SingleEntry is bound, INT-039 requires Ambiguous despite equal/invalid
values or missing value rules; this plan does not introduce that field resolver.

NoExact remains zero observed exact names. Diagnostic Absent alone never becomes
Missing/default or a plain false semantic accessor. A semantic absence/presence
answer still needs established scope and INT-034 Complete, uncut terminated
substantive record plus INT-048 NonAmbiguous (or explicit INT-031 labelled
ambiguity opt-in, never for cut text).
An unavailable field interpretation basis or unresolved required scope/link does
not become an absence proof; default-only uncertainty keeps the distinct
Missing-reason contract in section 4. The existing #181 host gate does not supply
the missing authenticated assembled record/revision binding for a counter operand, and an ambiguity opt-in never
selects a duplicate counter value. Empty/padding/cut text is never promoted.

Borrowing/inspection allocate nothing and do not change the ledger. All retained
summary/view controls, original inventory/scope, source and metadata stay in the
same aggregate managed domain; borrowing does not make backing free. If retained
storage is later introduced, first review one checked reservation covering full
enclosing controls/capacities and temporary peaks before private construction,
actual-capacity reconciliation, atomic rollback, no Drop refund and explicit retry.

## 4. Effective-resolution integration remains a separate contract

Do not add a five-state enum with a caller boolean to bridge these prerequisites.
A follow-on construction path must actually bind: reviewed field/cardinality/
range/default/condition metadata and source-text freshness; applied rules edition
and override/declared/fallback origin per ADR-0028/INT-044; actual source/record
revision and complete counter query; local validity dependencies; and qualified
candidate/absence evidence. No string labelled reviewed, bare same_record flag,
foreign equal token or reconstructed tuple supplies those facts.

Keep the INT-041 distinctions: a present locally supported value can be Explicit
with an independent applicability finding (false Allowed-when never erases the
candidate). A condition NEEDED for local validity that is unavailable blocks that
resolution. No available rule/basis does not prove Invalid. Known multiplicity
and independently proved failures are never erased by another unknown operand.
Only actually absent supported fields enter default/Missing handling; defaults
need exact reviewed field/prose origin and established applicability, and unknown
applicability is not false. Record eligibility and permission to consume a
locally explicit operand in a counter pass remain separate from local field state.
A child's explicit scope/read is independent of an unusable ancestor counter;
zero/excess parent identities stay facts, never replaced by unknowns or guessed
from the governed member index.

Registry rows remain inactive until the owner's exported 733-card review with
hashes is recorded and separate freshness/interpretation/test gates pass. This
plan neither adopts inactive rows nor invents a fake “active reviewed rule”
constructor. Implement unblocked diagnostic slices first. Any underivable
alignment/field/default/basis policy goes through ADR-0033, not a hidden reducer.

## Planned independent oracles and slices

| Fixture | Required result |
| --- | --- |
| MNF target query (1,1,1,2), mappings [m→3,x→0,y→1,n→2], unused/repeated query positions | Expected index selected by declared position/query_index; permuting mappings preserves truth/category, deterministic first witnesses follow the documented adapter order. |
| One exact 02 plus related malformed ASCII index or compatible literal damage | Diagnostic Present; exact count one, local Accepted with warning; unresolved candidate coverage remains, never unique usable N. |
| Two adjacent/nonadjacent exact copies, equal 02 or mixed empty/9/opaque values | Every physical occurrence retained, exact count two, all local results visible; no winner or validity filter; future reviewed SingleEntry must stay Ambiguous. |
| No exact; `D-1\MNF\N-1-1-x:2;` versus query m=2 | Compatible index damage blocks false; governed/member token never supplies the bad position. |
| Same tail damage with completed occurrence 2 versus query x=1 | Readable occurrence exclusion decides first; no all-scopes unknown verdict. |
| `D-1\MN<FF>\N-1-1-2:2;` | Same reviewed separator-free completion witness as legacy target; never exact field/member. |
| High byte may hide a separator; no independent exclusion | AnalysisRequired, never a guessed key, unrelatedness, Absent or pass. |
| EOF `D-1\MNF\N-1-1-2:2` | Raw-only diagnostic name, never Exact; retains unfinished/compatible evidence so zero exact does not default. |
| `BROKEN;`, empty, layout-only and <FF> bodies | Substantive no-name evidence unfinished; layout exact per #180. Empty/layout diagnostic Absent is not qualified absence, Complete or usable default. |
| One exact Invalid/Unavailable, all other names proved excluded | Complete bounded name evidence but local failure/unavailability stays; no usable N or default. |
| Exact alongside a late typed name/local error; MAX summary counts | Full summary withheld despite the earlier Exact; item error remains located, overflow updates atomically. |
| Equivalent legacy key and bound target, canonical 01/1, controls, >u64 indices, zero-slot API shapes | Same proof classes; first exclusion may differ only as documented. Legacy refusal/order unchanged; no index narrowing/capture allocation. |
| Equal bytes from another doc/record; empty inventory; moves/replay | Actual inventory/document/query identity retained, no content/sentinel equality as provenance; summaries borrow original backing. |
| Cut, retained leading loss, empty/padding, Ambiguous/unavailable record facts | No new semantic accessor. Any later qualified answer stays cannot-evaluate except the existing explicitly permitted, labelled, complete/uncut ambiguity case; duplicate counter selection still forbidden. |

These are planned oracles, not executed tests/markers. Implement each in an
independently reviewed PR: (1) private target adapter/shared-proof factoring,
(2) bound per-item field-presence view, (3) complete diagnostic coverage/local
summary. If factoring is too large, split its internal migrations with both old
and new regression suites; do not ship a half-implemented semantic resolver.
Only after a new concrete integration contract is reviewed proceed to effective
resolution/usable N. No L3 acceptance claim follows from this plan.

Counter rewriting remains out of scope under owner-approved INT-066 A: uniquely
identified well-framed existing reviewed target; established applicability/scope
and complete members; contiguous distinct 1..k, no compatible unassigned evidence,
k accepted by the counter's own cited range. Never distinct count despite gaps,
highest index, renumbering/insertion or guessed opaque X/private counts. Unknown
evidence, duplicate target, gaps or out-of-range result refuse and preserve the
original; malformed-old-value replacement keeps its separately conditioned allowance.
No dependency, CI/CodeQL job rename, core adapter, publication or merge is proposed.

## Plan validation (documentation only)

No crate/app/script/manifest/workflow/registry artifacts changed. Relative Markdown
file links, cited local anchors, diff whitespace and existing trace freshness
checked; requirements remain 28/487 with no new markers. Existing MSRV 1.85 full
workspace/all-features baseline: 600 passed, including four lifetime doctests.
That validates the unchanged baseline only; the table above is future work,
not executed evidence for this proposed contract. Independent review precedes
implementation, and each implementation slice needs its own tests/mutants.

Implementation staging: [slice 1 private target factoring](2026-11-30-borrowed-presence-target.md)
uses the bound adapter in the existing source scan and factors the legacy
completion witness without adding a public bound presence answer (#216 APPROVE
at a384a5f0, merged). [Slice 2 per-item exposure](2026-11-30-counter-operand-presence-items.md)
uses the position-based aligned read for reordered bindings and the shared
unaligned tail (#217 APPROVE at 85763c31, merged). [Slice 3 diagnostic summary](2026-11-30-counter-operand-summary.md)
retains the actual inventory/range and complete presence/local counts, without
promoting presence to uniqueness or a usable N. Effective operand and actual
record/rule/basis construction remain a separately reviewed follow-on contract.

Follow-on proposal after #218 APPROVE at 6ecaac35 (merged):
[actual record-gated operand construction](2026-12-01-counter-usable-operand-contract.md).
It separates real fragment/source and record producers from checked definition/
basis selection, then effective resolution and private consumption. This new
proposal needs its own independent review; the diagnostic contract grants no
semantic authority and does not clear registry or adapter/publication gates.
