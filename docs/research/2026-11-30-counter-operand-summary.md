# Complete diagnostic counter operand summary (#215 slice 3)

Design/tests before implementation. Authority: [#215 coverage contract](2026-11-30-counter-operand-resolution-contract.md)
APPROVED at 2fdec3b3; [#217 per-item proofs](2026-11-30-counter-operand-presence-items.md)
APPROVED at 85763c31, merged. Signed INT-035/038/039/040/041/042/055 and the
reviewed #180 reduction. MNF/WP fixtures: 106-24R1 Table 9-7 p.9-117.

Add a borrowed diagnostic_summary(range) on ONE admitted operand inventory. It
retains the actual inventory reference and supplied DecimalRange, including
empty/no-exact input, not just counts or a dangling empty-Vec sentinel. No public
constructor/Default/from_parts, external counts, arbitrary source/tuple/token,
field-state enum or semantic true/false accessor. Counts and status describe only
this available input and caller-selected local rule, not review authority.

Expose replayable diagnostic_observations(range) plus summary.items(): every
#217 presence item in physical order, original candidate and optional local
Result. Only presence Exact invokes #214 local read, once per occurrence;
non-exact and error items have no local read. Results borrow the original doc,
no source/tuple/key copy or retained result array. Name/local refusals remain
located; failed reads never default or filter later items in the lazy view.

Reduce the COMPLETE scan with checked, atomically updated counts: scanned,
exact names, compatible damage, unfinished analysis, proven exclusions, layout;
and exact local Accepted, Unavailable, Invalid separately. Local categories sum
to exact count on success, but none chooses a value or assumes cardinality. A
presence Exact and the retained name/local gate must agree; local NotExact,
missing local result or inconsistent exactness is typed ProofMismatch. Any
request, per-item presence/local error or overflow withholds the entire summary,
including after an earlier Exact, duplicate or local Invalid. Keep all underlying
items/errors/findings replayable. Do not exit early on a data classification.

Presence status uses #180 exactly: any Exact => Present, otherwise compatible
=> CannotEvaluate, otherwise unfinished => AnalysisRequired, otherwise Absent.
Keep compatible/analysis counts even when Present: presence never proves
uniqueness or usable N. NoExact is not Missing. Diagnostic Absent neither grants
record completeness nor defaults; no cut, empty/padding, ambiguous/unavailable
record, scope/link or field-basis uncertainty is upgraded. Existing semantic
INT-031/034/048 gates and actual record/rule/basis binding remain separate.

Extract only #180's checked layout classifier as needed, unchanged: remove the
actual region terminator, then exactly SP/00–1F/7F. No high byte is layout;
substantive NoDiagnosticName remains unfinished analysis. Legacy classification,
ordering/refusals and all public behavior stay unchanged. No member/index/domain/
gap behavior changes; child independence and zero/excess parent facts stand.

No allocation, sort or new owned capacity; inspection does not change any ledger
or inventory. Retained summary/view/result controls and all backing remain in the
same aggregate managed domain. Effective resolver, defaults, usable N/pass,
reviewed cardinality/rule/freshness/applied basis and record construction require
a separate reviewed contract. INT-066 A rewriting remains out of scope. Registry
rows inactive; comparison/checkpoint/source hashes and CI/CodeQL names fixed.

Tests first: literal 14-row counts with exact repeats, local failures/blank
unavailability and residual damage; 128 category subsets in both orders against
independent counts/status; 34 layout and 128 high-byte cases, cut/empty/padding
and EOF; actual empty inventory identity despite shared Vec sentinels; distinct
caller ranges; 1 MiB bounded Debug/replay and unchanged charge. Private integer/
category/local-reader seams pin each overflow update and total rollback, late
presence/local errors, exact/local proof mismatch and no read for non-exacts.
Existing #177–181 and #211–217 suites run unfiltered with new tests/mutants.

## Validation

Tests/design committed before production. MSRV 1.85 full workspace/all-features:
622 passed (109 library units, five new integration tests, existing four lifetime
doctests). Clippy all targets/features and rustdoc with warnings denied, fmt,
relative Markdown links, trace freshness and diff checks passed. Coverage stays
28/487; only existing INT rows gain tests. No manifest/dependency, required
CI/i686/CodeQL name or registry/source/comparison/checkpoint artifact changed.
Native validation does not claim i686; the unchanged required job runs the nine-
counter checked-update integer seams and all bounded library tests.

Thirty compiled mutations all killed, with lib, the new summary and existing
#177–181 / #211–217 integration targets selected using --no-fail-fast and NO
name filter; source restored. Mutations cover status priority and ignored damage/
analysis; duplicate/exact/scanned/local count loss; non-atomic/wrapping updates;
early success after Exact/duplicates/Invalid; swallowed errors; substantive
no-name misclassified as layout; missing terminator strip, SP-only/high-byte/any-
byte layout; proof guard/typed local error loss; local reads on non-exacts;
ignored applied/stored range; wrong error ordinal; local NotExact or missing read
accepted; payload bytes exposed in observation/summary Debug; residual uncertainty
erased after Exact. Exact small-input Debug strings accompany large-value bounds.

The layout extraction is the verbatim checked #180 body test behind a crate-
private helper; legacy public APIs and tests are unchanged. The retained-inventory
source delta is only a new private late-error test. The local-reader/category
seams are private test injection, not a public proof constructor or alternate
source/field resolver. No data, findings, metadata, inventory or ledger is mutated
by the actual summary/inspection methods; retained controls still need caller
aggregate accounting. #215's diagnostic milestone is implemented, not its
separately gated future effective-rule/default/basis/record integration.

Independent review: **APPROVE at #218 6ecaac35686d1dab345e12fead0717d45185361d**,
now merged. Exact-head CI 46541781506 succeeded 12/12; CodeQL 46541776710
succeeded 3/3. Reviewer ran full lib plus five integration targets separately:
13 mutants killed, one equivalent survivor (removing the redundant presence-vs-
retained-name consistency check), one construction error that did not compile.
The fresh #217 assessment already enforces that consistency on real input;
no survivor is claimed killed. This completes #215's diagnostic milestone only.
The [next construction proposal](2026-12-01-counter-usable-operand-contract.md)
requires separate review before semantic integration.
