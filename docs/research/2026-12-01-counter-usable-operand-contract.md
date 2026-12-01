# From diagnostic counter candidates to a record-gated operand

Status: **independently APPROVED as #219 at dc0afb99, merged**.
Each storage/implementation slice still needs its own review. #218 was APPROVED at 6ecaac35 and is merged. Its complete
diagnostic summary finishes [#215's three slices](2026-11-30-counter-operand-resolution-contract.md),
not effective resolution. This proposal supplies a dependency order and concrete
producer/consumer boundaries; it activates no registry row or public usable N.
Names below describe responsibilities, not fixed Rust API spellings.

## Authority and implementation limits

Use [ADR-0022](../adr/0022-registry-source-text-and-reviewed-interpretations.md),
[ADR-0023](../adr/0023-validation-passes-and-effective-values.md),
[ADR-0026](../adr/0026-counter-scopes-link-namespaces-and-comparison.md),
[ADR-0028](../adr/0028-edition-declarations-and-validation-basis.md) and signed
[INT-031/034](../INTERPRETATIONS.md#int-034),
[INT-039–042](../INTERPRETATIONS.md#int-041),
[INT-044](../INTERPRETATIONS.md#int-044),
[INT-048](../INTERPRETATIONS.md#int-048),
[INT-055](../INTERPRETATIONS.md#int-055) and
[INT-062](../INTERPRETATIONS.md#int-062).
No rule, recovery policy or field meaning is newly approved by this proposal.

Source bearings already reviewed in the linked analyses: 106-24R1 Chapter 9
§9.4.2 p.9-2 (physical attributes), §9.5.1 a pp.9-5–6 (usage/defaults and
indices), Table 9-7 p.9-117 (MNF/MML fixture ranges); Chapter 11 §11.2.1.1 f
p.11-8 and §11.2.7.2 pp.11-50–51 (packet continuity/setup segmentation).
The recovery and consumption decisions come from the signed INTs, not an
inferred promise in these printed passages. The
[assembly analysis](2026-11-28-assembly-governing-development-analysis.md) and
[effective/presence analysis](2026-11-28-effective-presence-basis-development-analysis.md)
retain the source evidence; ADR-0036 setup copy A supersedes the assembly
analysis's historical borrowed-retention description.

The present code has neither an authenticated assembled-record producer nor an
active reviewed field registry. SetupStream retains host-supplied scalar
observations; OwnedSetupSequence is caller-selected ownership order. Neither
alone authenticates a record. PresenceRecordEvidence is explicitly host facts,
not assembler proof. #209 binds an actual document/query, not record eligibility.
#218's supplied DecimalRange is mathematical metadata, not a reviewed rule.
Do not relabel any of those as the missing producer.

## 1. Produce the actual immutable record revision before binding a counter

The record producer must own the text/provenance sequence it actually assembled,
and retain the join, source-availability and closure evidence that produced its
classification. It must derive classification from that history under
INT-011/034/045/048, including damaged A, rather than accept a caller's Complete
enum or a same_record flag. Core admission/trust evidence remains core-owned;
opaque origin keys, source geometry and readable-looking bytes cannot substitute
for the reviewed PacketFacts/PacketInfo adapter. Its real integration remains
dependent on the shared-types/publication and core API gates.

Build framing against that actual immutable text revision. The parser handoff
must read the existing owned fragments with correct assembled offsets and
original packet mappings, including a name/value split across fragments. Never
coalesce a second full setup-text copy merely to call the contiguous document
API. A fragment-aware handoff needs its own reviewed source/storage contract and
tests before migration of counter scans. Existing contiguous diagnostic APIs
remain unchanged. A standalone file needs its own reviewed input/closure
construction path; it cannot pretend to be a packet-assembled record.

Retain the actual record revision and its actual framed-source view together.
Every later scoped union, candidate inventory and effective result must borrow
that view through the record's construction path. Reuse #209's fresh framing,
span and raw-source identity validation wherever contiguous source is used;
for fragment-backed source, establish equivalent per-piece origin checks before
publishing its framing view. Byte equality, a digest, an empty Vec pointer or an
externally supplied revision number never establishes identity. Moving the owner
must not depend on a stable stack address. An explicit edit creates a new revision
and requires reassessment; no old basis, eligibility or operand transfers by
equal bytes. Open/versioned provisional snapshots retain their own invalidation
contract and cannot silently become final records or govern data.

INT-034 closure is independently necessary: actual EOF and same-channel follower
evidence have their labelled meanings; pause, budget refusal and other-channel
traffic never fabricate EOF. INT-045 phase seals, cuts, missing source and
INT-048 ambiguity retain their existing separate facets. A semicolon is only a
text boundary. Leading loss, empty/padding-only text and substantive EOF tails
cannot be upgraded by a host assertion. Checksum failure alone does not invent
a cut or a new integrity quarantine (INT-051).

## 2. Admit executable definitions and select the applied basis

The definition producer is the checked-in generated registry built from extracted
source and executable interpretations, not CounterOperandBinding::new or a
user-supplied range. Its activation gate verifies the owner's exported comparison
of the **733-card (731-row)** document preserved at
[registry/comparison/comparison.html](../../registry/comparison/comparison.html),
HTML SHA-256 `f9cd00854b27a7e85352cf6c91de382b63786dca759f56a1946389bafc2cda2c`,
and source/row/sheet/manifest/export hash bindings, source freshness,
ADR-0033 sign-off/independent review and executable verification. Hashes establish
freshness, not semantic correctness. All present rows remain inactive until those
gates pass. The
[registry plan](2026-11-29-reviewed-name-registry-plan.md) governs that work.
No test-only constructor, handwritten active row, arbitrary reviewed string or
override flag may supply production authority while the gate is pending.

A checked definition identifies the exact counter name, SingleEntry cardinality,
complete positional binding, decimal representation, cited local range,
conditions and default origin or reviewed absence of a default. A member rule
separately names its properties and roles; the WP/WI fixtures are not themselves
certification of an MNF member rule. Rule/field scope agreement must come from
that reviewed metadata, not the first property or the observed positive members.
Unsupported definitions/representations stay unavailable, never data Invalid.

The basis producer reads the actual revision's G\\106 candidates and eligible
recording-format evidence through the reviewed declaration rules, retaining every
occurrence. It takes an explicit edition override only as ADR-0028's selection
input, not permission to activate rows. Duplicate G\\106 stays Ambiguous with
the INT-044 fallback reason; an unusable override refuses rather than silently
falling back. Keep declared edition, intended selection and actually available
registry vocabulary separate. INT-017/062's baseline-availability limitation
must stay visible; never claim historical rules were executed when only the
106-24R1 baseline is available. Fallback does not cure record ambiguity.

Bind the selected definition and actual basis to the same record revision before
any semantic read. A new revision, changed source hash or different definition
generation requires a new binding; a foreign equal-content basis refuses. Do
not implement a public constructor accepting an edition plus arbitrary rule
pointer as proof that selection or review happened. Overlay definitions retain
ADR-0022's provenance obligations and need their own reviewed construction path.

## 3. Resolve the supported local field without choosing a duplicate

The resolver takes the bound revision/definition/basis and the exact retained
query, then obtains the complete candidate evidence from that source. Derive
the name binding and DecimalRange from the bound definition, not another caller
argument. #218's summary is reusable evidence only when those actual inputs
agree; otherwise obtain a fresh diagnostic read. Do not trust external counts.

Keep every candidate and independently established finding. Under reviewed
SingleEntry, two or more exact names prove Ambiguous regardless of equal, empty,
bad or opaque values. Never filter invalid values to manufacture uniqueness.
One exact name plus compatible or unfinished name evidence does not establish
a unique usable operand. Zero exact requires the complete absence proof before
entering default/Missing handling. Missing rule or unresolved scope cannot
become Missing, a false predicate or a default.

For a unique supported present candidate, reuse its INT-055 raw local result
and warning locations. Accepted alone is not Explicit until required local
validity dependencies have been evaluated. Unknown dependencies block the
unproved result; independently proved Invalid and reviewed multiplicity remain
visible. A false Allowed-when may produce Explicit plus an applicability finding
under INT-041; never turn it into absence. Applicability and permission to consume
that local value in this counter rule remain separately evaluated obligations.
Do not invent a universal policy that every applicability finding either blocks
or permits all consumers: follow the actual reviewed rule, and raise any missing
composition under ADR-0033.

Only a supported actually absent field may be Defaulted from an applicable
reviewed field/prose default with its exact citation. Without a verified
applicable default, keep INT-041's Missing reason and condition uncertainty;
unknown default applicability is not false. Present Invalid or Unavailable never
defaults. Preserve basis and findings on every outcome. No generic sixth field
state or public proof constructor is selected here; blocked reads wrap the five
supported states as INT-041 requires.

## 4. Issue usable N only through the record/rule consumption gate

The consuming counter rule must refer to the SAME revision, complete parent
query, applied basis and definition binding as the resolved operand and member
union. Validate actual origin even for empty/no-positive unions. A raw token,
equal digits, tuple reconstructed from positives, arbitrary record ID or a bool
cannot supply this relationship. Child evaluation remains independent of an
unusable ancestor; zero/excess query identities remain facts.

Only a supported singular Explicit or verified Defaulted decimal operand can
reach this gate, after the required rule/scope/applicability obligations are
established. Require INT-034 Complete, no retained cut, terminated substantive
text and INT-048 NonAmbiguous, or the explicit per-query labelled INT-031
ambiguity exception where allowed. That exception never picks one of duplicate
counter values or overrides a cut, incomplete or unavailable record. Derive the
record facts from section 1; the existing host-qualified presence result cannot
replace them. Unknown eligibility yields cannot-evaluate, not a semantic false.

The successful operand retains its value origin (original candidate/value span
or cited default), record revision, query, definition and applied basis. Private
construction only at this gate; no Default, from_parts, retagging, public success
enum payload constructor or conversion from RawDecimalToken. The rule-bound
consumer borrows it with the matching member evidence. A usable N still does
not prove counter pass: distinct cardinality, positive domain, compact gaps and
all compatible unassigned/unfinished member evidence remain independent checks.

## Reviewed slices, dependencies and decisive oracles

| Slice | Deliverable and acceptance oracle | Dependency |
| --- | --- | --- |
| A | Concrete fragment-backed framing/source contract, then implementation: every split of names, raw decimal values, controls and layout produces the same spans/results as independent contiguous fixtures; packet mappings remain exact; no second full text copy. | Separate design review before changing parser storage. |
| B | Actual record/revision producer and closure classification: foreign equal bytes and reassigned framing refuse; EOF/follower/seal evidence retained; cut, empty/padding, leading loss, unavailable source and open snapshot cannot become eligible. | Reviewed assembler/phase/source contract and actual adapter evidence; publication gates unchanged. |
| C | Registry readiness plus bound basis selection: stale hash or absent exported comparison never yields active metadata; duplicate G\\106 uses labelled ambiguous fallback without curing record ambiguity; unusable override refuses; baseline limitation is explicit. | Owner review plus separate interpretation/freshness/test gates; approved declaration/basis implementation. |
| D | Effective local counter resolution from actual B/C inputs: every exact duplicate survives, one Accepted plus compatible damage never yields unique N; local failure/warning survives other unknowns; absent/default origins and condition dependencies are cited. | Actual definition and record producers, not substitute flags. |
| E | Private record-gated N and rule-bound consumption: equal token from another revision/basis/tuple refuses; cut/empty/padding and unaccepted Ambiguous cannot yield N; labelled ambiguity never selects a duplicate; exact accepted count with a gap/unassigned member never passes. | D plus reviewed member rule and complete evidence. |

These are independent PRs, not permission to ship empty authority scaffolds.
A is the next unblocked design slice; B/C have real dependencies and can proceed
only as those dependencies become available. Native/i686 tests must pin checked
charges and refusals; compile-fail lifetime tests must prevent a value escaping
its original revision/definition/query. Test private corruption seams separately
from production-reachable paths and report equivalent mutants honestly. Run old
and new integration targets without accidental cargo name filters.

Any new retained owner needs ONE checked aggregate reservation for enclosing
inline, all capacities and temporary overlap before private allocation, actual
capacity reconciliation before publication, identical state/ledger on refusal,
no Drop refund and explicit retry. Borrowed definition/query/report backing is
not free. No new dependencies or CI/CodeQL job renames are proposed.

Counter rewriting remains out of scope. Future recompute follows INT-066 A:
unique well-framed existing reviewed target, established applicability/scope and
complete members, contiguous distinct 1..k, no compatible unassigned evidence,
k in the counter's own range; never distinct-count-despite-gaps, highest index,
renumbering, insertion or guessed opaque X/private counts. Unknown evidence,
duplicate target, gaps or out-of-range result refuse and keep the original;
malformed-old-value replacement retains its separate approved conditions.

## Validation boundary

Documentation only: no code, requirements/markers, generated registry/source,
comparison/checkpoints, dependencies or workflows change. All 278 relative
Markdown file links in changed documents resolve; trace freshness and diff
whitespace checks pass. No build is needed for this docs-only change. Planned
oracles above are not executed tests. Existing coverage remains 28/487.
Independent review of this contract precedes implementation; any underivable
semantics go to ADR-0033.

Independent review: #219 APPROVE at dc0afb9930910f3fbc0d3cc6fdc3c0c9b0a41bfc;
exact-head CI 46542964626 succeeded 12/12 and CodeQL 46542959528 succeeded 3/3.
No interpretation change was requested. The document identity clarification
above folds the reviewer's precision nit; it does not activate a row or replace
the exported review. The [fragment-backed framing storage proposal](2026-12-01-fragment-backed-framing-contract.md)
is slice A's separate design review, not a record-eligibility implementation.
