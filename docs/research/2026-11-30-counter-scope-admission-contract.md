# Counter slice 5b prerequisite: fresh document/query-bound admission

Status: **API/construction contract independently APPROVED as #207 at 63d0b101,
merged**. [#204](2026-11-30-counter-observation-report-contract.md) requires a
concrete source/scope construction and accounting review before a bound report.
[#203](2026-11-30-admitted-counter-property-union.md) and the mathematical
[#205](2026-11-30-counter-union-count-domain.md)/[#206](2026-11-30-counter-union-gaps.md)
views are merged. This proposal addresses only original document/query retention,
not all of 5b, a final report or qualified counter evaluation.

## Authority and the exact remaining gap

- Signed [INT-038/039/040](../INTERPRETATIONS.md#int-040): canonical positional
  identity, every physical/property witness, no borrowed governed token as a
  parent, and compatible unassigned evidence that never permits pass.
- [ADR-0022](../adr/0022-registry-source-text-and-reviewed-interpretations.md)
  and [ADR-0026](../adr/0026-counter-scopes-link-namespaces-and-comparison.md):
  reviewed counter/member definitions explicitly declare roles and parent scope.
  A syntactically supported descriptor does not establish review or completeness.
- 106-24R1 Chapter 9 §9.4.2 p.9-2 and §9.5.1 a pp.9-5–6 provide index context;
  Table 9-7 p.9-117 supplies the existing MNF\N/WP/WI fixtures. Those fixtures
  remain structural oracles, not an activated exhaustive member declaration.
- [ADR-0023](../adr/0023-validation-passes-and-effective-values.md),
  [ADR-0028](../adr/0028-edition-declarations-and-validation-basis.md) and
  [INT-044](../INTERPRETATIONS.md#int-044) still require actual effective operand
  provenance and applied rules basis. This contract supplies neither.

The existing admission intentionally permits the requested tuple controls to die
once construction finishes. An empty result has no witness from which to recover
that tuple or authenticate the original document object. Equal bytes, matching
spans, equal query keys and a caller's record label do not recover those facts.
The new constructor must retain them from its actual inputs before that loss.

## Proposed construction and observable API

Add a separate `TmatsDocument::admit_scoped_counter_union` entry point returning
an `AdmittedScopedCounterUnion`. The [scoped implementation](2026-11-30-scoped-counter-union.md) supplies this API.
Keep the existing `admit_counter_property_union` API and query-lifetime freedom
unchanged. The new owner has private fields and only the fresh document method
can construct it. No public constructor/Default, from_parts, wrapping/adoption
of an existing union, or mutation/extraction API is introduced.

The enclosing owner contains:

1. An actual immutable borrow of the receiving TmatsDocument object, retained
   even for empty/layout/no-positive input. It identifies this in-memory document
   for this borrow lifetime, not a global ID, serialized revision or completed
   assembled record. Do not substitute the source buffer pointer, which cannot
   distinguish different empty documents, or content/hash equality.
2. The exact ordered caller-supplied parent-query reference slice, whose tokens
   and source backing remain borrowed. Retain every position and original token
   reference, including repeated references, zero, huge values and alternate
   spellings. Do not copy/normalize/reconstruct the tuple or retain only positives.
   Query tokens from another document supply canonical identity only; their own
   locations/notices stay query evidence, never imported member locations.
3. The original property/role descriptor and complete retained #203 union built
   freshly from THAT document, descriptor and tuple. Existing association/index
   guards, all physical items and all uncertain/error relations remain mandatory.

Proposed accessors expose `document`, `requested_parents`, a borrowed `union`
and the complete enclosing `managed_bytes`. Return original references and
source-coordinate views, never a synthesized document/key. The borrowed inner
union supports existing count/domain/gap observations; it is an embedded view,
not another independently charged owner. Document its standalone inventory as a
subtotal only: release the enclosing owner's charge once after actual release,
never refund the inner subtotal as well. No consuming conversion is proposed.

These borrows deliberately keep the document, tuple slice, tokens and their
backing alive while the new owner is used. Callers unable to retain query backing
can still use the unscoped API. An owned tuple snapshot is a separate future
capacity/ownership contract, not an uncharged copy added here. Moving the enclosing
owner keeps its borrowed document/tuple identity and all union buffers unchanged.

## Freshness and source/scope consistency

The construction path must use one immutable set of actual source/descriptor/
query inputs for probe counts, fresh private builds, and retained header fields.
Do not build for one tuple and attach another header afterwards. Fields cannot
be supplied by a caller, and no existing free-standing union can be relabelled.

Preserve marker-first, then requested-parent-arity request guards BEFORE counting,
reservation or an empty/no-name result. Reuse fresh source selection and the
existing family-disjoint descriptor contract; no role, literal family, scope or
membership is inferred from a convenient first/last token/property.

Before publication, validate each private physical item against the receiving
source's fresh raw-item sequence: complete FramedRegion syntax/spans and original
raw-subslice identity, counts and order, including raw-only/layout/EOF items.
The existing association/read/index checks still apply. Equal byte/span items
from another live source must refuse with InconsistentBuild, not acquire this
object's provenance through an injected builder. Empty input has no items to
compare, so retain the actual document reference directly at construction;
never infer its identity from an empty Vec or a sentinel source pointer.

Use the same retained query and descriptor in all fresh selection passes. Test
nonempty different tuples against literal expected contributors, and empty or
no-positive tuples against their exact retained references. These pin the
construction wiring without inventing a public "binding assertion" flag.

An immutable document borrow fixes the source object available to this operation;
it does not classify record/revision history outside that object. There is no
same_record boolean, externally supplied pass/status, persistent pointer ID or
string labelled reviewed that upgrades a result. Rule identity/freshness,
complete member declaration, actual assembled-record association, basis selection,
applicability, effective/default counter provenance and record-use eligibility
still need their own real construction paths before a final 5b report.

## One aggregate admission, no post-build decoration

Refactor only private admission plumbing as needed so the fresh scoped path
shares the #203 count/build/validation/sort behavior while using the actual
ENCLOSING inline charge. Do not call the already-publishing standalone admission
and then try to add the missing header charge after its buffers were allocated.
There must be ONE reservation before any private owned allocation and ONE final
actual-capacity commit before either scope header or union is published.

For physical capacity I, assessment capacity A and positive-index capacity P:

```text
scoped managed bytes = size_of(AdmittedScopedCounterUnion)
                     + I * size_of(CounterUnionItem)
                     + A * size_of(CounterPropertyAssessment)
                     + P * size_of(usize)
```

The embedded union's inline/header is already part of the enclosing size. Never
add its standalone inline charge again or omit the new document/query controls.
The descriptor, three Vec headers and new borrowed controls are each counted
once. Borrowed tuple/source/property backing stays separately charged to the
SAME aggregate ledger; this method owns no tuple Vec or second payload copy.
Use checked Cartesian/count/capacity arithmetic on both pointer widths. Do not
expose caller-selected inline sizes or a public alternate builder/proof path.

Allocation/count/source/index inconsistency, overflow or actual-capacity refusal
drops every privately built buffer and restores the precise prior charge. No
source/tuple/descriptor/prior-owner mutation, buffering or automatic retry.
In-place sorting needs no new scratch. An external shared-ledger lock covers
the full operation. Drop never refunds; release/retry remain caller-explicit.
No allocator/RSS or whole-reader resource guarantee is added.

## Required independent oracles (planned before code)

| Fixture | Required result |
| --- | --- |
| Two distinct empty document objects | Each new owner returns its own exact receiving document reference and original tuple, even if source Vec pointers coincide; no content/empty-buffer identity shortcut. |
| Two equal nonempty documents with identical spans | Returned physical/read pointers belong only to the receiving document; an injected foreign equal-source private build refuses atomically. Compare full framing syntax as well as raw spans. |
| Empty and no-positive scope 1 versus scope 2 | Both retain their complete exact requested tuple references in order, despite indistinguishable empty positive indexes. No reconstruction from witnesses. |
| Literal same-source scopes (1,1,1,1) versus (1,1,1,2) | Fresh builds select the different literal contributor ordinals for each requested tuple; a hardcoded or wrong-tuple scan cannot gain the retained header's authority. |
| Foreign query with 01/control-projected 1, repeated references, zero or huge parents | Retain original token references/raw spans/notices; compare canonical identities only for selection. Query locations never become member evidence or parent-domain approval. |
| Bad query plus marker; empty/BROKEN;/layout/EOF | Existing marker-before-query precedence; otherwise bad arity refuses before allocation/debit independent of input. No fabricated tuple or field. |
| Property/source permutations and owner moves | Original descriptor/roles, every physical/property relation and all buffer pointers preserved; existing canonical groups and math remain unchanged after remapping. |
| Empty enclosing-header allowance one byte short | Preflight refusal with a panicking builder and identical ledger; charging only the standalone union control must fail the test. |
| Each capacity/inline component, Cartesian overflow and allocation site | Independent preflight omissions, actual-capacity overshoot, allocation/short/excess/source inconsistency restore exact prior charge and preserve prior owner; native/i686 scalar seams avoid huge allocation. |
| Spare capacity in each buffer, retry after relief | Reconcile all ACTUAL capacities plus enclosing inline once, with no embedded-header double charge. Drop does not refund; explicit complete-owner release/retry is exact. |
| Query/document lifetime and unscoped compatibility | Compile-time examples keep all borrowed inputs alive for scoped use. The original unscoped API still allows query controls to die after admission and keeps its charge/behavior. |
| Long tuple/10,000-digit token/opaque source Debug | Only bounded scalar metadata is formatted; no document bytes, full parent array or arbitrary review label. Source/tuple/notices/ledger unchanged. |

These are implementation oracles, not executed evidence, test markers or record
qualification. The next code slices should first establish/refactor the private
single-transaction enclosing-charge path with legacy regressions, then expose
the fresh scoped owner with binding, lifetime and failure tests. Review each PR
independently; do not smuggle later effective-field or report APIs into this step.

## Gates that stand

No final report, active reviewed rule, usable N, pass, semantic false/absence or
completion/coverage reducer is introduced. INT-031/034/048 eligibility and retained
cut blocking remain separate; a structurally scoped empty result cannot promote
cut/empty/padding text or choose an Ambiguous counter. Unknown/unassigned evidence
is retained, and a readable exclusion for one property never clears another's
uncertainty. Children remain independent of an unusable ancestor count.
Counter rewriting remains outside this work under all [INT-066 A](../INTERPRETATIONS.md#int-066)
conditions: unique well-framed existing reviewed target, established applicability/
scope/complete members, contiguous distinct 1..k, no compatible unassigned evidence,
k within the counter's cited range; no distinct-count-despite-gaps, highest-index,
renumbering/insertion or guessed opaque X/private count. Unknown evidence,
duplicate target, gap or out-of-range result refuses and preserves the original;
malformed-old-value replacement retains its separately conditioned allowance.

All registry rows remain inactive pending the owner's recorded export and the
separate freshness/interpretation/test gates. The comparison/checkpoint hashes
stay fixed. No interpretation, dependency, L3 marker, CI/CodeQL rename, core
adapter, publishing or merge is part of this proposal.

Implementation staging: the [private enclosing-output transaction](2026-11-30-counter-enclosing-admission.md)
prepares the shared charge/commit path. The [fresh scoped owner](2026-11-30-scoped-counter-union.md)
now retains the actual document/query inputs and checks every physical region's
complete framing and raw pointer against the receiver before commit. This binds
construction origin only; record/rule/basis/effective-operand authority and a final
bound report remain separate prerequisites.
