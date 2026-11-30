# Source-aligned diagnostic evidence: implementation plan

The next step after the reviewed literal, source-view and parent-compatibility
primitives is producing diagnostic facts from actual names. The important boundary
is alignment: an unreadable parent must not shift a later governed index into its
place. This plan implements existing owner-approved INT-035–042, not a new grammar,
registry activation, owner choice or permission to infer missing data.

## Authority and existing boundaries

- INT-035/036/037 and the accepted #84 analysis: literal framing first, raw-only
  EOF suffixes, source-preserving projection and whole-document marker refusal.
- INT-038/040 and accepted #86 analysis: canonical index strings, distinct entry
  identities, explicit parent/governed positions, and unassigned wrong-arity or
  unreadable-parent evidence. The signed D-1\WP-1-1-x-2 example constrains parents
  to (1,1,1,unknown); its final 2 must never supply the unknown m.
- INT-041/042 and accepted #90 analysis: unavailable interpretation is not absence,
  known errors survive uncertainty, actual presence is distinct from usable values,
  and high-byte/EOF compatibility is diagnostic only.
- 106-24R1 Chapter 9 §9.4.2 p.9-2 and §9.5.1 a pp.9-5–6 supply name/scoping
  context; Table 9-7 p.9-117 supplies the counter examples. The malformed recovery
  choices come from the signed INTs, not claims that the printed tables define them.

NamePattern remains caller-supplied reviewed group/path/arity metadata, separate
from registry discovery and field/edition basis. All registry rows remain inactive.
No source-derived key, field state or scope assignment may be fabricated by a
successful diagnostic operation. Unsupported/private H/V/X grammar is not
invented from this metadata interface. Same-record association and qualification remain
explicit host obligations until their own adapters exist.

## Small implementation slices

| Slice | Concrete change | Limit of the claim |
|---|---|---|
| 1. Complete ASCII shape probe | Inspect actual framed names against one explicit NamePattern. Recognize exact readable group/path literals and declared delimiter/index arity, without requiring each index token to be usable. Retain raw/name spans and classify exact shape, readable literal mismatch, wrong shape/arity, or damage needing further analysis. | No parent assignment, membership or presence. A high byte is not an unrelated-family verdict or an empty success. EOF suffixes stay on their separate evidence path. |
| 2. Aligned index evidence | After exact shape/arity is proved, expose occurrence/path index slots in declared order as raw spans plus readable canonical IndexToken or explicit unusable evidence. Empty/bad slots never compact the tuple; literal digits are never mistaken for indices. | No usable full key from a bad token. No source-position facts from a wrong-arity or separator-damaged name until an independent alignment proof exists. |
| 3. Managed retention and parent guard | If facts are retained, count actual observed slots, reserve aggregate inline/slot/nested capacities before allocation, build privately and reconcile actual capacity. Connect only unambiguously mapped parent slots to #171's guard. | Refusal leaves state/ledger identical, with explicit retry; no hidden unbudgeted Vec. Query identities are not evidence from other records. |
| 4. Unassigned damage and prefix proofs | Retain exact-family wrong-arity evidence at rule level and diagnostic-compatible high-byte/EOF evidence for presence. Preserve provable readable prefix facts; unknown positions impose no restriction. Review each delimiter/parent alignment proof before using it to exclude a scope. | Never guess a suffix alignment, enumerate hypothetical parents, drop known contradictory facts, or treat unavailable analysis as unrelated/absent. A missing proof yields unavailable scoped evaluation, not a fabricated compatibility result. |
| 5. Scoped presence composition | With an available established document/family/parent lookup, an actual exact item proves presence despite bad/empty/duplicate values or incomplete damage coverage. Only the zero-match absence verdict requires enough coverage to exclude compatible unresolved damage/EOF evidence. Preserve candidates and uncertainty; complement only known presence/absence for is-not-specified. | No value usability, default insertion, scalar winner, general Boolean grammar or record-use authorization. |

Each slice remains its own reviewed PR. The plan adds no new owner-approval gate
or interpretation decision. If a source-alignment proof cannot be derived from
the signed rules, raise that specific question under ADR-0033 before relying on it.
The normal independent code-review and intensive-test requirements still apply.

## First slice: source-driven, allocation-free probe

