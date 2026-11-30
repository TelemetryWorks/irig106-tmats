# Bound counter operand presence items (#215 slice 2)

Design/tests before code. Authority: [#215 coverage contract](2026-11-30-counter-operand-resolution-contract.md),
APPROVED at 2fdec3b3, and [#216 private targets](2026-11-30-borrowed-presence-target.md),
APPROVED at a384a5f0, both merged. Signed INT-035/036/038/039/040/042; MNF/WP
fixture context 106-24R1 Table 9-7 p.9-117. No registry row is activated.

Expose diagnostic_presence_items on ONE admitted counter operand inventory.
Construct the guarded ScopedTarget from its actual scoped owner/binding before
iteration, even for empty input. Yield one borrowing item per original candidate,
in physical order, with access to that exact candidate (and therefore raw item,
name evidence, scope/query/binding and optional #214 local read). Store its
per-item Result; no error/duplicate/raw-only/unrelated item is filtered. New item
fields stay private, with metadata-only Debug and fused independent replay.

For aligned names, explicitly use #212's fresh position-based read, NOT the
legacy zip. Preserve its first-MAPPING contradiction and all unknown slots. Map
Exact to Exact, UnresolvedIndices to CompatibleIndexDamage, and Contradictory to
ExcludedIndex with the exact slot/span. This works with all 24 mapping orders
and non-equal/repeated/unused query positions; no ordinal-as-query lookup or slot
shift. Keep the retained name read and verify that a fresh read of these same
immutable inputs agrees; disagreement is a typed ProofMismatch, not a value or
ignored candidate. A retained name error remains a typed Name refusal before
any fresh read, preserving the original candidate/location.

Factor only the reviewed #179 UNALIGNED tail into a generic private helper:
family exclusions, each completed-prefix index fact in target order, actual
framed/EOF diagnostic name, then the #216 shared completion witness. Legacy
aligned zip and syntactic order remain unchanged. Bound prefixes use supplied
mapping order, with the documented first-witness difference. Earlier readable
contradictions exclude before later unproved damage. NoContradiction is not
coverage; failed witnesses stay AnalysisRequired. EOF/missing-colon never Exact;
layout versus substantive NoDiagnosticName remains for the later summary.

Per-item presence never reads values, selects a duplicate, fabricates Missing/
default, proves uniqueness or qualified semantic absence, or yields usable N.
No counter MEMBER, positive index or field/record state changes. Child and
zero/excess parent facts remain independent. Actual rule/basis/default and
assembled-record INT-031/034/048 eligibility gates and INT-066 A stay separate.
No source/tuple/key copy, NameMatch capture, heap, sort or ledger mutation; any
retained view/control and all backing still need the same aggregate accounting.

Tests first: full mixed physical inventory with adjacent duplicates and opaque
values, exact/compatible/analysis/exclusion/no-name/EOF proofs, pointer/ordinal
identity, all 24 bindings with distinct query values and literal first-contradiction
oracles, legacy parity including its intentionally different witness order,
empty/1 MiB input fused replay and exact bounded Debug, and distinct actual query
contexts. Private seams preserve injected name/fresh-read errors, reject proof
mismatches and keep later items visible; no public alternate reader/factory.
Existing #177–181 and #211–214 suites run unfiltered with new tests/mutants.
Next slice is the complete diagnostic summary, not effective resolution/usable N.

## Validation

Tests/design committed before production. MSRV 1.85 full workspace/all-features:
613 passed (105 library units, five new integration tests, existing four lifetime
doctests). Clippy all targets/features and rustdoc with warnings denied, fmt,
relative Markdown file links, trace freshness and diff checks passed. Coverage
stays 28/487; existing INT rows gain tests, no L3 acceptance. Manifests/dependencies,
required CI/i686/CodeQL names and registry/source/comparison/checkpoint files are
unchanged. Native results do not claim local i686; the unchanged CI job runs the
bounded private tests. Existing retention source code changes only its error test;
read_name becomes crate-private for fresh reuse, not a public alternate reader.

Twenty compiled mutations all killed. Each invocation runs lib plus the new
counter_operand_presence target, existing #177–181 prefix/admission/family/
per-item/document/qualified suites, and #211–214 binding/lazy/retention/local
suites, with --no-fail-fast and no name filter; source restored. Mutations:
legacy aligned zip reused; unknown/contradictory names promoted to Exact; Exact
lost; retained error re-read/hidden; fresh error erased; consistency guard lost;
first skipped/first only; errors/non-exacts filtered; prefix or family proof lost;
no-name flattened; failed witness falsely excluded; completion promoted to Exact;
wrong span/ordinal/candidate association; one raw value byte exposed by Debug.
The private fresh-read seam is test injection only; release always performs the
actual source read. No new field/record proof factory, value decoder, summary,
Defaulted/Missing resolver or usable-N authorization is introduced.
