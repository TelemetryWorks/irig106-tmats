# Document-wide diagnostic presence reduction (slice 5b)

Authority: #172's reviewed plan and owner-signed INT-035–042; #179's independently
approved per-item proofs. T-x\ID uses 106-24R1 Ch9 Table 9-3 p.9-18 (AN1 condition);
G\106 uses Table 9-2 p.9-10. No registry activation, automatic scope binding or
record qualification is added. This is a diagnostic query over one supplied
immutable text document and a fully bound caller-reviewed pattern/key.

## Query and evidence

The whole-document marker guard then key/pattern validation run before creation,
even for empty/no-name documents. The query borrows document, metadata and key;
it imports no candidates from the key's document. Its fresh items() traverses
EVERY physical region in source order, retaining RawItem, physical ordinal and
the original #179 result (including typed failures). It does not collect/filter,
merge duplicates, pick a scalar winner, decode values or alter findings/source.
Each traversal is independent and fused. Source/key ownership remains explicit.

summary() reduces a COMPLETE traversal, never returns early after the first
match/blocker, and publishes no partial summary after a typed failure. Counts
are checked usize values. Precedence follows the owner-signed presence rules:

1. Any Exact -> Present, irrespective of compatible damage or unfinished analysis.
2. Else any CONFIRMED CompatibleIndexDamage/CompatibleNameCompletion ->
   CannotEvaluate: zero exact matches with known compatible damaged evidence.
   Additional unfinished items cannot erase that proved blocker.
3. Else any AnalysisRequired or unresolved substantive NoDiagnosticName ->
   AnalysisRequired, NOT a claimed compatible blocker/cannot-evaluate verdict.
4. Otherwise -> Absent within this established supplied text/key scope. Every
   scanned region was excluded by a reviewed proof or proved layout-only.

The known boolean accessors return true/false only for Present/Absent; the
is-not-specified accessor complements those two only. Both uncertainty states
remain None with their distinct status/counts preserved. No default creates a
physical item. A Present report is not scalar/value/record validity.

## No-name coverage and absence limits

NoDiagnosticName from #179 alone does NOT authorize absence. Strip only the
ACTUAL semicolon terminator from a terminated region, then use INT-035's exact
SP/00–1F/7F layout set. A layout body or silent layout EOF suffix is harmless.
A substantive unframed terminated region (e.g. BROKEN; or T-1\ID;) is counted
as unfinished analysis, not assigned to a family and not silently ignored. The
original MissingColon/other findings and all raw bytes stay available. This is
an implementation limitation, not a new interpretation saying every malformed
region permanently blocks every scope. It is NOT converted into cannot-evaluate.

A related EOF/high-byte witness supplies CannotEvaluate only through #179's
proved compatibility, and independently proved family/index exclusions still
win per item. Unknown separator/partial-index analyses remain AnalysisRequired.
The reducer does not infer cuts/completeness, sessions, governing records, edition
basis, linked scope or input availability. Absent is conditional on the caller's
supplied text being the intended available document/scope. Do not use it to
bypass INT-031/034 qualifications, missing records or unresolved links. Other
records/documents are separate; keys from them provide identity only.

## Resources and implementation boundaries

All query/item traversal and reduction allocate nothing and copy no source/key
capture. Counts/report are fixed-size; retained query/report/item/control, query
keys and backing still need the SAME aggregate host accounting. No hidden Vec,
whole-parser/RSS claim or allocation failure is introduced. Repeated summary
calls deliberately rescan; per-item prefix/wildcard work retains its reviewed
bounds and no throughput claim. Existing required CI job names stay fixed.

The reducer consumes #179's evidence without weakening its proofs. Operational
errors or count overflow return typed errors, never partial Present/Absent or
silently lost candidates. Private synthetic category/count seams test error and
overflow wiring without huge source or allocator faults; no public alternate
constructor can authorize a forged summary. Full alternate separator/partial-
component analysis and aggregate rule/registry discovery remain pending. #157
and human-review/release/qualification gates are unchanged. No L3 completion or
intensive-coverage claim.

Verification: all result precedence combinations/orders and duplicates;
exact bad/empty values versus additional damage; known blocker versus unfinished
analysis; proven unrelated/parent exclusions versus tentative uncertainty; EOF
and wrong-arity cases; independent 34-byte layout table versus missing-colon raw
regions; empty documents and other-document keys; request/marker guards before
empty success; source pointers/ordinals/replay/fused traversal; unchanged managed
retention; private typed-error/checked-count cases and bounded Debug.


Live oracle coverage includes 32 source-category subsets × three source orders
(96 documents), plus a private independent 243-case count truth table. The layout
oracle is a literal 34-byte table, checked over all nonframing byte bodies. Private
error/overflow wiring uses only fixed-size synthetic state and tiny source; no
allocation-failure seam is necessary for this borrowing-only layer.

Local validation: 387 workspace tests pass; formatting, Clippy with warnings
 denied, rustdoc with warnings denied, trace regeneration/check and diff check
pass. Twenty compiled mutation probes are killed, covering precedence, known-only
negation, request/marker guards, no-name classification, exhaustive traversal,
checked totals/categories, operational-error propagation and payload-free Debug.
These are focused regression oracles, not an intensive-coverage completion claim.

## Composing gate follow-up

[Record-gated presence](2026-11-30-qualified-presence.md) now separates diagnostic
bool accessors (`diagnostic_known_is_specified` / `diagnostic_known_is_not_specified`)
from plain qualified booleans. Diagnostic Absent on an empty or excluded cut
suffix remains observable, but cannot authorize semantic false. Caller-supplied
INT-034/048 facts and explicit per-query INT-031 policy gate the composed answer;
no classifier or automatic record upgrade is implied.