Start with actual terminated RawItem names only. Do not search code-like values,
borrow the next region's colon, or promote an unterminated suffix into a field.
Use the existing whole-document marker guard and INT-036 projection before shape
inspection. Keep internal SP; do not trim individual index/literal pieces to force
shape agreement. Literal comparison is whole-component and ASCII case-insensitive.

The probe must be driven by bytes actually present, not iterate/allocate up to an
untrusted declared arity or numeric index. A hostile metadata arity of usize::MAX
must refuse/mismatch after bounded source inspection. No array indexed by a source
number, build-time registry, new dependency or payload copy is needed.

An exact ASCII shape may contain an unusable index, e.g. x in the signed example:
that proves a slot exists, not its value or scope. Extra/missing hyphens or paths
must not be silently zipped or aligned. A high byte may hide a separator, so the
first slice must return an explicit needs-analysis outcome rather than assume the
visible delimiter split is authoritative. It must not return a scoped absence,
counter pass or exclusion from unsupported analysis.

## Required proof before source positions constrain scopes

The caller's reviewed rule identifies parent positions and the governed position;
matching numeric spelling or a convenient final index is not that rule. Preserve
raw spans, declared positions and original physical ordinals. Known parent facts
are canonical strings even for zero/out-of-domain indices; domain findings and
unusable ancestor counts do not erase them or hide independent child evaluation.

Wrong source arity remains unassigned rule-level evidence. Where a prefix is
provably aligned, preserve it; where a separator/high-byte run prevents proof,
retain unknown positions and the source rather than shift subsequent tokens.
Until that proof is implemented, refuse the scoped verdict instead of pretending
all positions are unknown or excluding a scope by guess. Compatible unassigned
evidence prevents a counter pass even if the known set already equals N.

INT-040 counter relevance requires its EXACT declared literal family and a framed
name; do not import INT-042's damaged-literal wildcard or EOF evidence as counter
members. INT-042 presence has its separately approved diagnostic compatibility.
The shared parent guard does not merge those two evidence policies.

## Planned independent oracles and regression targets

- Literal source/span tables for D-x\WP-y-n-m-e with exact shape, an unusable m,
  an unusable governed e, empty slots, leading-zero/control spellings and extra or
  missing separators. Record the signed example's parents separately from e.
- Multi-part D-x\MNF\N-y-n-m shapes, literal-digit G\106, group/path/case negatives,
  internal SP and code-like values. Use only already reviewed metadata examples;
  source citations stay with each actual fixture.
- High bytes adjacent to or spanning separators and wrong arity with readable
  contradictory prefixes. No guessed parse may turn these into a usable key or
  a false absence/counter success. Test all available-prefix/unknown combinations.
- Actual EOF witnesses T-1\I, T-1\ and T-1\ID:a remain raw-only. Complete I before
  a colon has no unread D. Leading markers block even empty/no-result scans.
- Budget refusal before allocation, actual-capacity reconciliation, unchanged
  prior evidence and retry after relief for any retained representation. Borrowed
  probes/iterators must not allocate or change source/findings/ledger state.
- Presence with exact empty/Invalid/duplicate values remains true; defaulted-only
  data is not physically present. Zero exact matches plus compatible damage stays
  unknown; unrelated families/contradictory readable parents do not block absence.

No requirement or test acceptance is claimed by this plan. Existing tested counts
and requirements are unchanged. #157's storage answer and all registry human-review
activation gates remain held; no core/types dependency is added here.

Slice 1's first implementation is recorded separately in
[the complete-ASCII shape probe note](2026-11-29-ascii-name-shape-probe.md).
Its results are source observations only; slice 2 supplies source slots below,
while scoped prefix proofs and presence/counter outcomes remain later slices.

Slice 2's implementation is recorded in
[the aligned ASCII index-slot note](2026-11-29-aligned-ascii-index-slots.md).
Its borrowed slots preserve unusable positions after fresh exact shape proof.
Parent roles/managed retention, prefix proofs and scoped outcomes remain later
slices; wrong-arity/high-byte names expose no aligned source positions here.

Slice 3's implementation is recorded in
[the managed aligned evidence note](2026-11-29-admitted-ascii-indices.md).
It admits ONE actual physical item's slots, preserving its RawItem/ordinal;
there is no hidden whole-reader collection. Explicit caller-reviewed syntactic
parent selection validates all positions and reuses the canonical guard, without
inferring semantic roles or record association. Actual slot capacity plus owner
inline is charged atomically; all token storage is embedded/borrowed. Scoped
prefix proofs, unassigned evidence retention and presence remain slices 4/5.

