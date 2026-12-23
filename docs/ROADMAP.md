# irig106-tmats Roadmap

Current strict-route acceptance and next gate: [RELEASE-0.1](RELEASE-0.1.md#strict-route-acceptance-and-next-gate).
Earlier slice-local pending statements below are historical; use that status.

> **This roadmap is forward-looking only.** Completed work is not tracked here —
> it lives in `CHANGELOG.md` (release history), `docs/L1-REQ.md` /
> `docs/L2-REQ.md` / `docs/L3-REQ.md` (the normative requirements), and
> `docs/TRACE-MATRIX.md` (verification status), all backed by git history.
>
> **Do not mint requirement IDs (`L2-*`, `L3-*`) in this file.** An ID is born
> only when its requirement is written in `docs/L2-REQ.md` / `docs/L3-REQ.md`;
> describe intended work in prose and let the requirement process own the IDs.
> Provisional IDs minted in a roadmap collide with real assignments once the
> requirement documents catch up.
>
> Likewise, do not record test counts, line counts, or requirement counts here.
> They drift the moment they are written; the trace matrix is the source of
> truth for coverage.

## Frozen machinery

Maintain these boundaries under the owner's recorded freeze decisions. Keep
existing safe behavior and regressions; this is not a rewrite or permission to
remove a guard. Reopen only for demonstrated use or a concrete defect, with
review before broader implementation.

| Item | What is frozen | What stays maintained | Reopen trigger / decision |
| --- | --- | --- | --- |
| A — Paged owner generality | Concurrent-owner routing/storage, pending-link catalog and the existing flood/scale envelope. No further generality work. | Record identity, stale-reference rejection, capacity refusals and all current regressions. The mandatory `--active-limit` for recordings remains a visible user cost. | A real recording or defect requiring more; a distributed-multiplexer multi-setup recording from before the channel-zero setup rule would reopen the question. [Owner decision](research/2026-12-13-cli-practicality-audit.md#freeze-a--paged-multi-owner-generality). |
| B — Structural-version staging | The prepaid structural-version bank and its staging architecture. No new features are planned. | Atomic publication, retained qualifications, immutable historical versions and their regressions. No architectural unwind. | A concrete defect or demonstrated task that cannot use the frozen behavior; review before new features. [Owner decision](research/2026-12-13-cli-practicality-audit.md#freeze-b--prepaid-structural-versions). |
| C — Work-counter taxonomy | Test-only work, freeze, snapshot and catalog counter kinds/subtotals. | Correct increments when real code changes, the [counter reference](research/2026-12-14-work-counters.md), bound sensitivity and existing tests. | A concrete regression requiring a new kind/subtotal; no speculative instrumentation. [Owner decision](research/2026-12-13-cli-practicality-audit.md#freeze-c--work-counters). |
| D — Measurement campaign | Automatic timing cadence; the existing matrix stays an on-demand tool. | Cheap per-change copy inventory/controls, release-profile reports, artifacts and the accepted historical baseline. | A deliberate performance review, release check or concrete regression; broader campaigns need reviewed justification. [Owner decision and commands](research/2026-12-13-cli-practicality-audit.md#freeze-d--copytraversal-cadence). |
| E — WASI runtime campaign | Automatic full-suite execution cadence. | Per-change plain-WASM compilation plus the retained, pinned full WASI suite, exclusions and shared script on demand. | A release/portability check or actual consumer/defect; re-enable per-change runtime execution only through a reviewed cadence change. [Owner decision and commands](research/2026-12-13-cli-practicality-audit.md#freeze-e--wasm-and-wasi-cadence). |

Run the retained heavier tools intentionally, preferably before a release;
choose a reviewed ref and inspect its evidence. No cron is implied:

```sh
gh workflow run on-demand.yml --ref main -f copy_measurement=true
gh workflow run on-demand.yml --ref main -f wasi_tests=true
```

[Measurement usage](../scripts/measurement/README.md#on-demand-operation) and
[WASI reproduction](research/2026-12-12-plain-library-wasm-qualification.md#run-the-retained-full-suite-on-demand)
cover local controls, runtime setup, exclusions and evidence review. A freeze
changes investment/cadence, not the qualifications callers must receive.

## Where the project stands

The original implementation was a prototype. A review against IRIG 106
Chapter 9 found that its core design could not be made correct incrementally:
it lost data on a parse/serialize round trip, mapped several P-group code names
to the wrong meanings, and hand-coded validation that disagreed with its own
attribute registry. Its history is preserved at the git tag `prototype-0`. The current virtual
workspace is a version/help skeleton; the prototype code is retired.
No TMATS behavior is implemented by that mechanical change.

The project is being rebuilt **documentation first**: nothing below is
implemented until the design phase has produced reviewed use cases,
architecture, ADRs, and L1/L2/L3 requirements.

## 0.1 dependency release (owner direction, 2026-11-21)

Release the **full documented 0.1 scope** before `irig106-time` 0.8.0, plus
its bounded time-view prerequisite: TIMEIN channel metadata, secondary-header
time format, effective-value provenance, explicit source-bit splitting,
association uncertainty and labelled caller assumptions. Measurement time-word
views and the rest of the general views stay in 0.2. The dated owner amendment
below now defers the normalization engine; no other scope change is implied.

[The release scope and time-view contract](RELEASE-0.1.md) defines the boundary,
API review, acceptance cases, dated decisions and twelve-family order.
L2/L3 and tests precede implementation. ADR-0033 records the owner's revised
interpretation-review rule; ADR-0035 records the owner's W1 override.
ADR-0034's W2/W3 remain coordinator-decided. Joey approved F1/F7 under ADR-0033,
2026-11-23 (INT-021/030); development evidence remains outstanding. No implementation is claimed.

### Owner scope boundary (2026-12-14)

Keep byte-faithful output and the no-implicit-change guarantee in 0.1, with no
normalization engine. Deliver actual order/newline/counter transformations in
0.2 under the existing signed policies and their development/review gates.
Keep the suspect-delimiter pattern exemplified by Appendix C-8 in 0.1 as a warning
only: no replacement-edit suggestion, automatic fix or repair/edit engine.
Review its precise diagnostic/report contract before implementation; do not
broaden it into a general typo detector. The
[owner decision record](research/2026-12-13-cli-practicality-audit.md#owner-scope-decisions-2026-12-14)
records these changes. The flex decision is recorded below; mmap, replay and
sample items remain owner-pending.

### Flex compatibility after the first release

Owner decision, 2026-12-20: keep only the standard G\SHA checksum feature in
0.1. Flex, --flex and --include are excluded from that release and deferred
to a later release, not assigned a version. Retain every reference artifact,
script and CI qualification check unchanged and frozen; this is no request
for a rewrite or another qualification expansion. Use the preserved evidence
when a later flex port is scheduled, with its existing compatibility gates.
The [ADR amendment](adr/0014-tmats-checksums.md#owner-release-scope-amendment--2026-12-20) records the
decision. It approves no SHA implementation/dependency or release and leaves
other owner questions open.

### Public replay qualification gate

L3-WRT-005 remains open after private replay and ADR-0045. Owner decision,
2026-12-20: **replay option A — keep the reviewed #294 contract**. Option B
will not be pursued. The
[appended decision](research/2026-12-20-smaller-replay-handoff-options.md#owner-decision--2026-12-20)
settles the earlier options paper without changing the
[public replay contract](research/2026-12-10-public-replay-qualification-contract.md).
Keep its qualification, original errors and acknowledged-prefix evidence
together. Implementation still needs a separate explicit owner go-ahead;
the choice is not code authorization. The first public exposure must include
its whole-host allocator-gate extension, and the full writing gate stays partial.

The [strict-extraction preflight contract](research/2026-12-20-strict-extract-preflight-contract.md)
now reuses option A's Qualification and Closure. Its separate unassessed-class
policy options remain unanswered; replay A does not select one. **Owner
sequencing decision, 2026-12-22:** hold this question and similar
registry-dependent policy questions until the owner's registry comparison
review is completed, exported and committed. Resume the policy discussion only
after that prerequisite; infer no answer from it. Final inspection-contract
review and explicit implementation authorization still precede code.

### Release-pipeline scheduling gate

Family 12 must adopt the organization TRUSTED-PUBLISHING.md binary variant
before any 0.1 tag/publish: trusted-publishing.yml with reusable binary builder,
crate/binary/SBOM checksums and attestations, draft-release asset verification
and served-crate verification. Schedule this after component/evidence work
and before release approval. The
[inert trusted-publishing engineering](research/2026-12-09-trusted-publishing-engineering.md)
adds unsigned candidate construction, comparisons and hard-disabled final jobs;
it neither completes adoption nor authorizes activation/publication.
The existing paired publish dry run is not pipeline adoption or publishing.

### Published dependency prerequisites for tmats 0.1

Publish `irig106-types` 0.2 and `irig106-core` 0.2 BEFORE tmats 0.1.
Owner-reported 2026-11-28: core 0.2.0 is published, with
[release run 46162767638](https://github.com/TelemetryWorks/irig106-core/actions/runs/46162767638)
green; its publication prerequisite is met. Types 0.2 is still unpublished.
This workspace skeleton adds neither dependency; compatible API/release-graph
evidence remains required when integration is implemented.
The integration uses header-only PacketFacts from types, core's PacketInfo
integrity/trust sideband and borrowed DATA spans. Core 0.1.0 already being
published, or the core 0.2 reader being merged, does not satisfy publication
of these 0.2 dependencies. Verify the compatible published APIs before the
tmats release; do not add fields to PacketFacts or ship a fallback reader.
Owner Q7 selects core data-checksum verification on by default with opt-out
(core #29); consume its actual state unchanged, including NotChecked when reported. No publishing action is
authorised/performed by this documentation change.

### Family-2 remaining gates

Use the [post-integration reassessment](research/2026-11-27-family2-unheld-queue-reassessment.md)
for the remaining owner/source gates and the [owner-item/blocker table](research/2026-11-27-family2-coverage-audit.md#owner-items-and-the-work-they-block)
for decision routing. Use the [current completion audit](research/2026-11-28-family2-completion-audit.md)
for the documentary closure recommendation and remaining component gates.
The owner explicitly authorized the mechanical ADR-0035 restructure on
2026-11-28. Keep semantic implementation behind its component source/analysis/
acceptance gates; layout/scaffold CI is not parser readiness evidence.

Joey accepted the outstanding recommendations on 2026-11-28: see ADR-0038
and the current decision table below, plus the INT sign-off/final-check
records. #59 records the selected std policy separately. The dated audit
blocker table is historical; it is not a current list of owner questions.
Owner Q26 A now selects reports/show policy through ADR-0039; Q25 A
precedence is recorded in INT-034 (FINAL CONCUR at #91 5f4f3c4). The owner confirmed ASCII-only JSON with irigtime Unicode escapes/surrogate
pairs on 2026-11-28 (ADR-0039); raw/extract bytes remain unchanged. Source freshness, actual core/ownership/dependency APIs,
resource design and development analysis/review/tests are still readiness
work, not completed by a decision record. Keep the full documented scope.

| Decided item | Selected policy / remaining work |
|---|---|
| Patterns / exact lookup | Whole-part/index * over reviewed registry only; ANY-name raw exact lookup; reviewed query implementation/acceptance still required |
| Host allocation | Zero per-packet steady-state non-setup allocations; real host instrumentation required |
| File order | First-fragment inventory, closure/takeover separately |
| Flex reference | Original bbaggerman/irig106lib at the recorded exact revision; retain qualification evidence and CI frozen; production feature is post-0.1 (owner, 2026-12-20) |
| L1-CH10-005 / mixture | Archived edition wording; Complete-only mixture within supplied session; core evidence unchanged |
| Strict extraction | Listed bad-data kinds/class, not informational notes; no severity-derived predicate |
| Reader progress | Setup copy A: owned budgeted text, zero core credits retained beyond current packet; concrete copy/admission/adapter proof required |
| Stdin | Explicit - only, never fallback |
| Criterion | Drop in restructure; informational ignored CI benchmark tests, no new dependency |
| INT-022–034 / 061–066 | Signed choices plus recorded final checks; Q25 precedence FINAL CONCUR at #91 5f4f3c4; written analyses/tests still required |
| std / #59 | Owner Q6 A selected; ADR-0015/build acceptance amendment in #59 |
| Latest owner decisions | Q25 A precedence in INT-034; Q26 A reports/show in ADR-0039. Reviewed development/executable evidence remains required |
| JSON encoding | Owner-confirmed Q26 “matching irigtime” (Joey, 2026-11-28): ASCII-only JSON stdout with Unicode escapes/surrogate pairs. Non-UTF-8 source-byte representation remains for schema review; raw/extract stay byte-exact |

Verify source freshness and independent interpretation review, actual borrowed
ownership/dependency APIs and development evidence where required. Component
contracts or synthetic adapters do not prove real text/recording integration,
a complete accounting model, qualified flex vectors or release compatibility.
Historical Chapter 10/11 CSDW layout and Appendix 9-C vocabulary research
notes are now present; retain their source/coverage limits. Review the linked
approved-INT analyses at exact heads before their corresponding code; add
source/delta follow-ups only when new evidence requires them. The
[final edit/mapping/default analysis](research/2026-11-28-final-interpretation-development-analysis.md)
keeps later release scopes and uncertainty intact.
The [checksum-domain analysis](research/2026-11-28-checksum-domain-development-analysis.md)
records checksum-domain work; the [retransmission development analysis](research/2026-11-28-retransmission-development-analysis.md)
adds the next related approved group, preserving QD/QI precedence, raw/integrity
evidence and governing-target history without changing matrix policy or
completing other analyses/executable evidence.
Read the [link/condition analysis](research/2026-11-28-link-condition-development-analysis.md)
before its implementation; historical H/PDLN differences are not approved
aliases, and general cross-group resolution keeps its later release scope.
Review the [assembly/governing analysis](research/2026-11-28-assembly-governing-development-analysis.md)
for separate joining, closure, cut/access and takeover evidence; concrete
source/profile bindings, resource-progress proof and executable checks remain.
Legacy independent checks are recorded; the normalization-order recheck CONCUR is
recorded with the 2026-11-28 owner A+D choice;
the coordinator and core maintainer own types/core publication with owner
go-ahead. The owner decides decision items only; source/analysis work must
not be left idle awaiting an unrelated policy answer.
Route answered work as bounded reviewed requirement slices; executable tests
follow in the appropriate implementation family. The earlier audit's batch
estimate is historical, not permission to bypass remaining gates.

### Streaming setup-record follow-ups

Carry the reviewer consequences relayed by the owner after INT-011's
reconfirmation on 2026-11-23: same-channel completeness boundaries; labelled
complete EOF records; provisional open-run observations that never stop
joining; and an explicit aggregate open-run memory budget with a typed limit
error, never silently dropped runs. INT-034's precise completeness rules and
INT-028/031 have owner sign-off and final CONCUR at #87 e0a0cce;
development/source/test gates remain. INT-034 permits explicit
versioned snapshots with invalidation and no automatic governance, plus the
exact padding/source-availability/modulo-256 rules; Q25 A now adds the
padding-only/leading-loss precedence, with independent FINAL CONCUR at #91 5f4f3c4. Review resource accounting/defaults separately.

Review the [retention/limit contract](research/2026-11-27-retention-limit-evidence.md)
and verify actual ownership APIs, capacity evidence and retained reference
lifetimes before implementing resource accounting. Distinguish a retained-owner
inventory from its charging policy and an open-run budget from process-wide
memory. Qualify the full accounting domain, including metadata, snapshots and
error paths; supplied synthetic charges are not production memory evidence.
Choose numeric defaults, shared/caller/allocator accounting and failure
atomicity/recovery separately; typed source-disposition evidence must not
silently choose those policies or manufacture closure on resource exhaustion.

**Priority after the #124 resource review:** review the [compact-region and
capacity-budget proposal](research/2026-11-29-compact-regions-and-budget-model.md),
then charge metadata CAPACITY alongside all other retained owners/state before
acceptance. A compact layout or a per-document capacity inventory alone does
not implement the aggregate budget. Owner "memory A" (Joey, 2026-11-28;
verbatim L2-ROB-003 note) selects managed-capacity accounting, with allocator
overhead outside the budget, reported as uncertainty, and no RSS claim.
Owner [budget decisions](research/2026-11-29-budget-default-atomicity-resume-owner-decision.md)
(Joey, 2026-11-28) select a configurable 512 MiB aggregate default,
all-or-nothing refused adds with prior state unchanged, and explicit retry
after relief, with no buffering/automatic retry/run termination. Continue
reviewed enforcement slices: integrate the [document admission transaction](research/2026-11-29-budgeted-document-admission.md)
with aggregate run/provenance/snapshot/error ownership and Q22 credit/progress
evidence. Verify that release follows actual last-owner relief, that shared
owners/control are charged exactly within the declared domain, and that
source disposition survives refusal without fabricated joining/finality. Arithmetic ledger tests alone
must not be called full budget enforcement.

**Owner damaged A (2026-11-29):** replaces the #151 unknown-channel hold.
Exact available +1 modulo-256 sequence from the last admitted fragment proves
continuity; keep the unknown packet as finding evidence. Gaps/known stops and
other unknown guards retain INT-011/#150 behavior. The
[owner-signed clarification](research/2026-11-29-int011-damaged-a.md) independently
CONCURS at #156 0ad21bb; the test-only delta APPROVE at c4f55fec is merged.

**Owner setup copy A, 2026-11-29 — reader progress:** supersedes the former
Q22 retained-core-credit reserve strategy for setup text. Copy CSDW-stripped
fragments into the configurable aggregate 512 MiB managed budget as they arrive,
charged at actual retained size; retain no core blocks beyond the current
packet. Zero retained core credits satisfies Q22's architectural progress need;
other data payloads remain zero-copy. No new core reserve feature is needed.
Follow the [reviewed-slice plan](research/2026-11-29-setup-text-copy-plan.md)
for atomic per-fragment admission, run/provenance integration and actual
core-adapter release/progress verification. No runtime completeness claim
follows from the decision alone. No eviction or invented EOF is authorized.

Core admission refusals and drain reports remain unchanged core evidence,
separate from the assembler-retention limit, with no double-counting of bytes.

### Remaining bounded time-view derivations

Review the association-uncertainty/caller-assumption derivations and implement
only after source/development/verification gates, keeping
DATA SOURCE ID (`R-x\DSI-n`, 106-24R1 Chapter 9 Table 9-4 p. 9-49) as
source context, never a clock reference. Owner-signed INT-054/055 record CHE
context without silent filtering and general numeric field-value syntax.
INT-054/055 and INT-056–060 have final independent AI concurrence. Review the [time-view/choice development analysis](research/2026-11-28-time-choice-development-analysis.md)
(including its complete non-decimal representation inventory/accounting scope),
retain source-freshness/actual metadata readiness,
and implement the planned executable tests before relying on them. The owner
choices are recorded; independent review and development gates remain.

### Remaining build-compatibility acceptance

The [plain-library WASM qualification](research/2026-12-12-plain-library-wasm-qualification.md)
adds explicit redesigned-library builds for both wasm32 targets and all
WASI integration targets, keeping six exact-name platform gaps visible. Review actual MSRV,
native-platform and isolated consumer evidence separately; add the exact
std-only consumer build once the time view exists. Inspect actual source/toolchain/
target/feature binding and completed CI results; prototype checks do not
verify replacement code. Keep dependency publication/API and semantic-use
gates separate from compile success.

Owner Q6 (Joey, 2026-11-28) keeps std default-on and always required,
"not a no_std promise"; ADR-0015 is amended. Positive supported builds cover
default std and isolated explicit std with defaults disabled. Std-disabled
is an unsupported negative case. Retain the exact irigtime consumer line,
actual rustc -V and per-target/features/source/CI evidence. Source overrides
for prepublication CI are separate from crates.io-only release evidence.

### Remaining edition-independent reading acceptance

Review the common text-reader boundary independently of historical definition
coverage: retain every source item and qualification when declaration/basis
metadata is missing, unknown, older or future. Synthetic syntax fixtures do
not prove historical conformance. Complete source-freshness/development
analysis and executable tests before claiming the reader implemented; do not
use baseline aliases/defaults to fill missing historical definitions.
Full edition deltas and compatibility validation remain their later scope.

### Remaining dependency and artifact acceptance

Review redesigned dependency-graph evidence against existing deny.toml and
crate and binary SBOM/checksum/provenance identity/verification before release
implementation. Resolve published types 0.2/core 0.2 from crates.io without
external source overrides; CI overrides are not release evidence. Adopt the
org TRUSTED-PUBLISHING.md binary variant: one trusted-publishing.yml pipeline,
self-attesting reusable builder, attested package cmp/served-copy checks and
one draft-then-publish release with verified assets. This supersedes the old
separate release.yml/cargo-dist plan (owner direction, 2026-11-22). Old
prototype passes/workflow names are not completed evidence. This planning
adds no policy exception, credential or publishing authority.

### Remaining performance evidence

Review parser and whole-recording benchmarks with independent expected-work
inventories before treating timings as evidence. Use core for packet finding,
keep parser/scan phases and byte domains explicit, and label reference-tool
partial work, unsupported inputs and timeouts. Plan bounded CI workloads and
authorized sample comparisons; set numeric budgets only after measurement.
Recording-scan measurement must include ADR-0036 setup-copy-A ownership and
required text copies inside timed traversal. Whole-DATA coalescing and copies
of other data payloads remain excluded. Report allocation counts and payload-copy
bytes from paired untimed instrumentation (test allocator plus copy
accounting), with no new numeric threshold; retain compile-time target
features as well as Cargo features. Owner Q24 drops Criterion during the
restructure; use informational ignored CI benchmark tests, no new dependency.
Q9 requires zero per-packet steady-state non-setup host allocation, analogous
to core L2-HOT-008; qualify the real host paths with untimed instrumentation.
This does not approve the full proposed ADR-0021 scanner design.

The accepted [current-route measurement contract](research/2026-12-12-copy-traversal-measurement-contract.md)
adapts those obligations to standalone ownership, the flat candidate, the paged
public Host and explicit views. It fixes a bounded CI-only matrix and paired
copy/allocation/work evidence; timings remain informational, with no new
performance threshold.
The [implementation](research/2026-12-12-copy-traversal-measurement-implementation.md)
checks inventory in PR CI; heavy observations run only on explicit
workflow_dispatch (owner-authorized cadence change, 2026-12-14). The
first synthetic 36-cell baseline is accepted at main `7ba220eb` from run
48951386539, as recorded in that implementation note. Sample/idmptmat
comparisons and full L1-PERF-001 acceptance remain separate.

### Remaining library guard-rail and coverage acceptance

Review effective library lint enforcement and the existing 80% line-coverage
floor before adding their checks with the first redesigned library code.
Inspect actual package inheritance, failure propagation and measured library
scope at the reviewed head; prototype CI and overall green status cannot
substitute. Keep semantic/requirements coverage and owner gates separate.
This does not approve the remainder of proposed ADR-0020 or resolve #59's
owner-selected std A contract, amended in ADR-0015 (2026-11-28).

Compile-fail fixtures for the guard rails use CI-scripted cargo clippy runs
on fixture crates. Do NOT add trybuild/ui_test or any dev dependency without
owner approval.

### Remaining raw lookup and extension derivations

Review the indexed X/original attachment and V source/vendor derivations
against Joey's 2026-11-28 INT-061/062/063 A sign-offs. Unindexed-original X
mapping is cannot-evaluate; decomposition uses only reviewed registry code
names (106-24R1 baseline until deltas exist), not private/document-only names.
Keep registry basis beside INT-044 labels; no renamed-code alias or heuristic
split. Vendor attribution needs exactly one usable VN agreeing with the path
acronym: INT-036 projection, INT-041 availability, three characters under
section 9.5.13, ASCII case comparison. Otherwise attribution is unconfirmed,
with all evidence/raw bytes. Final rule checks CONCUR at #87 e0a0cce; complete
source/development analysis/review/tests before implementation; unique-path C
and hybrid vocabulary are not selected.

Owner Q4/5 (2026-11-28) selects one-whole-name-part/index * and no partial
wildcards/regex in 0.1; wildcard queries use only reviewed registry patterns.
Exact literal raw lookup works for ANY name, vendor/unknown included. Keep
record qualifications and owner-signed INT-031 access guards; grammar beyond
the selected spelling is not invented by these source/query contracts.

Review structural pattern retrieval alongside exact lookup before query
implementation: retain every raw candidate/location and canonical index
identity without treating collection results as effective values or absence
proof. Keep query representation and private/extension grammar separate;
complete V/X grouping/linkage derivations before their implementation.

### Remaining output derivations

ADR-0037 records the owner's 2026-11-27 extract policy, removing the three
#57 owner holds: existing unrelated regular output refuses unless --force;
write through the non-truncating identity-checked same handle, never
temp-file+rename. Stdout/pipes are allowed without identity proof; a regular
file with unproven identity refuses unless --force. Known input aliases
still refuse. Extract despite findings by default, byte-exact with every
finding reported, with no default always-refuse class. --strict refuses the
listed bad-data kinds and that bad-data class, not informational notes
(owner Q18, 2026-11-28). No all-findings or severity-derived predicate.
Overwrite/identity and raw extraction permissions remain as previously signed.
Remaining design/review item: define Q18 bad-data-class membership beyond
the six listed kinds with an explicit reviewed mapping and named fixtures.
No additional member is decided here; message text or severity cannot supply
membership. This is unfinished derivation, not a new owner-choice hold.

Review executable byte, qualification, identity/race and destination tests
before implementation; owner policy is not completed evidence. --force and
--strict spellings are decided; remaining argument forms need their reviewed
request table. Q26/ADR-0039 supplies report policy; concrete schema/rendering
work and the encoding addendum’s provenance label remain separate. Raw extraction is not semantic or governing use and does
not settle owner-signed INT-031. Other commands' destination policy is not
silently approved. No new atomic replacement/durability promise is made.

The [paged frozen-revision replay contract](research/2026-12-09-paged-lossless-replay-contract.md)
is accepted through #290 (`901d9bb1`); track its
[private implementation](research/2026-12-09-paged-lossless-replay.md). It adapts the lossless-replay/caller-supplied
output boundary to R3c/R4-R5. The standalone writer now follows owner option C
([ADR-0045](adr/0045-write-to-interrupted-without-auto-retry.md)); the
[pre-release implementation](research/2026-12-10-write-to-interrupted.md)
closes bounded progress/error delivery for current adapters. Public paged
qualification handoff remains open. For the deferred 0.2 normalization engine,
retain transformation-specific canonical ordering, line-ending and
counter-rewrite rules with independent byte oracles. Owner scope decision,
2026-12-14: 0.1 keeps the no-implicit-change boundary and has no normalization
engine. The earlier signed policies are retained for 0.2; implement them only
after source/development analysis, review and independent byte oracles.
Review the [edition/syntax analysis](research/2026-11-28-edition-syntax-development-analysis.md)
for scoped counters, equality/framing and declaration-versus-fallback evidence;
keep S1 suspect qualification and actual historical binding coverage separate
from source inspection and planned tests.
Use the [extension/transform analysis](research/2026-11-28-extension-transform-development-analysis.md)
for the shared evidence/explicitness boundaries; it does not implement or
complete review/testing of those policies or their dependencies.
A validates caller region order; built-in Chapter 9 group order, v1 uses
G/T/R/M/P/D/B/S/Q/C/H/V/X, stable within groups and bounded by anchors.
Newline conversion touches only positively identified layout, with explicit
LF/CRLF. Counter rewrite requires complete contiguous distinct 1..k within
range, otherwise refusal. No implicit normalization or L1 scope reduction.

### Remaining session-format and configuration-change evidence

Review same-session ASCII/XML observations without requiring unsupported XML
body parsing or inferring session boundaries. Keep first-record SRCC=1,
fragment disagreement and nearby generic event candidates as separate evidence.
F7 remains indeterminate until event identification and a cited reviewed prior
scope are established; no event type is guessed. Core owns edition-dependent
packet/channel rules. Archived 106-05/07/09/11/13/15/17 header sources are
re-verified in the argument-contract/session-scope research note: setup-only-on-0
begins in the explicit 106-11 rule; 106-13/17 change channel-0 exclusivity.
Owner Q16/17 (2026-11-28) selects the archived 106-11 setup-channel onset,
106-13/15 Format-1-only channel 0 and 106-17+ Format-1/4 content wording in
L1-CH10-005; consume core evidence, never add a tmats reader/route threshold.
The mixture finding uses Complete records only, retaining non-Complete FRMT
as qualified evidence without that finding.
Treating one whole recording as one session requires explicit labelled caller
assertion or supplied session evidence; otherwise scope is unavailable.

### Remaining flex source qualification and acceptance

**Release scope — owner, 2026-12-20:** this is a later-port checklist, not a
production-flex gate for 0.1. Reuse the accepted
[reference qualification evidence](research/2026-12-09-checksum-qualification-implementation.md),
and keep its scripts/CI/evidence unchanged and frozen. The earlier constraints
below remain the compatibility requirements for any later port, not a request
to repeat or expand the completed qualification work now.

Qualify the exact irig106lib reference revision, relevant source/options and
build/runtime environment before implementing bit-for-bit flex compatibility.
Spell out byte/line preparation, filters and complete arithmetic; retain the
accepted D7 quirk rather than silently fixing it. Independently fixed vectors
and arithmetic checks must cover default/inclusion options and bounded edge
cases. Historical prose or wrapper mocks alone are not compatibility evidence.
Raise undefined/platform-sensitive behavior before selecting product policy;
no source vendoring, new dependency or output-format choice is approved here.
Coordinator calls carried after #69: run the reference only in bounded
GitHub CI, with synthetic inputs and no new project dependency. Record output
values and pinned revision/file hashes, never paste reference source into
this repository. Owner Q15 selects original bbaggerman/irig106lib; the
[qualification pin](research/2026-11-28-owner-policy-signoffs.md#flex-qualification-pin)
records exact revision and inspected file hashes. Other revisions/forks are
known differences, not substitute oracles. Output vectors/build/API/arithmetic
qualification still requires bounded GitHub CI; no local execution is implied.

### Remaining checksum command acceptance

Review checksum/verify/stamp command computation as thin library consumers
for explicitly selected eligible records: preserve defined-domain versus
value-verdict distinctions, every refusal/finding and final-byte verified
stamp results. Flex is deferred beyond 0.1 (owner, 2026-12-20); any later
port remains explicitly requested, non-standard and never a G\SHA replacement.
Retain its frozen evidence and compatibility requirements for that later work.
Owner-signed INT-031 gates incomplete/ambiguous access. Public selection defaults,
rendered formats and stamp's remaining destination/eligibility policy stay
separate; ADR-0037 settles extract only.

### Remaining complete-record enumeration acceptance

Review internal all-record enumeration against final evaluated assembly
outcomes: retain distinct records, exact fragment provenance and first-fragment
file order independently of finalization order. Qualifying a record as
Complete does not approve command eligibility or governing use. Preserve
non-Complete evidence and partial-traversal failures without inventing a clean
full inventory. Public selection/numbering, live provisional emission and
report rendering remain their separate owner-review scope. Owner-signed INT-031
explicitly gates incomplete/ambiguous record access; enumeration never approves
its optional labelled split. Owner Q14 confirms first-fragment order (2026-11-28); takeover follows
INT-028 closure, never inventory/completion order by itself.

### CLI command tables and schema review

The [proposed command contract](research/2026-12-12-cli-command-schema-contract.md)
and [schema 1.0](schema/tmats-report-1.0.md) define request/format applicability,
exit and diagnostic shapes and compatibility rules, reviewed through #299.
Joey's seven 2026-12-13 answers are recorded in contract §8. The docs-only
[practicality audit](research/2026-12-13-cli-practicality-audit.md) identifies
standard-backed tasks, missing samples and recommended scope choices. It
changes no release obligation; implementation still needs explicit go-ahead.
Registry-dependent readiness is not inferred from this work.

### Remaining argument-parser acceptance

Review the hand-rolled table-driven mechanism over caller-supplied tokens,
returning request/usage outcomes without I/O, printing or process exit.
Independently cover every implemented reviewed flag/value/error rule; a
synthetic table or help/version pass does not qualify the product grammar.
Do not silently decide held option syntax, defaults, numeric CLI grammar,
non-Unicode handling, output schema or exit mapping through table entries.

### Remaining CLI input and presentation derivations

Review the reusable mounting boundary before implementation: the host owns
data-type dispatch, the fragment adapter checks Format 1 only as a guard,
and assembly still receives required non-fragment boundary observations.
Runner/individual-command reuse must preserve caller streams and host
process lifetime without selecting command-specific presentation policies.

Review the retained content selector and acquisition/failure boundary before
CLI integration; it routes by initial bytes without adding packet finding or
fallback recovery. Review core-backed borrowed DATA/CSDW slicing before
integration. Core owns the single reader and all packet/header trust; no local checksum fallback
is permitted. Record packet-data verification as a core feature request,
with timing decided by the owner. Keep failure use/recovery policy
separate from mechanical bounds/checksum evidence. Owner Q26 A/ADR-0039
now supplies the text/JSON, finding/assumption/suppression and exit contract.
Derive and review concrete schema artifacts, request applicability and
renderers against that policy; internal evidence is not itself a wire schema.

### Known suspect-delimiter diagnostic

Review the [warning-only contract](research/2026-12-20-suspect-delimiter-diagnostic-contract.md)
and its schema mapping before seeking the owner's implementation go-ahead.
Retain the specific C-8 suggestion payload as deferred work for the later
edit contract, rather than removing that obligation.

Owner scope decision, 2026-12-14: plan only a diagnostic for the known
colon-for-semicolon pattern exemplified by Appendix C-8 in 0.1. Keep its
located warning,
recognition evidence and suspect qualification; no edit suggestion, automatic
fix or repair/edit engine. Review the precise trigger, negative/lookalike
cases and report contract before implementation. Preserve semicolon-only
framing and original bytes, and keep unavailable recognition coverage visible.
The owner carried the reviewer's line-break-followed-by-complete-name-and-colon
proposal forward on 2026-11-21; it remains a separate later item, outside this
0.1 scope. Keep Appendix C-8 recognizer coverage visible through the D MML/N,
MNF/N and WP name/index patterns and their source-fixed inventory. The earlier
replacement-edit proposal does
not govern this diagnostic's current scope. S1 sample confirmation remains
pending; this decision supplies no real-recording evidence or sample access.

The next enabling name-registry work follows the
[reviewed-name registry slice plan](research/2026-11-29-reviewed-name-registry-plan.md):
source/readiness evidence, deterministic static generation, bounded Appendix
and release-vocabulary batches, admitted registry discovery, whole-part Q4
selection, then suggest-only recognizer consumers. Name-only coverage does not
advance full semantic registry work from 0.2 or edition deltas from 0.4.
READ-029 needs registry-driven discovery before whole-reader readiness is claimed.
Owner PDF A (2026-11-29) approves the CI-only pinned Poppler pdftotext tool,
no project dependency. The source-producing first slice must deliver PDF-to-row
extraction provenance and --check with tool-version refusal, PDF/raw/row hashes
and human rendered-cell comparison; source cells are never hand-patched.
Later owner direction (2026-11-29) supersedes per-batch/per-table sheets:
ONE all-tables comparison document, preserved under a reviewed size/storage
plan, with progress across sittings and a committed exported owner review.
Owner build-it approval (2026-11-29): build the single document, committing
HTML at the measured 27.6 MB under owner doc B (2026-11-29; ADR-0040),
superseding the former 25 MB storage stop. Fixed CI artifact links and source/row/sheet/manifest/export
hash bindings remain required; no row activation before recorded human review.
AI checks and passing CI do not replace it.

## Queued for the next release (`[Unreleased]`)

`[Unreleased]` is emptied at each release cut; whatever sits above the most
recent dated section in `CHANGELOG.md` is the live queue.

## Design phase (before any new code)

Produced in this order, each reviewed before the next begins:

1. **Use cases and concept of operations** — who reads, writes, validates,
   and extends TMATS, from which sources (Chapter 10 setup records, standalone
   `.tmt` files, telemetry network metadata), and what they need back.
2. **Architecture and data flow** — the lossless ordered attribute store, the
   code-name grammar, the layered attribute registry, the validator, the
   edit/suggestion model, and the Chapter 10 setup-record boundary.
3. **ADRs** — written for the decisions taken so far (`docs/adr/`); two
   architecture ADRs (0020, 0021) are proposed pending the architecture
   review.
4. **L1 → L2 → L3 requirements** — L1 drafted, the trace-matrix script and
   test-marker convention in place (CI-checked); L2 and L3 follow the
   architecture review.
5. **Standards baseline** — the RCC 106 archive (`TelemetryWorks/rcc-106-standards`)
   in place, so every registry entry can cite an edition, table, and row.

### Decisions

Decisions taken so far are recorded in `docs/adr/` (index in
`docs/adr/README.md`). `irig106-cli` will mount the `tmats` commands through
a library in `irig106-tmats-cli` rather than duplicating them (owner
direction, 2026-09-26); the owner-decided organisation is
recorded in the next section.

### Virtual workspace and a reusable CLI library (owner override)

Owner decision, 2026-11-21 (ADR-0035), supersedes ADR-0034 W1 only:

- **W1 (owner-decided):** a virtual workspace, with the library under
  `crates/irig106-tmats/` and the CLI under `apps/irig106-tmats-cli/`, modelled
  on Praevis-Quant/praevis-thetadata. The root contains workspace configuration,
  a shared `[workspace.package]` version and exact-version library path
  dependency under `[workspace.dependencies]`, not a root package. The CLI
  is for testing and simple examples; its documented 0.1 scope is unchanged.

The following coordinator decisions remain unchanged; the owner may override them:
- **W2:** remove the prototype in the restructure change; `prototype-0`
  retains its history. Split the PR if it is too large to review, or return
  to the owner. This does not authorize an unreviewable bulk deletion.
- **W3:** expose both a host-callable `run(args, stdout, stderr) -> exit class`
  that never exits the process and individual command/render APIs, with a
  thin `main`, matching irig106-time.

W1 follows the owner's 2026-09-26 section 25 direction and replaces the
coordinator's root-layout choice, without changing reusable commands. The CLI library holds the argument table, input boundary,
commands, report models and renderers; printing and process exit stay at the
binary edge. The published crate names and lockstep versions do not change.

The restructure affects the CLI targets and public library surface, prototype
retirement, manifest paths only where needed, source roots used by trace/fuzz
checks, documentation and CI. Keep CI green before and after each bounded
change; new library code still requires reviewed design and requirements.

## Specification coverage plan

A section-by-section review of IRIG 106-24R1 Chapter 9 (the baseline
edition) against `docs/ARCHITECTURE.md`, `docs/adr/`, and `docs/L1-REQ.md`
(2026-09-26) found the chapter covered at the section level except for the
items below. They are additions and clarifications, not changes of
direction; each is folded into the architecture, the ADRs, and the L1
requirements before L2 is written. New requirement IDs are assigned in
`docs/L1-REQ.md`, not here.

Checked and not a gap: the Q group's "the first item is numbered 0"
(§9.5.10) refers to element and field offsets, which are values; Q code-name
indices are 1-based like every other group's, so the index-contiguity rule
stands.

### Coverage work items

1. **Prove attribute-level completeness mechanically.** No requirement yet
   says the built-in registry defines every code name in Tables 9-2 through
   9-11 of each supported edition. Add an L1 registry requirement for it,
   verified by a CI check that compares the Chapter 9 table extractor's
   output with the registry: every code name is either defined or explicitly
   excluded with a reason. This check is the standing proof of coverage and
   keeps it current when a new edition is published.
2. **Treat the H group as an extension mechanism.** *Applied with T5
   (ADR-0027, L1-EXT-004, INT-006).* §9.5.12 reserves H for
   user-defined airborne-hardware attributes, tied to G by `H\TA`, with
   `H\ST-n` determining how the rest are interpreted — the same pattern as
   the V group. Extend ADR-0008 and the extensibility requirement to cover H
   (grouping by test item and system type; user-supplied definitions).
3. **Decide the scope of Appendices 9-D and 9-E, and of conversions.**
   Appendix 9-D (floating-point formats) is referenced by `C-d\FPF` and
   S-group enumerations; validating those names is already covered, while
   interpreting raw bits is `irig106-decode`'s work and should be stated as a
   non-requirement. Appendix 9-E (derived-parameter grammar) governs the
   value of `C-d\DPA` when `C-d\DPAT` is `A`. *Resolved by team review T2
   (2026-09-26): the library parses and validates derived-algorithm syntax
   and describes it; evaluation, engineering-unit conversion, and the
   interpretation of floating-point bit patterns are non-requirement NR-007.* Evaluating any C-group conversion to engineering units is stated as
   out of scope either way (it is implied today but not written).
4. **Follow every link, not only the pictured ones.** §9.5.1 b says "Not all
   valid paths are shown" and that all are documented in the "Links to /
   Links from" fields (for example the R-group filtering and overwrite links
   into P, D, and B). Reword the channel-view requirement to follow every
   registry link.
5. **State how nonprintable characters are interpreted.** §9.4.1: TMATS is
   7-bit ASCII and "nonprintable characters will be discarded by the
   destination agency". Keep them in the bytes (lossless), ignore them for
   meaning, and report them.
6. **Warn on `OTH` without an explanation.** Many enumerations offer "OTH –
   Other, define in comments", and §9.2 places nonstandard values in each
   group's comments. **Owner decision needed:** whether a missing comment is
   a warning by default.
7. **Check the §9.4.2 recommendations.** Blanks should not appear in code
   names, keywords, or link values, and link and measurement names should use
   only capitals, digits, and `_`. **Owner decision needed:** warnings by
   default, matching the decision on recommended maximum lengths.
8. **Declare the cover sheet out of scope.** Appendix 9-B concerns exchanging
   physical media; record it as a non-requirement.
9. **Complete the citations.** Appendix 9-F cites IEEE 1588-2008, RFC 1305,
   and RCC 200-16; add RFC 1305 and RCC 200-16 to the standards archive's
   "cited but not mirrored" list (RCC 200 may instead be mirrored, since it is
   an RCC document).

Also carried into L2 (already covered at L1): the §9.4.2 scientific-notation
regular expression, line breaks as insignificant between attributes, one
mission configuration per document, and the D-group location types and
subframes removed as of 106-11 as an edition delta.

### Team design review (in progress)

The team reviewed `docs/ARCHITECTURE.md`, the ADRs, and `docs/L1-REQ.md`
against 106-24R1 Chapter 9 (Appendices 9-A to 9-F) and Chapters 6 and 11.
Their summary: keep the lossless document, owned byte buffer, generated
registry, explicit edits, and library/CLI separation; the main gaps are in
semantic validation, appendix coverage, and setup-record handling. They
raised seven priorities plus further comments; the text is recorded verbatim
in `docs/research/2026-09-26-team-design-review.md`. Each priority is
checked against the archived standard, mapped to the existing documents and
the coverage items above, and planned here. Items are added as they arrive.
Every interpretation the review produces goes into `docs/INTERPRETATIONS.md`,
and **every entry there requires intensive testing and deep analysis during
development** (owner, 2026-09-26): a written analysis across every archived
edition it touches, and tests beyond the focused one, before its code is
written.

**T1. Make the registry an executable specification, with reviewed
interpretations.** *Applied 2026-09-26: `docs/ARCHITECTURE.md` section 4,
`docs/diagrams/data-flow.svg` and `registry-pipeline.svg`, ADR-0022 and
ADR-0023 (with status pointers on ADR-0004, 0005, 0006), and L1-REG-002 to
004, L1-VIEW-004, L1-VAL-005 and 006. Implementation follows L2.* Confirmed against 106-24R1: `C-d\DPNO` has its default
only in prose ("Default is 1.", Table 9-11; the chapter has 107 `Default:`
fields and further prose-only defaults), and `G\106` is "Required when:
Always" (Table 9-2), which a pass over present attributes cannot report
missing. Also found: `C-d\DPNO`'s condition names `C\DCT` without an index,
so the occurrence it refers to needs an explicit interpretation. Mapping:
strengthens ADR-0004, ADR-0006, the registry requirement (L1-REG-002), and
the validation requirements (L1-VAL-001/002); overlaps coverage item 1;
nothing conflicts. Plan:

1. *Two layers per registry entry.* A **source layer** holding the table row
   exactly as printed (parameter, code name, usage-attribute text, definition
   prose) with its citation, produced by the table extractor and never edited
   by hand; and an **interpretation layer** holding reviewed, executable
   rules — conditions in a small defined condition language, the default and
   where it came from (Default field or prose), typed ranges, links — with
   reviewer, review date, and a note wherever the interpretation is not
   literal. A CI check requires every source row to have an interpretation or
   an explicit "not yet interpreted" status; each interpretation stores a
   hash of its source text so a changed row (for example in a new edition) is
   flagged for re-review.
2. *Condition semantics, defined once in a new ADR:* occurrence scope (same
   occurrence, linked occurrence, or document-wide, declared per rule);
   whether a condition follows a link; a missing or invalid dependency makes
   the condition "cannot evaluate", reported as its own finding, never
   silently true or false; whether conditions see defaulted values, declared
   per rule.
3. *Four validation passes* replacing ADR-0006's single pass: present
   attributes (known, allowed, range and type); presence (Required-when and
   R/R Ch 10 Status per applicable occurrence — this detects a missing
   `G\106`); counters and index contiguity; relationships (links resolve,
   keys unique). Each finding names its pass.
4. *Effective values* without changing the document: explicit (value and
   location), defaulted (value and citation), missing, invalid (raw text and
   reason), or ambiguous (for example, conflicting duplicates). Defaults are
   never inserted into the stored bytes (ADR-0002).
5. *Proof and tests:* the completeness check (coverage item 1) also covers
   prose defaults; every reviewed interpretation has tests; the first
   regression tests are "`G\106` absent is reported" and "`C-d\DPNO` absent
   is defaulted to 1".

Documents affected: two new ADRs (two-layer registry with condition
semantics; validation passes and effective values). ADR-0006 keeps its
decision — registry-driven validation with severity policy and user rules —
and its status line becomes "mechanism superseded by" the new validation
ADR, following the rule that records are superseded, not rewritten;
ADR-0004 gains a similar pointer. L1-REG-002 is strengthened, and new L1
requirements cover missing-required detection and effective values.
**Revised by the owner, 2026-11-21 (ADR-0033):** one human sign-off by
the owner plus an independent AI reviewer as a second, non-human check
approves an interpretation. Agents draft with citations; the owner signs.
Record draft author, owner sign-off and independent AI review, and re-review
source changes. This supersedes the 2026-09-26 two-human requirement; planned
review checks must enforce the revised rule, not distinct-human identity.

**T2. Add explicit Appendix 9-E (derived parameter) support.** Verified
against 106-24R1 Appendix 9-E and Table 9-11:

- *Two forms* (§E.1): function style (`C-d\DPAT` = `N`; `C-d\DPA` names an
  operator, a function, or a custom algorithm such as `NEWALG` in §E.9.d, with
  ordered inputs `C-d\DP-n` and constants `C-d\DPC-n`; order carries meaning —
  "the division algorithm assigns the first input measurement as the
  dividend") and formula style (`C-d\DPAT` = `A`; `C-d\DPA` holds an
  expression; inputs and constants are not used).
- *Precedence differs from C*: §E.7 says the grammar "strictly speaking, does
  not match the C language". Table E-6 binds `& ^ |` tighter than `* / %`,
  and `+ -` tighter than `<< >>`. Checked: Table E-6 and the Yacc `%left`
  declarations (Figures E-2/E-3) agree, lowest to highest `,` `?:` `||` `&&`
  `== !=` relational `<< >>` `+ -` `* / %` `|` `^` `&` `**` `! ~` unary minus.
- *Lexical rules* (§E.4–E.5, Lex figures): measurement names of
  alphanumerics plus `$ _ .` (for example `A00.1`); names quoted with `"` or
  `'` (for example `'Air Speed'`); names such as `00A1` versus hexadecimal
  `0x…`; decimal and scientific constants; case-insensitive throughout.
  Table E-9 lists "selected" functions (`sin`, `atan2`, `pow`, …), so other
  names are allowed (custom algorithms).
- *Dependencies*: derived measurements may use other derived measurements
  (§E.5; §E.9.d chains `XA` → `XB` → `XC` → `DMD`), and appear only in the C
  group (§E.1).
- *Triggers*: `C-d\DPTM` (trigger measurand) and `C-d\DPNO` (occurrences,
  default 1 in prose); with a single input and no trigger, "there is only one
  input, which must trigger the calculation" (§E.9.c).
- *Scanner*: a colon is legitimate inside a value — §E.6.b example h is
  `A<B || B<<C ? D : E`, so `C-1\DPA:A?B:C;` is valid. Only the first colon
  of an attribute separates code name from value. Also found: the standard's
  own example `C-6\DCN :DMC;` (§E.9.c) has a blank before the colon, so blanks
  around the code name must be tolerated for interpretation (while kept in
  the bytes).
- *Errata to interpret (owner sign-off and independent AI review)*: Table E-3 prints the equality
  operator as `= =` while the Lex grammar recognises `==`; the figure numbers
  in the body differ from the List of Figures.

Mapping: not covered today (ARCHITECTURE and L1 treat `C-d\DPA` as a plain
string); it answers coverage item 3's open question about Appendix 9-E with a
recommendation; the scanner rule refines ARCHITECTURE point 1 and ADR-0021;
no conflict with any decision. Plan:

1. *A derived-expression component* in the library: a lexer and parser for
   formula style implementing Table E-6 exactly (with the verified Yacc
   declarations as the cross-check), and a binder for function style
   (operator or function name, ordered inputs, constants). Output is an
   interpretable description — an expression tree or a bound function call —
   with spans back to the `C-d\DPA` bytes.
2. *Validation*: syntax errors with locations; arity of known Table E-9
   functions; unknown function names reported as custom algorithms (a
   warning, not an error); inputs and constants used only in the style that
   allows them; unresolved measurement names; and cycles among derived
   measurements.
3. *Dependencies*: for each derived measurement, the measurements it reads,
   resolved to telemetry measurements (R, M, D, B, S groups) or other derived
   measurements (C group), as a graph in the link-graph layer, with cycle
   detection.
4. *Trigger semantics*: the trigger measurand (explicit, or implied by a
   single input), occurrences with its prose default of 1 (an effective value,
   T1), reported with each derived measurement.
5. *No evaluation*: computing values stays with `irig106-decode`, which
   consumes the description; stated as a non-requirement, together with
   engineering-unit conversion (coverage item 3).
6. *Scanner rule*: the first `:` in an attribute ends the code name; every
   later `:` belongs to the value, which ends at `;` (semicolons are not
   allowed in data items, §9.4.2). Blanks around the code name are ignored for
   interpretation and kept in the bytes.
7. *Tests*: every expression and TMATS example in Appendix 9-E (§E.6.b e–h,
   §E.9.a–d, function and formula styles) as fixtures; a precedence test per
   level of Table E-6, including the cases where C would differ; the
   colon-in-value and blank-before-colon cases.

Documents affected: ARCHITECTURE (the derived-expression component, the
dependency graph, the scanner rule), a new ADR (Appendix 9-E: parse,
validate, and describe; no evaluation), ADR-0021 (status pointer for the
scanner rule), L1 (derived-parameter parsing, validation, dependencies,
triggers; the scanner rule; a non-requirement for evaluation).
**Decided (owner, 2026-09-26):** the library parses, validates, and describes
derived parameters; `irig106-decode` evaluates them. Added to the plan: a
reference evaluator that exists only in the tests, to prove the Table E-6
precedence (for example that `2 + 3 & 1` means `2 + (3 & 1)`), and never
ships; and the reading of the errata — `==` is the equality operator (the
grammar is the machine-readable source) and `= =` is accepted with a warning.
*Applied 2026-09-26: `docs/ARCHITECTURE.md` section 5, the data-flow and
derived-parameters diagrams, ADR-0024 (with a status pointer on ADR-0021),
L1-DER-001 to 005, L1-READ-006, and NR-007.*

**T3. Distinguish a setup-record packet from a complete setup record.**
Verified against 106-24R1 Chapter 11:

- *Spanning* (§11.2.7.2): "A single setup record may span multiple
  consecutive packets. When spanning multiple packets, the sequence counter
  shall increment in the order of segmentation of the setup record, n+1."
  The packet body of each Format 1 packet begins with the CSDW, so every
  fragment carries its own CSDW. The maximum packet size is 512 KB
  (§11.2.7.3).
- *No end marker*: nothing marks the last fragment of a setup record, so the
  boundary between one multi-packet record and the next is not defined by the
  standard and needs a reviewed interpretation.
- *Slicing* (§11.2.1.1–11.2.1.4): a 24-byte header (sync `0xEB25`); a 12-byte
  secondary header when packet-flags bit 7 is 1; Data Length "includes
  channel-specific data … and data but does not include packet trailer filler
  and data checksum"; filler of `0x00` or `0xFF` for 32-bit alignment;
  packet-flags bits 1–0 declare an 8-, 16-, or 32-bit data checksum; header,
  secondary-header, and data checksums are defined. The TMATS text is the
  body from offset 4 (after the CSDW) to Data Length.
- *Sequence numbers* are per channel, 8-bit, and roll over after `0xFF`.
- *CSDW* (Figure 11-34) — this confirms the bit positions left open by
  ADR-0009: bits 31–10 reserved; bit 9 FRMT (0 ASCII, 1 XML); bit 8 SRCC;
  bits 7–0 RCCVER. "It is not permissible to have both ASCII and XML
  Chapter 9 TMATS attributes in the same session." When SRCC is 1, "a setup
  record configuration change event packet shall be inserted into the
  stream" before the new setup record.
- *Channel 0* (§11.2.1.1 b): "as of 106-17" channel ID `0x0000` carries only
  setup records and streaming-configuration records.
- *Also found — edition codes*: RCCVER defines `0x07` = 106-07 through
  `0x0E` = 106-22 and reserves `0x0F`–`0xFF`; the header's Data Type Version
  stops at `0x0A` = 106-22. The CSDW therefore cannot distinguish 106-22,
  106-23, and 106-24, and 106-20 has no code. `irig106-time` maps `0x0F` to
  106-23, which contradicts the standard; recorded here for the
  `irig106-types` work (ADR-0009), not changed in this repository.
- *Also found — multiplexer source bits*: `R-x\NSB` gives the number of
  channel-ID high bits that identify a multiplexer source (§11.2.1.1 b), so
  channel views (UC-05) must split channel IDs accordingly.

Mapping: contradicts UC-02 ("each is read independently") and under-specifies
L1-CH10-001, L1-CLI-003, ADR-0019, and the `G\SHA` checksum (which must cover
the assembled record, not one fragment); consistent with ADR-0010 if the
assembler takes bytes, not files. Plan:

1. *Assembly contract.* Fragments enter an assembler with their provenance —
   file offset, channel ID, sequence number, relative time counter, CSDW
   fields, data-type version, and the fragment's TMATS bytes. A complete
   setup record leaves it: the concatenated TMATS body, one CSDW summary, and
   a map from every byte of the body back to its packet and offset (for
   diagnostics). Only complete records enter the document parser.
2. *Assembly rules* (a reviewed interpretation, because the standard defines
   no end marker): fragments of one record are consecutive data type `0x01`
   packets within each channel independently, sequence +1 modulo 256 and
   matching FRMT/RCCVER. Owner clarification 2026-11-23 (INT-011, reconfirmed;
   AI CONCURS on #38 at c623b15): other-channel packets are provenance/information only and never
   stop joining; a same-channel interruption, sequence discontinuity, field
   change or end of input stops the affected run, not proves completeness.
   Retain START and stop reasons for INT-034, including leading-truncation
   evidence. Channel-0 conformance from 106-17 is a separate edition check.
   Anything ambiguous is reported, never guessed.
3. *Slicing rules*, responsibility corrected by ADR-0036: core finds packets,
   supplies validated DATA spans and header/secondary checksum evidence.
   TMATS reads each CSDW prefix/text over current-packet borrowed spans, then
   copies only setup text into managed storage, retaining no core blocks;
   no local packet/data-checksum implementation. Data checksum evidence is
   passed as core provides it (NotChecked until core's owner-scheduled feature).
4. *Checksums*: standard `G\SHA` uses the assembled record in 0.1; the
   labelled flex compatibility feature is post-0.1 (owner, 2026-12-20).
5. *Session rules* reported across setup records: ASCII and XML not mixed;
   SRCC = 1 preceded by a configuration-change event packet; a setup record
   on a channel other than `0x0000` in a 106-17-or-later recording (a
   warning).
6. *Edition codes*: RCCVER `0x0E` reads as "106-22 or later"; reserved values
   are reported as unknown; `G\106` stays the primary edition source
   (ADR-0016).
7. *Channel IDs*: channel views apply `R-x\NSB` to separate the multiplexer
   source ID from the channel ID.
8. *Tests* (synthesized recordings): one-packet and multi-packet records,
   sequence rollover `0xFF` → `0x00`, secondary header present and absent,
   filler, each checksum width, back-to-back records, a configuration change
   with SRCC = 1, an XML record, a sequence gap, a corrupt header checksum.

Documents affected: `docs/USE-CASES.md` (UC-02, UC-17), ARCHITECTURE (the
assembler and the slicing rules; system-context and data-flow diagrams), a
new ADR (the setup-record assembly contract), ADR-0019 (status pointer:
header checksums now verified), L1-CH10-001 and L1-CLI-003 revised, new L1
requirements for assembly, provenance, slicing, and session rules.
**Decided (owner, 2026-09-26): the assembler lives in the library**
(fragments with provenance in, complete records out; no I/O); packet slicing
is now core-owned under the 2026-11-22 owner architecture (ADR-0036);
TMATS slices borrowed DATA directly and copies only setup text into managed
ownership (owner setup copy A); other data payloads remain zero-copy. The multi-packet case
has a named acceptance test, `multi_packet_setup_record_is_assembled`
(`docs/TEST-DATA.md`), and a diagram (`docs/diagrams/setup-record-assembly.svg`).
*Applied 2026-09-26: `docs/USE-CASES.md` (UC-02, UC-17), `docs/ARCHITECTURE.md`
section 6, the system-context and data-flow diagrams, ADR-0025 (with a status
pointer on ADR-0019), L1-CH10-001 and L1-CLI-003 revised, L1-CH10-004 to 006,
L1-CLI-008, L1-VIEW-005.*

**T4. Define counter scopes, key namespaces, and ambiguous links
precisely.** Verified against 106-24R1 Chapter 9:

- *X-group occurrences*: "The values of "x" in "X-x" are not necessarily
  contiguous" (§9.5.14) — an exception to "have no missing values"
  (§9.5.1 a).
- *Nested counters*: 49 distinct counters carry parent indices (for example
  `D-x\MN\N-y`, `B-x\NML\N-i-n-p`, `Q-d\NSF\N-i-n-m-o`) and count items only
  within one parent-index combination; 37 more carry only the group
  occurrence index. Some conditions name counters with no index at all
  ("Allowed when: D\MNF\N > 1"), which is T1's occurrence-scope question.
- *Keys are per attribute, not per file*: `P-d\DLN` lists "Links from: …
  R-x\CDLN …" and "Links to: D-x\DLN, B-d\DLN", and `D-x\DLN` lists "Links
  from: P-d\DLN". Both are keys under "Any attribute with a Links from: is a
  key and must be unique in the TMATS file" (§9.5.1 a), yet they carry the
  same value by design — uniqueness can only mean among the values of the
  same attribute.
- *Case*: "For alphanumeric data items, including keywords, either upper or
  lower case is allowed; TMATS is not case sensitive" (§9.4.2) — so keywords
  and link values compare case-insensitively, not only code names
  (L1-READ-004 names only code names).
- *The two ends of a link can disagree*: `R-x\CDLN-n` and `R-x\EV\DLN-n`
  list "Links to: P-d\DLN, B-x\DLN, S-d\DLN", yet `Q-d\DLN` lists "Links
  from: R-x\CDLN, R-x\EV\DLN-n" — Q appears only on the receiving side. The
  B group's own table names the attribute `B-x\DLN`, while `P-d\DLN` points
  to "B-d\DLN".
- *Link targets overlap*: `B-x\DLN` is linked from both `R-x\CDLN` and
  `P-d\DLN` ("Links from: R-x\CDLN, P-d\DLN, …"), and `P-d\DLN` "Links to:
  D-x\DLN, B-d\DLN". Bus data carried in a PCM stream therefore shares the P
  group's data-link name, and a recorder channel naming that stream matches
  both a P and a B group. What distinguishes them is the channel data type
  (`R-x\CDT-n`); the S and Q groups' own conditions ("Allowed when: R\CDT is
  either …") point the same way.
- *Also found — an erratum in the standard's own example* (**suspect**, see
  below): Appendix 9-C, page C-8 of 106-24R1, prints `D-1\MML\N-1-1:2:
  D-1\MNF\N-1-1-1:1: D-1\WP-1-1-1-1:14;` — colons where semicolons are meant.
  Re-verified at the owner's request: **18** places (a first count of 12 came
  from a scan that skipped every second one), all after a D-group counter in
  D-1 and D-2; D-3 and D-4 are correct; no other delimiter anomaly in the
  appendix; the page image agrees with the text layer; and the same 18 occur
  in every edition since the example appeared in 106-17. A scanner following
  §9.4.2 reads each as one attribute whose value contains the next ones.
  (A first reading that some counters appear with two index depths was an
  artefact of PDF line wrapping, not the standard; the table extractor must
  join wrapped code names.)

Mapping: refines L1-VAL-002 and L1-READ-004, ADR-0022 (the interpretation
layer), ADR-0023 (passes 3 and 4), and the "ambiguous" effective-value state
of T1; affects the Appendix 9-C spec fixture; no conflict. Plan:

1. *Counter declarations* in the interpretation layer: which code pattern
   and which index position a counter governs, and its parent scope (the
   indices held fixed). Contiguity from 1 to N applies per parent-index
   combination unless the registry records a cited exception (the X group).
2. *Link declarations*: each linking attribute names its target attribute(s)
   — its namespace, for example `R-x\CDLN-n` → `P-d\DLN`, `B-x\DLN`,
   `S-d\DLN`, `Q-d\DLN` — a **selector** where the targets overlap (for
   `R-x\CDLN-n`, the channel data type `R-x\CDT-n` of the same channel), and
   its cardinality (exactly one, at most one, or many). The declarations are
   built from both the "Links to:" and the "Links from:" fields; where the two
   sides disagree (Q above) the interpretation records how it was resolved,
   under the owner sign-off and independent AI review. Resolution returns **resolved**,
   **unresolved**, or **ambiguous** (several candidates after the selector,
   all listed); the library never picks one.
3. *Key uniqueness per namespace*: a key must be unique among the values of
   the same attribute, in the scope the registry declares (whole document or
   within a parent occurrence); equal values across linked attributes are the
   link, not a conflict.
4. *Comparison rules*: code names, keywords, and link values compare
   case-insensitively (ASCII case folding); original spelling is kept. Blanks
   in link values are compared as written and reported (coverage item 7).
5. *Suspected missing semicolon* (**suspect**): when a value contains a
   colon followed, after optional blanks, by a complete code name and its own
   colon, report "possible `;` typed as `:`" as a diagnostic only for the known
   Appendix C-8 case (owner scope, 2026-12-14); do not offer a replacement edit
   or split silently (lossless). A colon inside a value
   is otherwise legitimate (`C-1\DPA:A?B:C;`, section 5.4 of the
   architecture), so only a following code name triggers it. The Appendix 9-C
   fixture must retain the standard's text verbatim and independently locate
   the expected warnings; it does not prove a real writer made a typo.
6. *Tests*: X-group occurrences 1 and 5 (no gap reported); nested counters
   across several parent combinations; `P-d\DLN` equal to `D-x\DLN` (no
   conflict); two P groups with the same data-link name (ambiguous link, both
   candidates); a PCM channel whose stream carries bus data (P and B share the
   name; the selector resolves to P); keyword and link-value case variants;
   the Appendix 9-C errata; a derived expression with colons (no diagnostic).

Documents affected: ARCHITECTURE (a section on counters, keys, links, and
comparison), a new ADR (counter scope, link namespace and cardinality, key
uniqueness, comparison rules), ADR-0022 and ADR-0023 (status pointers),
L1-VAL-002 and L1-READ-004 revised, new L1 requirements for ambiguous links
and the suspected-missing-semicolon diagnostic, the link-graph diagram
(cardinality and ambiguity), and `docs/TEST-DATA.md` (the Appendix 9-C
errata).
*Applied 2026-09-26 at the owner's direction: `docs/ARCHITECTURE.md` section
7, `docs/diagrams/link-resolution.svg` (new) and `link-graph.svg`, ADR-0026 (with status pointers on ADR-0022
and ADR-0023), L1-READ-004 and L1-VAL-002 revised, L1-REG-005, L1-VIEW-006,
L1-READ-007, and `docs/TEST-DATA.md`. The erratum and L1-READ-007 stay
suspect (below).*

**T5. Record standards inconsistencies instead of assuming tables are
mechanically complete.** Verified against 106-24R1 Chapter 9:

- *R to Q*: `R-x\CDLN-n` (Table 9-4) lists "Links to: P-d\DLN, B-x\DLN,
  S-d\DLN"; `Q-d\DLN` (Table 9-10) lists "Links from: R-x\CDLN,
  R-x\EV\DLN-n"; §9.5.1 b (h) says "The tie from the R group to the Message
  Data group (S) or Message Structure Definition Group (Q) is from the
  Channel Data Link Name, Sub-Channel Name, or Network Name (R) to the Data
  Link Name (S) or Data Link Name (Q)". `R-x\EV\DLN-n` omits Q the same way.
- *Also found — ties that exist only in prose*: §9.5.1 b (g) and (h) name
  the R group's sub-channel and network names as sources of ties to B, S,
  and Q, yet `R-x\ANM-n-m` (ARINC 429), `R-x\UCNM-n-m` (UART),
  `R-x\MCNM-n-m` (message), `R-x\ENAM-n-m` (Ethernet), and `R-x\CBM-n-m`
  (CAN) have **no "Links" field**, and the B, S, and Q data-link names do not
  list them under "Links from:". Reading both directions of the fields still
  misses these ties.
- *The standard's completeness claim does not hold*: §9.5.1 b says "All valid
  paths are documented in "Links to:" and "Links from:" attributes"; the two
  items above contradict it.
- *H group*: "The only H group attributes defined in this standard are …
  Test Item (code name H\TA) - specifies the item under test and ties the H
  group to the G group" and "Airborne System Type (code name H\ST-n)"; the
  rest is reserved "for those instrumentation organizations that choose to
  use the TMATS standard in this way" (§9.5.12). §9.7 adds that IHAL was
  adopted "to serve the purpose originally intended for the Airborne Hardware
  Attributes (H) group …, which has never been implemented". So H has one
  defined tie (`H\TA` to G) and no table to transcribe. The caption in
  `docs/ARCHITECTURE.md` section 3 is wrong; coverage item 2 already has it
  right.

Mapping: extends ADR-0022 (the interpretation layer gains a register of
inconsistencies) and ADR-0026 (link declarations gain a third source, the
§9.5.1 b prose); corrects `docs/ARCHITECTURE.md` section 3 and the link-graph
diagram; carries out coverage item 2 for H; no conflict. Plan:

1. *An interpretation register* — one entry per place where the standard is
   inconsistent, incomplete, or silent and the design had to choose. Each
   entry has a permanent identifier, the conflicting citations quoted
   verbatim, the chosen behaviour, the reason, the draft author and review evidence
   (ADR-0033 review rule), a status (accepted, or suspect as in S1),
   and **a focused test** that pins the behaviour. A test names its entry
   with a doc-comment marker, and the trace-matrix script reports any entry
   without a test.
2. *Relationships from three sources*: "Links to:", "Links from:", and the
   ties of §9.5.1 b. The registry generator takes the union as candidates;
   every relationship that appears in only one source must have a register
   entry, or the generator's CI check fails. Relationships are generated
   only from reviewed definitions.
3. *Extraction never assumes completeness*: the table extractor also
   reports links that name code names not defined in any table, conditions
   that name unknown attributes, and prose that defines an attribute outside
   the tables (`H\TA`, `H\ST-n`). The coverage check (coverage item 1) counts
   these, so nothing is silently dropped.
4. *H group*: `H\TA` and `H\ST-n` are built-in, with the `H\TA` → G tie
   (read as matching `G\TA`, a register entry); every other H attribute is
   organisation-defined, supplied through the user overlay like V (coverage
   item 2, ADR-0008), and preserved when no definition is given. Fix the
   architecture caption, and add H with its one tie to the link-graph
   diagram.
5. *First register entries* — the inconsistencies and interpretations
   already found, so the register starts complete:
   R → Q from both link sources; sub-channel and network names → B, S, Q
   (prose only, including which name reaches which group); the §9.5.1 b
   completeness claim; `B-x\DLN` printed as "B-d\DLN" in `P-d\DLN`; the
   channel-type selector for overlapping targets (T4); `H\TA` → G;
   `C-d\DPNO`'s unindexed `C\DCT` (T1); unindexed counters in conditions
   such as "D\MNF\N > 1" (T1, T4); `==` against `= =` (T2); the setup-record
   boundary rule and RCCVER `0x0E` as "106-22 or later" (T3); the
   Appendix 9-C colons (T4, suspect S1).
6. *Tests*: an R channel whose data-link name matches only a Q group
   resolves; a message sub-channel name resolves to its S group; `H\TA`
   ties to G; an H attribute with no user definition is preserved and
   reported as organisation-defined; a relationship present in one source
   only is reported by the generator check.

Documents affected: a new register document (for example
`docs/INTERPRETATIONS.md`, becoming generated from the registry's
interpretation files once they exist), a new ADR (the register and
three-source relationship generation), ADR-0022 and ADR-0026 (status
pointers), ARCHITECTURE (section 3 caption; a section for T5), the link-graph
diagram (H), L1 requirements for the register and for relationships from
all three sources, ADR-0008 and L1-EXT for H (coverage item 2),
`scripts/build-trace-matrix.py` (register markers), and
`docs/PROJECT_STRUCTURE.md`.
**Owner decision needed:** whether the register starts now as a hand-written
document that the registry later generates, or waits for the registry.
Recommendation: start it now, seeded with the entries in step 5, so the
findings of T1–T5 are gathered in one place before any code.
**Decided (owner, 2026-09-26): start the register now.** Two more
inconsistencies were found while writing it and entered: the Q group's
condition names the channel type `FBCIN`, which Table 9-4 does not define
(`FBCHIN`; every edition since 106-22), and no B, S, or Q group accepts CAN
data (`CANIN`), so CAN sub-channel names tie to nothing.
*Applied 2026-09-26: `docs/INTERPRETATIONS.md` (INT-001 to INT-013),
`docs/ARCHITECTURE.md` section 8 and the section 3 caption, the
link-graph (H) and registry-pipeline (register, check 5) diagrams, ADR-0027
(with status pointers on ADR-0008, 0022, 0026), L1-REG-006 to 008,
L1-EXT-004, and the register report in `scripts/build-trace-matrix.py`.
Also corrected: the T4 documents gave the D-group fragment counter as
`D-x\MNF\N-y-n`; it is `D-x\MNF\N-y-n-m` (Table 9-7).*

**T6. Separate the TMATS edition, the recording-format version, and the
validation rules selected.** Verified against the archived editions:

- *`G\106` declares the edition that generated the TMATS file, as two
  digits*: "Version of RCC IRIG 106 standard used to generate this TMATS
  file. The last 2 digits of the year should be used. Use a leading 0 if
  necessary." "Range: 0 to 99" (Table 9-2, 106-24R1). `24` cannot tell 106-24
  from 106-24R1 (their Chapter 9 is identical, ADR-0016); "should" makes the
  two-digit form a recommendation, and "0 to 99" admits `4` for `04`.
- *Also found — the format is recent*: the year rule is already printed in 106-15 (INT-015 source correction).
  106-05 and 106-07 say only "VERSION OF IRIG 106 STANDARD USED TO GENERATE
  THIS TMATS FILE", with maximum field size 2 already present; 106-13 also
  has MFS 2 but no year-format wording. Files written to
  earlier editions may hold other forms.
- *RCCVER declares what the recorded data complies with, not the TMATS
  edition*: "Bits 7-0 specify which RCC release version applies and to which
  the following recorded data complies with" (Chapter 11, 106-24R1), whose
  newest code is still "0x0E = RCC 106-22". In 106-07 the same byte was
  CH10VER: "which IRIG-106 Chapter 10 release version the recorder
  requirements and following recorded data are applicable to and comply
  with", with only `0x07` defined.
- *Also found — older recordings declare nothing*: in 106-05 the setup
  record's channel-specific data word is "Reserved. (Bits 31-0)". A 106-04 or
  106-05 recording carries no version, so a reserved or zero value there is
  "not declared", not an error.
- *Therefore the two declarations answer different questions*, and differing
  labels are normal: `G\106` = `24` with RCCVER `0x0E` is consistent (0x0E
  means "106-22 or later"). L1-EDN-002 currently reports "any disagreement
  between sources", and ADR-0016 validates pre-2004 files "against the oldest
  known edition" while saying unknown editions are "not guessed".

Mapping: revises ADR-0016 (a new ADR partly superseding it), L1-EDN-002, and
UC-04; refines INT-012 and ARCHITECTURE section 6.5; touches `docs/CLI.md`
(what `tmats` shows); no conflict with T1–T5. Plan:

1. *Two declarations, kept apart and preserved*:
   - **TMATS edition declared** — `G\106`'s raw value and its reading: the
     candidate editions (`24` → 106-24 or 106-24R1), or "unrecognised" for a
     value that is not a year of an edition (kept verbatim, never guessed).
   - **Recording-format version declared** — per setup record, the CSDW's
     RCCVER/CH10VER raw value and its reading for the recording's era
     (`0x0E` → "106-22 or later"; reserved in 106-07's table; "not declared"
     where the field did not exist).
   Neither is rewritten from the other.
2. *No automatic conflict finding*: differing declarations are shown side by
   side and are not a finding by default — TMATS written to one edition may
   legitimately describe a recording that complies with another. A user who
   wants them flagged adds a rule (ADR-0006).
3. *The validation edition, selected and labelled*: the report states the
   edition whose rules were applied and **its basis** — caller override;
   declared by `G\106`; or an explicit **fallback** with its reason (for
   example "`G\106` missing: rules of 106-22 or later taken from RCCVER" or
   "baseline 106-24R1"). When `G\106` has two candidates with identical
   Chapter 9 rules, either may be named; when their rules differ, the choice
   is a reviewed interpretation.
4. *Compatibility checking is not validation*: for pre-2004, unrecognised,
   or future editions, the library does not claim to validate against the
   file's edition. It may run a **compatibility check** against a named
   edition (106-04, or the baseline) when the caller or the default policy
   asks, and every report calls it that. This reconciles ADR-0016's two
   statements.
5. *Register entries*: `G\106`'s two digits and the 106-24/106-24R1 pair;
   `G\106` forms before 106-17; RCCVER meaning and "not declared" before
   106-07 (refining INT-012).
6. *Tests*: `24` with `0x0E` gives no finding and names 106-24R1 as the
   rules applied, declared by `G\106`; `4` is read as 106-04 with a note;
   `G\106` missing gives a labelled fallback; `96` gives a compatibility
   check against 106-04 and never "validated against 106-96"; a 106-05
   recording's zero CSDW is "not declared"; `2024` is unrecognised and
   preserved.

Documents affected: a new ADR (partly superseding ADR-0016), ADR-0016
(status pointer), L1-EDN-002 revised and new L1 requirements for the
declarations and the labelled validation basis, `docs/USE-CASES.md`
(UC-04, UC-06), ARCHITECTURE (section 6.5 and a section for T6),
`docs/INTERPRETATIONS.md`, and `docs/CLI.md`.
**Owner decision needed:** the default when `G\106` is missing or
unrecognised and no override is given — (a) apply a labelled fallback
(RCCVER's edition, else the baseline) and continue, or (b) validate nothing
edition-specific and ask for an override. Recommendation: (a), because a
labelled fallback is still useful and says plainly what it is.
**Decided (owner, 2026-09-26): (a), a labelled fallback** — RCCVER's
edition (for `0x0E`, the newest it covers), else the baseline.
*Applied 2026-09-26: ADR-0028 (with a status pointer on ADR-0016),
`docs/ARCHITECTURE.md` section 9 and section 6.5, a new diagram
`docs/diagrams/edition-basis.svg`, L1-EDN-002 revised, L1-EDN-005 and 006,
`docs/USE-CASES.md` (UC-04, UC-06), INT-014 to INT-017 (and INT-012
cross-referenced), and `docs/CLI.md`.*

**T7. Complete the edit and checksum contracts before committing to the
APIs.** Verified against 106-24R1 and our documents:

- *What is hashed*: "The entire contents of the TMATS file except the
  characters from "G\SHA:" to the following ";" (inclusive) shall be used to
  calculate the checksum" (Table 9-2); "If the TMATS includes a G\SHA code
  name, all text between the "G\SHA" and the following semicolon, inclusive,
  shall be discarded for the purposes of digest calculation" (Chapter 6
  §6.2.3.11 f). Separators around the item — a line break added on
  insertion — are outside that range and are hashed, so a digest computed
  before the item is inserted is wrong. Stamping must hash the final emitted
  bytes.
- *What is not defined*: both texts speak of one item and "the following
  semicolon". Neither says what to do with two `G\SHA` items or one with no
  following semicolon; and since "TMATS is not case sensitive" (§9.4.2),
  `g\sha` is the same code name. Chapter 6 also requires "64 lower-case
  hexadecimal characters" while Table 9-2 says only "hex characters".
- *X extensions*: §9.5.14 covers renumbering ("the extension code could be
  updated to preserve the link") and says "no new values may be added", but
  not what happens when the original attribute is removed.
- *Our gaps*: ADR-0007 makes edits a patch list and ADR-0014 suggests a stamp
  edit when `G\SHA` is stale, but nothing defines overlapping patches, edits
  that name items from an older revision, edits to duplicated attributes,
  renumbering onto an index already in use, or orphaned extensions.
  L1-WRT-006 asks for output that "passes validation" while "reporting what
  the caller must still supply", which cannot both hold; UC-13 says the same.
- *Also found — Chapter 6's own examples*: the `.TMATS WRITE` and `.TMATS
  READ` examples send `G\DSI\N=18;`, `=` where §9.4.2 requires `:`; and the
  example setup file carries `G\SHA:0;`, a value the Range ("integer
  followed by "-" followed by hex characters") does not allow.

Mapping: refines ADR-0007 and ADR-0014 (a new ADR for transactional edits
and the stamping contract), revises L1-WRT-003, L1-WRT-006, and L1-SUM-002,
revises UC-10, UC-13, UC-15, and the edits-and-checksum diagram; adds
register entries; no conflict with T1–T6. Plan:

1. *Edit targets*: every edit names its item by an item ID bound to one
   document revision, or by code name. Defined outcomes, each a rejection of
   the whole set with a finding naming the items involved:
   - **overlapping patches** — two edits in a set touching the same bytes or
     the same item (no order-dependent merging); inserts at one position keep
     the set's order;
   - **stale item IDs** — an ID from another revision; never re-targeted by
     guess;
   - **duplicate attributes** — a code name with several items is ambiguous
     unless the edit names one item ID or says "every occurrence";
   - **renumbering collisions** — a target index already in use, unless the
     same set moves the occupant (a swap or permutation is validated as a
     whole); counters change only if the set says so, with a suggested
     counter edit otherwise;
   - **extensions whose original is removed** — rejected unless the set also
     removes or re-targets them, or the caller explicitly keeps them as
     orphans, which are then reported (§9.5.14's "preserve it").
2. *Transactional edits*: **validate** the set (targets, the rules above,
   and that new text is well formed — code names parse, values contain no
   `;`); **apply** it atomically as a new revision, the original untouched
   and nothing changed on any failure; **rebuild** the derived state it
   affects (index, link graph, derivation graph, effective values — first by
   rebuilding in full, measured by the benchmarks); **verify** by re-reading
   the emitted bytes and checking they hold exactly the intended attributes
   and, when the set stamps, that the emitted checksum verifies.
3. *Stamping contract*: the stamp is the last step of a transaction. The
   writer emits the final bytes with the `G\SHA` item in place (with the
   document's own separator and line ending), computes SHA-256 over every
   emitted byte outside that item, writes the value inside the item (which
   cannot change the digest), and re-verifies.
4. *`G\SHA` diagnostic policy*, each a register entry: `g\sha` in any case is
   the code name, text inside a value never is (D6); **two or more items** —
   an error, verification reports "ambiguous" and never "match", and stamping
   is refused until one remains (a suggested removal); an item with **no
   following semicolon** — an error, verification reports "malformed", and
   stamping suggests the terminator; **upper-case hex** — verified as a
   match of the digest with a warning, because Chapter 6 requires lower
   case.
5. *Generator (L1-WRT-006, UC-13)*: with sufficient input, output passes
   validation for the selected edition; with insufficient input, the result
   is an **incomplete draft** plus missing-input findings, never presented
   as valid and never filled with invented values.
6. *Chapter 6 errata*: `G\DSI\N=18;` is read as the standard requires — no
   colon, so a missing-delimiter finding — with a suggested edit replacing
   `=` by `:` when the text before it is a complete code name; `G\SHA:0;` is
   verified as malformed. Both go into `docs/TEST-DATA.md` as fixtures.
7. *Tests*: each rejection above; a failing set leaves the document
   unchanged; a swap renumber succeeds; stamp by insertion with a new line
   then verify (the team's case); `G\SHA` first, middle, last (D5), in a
   value (D6), duplicated, unterminated, in lower and upper case; generator
   with full and with insufficient input; the Chapter 6 examples.

Documents affected: a new ADR (transactional edits and the stamping
contract; status pointers on ADR-0007 and ADR-0014), ARCHITECTURE (a section
for T7; the edits-and-checksum diagram), L1-WRT-003, L1-WRT-006, and
L1-SUM-002 revised, new L1 requirements for the transaction and the stamp,
`docs/USE-CASES.md` (UC-10, UC-13, UC-15), `docs/INTERPRETATIONS.md` (the
`G\SHA` policy, orphaned extensions, the Chapter 6 errata — each marked for
intensive testing and deep analysis), `docs/TEST-DATA.md`, and `docs/CLI.md`
(`stamp`).
**Historical proposal (2026-09-26); F1 was coordinator-decided by ADR-0034 and owner-approved 2026-11-23 (INT-021).** Owner decisions requested then: (1) the duplicate-`G\SHA` policy — recommended:
an error, "ambiguous", never "match", stamping refused until one remains;
(2) orphaned extensions — recommended: reject the removal unless the set
handles them or the caller explicitly keeps orphans; (3) the Chapter 6 `=`
suggestion — recommended: offer it, marked **suspect** like S1 until real
data shows whether writers produce it.
**Owner direction (2026-09-26): apply T7, and hold the three decisions** as
follow-ups F1–F3 (below) until their meaning and consequences are explained
in detail; the recommendations above are not adopted.
*Applied 2026-09-26 without F1–F3: ADR-0029 (with status pointers on
ADR-0007 and ADR-0014), `docs/ARCHITECTURE.md` section 10, a new diagram
`docs/diagrams/edit-transaction.svg`, L1-WRT-003, L1-WRT-006, and L1-SUM-002
revised, L1-WRT-007 and L1-SUM-004, `docs/USE-CASES.md` (UC-10, UC-13,
UC-15), INT-018 to INT-020 (decided) and INT-021 to INT-023 (open),
`docs/TEST-DATA.md` (errata E3, E4), and `docs/CLI.md`.*

**T8. The 106-24R1 spec alignment review (2026-09-27).** The team reviewed
local HEAD `da59b01` against 106-24R1 Chapters 9 and 11, ran the test suite,
and reproduced prototype defects; their text and reproductions are in
`docs/research/2026-09-27-spec-alignment-review.md`. Checked against the
archive and the design documents; the owner accepted all six
recommendations on 2026-09-27 ("Yes to all three, go ahead").

| Point | Verdict | Applied |
|-------|---------|---------|
| Five prototype defects (PCM D/F meanings; `G\DST` `STO`; CSDW bit 9; RCCVER over `G\106`; lenient recovery) | all confirmed against 106-24R1; all but the RCCVER override were already in the 2026-09-25 prototype review, and the design (ADR-0028) already separates the declarations | regression tests P1–P5 in `docs/TEST-DATA.md` |
| SRCC judged by byte identity (INT-029) | correct: reordered or re-cased attributes would be called an unannounced change, against Chapter 9 §9.4.2 and this project's own L1-READ-004 | INT-029 revised: identical, same configuration, changed configuration, not comparable; `srcc_compares_configuration_not_bytes` |
| "106-22 or later" (INT-012, INT-017) | mostly correct: the table says "0x0E = RCC 106-22"; that 106-23 to 106-24R1 keep the code is an observation, not a guarantee. Also found: 106-20 keeps `0x0D` ("RCC 106-19") the same way | ADR-0032; INT-012, INT-017, L1-CH10-006, `docs/ARCHITECTURE.md`, `docs/TEST-DATA.md`; the same wording in `irig106-time` |
| Record completeness (INT-011 against INT-031) | correct: the same conditions meant "finished" in one and "incomplete" in the other | ADR-0031 and INT-034 (complete, incomplete, ambiguous); INT-011 and INT-031 aligned; `setup_record_completeness_outcomes` |
| The README does not say the code is a prototype | correct | a notice at the top of `README.md` (and of `irig106-time`'s) |
| Prove a small registry slice first, with independently sourced fixtures | agreed; matches ADR-0016 and the tests-first order | first slice: the G group and the P group's D and F attributes, the families the prototype got wrong |

Decided (owner, 2026-09-27, "Yes, use 106-20"): RCCVER `0x0D` falls back to
106-20's rules, as `0x0E` falls back to 106-24R1's (ADR-0032, INT-017).

### Suspect findings to confirm against real data

Findings accepted into the design but held in doubt by the owner until they
are checked against real recordings (the local-only sample data of
`docs/TEST-DATA.md`). Each stays listed here until that check is done and
its result recorded in `docs/research/`.

| # | Finding | Owner's concern | Check against real data |
|---|---------|-----------------|-------------------------|
| S1 | Appendix 9-C erratum: 18 attributes ended with `:` instead of `;` (106-17 onward), and the "possible `;` typed as `:`" diagnostic built on it (L1-READ-007, ADR-0026). | "Lets still mark this as suspect so when we run against real data we dont forget I have some concerns." (2026-09-26) | Run the reader over every local sample; count and review each "possible `;` typed as `:`" diagnostic and each value containing `: ` followed by a code name; record whether real TMATS writers produce the pattern, whether any legitimate value triggers it (false positive), and whether the default severity (warning) is right. |

### Follow-ups for the owner

Questions the owner has asked to understand in depth before deciding. Each
stays open — and the implementation chooses no behaviour for it — until the
owner decides; the decision is then recorded in
`docs/research/2026-09-25-owner-direction.md` and applied here.

| # | Question | Why it is open | Where it lands |
|---|----------|----------------|----------------|
| F1 | **Owner-approved, 2026-11-23, under ADR-0033; AI CONCUR at #30 head 13173b0.** Duplicate SHA items are indeterminate. | List every occurrence, preserve every byte, never claim positive verification, and refuse stamping until fixed. Review and test evidence still required. | INT-021; ADR-0034 |
| F2 | **Owner-signed A, Joey, 2026-11-28:** refuse deletion while X items attach or may attach with unresolved/ambiguous/cannot-evaluate evidence; list every attached/possibly attached X item. Cascade is a separate explicit edit (0.5). | Final rule CONCUR at #87 e0a0cce; source/development/test evidence still needed; never guess attachment. | INT-022; L1-WRT-003; ADR-0029 |
| F3 | **Owner-signed A, Joey, 2026-11-28:** suggest-only `=` to `:` when the complete code name is recognized and no colon occurs; never automatic. | Final rule CONCUR at #87 e0a0cce; source/development/test evidence still needed; raw reading/finding stays. | INT-023; `docs/TEST-DATA.md` E3 |
| F5 | **Decided 2026-09-26: A**, with C possible later (ADR-0030). Does `irig106-core` depend on `irig106-tmats`, or do the tools join them? | Raised by `docs/TMATS-IN-CHAPTER-10.md` section 1.6; proposal in section 2.4 (core stays structural and independent; checking packets against TMATS belongs to the layer holding both) awaits the owner. | `docs/TMATS-IN-CHAPTER-10.md` section 2.4; ROADMAP X3 |
| F6 | **Decided 2026-09-26: yes** — L1-REL-003, a CI check added with the first new library code. Must the library build for WebAssembly (a CI check that the plain library compiles for a `wasm32` target), so studio's browser build can use it? | Raised by `docs/TMATS-IN-CHAPTER-10.md` section 4.8. ADR-0015 moved WASM *bindings* out of the library; building the plain library for WebAssembly is a separate question. The library already performs no I/O (L1-IO-001), which is the main condition. | ADR-0015; a possible L1 requirement and CI job |
| F7 | **Owner-approved, 2026-11-23, under ADR-0033; AI CONCUR at #30 head 13173b0.** Require verified identification; report indeterminate meanwhile. | Never guess a packet type. The event identity still needs evidence; the decision does not supply it. | INT-030; L1-CH10-005; ADR-0034 |
| F8 | **Approved 2026-09-26 and applied**, except the notes for the other repositories (8.6), which wait for the owner to say where they are written. Approve, change, or reject the proposals of `docs/TMATS-IN-CHAPTER-10.md` section 8: use cases UC-18 to UC-20, requirements L1-VIEW-007 to 009, the release plan changes R1–R8, the documents to update (8.5), and the notes for the other repositories (8.6). | Section 8 found the planned releases predate T3–T7 and the consumer contracts; in particular L1-SUM-004's stamp (0.1) needs a transaction due in 0.5 (R2), and L1-CH10-008's differences (0.2) need a comparison due in 0.5 (R3). | `docs/TMATS-IN-CHAPTER-10.md` section 8; "Planned releases" |
| F9 | **Adopted 2026-09-26** (map in `irig106-docs/src/coverage.md`; Chapter 5 kept at very low priority; `irig106-time` next). Adopt the plan for covering the rest of IRIG 106 ("Covering the rest of IRIG 106", below)? | The owner asked (2026-09-26) whether other chapters need a document like `docs/TMATS-IN-CHAPTER-10.md`. | the ecosystem's repositories; `irig106-docs` |
| F4 | What does processing the TMATS setup record give the rest of Chapter 10 processing — `irig106-core`, `irig106-decode`, and the other consumers? | "When I am processing a CH.10 file what do I expect processing the TMATS packet to provide to the other parts of the processing … We need to document this in great detail." (2026-09-26) | `docs/TMATS-IN-CHAPTER-10.md` — outline approved 2026-09-26; all eight sections drafted for review |

**F5 broken down** (owner direction, 2026-09-26: "break down F5 so I can
answer").

*What `irig106-core` is.* Its crate description is "structural traversal and
packet parsing": walk a recording packet by packet, check headers and
checksums, and hand out each packet's header and body. It is a placeholder
today.

*The work in question.* Reading a recording well needs a check that no one
has placed yet: comparing the packets against the setup record that governs
them. For example — a packet on a channel the setup record does not list; a
packet whose data type differs from its channel's `R-x\CDT-n`; data on a
channel marked disabled (`R-x\CHE-n`); data packets before any setup record;
a configuration change (SRCC) without the event packet that must precede it
(Chapter 11 §11.2.7.2). The question is where that check lives, and
therefore whether `irig106-core` must be built with `irig106-tmats` inside
it.

*Option A — `irig106-core` does not depend on `irig106-tmats`* (proposed in
`docs/TMATS-IN-CHAPTER-10.md` section 2.4).
- Core stays a fast structural reader, usable when the TMATS is missing,
  damaged, or not wanted, and quick to build.
- Core still serves `irig106-tmats`: it produces the setup-record fragments
  (ROADMAP X3) as plain data.
- The check lives in `irig106-tmats` as a function that takes a plain
  summary of the packets (channel ID, data type, offset, sequence) and the
  description, and returns findings. The tools (`irig106-cli`, studio,
  ch10-reader, index) call it.
- Consequence: every tool must remember to call the check; a shared helper
  reduces that to one line.

*Option B — `irig106-core` depends on `irig106-tmats`.*
- Core builds the description while it reads and checks each packet as it
  goes: one call gives a checked stream.
- Consequence: core cannot be built or used without the TMATS library and
  its registry tables; every user of core pays for them; core's releases
  wait on `irig106-tmats`'s; and a structural reader starts making
  configuration judgements, which blurs the line between the two crates.

*Option C — a third crate joins them.* A small crate (for example a
"recording session" crate) depends on `irig106-core` and `irig106-tmats`
(and later `irig106-decode`) and offers one API: packets paired with the
description that governs them, already checked.
- One place for the check and for "which setup record governs this packet"
  (`docs/TMATS-IN-CHAPTER-10.md` section 5), with core and the TMATS library
  both independent.
- Consequence: one more crate to design, version, and publish.

*What each answer changes.* A: X3 as written; a checking function and its
L1 requirement here; section 4 contracts say which tool calls it. B: X3
grows (core takes a dependency and the check); `irig106-core`'s placeholder
design changes; this library must keep its API stable for core. C: a new
repository or crate enters the ecosystem plan; sections 4 and 5 point to
it.

*Recommendation:* A now — it decides nothing that C cannot build on later —
and revisit C if the tools start repeating the same joining code.

*Clarification (owner's question, 2026-09-26: are A and C the same code in
different places?).* Largely yes. Two pieces of code are involved:

1. **The check** — packets against the governing description. In both A and
   C it is the same function, in `irig106-tmats`, taking plain data.
2. **The joining loop** — open the recording, walk it with `irig106-core`,
   hand setup-record fragments to `irig106-tmats`, keep track of which
   description governs the packets that follow, call the check, and pass
   each packet with its description on to `irig106-decode`. In **A** this
   loop is written in each tool that needs it (or in a helper one tool
   owns); in **C** it is written once, in its own crate, and every tool uses
   it.

So the difference is not what the code does but whether the joining loop is
shared: A lets it be repeated; C makes it a crate. Choosing A now does not
lose anything, because moving the loop into a crate later is a move, not a
rewrite — the check stays where it is.

*Where `irig106-types` fits.* Option A only works if `irig106-core` and
`irig106-tmats` can exchange data without depending on each other. The
shared types crate is what makes that possible: the plain data that crosses
between them is defined in `irig106-types`, which both depend on. Beyond the
edition, the data-type codes, and the setup-record CSDW layout already
planned there (X2), that would mean:

- the **setup-record fragment with its provenance** (bytes; file offset,
  channel ID, sequence number, relative time counter, CSDW fields,
  data-type version) — what core produces and the assembler takes
  (ADR-0025);
- a **packet summary** (channel ID, data type, offset, sequence number,
  relative time counter) — what core produces and the check takes.

With those in `irig106-types`, core produces them, `irig106-tmats` consumes
them, and neither crate knows the other exists. `irig106-types` must stay
small and hold only such plain data; anything with behaviour stays in the
crate that owns it.

**Plan for F4.** Input: the survey of the other repositories
(`docs/research/2026-09-26-consumer-survey.md`) — no repository yet states
most of what a decoder needs from TMATS. The document
`docs/TMATS-IN-CHAPTER-10.md` answers the question in these sections:

1. *What `irig106-tmats` is for* — its purpose in one page: turn the setup
   records of a recording (or a TMATS file) into a verified, queryable
   description of the recording; what it deliberately does not do (read
   files, decode data, evaluate conversions).
2. *Where TMATS sits in Chapter 10 processing* — a diagram: file →
   `irig106-core` (packets) → setup-record fragments → `irig106-tmats` →
   the description → `irig106-decode`, `irig106-time`, `irig106-index`,
   `irig106-studio`, `irig106-ch10-reader`, `irig106-cli`; and
   `irig106-write` in the other direction.
3. *What the description answers*, one question at a time, each with the
   Chapter 9 attributes that answer it (verified and cited from 106-24R1),
   what the library returns (views, effective values, link results), and
   which consumer needs it: what is channel N, and is it enabled; how are its
   packets packed; what format do its data follow (PCM frame, bus messages,
   message data); where is each measurement in that format; how is each
   measurement converted to engineering units, and how are derived
   parameters defined; which channel carries time, in what format; which
   edition and recording version the file declares; is the TMATS intact.
4. *Contracts per consumer* — for each repository: what it gives
   `irig106-tmats`, what it gets back, what it must not do itself (for
   example, parse TMATS text, or find setup records by channel ID alone).
   Issues in a consumer's current code are recorded in that consumer's
   repository, not here.
5. *Configuration over a recording* — several setup records, the
   configuration-change bit, and how a consumer learns which setup record
   governs which packets.
6. *When TMATS is missing, wrong, or disagrees with the data* — no setup
   record, XML, a damaged record, channels in the data but not in TMATS and
   the reverse, disabled channels, data types that differ.
7. *A worked example* — the standard's own Appendix 9-C recording traced
   from a recorder channel to its PCM format, a measurement's location, and
   its conversion: exactly what `irig106-decode` would receive.
8. *What changes as a result* — new use cases (time source, configuration
   over a recording, checking packets against TMATS), new or revised L1
   requirements, register entries, and notes for the other repositories,
   written in those repositories where the owner directs — proposed for the
   owner's review, with no issues filed elsewhere.

Method: every attribute and rule cited is verified against the archived
standard first, the findings recorded in `docs/research/`; sections are
written one at a time for the owner's review, each with a diagram where it
helps.

### Covering the rest of IRIG 106 (adopted, follow-up F9)

**Adopted by the owner, 2026-09-26, with two changes:** Chapter 5 stays in
scope under `irig106-decode` at very low priority, and the contract
documents are written in the order `irig106-time`, `irig106-decode`,
`irig106-core`, `irig106-write`. **The map now lives in `irig106-docs`,
`src/coverage.md`** (committed locally there); it governs, and the text
below is the proposal as it was adopted.

The owner asked (2026-09-26): "are we going to expect an additional
document for like chapter 11 in order to cover the entire irig106
specification?" Proposal: not one document per chapter here, but one
document of the same kind in **each repository, for the chapters it owns**,
and one **map** of the whole standard in `irig106-docs`.

- `docs/TMATS-IN-CHAPTER-10.md` is this repository's contract: what the
  TMATS library gives everyone else. It already cites Chapters 6, 10, and
  11 wherever TMATS meets them, and needs no sister document here.
- Each other repository would carry its own contract document with the same
  sections (purpose, place in the pipeline, questions answered, contracts,
  failures, a worked example, consequences), for the chapters it owns.
- `irig106-docs` would hold a coverage map: every chapter of 106-24R1, its
  owning crate and document, or why it is out of scope — so "the entire
  specification" is accounted for in one place.

Proposed owners, by chapter of 106-24R1 (from the archive manifest):

| Chapter | Title | Proposed owner |
|---------|-------|----------------|
| 1 | Introduction | `irig106-docs` (terms, the map itself) |
| 2 | Transmitter and Receiver Systems | out of scope (RF equipment); the TMATS T group describes it |
| 3 | Frequency Division Multiplexing Telemetry Standards | out of scope; the TMATS M group describes subcarriers |
| 4 | Pulse Code Modulation Standards | `irig106-decode` (PCM frames, which the TMATS P group describes) |
| 5 | Digitized Audio Telemetry Standard | `irig106-decode`, at very low priority (owner, 2026-09-26) |
| 6 | Recorder & Reproducer Command and Control | `irig106-tmats` for §6.2.3.11 (`.TMATS`, the checksum); the rest out of scope unless a recorder-control crate is started |
| 7 | Packet Telemetry Downlink | `irig106-decode` (Chapter 7 formats, which `P-d\C7` describes) |
| 8 | Digital Data Bus Acquisition Formatting Standard | `irig106-decode` (bus data in PCM, which the B group describes) |
| 9 | Telemetry Attributes Transfer Standard | `irig106-tmats` |
| 10 | Digital Recording Standards | `irig106-core` (recording files and their organisation), `irig106-write` |
| 11 | Recorder Data Packet Format Standard | `irig106-core` (packet structure), `irig106-decode` (data-type bodies), `irig106-time` (time packets), `irig106-tmats` (setup-record packets) |
| 12 | Randomization Methods for Telemetry Systems | `irig106-decode` (derandomising, which `P-d\D7` and `P-d\D8` describe) |
| 21–28 | Telemetry Network Standard (TmNS) | out of scope for now. TmNS is IRIG 106's network-based telemetry: "The TmNS approach leverages existing standardized Internet protocols", adding bidirectional links to PCM telemetry (Chapter 21). Its Chapter 23, Metadata Configuration, defines the Metadata Description Language (MDL) that describes "the configuration of the components in a telemetry system" — TmNS's counterpart of TMATS — and reuses the TMATS XML schema for PCM formats ("The MDL schema requires the tmatsP:PCMFormatAttributesType"). A candidate for a future crate, and a reason to design XML TMATS support (deferred, ADR-0015) so that MDL could reuse it. |
| Annexes A.1–A.4 | PAM, magnetic tape, ADARIO, ARMOR | out of scope |

## Work for other repositories

Findings and decisions made here that require changes in sibling
repositories. This repository does not change them; each item is carried to
its repository as a tracked issue (link added when filed) and removed from
this list once that repository has it.

| # | Repository | Item | Source here |
|---|------------|------|-------------|
| X1 | `irig106-time` | Edition code `0x0F` is mapped to 106-23 (`src/version.rs`), but 106-24R1 Chapter 11 Figure 11-34 defines RCCVER `0x07`–`0x0E` (106-07 to 106-22) and reserves `0x0F`–`0xFF`; `0x0E` reads "RCC 106-22" (unchanged through 106-24R1, ADR-0032), and 106-20 has no code of its own. The version table in its `docs/ROADMAP.md` also omits 106-20 and 106-24. | ROADMAP T3; ADR-0025 |
| X2 | `irig106-types` | Define `Irig106Version` (`#[non_exhaustive]`, with an unknown value, RCCVER mapping per Figure 11-34), the Chapter 10/11 data-type codes and data-type-version field (Table 11-4, §11.2.1.1 e), and the Computer-Generated Format 1 CSDW (bits 31–10 reserved, bit 9 FRMT, bit 8 SRCC, bits 7–0 RCCVER); then remove the duplicate enum from `irig106-time` (fixes X1). Keep the packet header's data-type-version codes (§11.2.1.1 e) and the setup record's RCCVER codes (Figure 11-34) as two separate mappings: the same number names different editions in each (`0x09` is 106-19 in one and 106-11 in the other). Also define the plain data that crosses between `irig106-core` and `irig106-tmats` (F5 = A, ADR-0030): the setup-record fragment with its provenance, and the packet summary. | ADR-0009; ADR-0025 |
| X3 | `irig106-core` | When its packet reader exists, it takes over slicing from the `tmats` CLI (header, optional secondary header, Data Length, filler and checksums, header-checksum verification) and supplies setup-record fragments with provenance to this library's assembler. It depends on `irig106-types`, not on `irig106-tmats`, and produces fragments and packet summaries as `irig106-types` data (F5 = A, ADR-0030). | ADR-0019; ADR-0025 |
| X4 | `irig106-ch10-reader` | Report a mid-recording setup-record change by default, in one line naming what changed; assemble setup records that span several packets before reporting TMATS presence or size; replace the Windows guide's external extraction advice with `tmats extract`. | USE-CASES §5 and §7 (question 3); ADR-0025 |
| X5 | `irig106-studio` | Recorded in that repository: `docs/TMATS-ISSUES.md` (TI-1 to TI-10, committed locally 2026-09-26). | owner-direction entry 24 |
| X6 | `irig106-decode` | Evaluate derived parameters from this library's description (expression tree or bound call, derivation graph, trigger and occurrences), and own engineering-unit conversion and floating-point formats (Appendix 9-D). | ADR-0024; NR-007 |
| X7 | `irig106-types`, `irig106-time` | Push the local P6-01 commits and publish `irig106-types` 0.1.0 so `irig106-time` can drop its path dependency (from the earlier ecosystem work). | Owner direction log |

## Planned releases

### Small increments after 0.1 (owner direction, 2026-11-27)

The owner wants each feature released quickly in small, reviewed increments
AFTER tmats 0.1. Coordinator placement is tmats 0.2+ for the additions below;
do not wait for a whole later-release theme to be complete before shipping a
ready increment. The full tmats 0.1 scope is unchanged. In particular, the
existing 0.1 `show`, JSON and L1-WRT-002 library rule stay in 0.1; the
follow-on CLI clean-up command and actual transformation rules are planned
for 0.2+. Q26 A/ADR-0039 now unblocks JSON/output-format derivation for
the existing 0.1 scope; later views extend the reviewed schema.

| tmats 0.2+ increment | Planned behavior |
| --- | --- |
| `tmats validate` | Validate TMATS text rules: syntax, required fields, valid values, duplicates and cross-references. Accept a recording (`.ch10`) or a text file through the content-based routing derived in #55; this is TMATS validation, with recording cross-checks owned separately below. |
| `tmats show` | Extend 0.1 raw/tree/R-channel-summary show (CLI-002, Q26) with a richer readable summary: channel table, data types, time sources and recorder information. |
| `tmats diff` | Compare two setups at both field level and byte level. |
| `--tmats <file>` external override | Owner direction: FULL REPLACEMENT for the WHOLE input file/recording. The in-file setup is still parsed, including every mid-recording change, and its differences from the external setup are reported. Every result using the override is clearly labelled (exact representation follows the reviewed Q26 schema/text contract) as using the external setup. There is never any merge of external and in-file setups. |
| Explicit format clean-up | 0.2+ adds the CLI clean-up command and the actual transformation rules, building on the L1-WRT-002 library rule that stays in 0.1. Clean-up is only on explicit request; no automatic clean-up or implicit source rewriting. |
| JSON output | Owner Q26/ADR-0039 removes the format hold. The 0.1 CLI-006 schema/report contract is retained; later command/view increments use its major/minor compatibility policy. |

Cross-repository placement (recorded here only; no changes to those repos):

- **Cross-check setup versus recording:** `irig106-validator` owns that tool
  behavior; the `tmats validate` increment checks TMATS text rules.
- **Rewrite a recording with corrected TMATS:** `irig106-write` owns it. It
  always writes a NEW file, with checksums recomputed.

These additions record release intent and ownership, not implementation or
completed report/schema implementation, field interpretation or access evidence.
The release themes below remain planning context; this dated direction
supersedes any implication that initial `tmats validate` must wait for all
of 0.3 or that recording cross-checks belong in a `tmats check` command.

### Release themes

| Version | Theme | Scope |
|---------|-------|-------|
| before 0.1 | Restructure | The workspace layout and the reusable CLI library (virtual root and crates/apps layout per owner-decided W1, with W2/W3 unchanged), with CI green before and after; no new library code until it is done. |
| 0.1 | Read | Lossless parser for code-name (ASCII) TMATS, with the suspected-semicolon diagnostic (L1-READ-007). Setup records assembled from their packet fragments, with provenance, the CSDW fields, and the session rules (L1-CH10-001, 002, 004–006). The TMATS edition and recording-format version declared, and a labelled validation basis (L1-EDN-002, 005). Lookup by code name. V and X groups preserved and linked. Byte-faithful writer. `G\SHA` compute, verify, and stamp — the stamp as the minimal verified transaction it needs (L1-SUM-004) — with flex deferred beyond 0.1 (owner, 2026-12-20). The interpretation register seeded. The WebAssembly build checked in CI (L1-REL-003). First crates.io release of both crates. Bounded time view for irigtime (L1-VIEW-007 channel fields and applicable L1-VIEW-004/005/006/008), as specified in `docs/RELEASE-0.1.md`. **`tmats` CLI**: `show` in raw, tree, and channel-summary form (the three `idmptmat` formats), `extract`, `checksum` (standard `G\SHA` only), `verify`, `stamp`; every setup record in a recording; plain text and JSON output. |
| 0.2 | Registry, views and explicit normalization | Actual normalization engine for explicit order/newline/counter transforms, deferred by the owner on 2026-12-14; 0.1 retains no implicit changes. Spec-derived registry for the baseline edition (106-24R1) covering every group in Chapter 9 (G, T, R, M, P, D, B, S, Q, C, H, V, X), with counter and link declarations. Typed accessors generated from it. Channel views resolving R through P/B/S/Q to D and C, with link states (L1-VIEW-002, 003, 006) and effective values (L1-VIEW-004): each channel's recorder settings, format definition, measurement locations, and conversions — what `irig106-decode` needs first. The channel-type table and each channel's packet data types (L1-VIEW-009), the remaining measurement time-word views (L1-VIEW-007) beyond the bounded channel subset delivered in 0.1, and the remaining labelled assumptions (L1-VIEW-008). TMATS-side support for the packet check (L1-CH10-007) consumed by `irig106-validator`, and the configuration timeline (L1-CH10-008), with the attribute-by-attribute comparison it uses (L1-WRT-005). **`tmats` CLI**: incremental `validate`, readable `show`, field/byte `diff`, full external override and requested clean-up per the 2026-11-27 direction above; resolved-link/timeline views grow as ready. JSON follows owner Q26/ADR-0039; richer views extend the reviewed schema under its compatibility policy. |
| 0.3 | Validate | Registry-driven validation in four passes: required/allowed-when rules, keywords, ranges, value types, counters and index consistency, cross-group references. Derived parameters parsed, validated, and described (L1-DER-001 to 005). User registries, severity policy, custom rules. Extend `tmats validate` incrementally; its initial text-rule functionality is planned for 0.2+ above and does not wait for this whole theme. |
| 0.4 | Editions | Registry deltas for every edition from 106-04 to 106-24R1 (including renamed codes such as `R-x\DST-n` → `R-x\CDT-n`, to be confirmed), a generated `VERSION-DELTAS.md`, edition-aware validation, and compatibility checks, named as such, for editions the registry does not cover (L1-EDN-006). |
| 0.5 | Generate and edit | Edit API (set, insert, remove, renumber) as verified transactions (L1-WRT-003, 007), grown from 0.1's stamp; validation diagnostics carrying suggested edits with explicit apply, including the deferred Appendix C-8 colon-to-semicolon suggestion payload; a generator that returns valid TMATS or an incomplete draft with missing-input findings (L1-WRT-006); the setup-record payload for `irig106-write` (L1-CH10-003). Applying chosen fixes from `tmats`. |

*Revised 2026-09-26 (owner-approved follow-up F8; `docs/TMATS-IN-CHAPTER-10.md`
section 8.4, R1–R8) so that every requirement's own release note, and every
consumer contract, matches this table.*

Testing strategy for every release: spec-sourced fixtures (starting with the
Chapter 9 Appendix 9-C example), property tests (never panics on arbitrary
bytes; the attribute multiset survives a round trip), regression tests for
every defect found in the reference tools, fuzzing, and — locally only —
the irig106.org sample recordings and real program files, compared
semantically against `idmptmat` (`docs/TEST-DATA.md`).

## Deferred features

Removed from the prototype or not yet started. Each is recorded so it is not
forgotten; none has a committed version.

- **TMATS XML.** Chapter 9 §9.4.3 defines an XML form of TMATS as an XSD
  schema set published by RCC; `rcc-106-standards` holds the schemas from
  106-07 onward. The prototype had an invented `<Tmats>` mapping that was not
  that schema and lost data on a round trip. To bring it back: generate the
  mapping from the official XSDs, handle the documented
  differences from the code-name form (one C group per data link, no `\N`
  counters, expanded keywords, XML date formats, semicolons allowed in text),
  and prove round trips against the code-name form. Design it so that a
  future crate for the Telemetry Network Standard's Metadata Description
  Language can reuse it: "The MDL schema requires the
  tmatsP:PCMFormatAttributesType to describe pulse code modulation (PCM)
  measurements, and it is imported directly from the Telemetry Attributes
  Transfer Standard (TMATS) schema" (Chapter 23 §23.2.1.6; owner direction
  2026-09-26; `irig106-docs` coverage map). The Chapter 10 setup
  record already signals XML payloads through the CSDW format bit, so 0.1
  detects them and reports them as unsupported rather than misparsing them.
- **WebAssembly bindings.** The prototype exposed parse/validate/serialize to
  JavaScript through `wasm-bindgen` inside this crate, intended for
  `irig106-studio`'s in-browser TMATS view. To bring it back: a separate
  `irig106-tmats-wasm` crate (`crate-type = ["cdylib", "rlib"]`) so the core
  crate's dependency graph and semver are unaffected.
- **Required std feature (owner amendment, 2026-11-28).** Keep default-on,
  always-required std, labelled "not a no_std promise" (ADR-0015). Explicit
  std with defaults disabled is supported; std-disabled is unsupported.
  The following no_std discussion is historical/future scope, not a promise.
- **`no_std` support.** The prototype declared a `std` feature but used `std`
  unconditionally. To bring it back: a real `no_std` + `alloc` build with an
  output sink abstraction, verified in CI on a `no_std` target. Only worth it
  if an embedded consumer appears.
  *Owner's question (2026-09-26): is TMATS std or no_std, and what are the
  limits of no_std?* The library is and stays a `std` library; WebAssembly
  does not need `no_std` — `wasm32-unknown-unknown` supports `std`, and a
  library that performs no I/O runs there as it is (L1-REL-003). `no_std`
  matters only for targets without an operating system (embedded
  processors). Plain `no_std` is impossible here, because the lossless
  document owns a growable buffer (ADR-0003); `no_std` + `alloc` is possible,
  with these limits: no `std::io` traits, so writers need the library's own
  output trait or `core::fmt::Write`; no `HashMap` in `alloc`, so maps use
  `BTreeMap` or an extra crate; every dependency (SHA-256, for example) must
  itself support `no_std`; `f64` functions such as `powf` are not in `core`
  (which affects only the test-only reference evaluator, ADR-0024); and every
  feature must be built and tested twice. To keep the door open cheaply, new
  code keeps `std`-only use (I/O traits, hashing maps) at the edges.
- **Rich diagnostics.** The prototype's `rich-errors` feature pulled in
  `miette` with its `fancy` renderer but used nothing from it. To bring it
  back: source-span diagnostics rendered by a *binary* (CLI or example), not
  by the library, so library users do not inherit a terminal renderer.
- **Serde support.** Serialize/deserialize for the document and diagnostics,
  once the new model's public shape is stable.
- **GUI.** An `igDisplayTMATS`-style graphical viewer (raw, summary, tree,
  checksum status) belongs in `irig106-studio`, built on the same library
  calls as `tmats`; nothing GUI-related enters this repository.
- **Data Display Markup Language and IHAL.** Chapter 9 §9.6–9.7 define two
  further XML schemas (data displays and instrumentation hardware). Out of
  scope unless a consumer needs them.

### Non-core diagnostic source alignment

Continue the diagnostic primitives through the
[source-alignment implementation plan](research/2026-11-29-diagnostic-source-alignment-plan.md):
first an allocation-free complete-ASCII shape probe over reviewed NamePattern
metadata, then aligned index slots and managed retention, separately reviewed
unassigned-damage/prefix proofs, and scoped physical-presence composition. Keep
counter exact-family evidence separate from presence's high-byte/EOF guard.
Do not infer a parent from a governed index or discard unreadable alignment as
unrelated/absent. This plan activates no registry rows or semantic behavior.

### Source-bound counter evidence

Continue family 4 through the [source-bound counter plan](research/2026-11-30-source-bound-counter-plan.md):
first validate explicit syntactic parent/governed selection against one reviewed
pattern and fresh actual-source alignment, then add document-associated managed
evidence, declared property unions and provenance-bearing reports. Keep usable
effective counters, rule/record/parent binding, compatible unassigned evidence
and coverage as independent prerequisites before semantic evaluation. Do not
import presence's wildcard/EOF evidence into counter membership or activate
registry rows before the owner's recorded review and the other existing gates.
Follow the independently reviewed [property-union metadata and provenance contract](research/2026-11-30-counter-property-union-contract.md)
(#200): after the 4a descriptor, 4b source/property assessments and 4c atomic
retained structural union, proceed to provenance-bound mathematical reports
under the [reviewed slice-5 contract](research/2026-11-30-counter-observation-report-contract.md):
require concrete source/query/rule/basis/effective-operand bindings before a
bound report, preserving the independent source-backed count/domain/compact-gap
observations and all remaining uncertainty,
and only then qualified evaluation, once their prerequisites are concrete. Keep unsupported metadata refusals
distinct from TMATS Invalid, and retain one physical item with
all per-property evidence. The descriptor alone must never supply a source union,
active member rule, coverage or semantic pass.
Follow the [reviewed scoped-admission construction](research/2026-11-30-counter-scope-admission-contract.md)
(#207) when composing reports from the fresh scoped owner: preserve the original
document and ordered query bindings, complete physical/property evidence and
whole-owner accounting. Build real semantic record association, effective operand
and reviewed rule/basis construction paths next; do not replace them with labels,
caller booleans or retrospective relabelling of a union.
Follow the [reviewed counter operand source path](research/2026-11-30-counter-operand-source-contract.md):
use the complete counter-name/query descriptor to select every physical candidate
and unknown result from the scoped owner, then admit retained inventory and compose raw
local reads per exact candidate before designing the actual effective resolver.
Keep zero exact matches separate from absence/default and all local results
separate from unique usable operands and semantic qualification.

The [fresh scoped operand scan](research/2026-11-30-counter-operand-candidates.md)
implements source-selection stage 2: every physical item, fresh exact-position
mapping and distinct unaligned/error evidence, with marker/actual-arity guards.
Managed retained inventory (stage 3) and independent local raw reads per exact
name (stage 4) are now merged as #213/#214. No resolver, usable N or row activation
follows.

The [managed operand inventory](research/2026-11-30-admitted-counter-operands.md)
implements #210 stage 3 after #212's approved fresh source scan: one enclosing
reservation, exact private construction of every physical result, input-origin
validation and actual-capacity reconciliation. Scope/binding references survive
even empty scans. #214 implements stage 4 independent raw decimal local reading
per exact candidate; resolution, applicability/default/basis and record gates
stay separate.

[Counter operand local reads](research/2026-11-30-counter-operand-local.md)
complete #210 stage 4 after #213: fresh raw range checks per exact original
candidate, full non-exact/name-error evidence and local warnings/failures kept,
with no selection or new allocation. #213's O10/O12 retention fixtures now pin
own-item reordering and separately allocated equal mappings independently.
Further semantic operand resolution needs its own reviewed concrete contract:
all candidate/absence evidence, applicability/default origin, actual reviewed
range/rule/freshness/applied basis and assembled-record INT-031/034/048 gates.
Do not promote Accepted to Explicit/usable N or choose a duplicate/uncertain N.

Follow the reviewed [counter operand coverage/resolution gate contract](research/2026-11-30-counter-operand-resolution-contract.md)
after approved/merged #214 (#215 APPROVE at 2fdec3b3, merged): first private
target adaptation without a NameMatch capture, then fresh bound per-item presence
proofs, then a complete checked source-bound diagnostic summary. Each code slice
needs independent review. Keep presence
status separate from residual candidate uncertainty: one exact accepted value
plus related damage is Present but not unique usable N. NoExact is not absence;
no diagnostic summary authorizes Missing/default, a semantic false accessor,
five-state field resolution or record-qualified counter use. The real reviewed
rule/freshness/applied basis, conditions/default origin and assembled-record
INT-031/034/048 gates remain outstanding; do not fabricate placeholder proofs.

The [private borrowed target slice](research/2026-11-30-borrowed-presence-target.md)
implements #215 step 1: complete binding/query lookup keyed by actual positions,
used in the existing counter-name scan, plus legacy-key adaptation of the existing
presence proofs. Legacy ordering/refusals and all public signatures stay fixed;
at that slice no bound field-presence API was added. Continue with per-item exposure before the
complete diagnostic reduction. No registry activation or semantic N follows.

The [bound per-item counter field-presence view](research/2026-11-30-counter-operand-presence-items.md)
implements #215 step 2 after #216 APPROVE at a384a5f0 (merged): every original
candidate with a diagnostic proof or located error, fresh position-based aligned
matching for arbitrary binding order, and shared unaligned exclusions/witnesses.
The legacy syntactic zip/order stays unchanged. Inspection is borrowed/fused,
no value read or inventory allocation. Next is the complete diagnostic summary;
presence still does not prove uniqueness, actual field resolution or usable N.

The [complete counter operand diagnostic summary](research/2026-11-30-counter-operand-summary.md)
implements #215 step 3 after #217 APPROVE at 85763c31 (merged): actual inventory
and supplied range retained even empty, complete checked presence/local counts,
all item errors/findings replayable, and no partial summary on an error/overflow.
Present preserves residual compatible/unfinished evidence; NoExact and diagnostic
Absent never supply Missing/default, completeness, scalar uniqueness or usable N.
#215's diagnostic milestone is covered by its three slices; semantic integration
still requires an independently reviewed concrete rule/freshness/applied basis,
applicability/default and authenticated assembled-record/revision construction.
All registry owner/freshness/interpretation/test gates remain; no active rule or
N/semantic counter report is fabricated to bridge them.

Follow the [proposed usable-counter construction contract](research/2026-12-01-counter-usable-operand-contract.md)
for the next independently reviewed design: fragment-backed framing without a
second full setup copy, actual record/revision evidence, checked registry
readiness and applied basis, effective local resolution and record-gated N.
Do not implement semantic authority through host flags or diagnostic counts.
Actual core/types integration and the owner's exported registry review remain
real prerequisites. Each construction slice requires independent review before
code; usable N still does not alone establish member coverage or counter pass.

Review the [fragment-backed framing storage contract](research/2026-12-01-fragment-backed-framing-contract.md)
before #219 slice A implementation. Stage borrowed sequence traversal/ranges,
assembled framing and marker inspection, then managed region metadata with
actual source-bound item/provenance access. Preserve existing buffers and source
maps without a second full setup copy; no public source substitution or fake
contiguous item. This unblocked raw-source work does not establish eligible
records, activate definitions or authorize a counter operand. Actual record
producer and semantic API migration require separate reviewed contracts.

Continue #220 after the [A1 sequence text source](research/2026-12-01-sequence-text-source.md)
with A2's assembled-coordinate framing and source-wide marker query. Retain
raw-only EOF regions and all buffers without a second setup copy; then implement
A3's managed framing metadata and source-bound item/packet-map access. Include
setup-text copies in timed traversal and report region-Vec bytes/allocation
count separately per copy-plan step 4, without a new threshold. Record/revision
classification, semantic adapter migration and registry activation stay separate.

After [A2 raw sequence framing](research/2026-12-01-sequence-framing.md), continue
with A3's one managed metadata owner, bound to the original sequence and its
source maps. Count/build/validate actual assembled frames, propagate any typed
scan error, and reconcile capacity before publication. Do not import caller
frames, fabricate a contiguous RawItem or qualify a record from raw framing.
The timed-traversal measurement obligation and separate record/rule owner gates
remain in force.

After [A3 managed raw frames](research/2026-12-01-admitted-setup-frames.md), review
the actual assembly-history/record producer and fragment-backed semantic adapter
contracts before using these frames for record-gated counters. Raw source identity
and immutable framing do not establish join/closure, final revision eligibility
or active definitions. Keep the real core/types integration and exported owner
review gates. The copy-plan step-4 timed traversal must still report setup copies,
actual region-Vec bytes and allocation count separately from zero-copy payloads;
metadata inventory alone is not an allocation measurement or throughput claim.

Review the [coupled mapped candidate contract](research/2026-12-01-mapped-setup-candidate-contract.md)
before extending record construction: share the existing join transition state
privately, then couple actual mapped text and internally generated receipts
under one full peak reservation. Do not run two payload-copy owners or publish
a pair before history/slot admission. Preserve existing paths and supplied-
evidence limits. Actual source/admission/profile/closure/record classification
and registry review remain separate producer gates; candidate history alone
never makes Complete, active definitions or a usable counter operand.

After [B1a's shared private transition preview](research/2026-12-01-setup-transition-preview.md),
implement B1b under the reviewed coupled-candidate contract: one full mapped-
text/map/pair-slot/receipt-slot peak reservation, actual-capacity reconciliation
and atomic state/source/history publication. Keep existing standalone APIs and
their refusal/ownership tests. B1c candidate exposure follows only after complete
private accounting/build/association checks; no two-public-transaction append,
second payload copy, phase classifier or host-fact eligibility shortcut.

Continue B1b after [private mapped-fragment preparation](research/2026-12-01-prepared-mapped-fragment.md):
reserve the combined text/map, pair slots and transition-receipt growth peak
before any private build; validate association and actual capacity before the
single peak/retirement commit. Reuse the unadmitted builder under that complete
reservation, never two public pair/adoption admissions. The first factoring
preserves the standalone pair API and supplies no coupled owner or eligibility.

Review B1c public exposure after the [complete private B1b kernel](research/2026-12-01-coupled-candidate-kernel.md):
retain the one aggregate growth transaction and its post-build validation,
error/source-disposition and lifetime guarantees. Remove the localized staged
unused-entrypoint allowance when real external consumers exist. Candidate
source/receipts are supplied-evidence construction only; actual phase closure,
record/revision qualification, core/types adoption and reviewed registry/basis
must remain separate. No Complete/usable-N shortcut or source coalescing.


Continue the [published-core source adapter](research/2026-12-01-core03-source-adapter.md)
with a reviewed owned-sideband/source-provenance contract for the mapped candidate.
Core 0.3.0/types 0.2.0 publication removes the dependency hold; it does not prove
phase/record/revision scope. Preserve complete core admission/ranges/integrity,
without core owners, under the enclosing transaction before claiming full adapter
completion. Keep B1c exposure, registry activation and timed traversal separately
reviewed. Never replace core's reader/checksum policy or infer source disposition.


Review [owned core evidence and receipt storage](research/2026-12-01-owned-core-evidence-contract.md)
after the published source bridge: private full-info capture, complete enclosing
receipt accounting, then separately reviewed concrete geometry/projection and
real-pool integration. Do not compose published snapshots/list/candidate owners
as an atomic append or turn retained core metadata into record/revision proof.
Keep source association, field/binding producers, B1c, registry activation and
measurement gates explicit; missing semantics follow ADR-0033.


Before B1c/E3, correct #227's private receipt retention under Q9: text-contributing
receipts only in growable storage; first stop/unknown/same-channel barrier in
three fully prepaid fixed slots; unchanged-state non-setup events return without
allocation. Test sustained same-channel post-stop and pre-start traffic with an
actual alloc/realloc counter and no ledger growth, including first transitions.
Implement host provenance under owner [provenance C](adr/0041-bounded-host-provenance-summaries.md)
after E3b review: a bounded labelled summary, full three witnesses, fixed
per-class counts and first/last original offsets, attached to setup text
receipts and paid by setup processing. Possible-loss evidence stays separately
counted/located. Return all events before reuse; do not build lossless export
or claim complete per-packet provenance. First-public allocator and whole-host
Q9 acceptance remain gates. See the [approval record](research/2026-12-01-owner-provenance-c.md).


Review the independent [E2 bounded candidate correction](research/2026-12-01-bounded-candidate-witnesses.md):
its prepaid witnesses address private supplied-path growth while returning all
events. Whole-host provenance policy and allocation-counter acceptance remain
separate. Proceed to reviewed owned core capture/association only after those
storage and source/peak prerequisites; do not treat private candidate boundedness
as B1c, core-backed integration or implementation of owner provenance C.


Review [private E1 capture](research/2026-12-01-private-core-evidence-capture.md)
before coupling its full owned core info into the mapped receipt transaction.
No standalone snapshot publication or constructor may bypass the actual source,
full enclosing reservation/commit and receipt association. Keep provenance C implementation and its Q9 acceptance separate. First public B1c/E3 exposure still requires the
committed untimed alloc/realloc integration test, with library unsafe policy
unchanged; private capture tests do not discharge that gate.


Review the [private host provenance C implementation](research/2026-12-01-host-provenance-summary.md),
then complete the concrete public candidate surface and actual projection/host
producer review. No summary is complete per-packet provenance, and no lossless
export is built. Preserve the first public B1c/E3 HARD committed tests/-crate
allocation counter: identify setup/initialization separately, count first
no-text transitions and sustained mixed traffic, and keep library unsafe policy
unchanged. Whole-host Q9 additionally includes dispatch, event handling,
pool/refill and bookkeeping; private counter/ledger tests do not certify it.
Retained source facts do not qualify supplied format/version/scope or construct
record/phase/revision identity, completeness, governance or usable N. Registry
activation and source/review gates remain independent.


After #239's private summary, review the [concrete public core candidate
contract](research/2026-12-01-public-core-setup-candidate-contract.md). Its
implementation is the first public B1c/E3 exposure: the same PR must commit the
untimed tests/-crate alloc/realloc counter, including first no-text transitions
and sustained mixed traffic. Keep real projection/record production, registry
activation, effective resolution, whole-host Q9/Q22 and the full 0.1 release
scope as independent gates. No public candidate is a Complete record or usable N.


Review the [first public core candidate implementation](research/2026-12-01-public-core-setup-candidate-implementation.md)
with its committed integration-crate alloc/realloc gate in the same PR. Then
review real packet/profile/scope projections and immutable record/revision/closure
production; the public candidate's supplied scope cannot substitute for them.
Keep whole-host Q9/Q22, timed copy measurement, registry activation/applied basis,
effective values and full 0.1 library/CLI/time-consumer acceptance independent.


Review the [record-producer construction contract](research/2026-12-01-record-producer-construction-contract.md)
next, beginning with actual source-bound packet/profile projections. Derive
phase/closure evidence before constructing immutable record/revision assessment;
do not adopt an arbitrary public candidate or caller Complete enum. Review the
concrete channel/framing/snapshot storage and whole-host Q9 path before code.
Keep registry-dependent field assessment unavailable until step 3's owner export
and existing activation gates pass; source/structural work can proceed without
inventing NonAmbiguous, governing adoption or usable N.


Review [R1a source-bound raw observations](research/2026-12-01-source-bound-setup-observation.md)
before supported-layout binding/decoding in R1b. Keep core admission-size policy,
header-version, setup version and G\106 distinct; raw prefix availability is not
FRMT/SRCC/version authority. Then review the concrete R1b producer contract and
R2 traversal/EOF/marker/bounded-storage inputs. The first R-slice also carries
INT-028(c)/(d), INT-029/032 and Q17 completeness constraints into later use;
registry activation still waits on the owner export.


Review the concrete [R1b setup-layout binding contract](research/2026-12-01-setup-layout-binding-contract.md)
before decoding historical fields. Preserve exact edition/source identity and
explicit context provenance, NotDefined versus false/zero, reserved bits and
original source/context association. No implicit selector from core policy,
header codes, RCCVER or G\106, and no raw field becomes join/phase authority by
itself. Then implement private binding/decoding before the separate R2 producers;
registry activation and whole-host Q9 remain gated.


Review [R1b's bound raw fields](research/2026-12-01-bound-setup-layout-fields.md)
before composing them into actual producer inputs. The private context retains
explicit premises and exact source identity; raw version values and undefined
flags cannot become join/phase authority by conversion. Next review R2's actual
traversal/EOF connector, profile/trust/representation composition and prepaid
phase storage; keep registry activation and whole-host Q9 independent.


#245 R1b was APPROVED at b56d2dab and merged b6c3dcc0. Review the concrete
[R2 traversal/phase/closure contract](research/2026-12-01-phase-closure-evidence-contract.md)
before implementation: R2a actual-result ingress and terminal-cause protocol;
R2b sourced representation/marker guard composition; R2c bounded phase storage;
R2d atomic producer coupling and actual host connector. Each has independent
acceptance; no caller status token replaces a real producer. Keep immutable
revision/classification, registry activation and whole-host Q9 gates explicit.


#246 APPROVED df31db44, merged 1cf8f25f. The next implementation is
[R2a private actual-reader ingress](research/2026-12-01-traversal-ingress.md):
fixed inline diagnostic state, original error return, checked ordinals and
terminal causes preserved across fused calls. No I/O, closure classification,
public surface or host-Q9 claim. Real connector review remains required before
source-end consumption. R2b includes INT-045 channel-use conformance; R5 includes
the reviewed unambiguous sealed-text G\SHA exception.


#247 R2a APPROVED 4848fd2d, merged 7cd63fe0, with green macOS/full CI and
CodeQL. Review the concrete
[R2b representation/marker guard table](research/2026-12-01-representation-marker-guard-contract.md)
before producer code: literal join operands preserve absence/raw code spaces;
marker guards bind exact profiles, original geometry and core qualifications;
channel0/106-17+ conformance is reported separately, never format substitution.
Source/prefix/phase consumption and whole-host acceptance remain gated. No
registry activation follows; the owner's export is still required.


#248 R2b contract APPROVED 639e2fc4, merged 612c6bc3. Implement the reviewed
[private join/marker guard producers](research/2026-12-01-record-input-guard-producers.md)
with literal wire operands, original absent-field tags, exact time-profile
sources and independent geometry/revision/core-integrity/clock/channel readings.
No composite trust or phase adoption. R2c still needs source/prefix consumption
and bounded prepaid phase controls. Keep unsupported revisions/shapes distinct
from checksum trust failures; later relaxation needs cited review. Registry
activation waits on the owner's export; whole-host allocator acceptance remains.


#249 APPROVED 4e4db262, merged 6917924e. Review the
[R2c phase-trust readiness contract](research/2026-12-01-phase-trust-composition-contract.md)
and relay its narrowly scoped ADR-0033 questions: delivered size-authorization
qualifiers and positive setup-CSDW/phase trust under integrity findings. No
mapping selected. Signed local marker checks, phase ordering and no-quarantine
constraints stay in force; source/phase trust is not Complete/governance.
R2c trust-consuming transitions and final witness accounting are gated on
resolution plus the concrete finite-role/atomic-storage review. Diagnostic
R2a/R2b work stays available. Registry activation still waits on the export.


#251's factual ExactEof clarification is APPROVED 7d4fbfad and merged add92e46;
Q1/Q2 remain with the owner. Continue only independent construction work:
review [R3 immutable byte identity and frame storage](research/2026-12-01-immutable-byte-revision-framing-contract.md).
R3a mechanical admission factoring and R3b prospective-source transaction
requirements do not select phase trust. R3c's actual immutable hand-off stays
producer-only and cannot activate before the relevant R2c/R2d route exists.
No trust-consuming transitions or final phase witness count are approved.
Registry activation and actual-host allocation acceptance remain separate gates.


#252 APPROVED c8c1e84d, merged e8be1a37. Implement
[R3a enclosing-output frame admission](research/2026-12-01-enclosing-frame-admission.md):
retain the public standalone behaviour, precharge the full Output, validate
receiving source, check actual simultaneous peak, drop temporary inputs and
commit only retained additions. Exact successful ledger and explicit retry
are mandatory. This is metadata factoring, not actual record hand-off or
prospective append. Owner Q1/Q2, R2c trust transitions and its final witness
inventory remain gated; no new phase or semantic API follows.


#253 R3a APPROVED a3998ab8, merged afa2ed89. Review the concrete
[R3b prospective source and aggregate append design](research/2026-12-01-prospective-frame-append-contract.md)
before implementing the private source/scanner/framing-policy factors. Count
over actual borrowed input before copying, build/validate over the actual
private fragment, retain old frame backing until the single commit, and expose
the full setup-time cost. Existing modes remain unchanged and no-text routes
never enter framing. F1's old immutable-source path now validates once in
prepare and checks receiver identity at commit; source-error-before-peak is
mandatory. No R2c trust/witness or R3c record hand-off is authorised here.


[R3b D1 bounded suffix continuation](research/2026-12-01-bounded-suffix-framing-contract.md)
supersedes the whole-table replacement proposal. Review cached suffix state,
new-byte-only scans and bounded radix-page growth before implementation. D1
blocks public reachability until REAL whole-transaction work counters
(including pair/receipt/map growth and moves) and adversarial tiny-fragment
tests pass independent review and merge. Exact-by-one fallback at the managed
limit is forbidden; page-peak refusal preserves state for explicit retry. A
test-only model is not that gate. No trust or final witness policy follows.

D1 also blocks 0.1 until exact-growth public try_adopt and every mapped path
are repaired; see [release acceptance](RELEASE-0.1.md#delivery-and-release-gates).
Existing flat stores use reviewed checked geometric growth with charged slack,
a tested total-linear move bound and no near-limit exact-growth fallback.
The framed route retains its stricter paged per-append gate. No separate D2.

Owner trust C resolves R2c Q1/Q2: [accepted ADR](adr/0042-phase-trust-c.md), [approval record](research/2026-12-01-owner-trust-c.md), and [executable synthetic guide](guide/time-seal-trust.md). Build source-bound trust readings and the required byte examples; review finite phase-role inventory and atomic source/storage design before consuming transitions. D1, actual-host allocation acceptance, registry export and later record gates remain.

Review the [R2c closed role inventory and atomic protocol](research/2026-12-01-phase-role-inventory.md) before trust-consuming transitions: 32 first roles, source-bound first receipt, prepaid slots, zero-headroom marker updates and whole-target atomic capture/publication. Policy is accepted trust C; storage/source proof and actual allocation/work gates are not waived.


Implement the reviewed [R2c private phase kernel](research/2026-12-01-phase-transition-kernel.md) after #259: bind first proof inside E3b, prepay all witness controls, and validate all targets before one publication. R2d host routing, first-public alloc/realloc acceptance and strict framed D1 remain hard gates.

[R2c private implementation](research/2026-12-01-phase-transition-kernel.md) now supplies configured prepaid controls, first proof inside E3b and aggregate source-validated marker transitions. Review this kernel before R2d dynamic routing/actual-host coupling. The first-public whole-host alloc/realloc gate, role-31 producer association, strict framed D1, R3/R4/R5 and registry activation remain open.

## Next delivery sequence toward 0.1

1. R3c is accepted through #284, merged `d219177e` (APPROVE at `f254693e`).
   Retain its freeze/identity/atomicity, allocator and work-counter regressions.
2. Registry-independent paged R4/R5 is accepted through #286, merged
   `73cb49a7` (APPROVE at `3b0358e1`). Retain the
   [structural assessments](research/2026-12-08-paged-structural-assessments.md)
   and [construction contract §4](research/2026-12-01-record-producer-construction-contract.md#4-immutable-bytes-revision-bound-assessments-and-conservative-classification)
   boundaries: cut precedence, later continuity and revisable time seals.
   Field assessment, sealed-text G\SHA/identity exceptions, aggregate Complete
   and usable operands remain gated.
3. Activate definitions only after the owner's hash-bound 731-row/733-card
   export. Dependent field assessment and usable operands stay unavailable.
4. The [private checksum qualification contract](research/2026-12-08-checksum-qualification-contract.md)
   is accepted in #287; track its
   [option-C qualification evidence](research/2026-12-09-checksum-qualification-implementation.md).
   Standard SHA-256 and registry-dependent verify/stamp remain 0.1 gates;
   the Rust flex port is post-0.1 (owner, 2026-12-20), with existing reference
   evidence/scripts/CI unchanged and frozen. Dependency approval remains explicit. Remove the private
   checksum-domain `cfg_attr(not(test), allow(dead_code))` at its first
   production consumer (not during this qualification-only slice). Finish
   bounded time views and the full CLI under their reviewed contracts. For
   writing, retain the [private replay implementation](research/2026-12-09-paged-lossless-replay.md)
   regressions under accepted #290. Remove its non-test dead-code allowance at
   the first reviewed production consumer. Owner option C/ADR-0045 closes
   the standalone writer's automatic Interrupted retry. Public qualification
   handoff remains open under the proposed
   [public replay contract](research/2026-12-10-public-replay-qualification-contract.md),
   retained by the owner as replay option A on 2026-12-20; separate explicit
   implementation go-ahead and the required acceptance still precede code. No
   transformation or counter rewriting is selected.
5. Complete copy/traversal measurements, platform/consumer, package/release
   evidence and trusted-publishing.yml. Route acceptance is not release approval.

### Historical R2d delivery notes (superseded by #282)

The following slice descriptions preserve their local acceptance boundaries;
they do not reopen the closed strict-route gates or authorize more R2d work.

Implement [R2d-a's private borrowed delivery scope](research/2026-12-01-producer-delivery-scope.md)
under the reviewed coupling contract. Keep delivery and acceptance cursors
separate across explicit retries; actual host/API, dynamic source/owner routing,
role-31 association, whole-host allocator and strict framed D1 remain gates.

Review [R2d-b1 paged owner/index transactions](research/2026-12-01-producer-owner-index-contract.md)
after R2d-a: linked live/free slots, stable insertion order and aggregate
activation/retirement scratch before dynamic integration. The test model is
logical design evidence only. Retiring an owner still needs a reviewed summary
and late-continuity recipient; no marker allocation, archive walk or implicit
interval closure. Production source/peak/work and public allocator gates remain.

Review [active-index production/oracle storage](research/2026-12-01-active-index-production-oracle.md)
against the extended independent model. Then review the owner payload store and
source-coupled all-target admission; pre-text inheritance and semantic summary/
follower recipients remain named gates before actual producer integration.
Do not infer whole-host allocator or strict framed D1 acceptance from this index.

Recipient integration follows [ADR-0043](adr/0043-recording-receipt-summary-recipient.md) and the
[concrete context/P/recent-seal contract](research/2026-12-03-recipient-integration-contract.md):
review the context-local interval oracle, then source-bound P inheritance,
aggregate summary handoff and role-31/retirement. One summary destination per
context never means one phase target; whole-host allocator and strict framed
D1 remain open before public host acceptance.

[Recipient/P/recent-seal producer coupling](research/2026-12-03-production-recipient-context.md) is scoped to
the admitted configured bank. Next integrate source-bound paged owners and
complete P/continuity target inventories before active removal; then real-host
API/allocation and strict framed whole-append gates. R5 classification and
registry-owner export remain separate.

Review the [concrete dynamic paged-owner activation contract](research/2026-12-03-dynamic-owner-activation-contract.md)
before replacing configured storage: private preparation under one reservation,
source/P-derived seed, stable incoming slot, prospective coordinates and one
aggregate publication. Then implement and compare against the index/recipient
oracles before semantic removal, growing-host archive exclusion and public
allocator/whole-append D1 acceptance.

Implement dynamic activation in reviewed slices. The [shared E3b preparation
kernel](research/2026-12-03-activation-text-preparation.md) supplies the private
one-token text/page composition prerequisite. Next supply source/P/routing
factories, numeric P/Q inventories, actual aggregate activation and its
recipient/delivery differential oracles. Unavailable private membership keeps
the delivery pending; explicit scope abandonment is the only way onward until
a complete retention policy is reviewed. Public allocator and strict D1 stay open.

[Private source-bound paged activation](research/2026-12-03-dynamic-owner-activation.md)
now covers new runs, inherited prefix sources and atomic recipient/follower
handoff with the actual delivery fence. Next integrate existing-owner append
under strict paged whole-append D1 and reviewed retirement/archive exclusion;
unavailable-membership retention still needs its own policy review. The first
public host exposure remains inseparable from its whole-host allocator test.

After #270, the remaining R2d path is: review/implement the
[concrete strict framed append interfaces](research/2026-12-03-strict-framed-append-integration-contract.md)
and merge the complete private production D1 proof; review retirement with
bounded recipients/archive exclusion and re-pin actual slot reuse; review the
public host API, then expose it WITH the whole-host tests/-crate allocator gate
in that SAME implementation PR. The earlier scanner/page models and #270's
new-run-only producer do not close those gates.

Review the [production batch/split substrates](research/2026-12-03-paged-batch-and-split.md)
early, before building the existing-owner transaction on their safe loan shape.
Then integrate incoming-only continuation, the shared paged payload and actual
Joined append; close strict D1 only with the whole source/transaction oracle
and counters. Substrate-only bounds and measured controls are prerequisites,
not acceptance of retirement or first-public host exposure.

Split the remaining #271 implementation at the
[shared continuation + source-checked frame-page stage](research/2026-12-03-incoming-frame-continuation.md).
Then factor the E3b ports for paged pairs/receipts and integrate actual strict
Joined append with ActiveIndex and the ADR-0043 recipient. Only the integrated
whole-path oracle/counter/mutant evidence closes D1. The frame component's
65,536-success floods and multi-root packet are prerequisites, not substitutes.
Retirement and public host exposure remain later slices.

D1 whole-path implementation: [strict paged producer](research/2026-12-03-strict-paged-producer.md)
composes #272/#273 with shared source/phase/recipient mechanics and derived
per-append counters. Review/merge of that production evidence is still the D1
gate; retirement with reuse/Q re-pin and the first public-host API plus whole-
binary allocator tests remain subsequent gates.

#274 whole-path strict D1 is APPROVED at 4c3de03c and merged 19a24991.
The next [retirement contract](research/2026-12-03-strict-paged-retirement-contract.md)
is accepted in #275 (42ae6ec0): complete post-removal targets, q possibly
greater than active count, source-derived eligibility, free-first/tail reuse,
stale-ID rejection, closed-archive-independent counters and no fictitious
backing refund. Public host/whole-binary allocator remains the following gate.

#275 review refinement: retirement STORAGE may have q>a, but DELIVERY work uses
only q_changed (channel-resolved, first-uncertain or terminal-closed relations).
Unchanged Q is never a traversal allowance. Require the static-4,096-Q / 65,536-
delivery counter gate and the explicitly normalized #274 observation-scope
oracle.
COORDINATOR DERIVATION from ADR-0043, confirmed by the coordinator on
2026-12-03, reported to the owner, NOT owner-approved.
#275 is approved and merged as 42ae6ec0; implementation acceptance remains
open under the reviewed contract.

Retirement implementation begins with the
[locator/Q concrete interface review](research/2026-12-03-retirement-locator-queues.md)
required by #275. These private storage primitives do not enable retirement.
Aggregate source/recipient/Q/index publication, actual slot reuse, the exact
non-retiring differential and whole-path gates remain open before the separate
public-host/allocator slice.

### Retirement integration: producer-backed catalog before membership removal

The [producer-backed catalog integration](research/2026-12-03-producer-retirement-catalog.md) wires actual source-derived
newest-owner lookup, changed-Q publication and multi-owner seal arms into the
strict producer's one aggregate commit, with a frozen non-retiring real-reader
differential, independent native/i686 inventory and same-Pending refusal/unwind
tests. This is a private split after #277: no membership removal, reused-slot
producer acceptance, final Owner K or retirement reporting cutoff is enabled.
The remaining #275 merge/retire/reuse, static-Q whole-producer counters and exact
reporting-cutoff differential are named gates; the first public host and its
whole-binary allocator test remain later. #241 and #256 are unchanged.

### Strict paged membership retirement (2b)

The [private retirement implementation](research/2026-12-03-strict-paged-membership-retirement.md) adds the ordered A/changed-Q/S
merge, sealed/terminal membership removal, free-first reuse with fresh scoped
logical identity, generation-qualified output and the exact #274 reporting-cut
oracle. It pins final Owner K on native/i686, R=0 independent inventory, the
4,096-Q/65,536-delivery end-to-end counter flood with Q>A, and two long histories
with 4,096 reuse cycles. Earlier catalog-only open-gate statements describe
#278's non-retiring head. This slice awaits implementation review; the public
host API and its same-PR whole-binary allocator gate remain separate. #241 and
#256 are unchanged.

### Public core host: implementation and same-PR acceptance

#280/#281 are merged through d89856c4. Owner implementation authorization dated
2026-12-08 is "Go ahead"; it does not authorize release or broader policy.
The [implementation record](research/2026-12-08-public-core-host-implementation.md)
describes one additive `core_host` facade, cached premises, safe identity-only
addresses and Send + Sync pins, the complete refusal matrix and qualified
ExactEof/retirement views. #241 and #256 keep their public contracts.
The SAME implementation PR contains the whole-binary tests/-crate alloc,
alloc_zeroed AND realloc gate, deallocation pairing and real read/refill/return
windows; no dependency or library unsafe exception is introduced. #282 is
approved and merged as `2381b8aa`; other 0.1 obligations remain open.