Slice 4 is being split into small reviewed proof steps. The FIRST (4a) is
[the closed occurrence-prefix proof](2026-11-29-diagnostic-occurrence-prefix.md).
An actual clean group/index header ending at '\' proves the occurrence before
later damage/arity/EOF analysis. Contradictory group/occurrence excludes that
scope immediately. NoContradiction is an unfinished necessary constraint, NEVER
a final cannot-evaluate/compatible scoped outcome. This preserves #172's review
note: an interim refusal cannot override a proven readable-prefix exclusion.
It adds no owned retained representation; per-path parent proofs, managed
unassigned rule-level retention and full diagnostic family compatibility remain
slice-4 work before slice-5 composition. Counter relevance still requires the
separate exact literal-family/framed-name gate, with EOF/high-byte compatibility
kept out of membership.

Slice 4b supplies [completed-component parent proofs and standalone managed raw
retention](2026-11-30-diagnostic-parent-prefix.md). Only an uninterrupted exact
literal/arity/end prefix proves positions. Earlier facts survive later failed
analysis; no suffix is resynchronised after damage/wrong arity. A fixed-inline
owner retains one actual raw item/ordinal without a pattern, heap or source copy.
Retention is NOT family relevance, and NoContradiction is NOT a scoped verdict.
Remaining slice-4 work is full diagnostic literal-family compatibility,
partial-component/separator-hiding proofs and rule-engine aggregate discovery.
Counter and presence relevance stay separate; #157/activation holds are unchanged.

Slice 4c supplies [necessary literal-family constraints](2026-11-30-diagnostic-family-constraints.md),
not full compatibility. Readable contradictions and impossible actual path counts
exclude; high bytes stop later literal alignment, including when inside indices.
Complete ASCII versus open EOF/hidden-path bounds stay distinct. NoContradiction
remains unfinished analysis, never a final scoped cannot-evaluate/compatibility
verdict. Combine earlier proven parent exclusions before readiness decisions.
The #177 no-name request fixture now pins data-independent validation after the
encoding guard. Full separator-hiding/partial-component analysis and aggregate
rule discovery remain pending before slice-5 presence; all activation holds stand.

Slice 5a adds [scoped per-item evidence and safe completion witnesses](2026-11-30-diagnostic-presence-evidence.md),
not the document reducer. Exact framed canonical names prove physical presence;
fully aligned ASCII unusable slots provide known compatible damage when no
readable position contradicts. Otherwise family/prefix exclusions decide first.
A restricted existential witness completes only literals with alphanumeric bytes
and keeps every readable index equal to the fully bound key, never assuming a
unique separator split. Failure stays AnalysisRequired, not incompatibility or
automatic cannot-evaluate. Raw-only EOF never becomes Exact. Full alternate
separator/partial-component analysis remains unfinished. The NEXT reviewed slice
must reduce across all original items, preserve every candidate/finding, let any
exact item prove presence and withhold absence without coverage. No per-item
NoDiagnosticName/AnalysisRequired outcome authorizes a false condition/default.

Slice 5b now supplies [document-wide diagnostic reduction](2026-11-30-document-presence-reduction.md)
over one caller-supplied available text/full-key scope. It reuses #179's evidence,
retains access to EVERY original item/result, scans to exhaustion and counts all
duplicates without value filtering. Any exact match wins; with zero exact matches,
a confirmed blocker yields CannotEvaluate, otherwise unfinished analysis stays
AnalysisRequired, otherwise reviewed exclusions/layout coverage allow Absent.
Substantive unframed NoDiagnosticName is unfinished, not silently discarded.
Known-only negation complements Present/Absent and preserves both unknown states.
Operational/count errors withhold complete reports. No allocation or record/
linked-scope/registry authorization is introduced. Full alternate-split/partial-
component analysis and the existing activation/release holds remain pending.

The next composing step adds [record-gated predicates](2026-11-30-qualified-presence.md)
over the diagnostic scan. Completeness, ambiguity and retained-cut facts are
explicit host input for this record/revision, not classifier output invented by
the query. All semantic answers are withheld before this gate; cuts, empty and
padding-only text cannot acquire a semantic false from diagnostic Absent. The
INT-031 exception is labelled and per query, ambiguity-only and never cut-text
permission. Raw diagnostic booleans now have diagnostic-prefixed names. Record
classification, scope/basis binding, registry discovery and other holds remain.
