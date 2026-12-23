# 0.1 release scope and time-view contract

## Status and authority

Owner decision, 2026-11-21: deliver the full documented 0.1 scope, plus the
bounded time-view subset below, before `irig106-time` 0.8.0. The irigtime
consumer is CLI-only. This does not authorize releasing the prototype or
reducing the existing library, CLI, testing, or distribution obligations.

The release order and bounded scope are accepted owner direction. The API
contract and acceptance cases in this document are for independent review;
concrete Rust signatures, L2/L3 derivations, and interpretation reviews follow.
No implementation or passing-test claim follows from this document. The
[trace matrix](TRACE-MATRIX.md) remains the verification-status authority.

This document refines release scheduling in the [roadmap](ROADMAP.md) and
the consumer boundary in [TMATS-IN-CHAPTER-10.md](TMATS-IN-CHAPTER-10.md).
Existing [L1 requirements](L1-REQ.md) retain their identifiers; the dated
owner scope amendments below govern their release assignment.
A partial time-view delivery does not mark an entire broader L1 implemented.

## Owner scope amendments (2026-12-14)

The [suspect-delimiter contract](research/2026-12-20-suspect-delimiter-diagnostic-contract.md)
proposes the precise warning/report boundary for review. It provides no
implementation or readiness evidence; the specific C-8 suggestion payload
remains deferred to 0.5.

The owner decisions dated 2026-12-14, relayed in the coordinator's 2026-12-19
plan, amend only these two parts of the earlier full-scope direction:

- **Normalization:** the actual ordering/newline/counter transformation engine
  moves to 0.2. Version 0.1 retains byte-faithful output and the no-implicit-change
  guarantee; it has no normalization engine. Existing signed transformation
  policies remain requirements for the deferred capability, not 0.1 blockers.
- **Suspect delimiter:** 0.1 keeps a diagnostic only for the known Chapter 9
  Appendix C-8 colon-for-semicolon case. It reports suspicion while preserving
  the input; no automatic fix, replacement-edit suggestion or repair/edit
  engine is in this diagnostic's scope. The warning remains suspect, without
  claiming real-recording confirmation. Its detailed diagnostic/report contract
  must be reviewed separately before implementation. This is a 0.1 exclusion,
  not a permanent change to ADR-0007 or the later L1-WRT-004 edit policy.
  The coordinator's 2026-12-19 plan explicitly excludes edit suggestions for
  this diagnostic. The pattern may occur in other input; it is not restricted
  to the literal Appendix text.

The [dated audit decisions](research/2026-12-13-cli-practicality-audit.md#owner-scope-decisions-2026-12-14)
record this boundary. Ch9 §9.4.2 p.9-2 and Appendix 9-C p.C-8 supply the
framing rule/example, not a general typo-repair rule. Those 2026-12-14
amendments did not settle flex; the 2026-12-20 decision below now does.
Mmap and samples remain owner-pending. Replay option A was recorded on
2026-12-20; its separate explicit implementation go-ahead remains pending
([decision](research/2026-12-20-smaller-replay-handoff-options.md#owner-decision--2026-12-20)).
No implementation/readiness follows from these scope records.

## Owner checksum scope amendment (2026-12-20)

Flex is excluded from 0.1 and deferred to a later release, with no later
version assigned. Version 0.1's TMATS checksum feature is standard G\SHA only:
compute, verify and final-byte verified stamp remain required. The flex
obligations/statements remain as deferred work, not deleted or completed.
All existing reference evidence, vectors, scripts and CI qualification remain
unchanged and frozen; existing checks are not removed. See the
[ADR-0014 amendment](adr/0014-tmats-checksums.md#owner-release-scope-amendment--2026-12-20).

This does not authorize a SHA primitive/dependency, implementation or release.
Core DATA and secondary-header integrity reporting stay separate and unchanged.
Mmap and sample questions remain open; replay implementation authorization
remains pending under the recorded option-A choice.

## Owner registry-review sequencing hold (2026-12-22)

The owner will complete the 733-card registry comparison review first. The
[strict unassessed-class A/B/C question](research/2026-12-20-strict-extract-preflight-contract.md#owner-question-unassessed-classes--open-adr-0033)
and similar registry-dependent policy questions are **HELD** until that review
is exported and committed. No answer is inferred. Completing that prerequisite
does not select a policy, authorize implementation or establish release readiness.

## Published dependency prerequisites for tmats 0.1

The publication prerequisite is met: the selected baseline is published
`irig106-core` 0.3.0 and `irig106-types` 0.2.0. The workspace pins these exact
crates.io versions; #228's adapter was independently APPROVED at `22f4b3f7`
and merged as `fce81160`. See the
[adapter evidence](research/2026-12-01-core03-source-adapter.md) and
[ADR-0036](adr/0036-core-reader-and-borrowed-data-spans.md).
This supersedes the earlier core-0.2 prerequisite and unpublished-types hold.

The adapter borrows core's actual PacketInfo and original DATA spans; core's
header facts and integrity/trust sideband remain unchanged, including failed
integrity readings and NotChecked. Dependency publication and adapter acceptance
do not establish complete records, projections, time views or tmats release
readiness. Do not add fields to PacketFacts or ship a fallback reader. Re-audit
PacketInfo ownership/accounting before changing the pin. No publication action
is authorised/performed by this documentation change.

## Full 0.1 acceptance scope

The release obligations, including the dated scope amendments above, are grouped here for review. L2/L3 and
acceptance tests must precede implementation in each area; this inventory is
not a substitute for requirements or a new source of requirement IDs.

| Area | Existing L1 obligations |
| --- | --- |
| Ordered original bytes, all groups, complete indices, recovery and diagnostics, case folding, colon handling, suspect-semicolon warning | L1-READ-001 through L1-READ-007 |
| Complete setup records assembled from fragments, provenance and completeness outcomes, CSDW format/version/change fields and session checks | L1-CH10-001, 002, 004, 005, 006 |
| Edition-independent reading, separate raw declarations, labelled edition basis | L1-EDN-001, 002, 005 |
| Raw code-name/pattern lookup and locations | L1-VIEW-001 |
| Interpretation register and vendor/extension handling | L1-REG-006; L1-EXT-003 |
| Byte-faithful writing and no implicit normalization; transformation engine deferred to 0.2 | L1-WRT-001, 002 |
| Standard G\SHA compute, verify and final-byte verified stamping; flex deferred beyond 0.1 | L1-SUM-001, L1-SUM-002, L1-SUM-004; L1-SUM-003 retained for a later release |
| No library I/O; bounded handling of arbitrary input, guard rails and coverage | L1-IO-001; L1-ROB-001, 002, 003 |
| Recording/text input, every complete record, show modes, extract, checksums, text/JSON, safe output, core-backed borrowed DATA slicing | L1-CLI-001 through L1-CLI-009 |
| Measured parser and recording-scan performance | L1-PERF-001 |
| Lockstep versions, MSRV/platform/WASM checks, dependency policy, binary SBOM and provenance | L1-REL-001 through L1-REL-006 |

The `tmats` command scope remains `show` (raw, tree, channel summary),
`extract`, `checksum` (standard G\SHA only), `verify`, and `stamp`, with every
complete setup record addressable, plain text and versioned JSON output.
[CLI.md](CLI.md) governs command behavior. Help/version alone is insufficient.
The [command-table/schema contract](research/2026-12-12-cli-command-schema-contract.md)
and [schema 1.0](schema/tmats-report-1.0.md) were reviewed through #299. Joey's
seven answers are recorded in contract §8, dated 2026-12-13; they are not code
approval. The [practicality audit](research/2026-12-13-cli-practicality-audit.md)
separates standard-backed tasks, policy and missing proof. Recommendations
alone change no scope; its dated owner decisions record the normalization,
diagnostic and now flex amendments. Other changes and implementation still
require explicit authorization. Missing checksum/registry/time/replay prerequisites remain
0.1 gates; the contract does not move required commands to a later release.

Full registry generation and validation, general resolved format/measurement
views, time-word conversion views, configuration timelines, general edits,
and generation remain in their existing later releases. XML is reported as
unsupported; XML support and WebAssembly bindings are not added by this scope.
The [plain-library WASM qualification](research/2026-12-12-plain-library-wasm-qualification.md)
adds an explicit library-only CI build for wasm32-unknown-unknown and wasip1,
with the stable per-change check name `Plain library (WASM)`. Owner-authorized
2026-12-14: full integration execution under hash-pinned WASI (both std modes,
six exact-name platform exclusions) is retained on demand via workflow_dispatch,
recommended before each release; it is no longer per change. It does not supply
bindings,
no_std support or the exact irigtime consumer acceptance; that still needs
the bounded time views and its isolated fixture.

## Bounded time-view subset brought forward

The owner brings these parts forward from 0.2 for irigtime:

- L1-VIEW-007: enumerate TIMEIN channels with time data type format, time
  format and source category; expose secondary-header time format for each
  channel. PCM/network/1553 measurement time-word views remain in 0.2.
- L1-VIEW-004: effective-value states and their evidence for these fields.
  The general effective-value machinery remains in 0.2.
- L1-VIEW-005: split channel IDs where the recorder explicitly declares
  a valid number of multiplexer source bits; retain that declaration's source.
- L1-VIEW-006: unresolved and ambiguous results for time-view attribute
  lookups; no arbitrary winner among duplicates. Candidate clock associations
  are a separate L1-VIEW-007/008 contract with distinct states below.
- L1-VIEW-008: carry caller-assumption provenance through time-view answers.
  Other uses of labelled assumptions remain in 0.2.

L2-VIEW-016/017 and L3-VIEW-065–070 directly derive the bounded
L1-VIEW-006 lookup-state contract; their [source/acceptance note](research/2026-11-27-bounded-lookup-state-requirements.md)
separates candidate identity, effective values, availability and association.
They do not implement general link resolution or approve qualified-record use.

This is metadata extraction, not a time decoder or a general validation
engine. Time conversion, packet timestamp interpretation, clock quality,
correlation and selection policy remain the time consumer's responsibilities.

## Standards evidence for the subset

The baseline here is IRIG 106-24R1, Chapter 9, January 2025, section 9.5.4,
Table 9-4. Each row below names its exact source row and printed page.
Other editions require their own verified definitions; this contract does not
silently apply a baseline default to every historical edition.

| Code | Table 9-4 row | Page | Use in the view |
| --- | --- | --- | --- |
| `R-x\TK1-n` | TRACK NUMBER/CHANNEL ID | 9-48 | Actual channel ID; distinguish it from occurrence index `n` |
| `R-x\DSI-n` | DATA SOURCE ID | 9-49 | Preserve source identity as context, not a clock reference |
| `R-x\CDT-n` | CHANNEL DATA TYPE | 9-50 | Identify TIMEIN channels |
| `R-x\SHTF-n` | SECONDARY HEADER TIME FORMAT | 9-51 | Per-channel secondary-header format |
| `R-x\TTF-n` | TIME DATA TYPE FORMAT | 9-71 through 9-72 | Time packet format, distinct from TFMT |
| `R-x\TFMT-n` | TIME FORMAT | 9-72 | Time representation; baseline default A where applicable |
| `R-x\TSRC-n` | TIME SOURCE | 9-72 | Source category, not a time-channel ID |
| `R-x\NSB` | NUMBER OF SOURCE BITS | 9-33 | Explicit multiplexer source-bit declaration |

Sources: [official Chapter 9](https://www.trmc.osd.mil/wiki/download/attachments/335389015/Chapter9.pdf?api=v2),
[archived Chapter 9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf).
The archive manifest records SHA-256
`dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`.

Code-name, keyword and link comparison follows Chapter 9 section 9.4.2:
ASCII case-insensitive interpretation while preserving the input spelling.

## Public API review boundary

The following are semantic contracts, not declarations of stable Rust
symbols. Family 2 derives the actual public interfaces and their tests.
The library's owned ordered source store remains the source of truth;
channel and time views refer back to that store and its document revision.

| Current prototype surface | Required release outcome |
| --- | --- |
| `parse::parse_with_options` | Preserve input and return located findings with recoverable data; tokenizer failure must not silently return an empty successful document |
| `TmatsDocument` | Reviewed lossless representation and ownership/lifetime contract; current public group fields are not frozen by this review |
| `RChannel.extra` | Do not make it the consumer contract: the prototype never populates it and routes these time attributes to `RGroup.extra` |
| `ch10::decode_setup_payload` | Reviewed boundary for complete records, correct format handling and separate declarations; no implicit parsing of an arbitrary fragment |

A consumer must not need to reconstruct channel semantics by searching
prototype `extra` vectors. Preserve raw lookup for all attributes alongside
an explicit time view with located values, findings and provenance.
A malformed or incomplete record cannot produce an unqualified usable view.

The view must identify the recorder occurrence, entry index, actual channel
ID and governing complete setup record. Duplicate IDs or attributes must
remain observable. A source location includes the document byte span and,
for assembled records, the contributing packet/fragment provenance.

Parsed results must have a documented ownership/lifetime contract. Returned
views cannot outlive their source or silently survive a document revision;
no consumer may depend on dangling input buffers or stale item identities.

The release must preserve the exact consumer dependency configuration:

```toml
irig106-tmats = { version = "0.1", default-features = false, features = ["std"] }
```

This is a dependency of the irigtime CLI only. The time library must not gain
a TMATS dependency through this contract. Once the time view exists, add a
GitHub CI consumer build using this exact declaration and exercising the
public time-view API. A workspace all-features test alone is not that check.
No CI or manifest change is made in this documentation family.

## Owner-signed CHE and numeric field-value decisions

INT-054/055 (Joey, Option A, 2026-11-25) retain disabled TIMEIN entries with
located CHE context and specify numeric field-value/enum-code grammar:
raw nonempty ASCII digits for decimal-integer fields/numeric codes only,
at most ten before canonicalisation, leading zeros accepted with warning,
range checked afterward. Every leading blank is unavailable under INT-041;
trailing/embedded blanks and any raw control byte are Invalid. Float/hex
and binary/mask fields, plus all other non-decimal representations, are
excluded for their own reviewed rules; numeric codes must come from explicit
reviewed enumeration tables, never binary patterns; other failed syntax/range is Invalid,
never repaired/clipped. Raw binding alone asserts no usable numeric state.
INT-054/055 have final AI CONCUR at #51 ebd5c98 under ADR-0033. These decisions remove
the owner-choice blockers, not development/source/test gates. See the
[original record](research/2026-11-25-che-numeric-syntax-owner-decisions.md)
and [owner answers](research/2026-11-25-int055-owner-answers.md), extended by
the [complete non-decimal exclusions/Range audit](research/2026-11-26-int055-binary-exclusions.md).

## Effective values and default evidence

Each time-view field reports one of these semantic states:

| State | Required evidence |
| --- | --- |
| Explicit | Valid interpreted value, original raw value and location |
| Defaulted | Interpreted value, exact edition/table/row citation, applicability and edition-selection basis; no fabricated input location |
| Missing | Attribute absent and no verified applicable default available |
| Invalid | Raw value/location, reason interpretation cannot be used, and applied edition/basis including any fallback label |
| Ambiguous | Every conflicting candidate and its location; no selected winner |

For example, an explicit `R-1\TFMT-3:A;` and an absent TFMT with an applicable
106-24R1 Table 9-4 TIME FORMAT default both yield A as the interpreted value,
but they have different states and evidence. Defaulting requires the TIMEIN
applicability condition and an identified edition basis. If either cannot be
established, report the missing/indeterminate reason instead of inventing A.

Consumers must read the Missing reason. In particular, "default applicability
not established" means the default condition is unknown, not proven false;
an Ambiguous CDT operand can cause that result even though TFMT is absent.
The reason and condition finding must remain visible when deciding how to
proceed; Missing alone is not proof that a default is inapplicable.

For a present TFMT, lowercase `a` means Explicit A while raw `a` stays intact
(section 9.4.2, page 9-2). A leading value blank (` A`) stays unavailable
until a blank-handling rule is reviewed; intentional blanks are neither
silently trimmed nor automatically Invalid. A present locally valid TFMT on
a non-TIMEIN channel stays Explicit with an applicability finding. Any Invalid
verdict reached under a fallback edition keeps its fallback label and basis.
These are planned-view contracts; their acceptance cases live in TEST-DATA.md.

The full source for the future value-blank review is 106-24R1 Chapter 9 section 9.4.2, page 9-2:

> Leading, trailing, and embedded blanks are assumed to be intentional; they can be ignored in most cases but should not be used in code names, keywords, and data items used as links, such as measurement name.

No general blank-handling policy is approved by quoting this sentence;
the unavailable-value contract above remains in force until that review.

The TFMT default does not supply a time source, prove an association, or
change any bytes. Do not default to IRIG-B, UTC, a channel number, or a
multiplexer source-bit count. Invalid or conflicting explicit attributes do
not become valid by replacing them with defaults. Do not overwrite or insert
attributes while building a view (L1-VIEW-004; ADR-0002 and ADR-0023).

A labelled fallback edition under L1-EDN-002 remains a fallback, not a
claimed declaration by the recorder. That basis must accompany any default
whose interpretation relies on it. RCCVER and `G\106` remain separate;
`G\106` is the TMATS version declaration (106-24R1 Chapter 9 section 9.5.2,
Table 9-2, RCC IRIG 106 REVISION LEVEL row, page 9-10).

## Data-channel to time-channel association uncertainty

Owner direction: there is no cited TMATS field establishing this association.
The baseline rows above expose identity, formats, source category and
multiplexer grouping. They do not establish a clock-selection reference.
In particular, TSRC is not such a reference and TFMT is not a source ID.

This association is not a standard-defined TMATS link: a possible candidate
is not proof that a link resolved. Given a data channel and its governing
setup record, the contract returns an association state, all relevant
candidates, provenance and a reason:

| State | Meaning |
| --- | --- |
| `association_unestablished` | No adequate evidence identifies a time channel; may include one or more candidates that are only possible matches |
| `association_conflicting` | Competing evidence remains; return all candidates and their evidence; several unproven candidates are unestablished (INT-059) |
| `association_evidenced` | One association is actually established by evidence valid for this record; return that evidence, not just a selected ID |

These semantic state names are distinct from L1-VIEW-006 link/lookup states
and do not freeze Rust symbols. Parent this association contract to
L1-VIEW-007 and L1-VIEW-008 only.

A single TIMEIN channel is still `association_unestablished` without evidence.
The first, lowest-numbered, nearest, enabled, or only time channel must never
be selected by default. Equal DSI values, recorder occurrence or multiplexer
source grouping alone are not proof of association. A defaulted TFMT does
not change an unestablished association into an evidenced one.

Evidence for a future `association_evidenced` case must identify its origin, applicability
to the recording/setup record and channel identities, and how it establishes
the relationship. A cited extension with reviewed semantics may supply such
evidence; this family defines no extension, inference rule or resolver API.
Unknown vendor/extension attributes are preserved, never treated as proof
merely because their names appear to suggest a clock relationship.

An explicit caller choice without supporting evidence is an assumption,
not a verified TMATS association. A consumer may use such an override only
with the choice and assumption basis attached to every derived answer
(L1-VIEW-008). The underlying association remains
`association_unestablished` or `association_conflicting`; the override must
not relabel it as `association_evidenced`.

Owner answers of 2026-11-26 are recorded in INT-056–060 (final
independent CONCUR at #52 3fcbd2c). An explicit choice must name a scoped TIMEIN candidate in
the same recorder, otherwise typed refusal. Bad ID/format data has three
caller levels: Strict typed refusal; Warn DEFAULT accepts a labelled
assumption with all bad-data findings; Quiet accepts a labelled assumption
suppressing exactly Warn's bad-data findings of any severity. Every Quiet
result carries `suppressed: N bad-data findings`, including 0; the suppressed
findings remain readable in target field results and source diagnostics.
Unrelated findings are not suppressed by this policy. Every accepted result
keeps the level,
assumption label and original field states; Quiet does not repair or upgrade
them. Original input diagnostics remain intact. These levels never bypass
candidate eligibility, setup qualification or an established contradiction.

A contradiction requires a DIFFERENT association established by its OWN
owner-approved evidence INT. No such rule exists in 0.1. Every future source
needs its own signed/reviewed INT defining exactly what it proves; order,
only candidate, TSRC, DSI, NSB and observed time packets are never evidence.
There is no remembered/session-wide target default: each query carries its
choice explicitly. Default Warn is only a level default, not a target.

Do not carry associations from another recording or setup revision without
new evidence. Full configuration-timeline construction stays in 0.2; the
0.1 caller must identify the complete setup record used for each query.

The bounded requirements are decomposed in L2-VIEW-013/014 and
L3-VIEW-043–057, with [planned acceptance cases](TEST-DATA.md#planned-associationassumption-batch-20-bounded-time-view).
These are requirements, not an implemented resolver or a new positive-proof
source. They preserve uncertainty and assumption provenance without approving
remaining general governance, provisional-use or fragment-order policies.

## Setup-record boundary

Use 106-24R1 Chapter 11 section 11.2.7.2 and Figure 11-34 for format/SRCC/
RCCVER handling, and section 11.2.1.1 b for multiplexer channel-ID layout.
[Official Chapter 11](https://www.trmc.osd.mil/wiki/download/attachments/335389015/chapter11.pdf?api=v2).
These are Chapter 11 facts, not invented Chapter 9 defaults.

Only complete assembled records are parsed into usable views. Preserve the
assembly's complete/incomplete/ambiguous outcome and evidence. Reject XML
as unsupported for this release. Do not use RCCVER to overwrite the TMATS
edition declaration, or confuse packet data-type version with either one.
The packet reader and time decoder remain outside the TMATS library.

INT-011's per-channel joining is reconfirmed by Joey (decision 2026-11-23),
with independent AI CONCURS on #38 head `c623b15`. Review completion does not
complete analysis or tests. See the [reconfirmation record](research/2026-11-23-int011-owner-signoff.md).
INT-034's "followed by another packet" means SAME-CHANNEL; an otherwise
complete run ending in `;` at EOF stays complete, labelled "end of input".
An open run may expose PROVISIONAL boundary evidence, never a joining stop.
Joey signed explicit versioned provisional snapshots with invalidation and
no automatic governance on 2026-11-28 (INT-034), alongside INT-028/031's
closure/takeover and per-query ambiguity-only access rules. Cut text stays
unusable. Final rule checks CONCUR at #87 e0a0cce; source/development/tests remain. Q25 A now signs padding-only/leading-loss
precedence; its independent FINAL CONCUR at #91 5f4f3c4 is separate from #87's earlier check.
Per-channel open-run state needs an explicit finite aggregate memory budget
and typed limit error, never silent dropping; numeric policy, full accounting
and recovery/resume details need review before implementation. See the
[batch 15 review draft](research/2026-11-23-completeness-contracts-draft.md).

INT-045 is approved: Joey signed initial Option A, 2026-11-23 (AI CONCURS
on #40 at `93eb6e2`); the guarded SRCC=1 mid-session extension has independent
AI CONCURS on #41 at `79b94eb`.
It is a separate layered closure rule above INT-011 per-channel joining.
At a time boundary, cut text is INCOMPLETE with a located finding; a later
same-channel +1 fragment is continuous-but-split, never silently rejoined.
If an otherwise Complete semicolon-ending seal has matching-FRMT/RCCVER
continuation, its FINAL outcome becomes AMBIGUOUS with both readings and a
located possible-premature-seal finding. Verified G\SHA over the sealed text
alone can keep it Complete as classification evidence; every mid-session
Complete under this layer is labelled `time-boundary seal (owner policy)`.
Findings/revisions remain visible before consumer publication. SRCC=1
eligibility comes from the FIRST fragment; SRCC=0 retransmissions stay outside.
Session starts are caller-asserted labelled provenance; non-Format-1 initial
prefix packets and an untrusted initial first time packet withhold adoption.
Each asserted session start has its own initial phase. See the
[layered decision and guard refinements](research/2026-11-23-int045-layered-owner-decision.md).
Its interpretation-review gate is complete; this does not approve remaining
INT-034/governance rules or general pre-boundary provisional snapshot use.
The [original investigation](research/2026-11-23-initial-time-boundary-proposal.md)
remains history, including the recommendation overridden by the owner.

See the [approval record](research/2026-11-23-int045-owner-signoff.md) and the
[mid-session corner-case catalogue](research/2026-11-23-mid-session-setup-corner-cases.md).
The catalogue's likelihood order is an unmeasured working estimate; every
new option/recommendation is for owner discussion, not approved policy.
Source freshness, deep development analysis and executable tests remain gates.

## Acceptance cases to derive before code

These are test obligations for the next requirements family, not tests already
implemented. Give each derived L2/L3 obligation a parent and mark the tests;
regenerate the trace matrix without manually upgrading status.

| Case | Required result | Parent L1 requirements |
| --- | --- | --- |
| Entry index 3 has channel ID 42 | Associate fields by entry index, return actual ID 42 | L1-VIEW-007; L1-READ-002 |
| Lower-case codes/keywords and reordered fields | Same interpretation, unchanged bytes and locations | L1-READ-001, 004 |
| Explicit A versus applicable missing-TFMT default A | Different states and evidence, identical input bytes on emission | L1-VIEW-004; L1-WRT-001 |
| Invalid, duplicate/conflicting, or unsupported-edition format | Invalid/ambiguous or missing reason; no guessed default | L1-VIEW-004, 006 |
| One TIMEIN, no association evidence | `association_unestablished`, even with a valid/defaulted TFMT | L1-VIEW-007, 008 |
| Several possible time sources | `association_unestablished` or `association_conflicting` with candidates; never first-match | L1-VIEW-007, 008 |
| Caller selects a time channel without proof | Assumed answer; underlying association not upgraded | L1-VIEW-007, 008 |
| Evidence from another record/revision | No `association_evidenced` result for the current record | L1-VIEW-007, 008 |
| TIMEIN, TTF=2, TFMT absent at the baseline | TFMT is defaulted A with its edition/citation plus a finding about the network-time inconsistency; never override packet evidence | L1-VIEW-004, 007 |
| TK1=0; NSB=0; NSB outside 0-13 | TK1 invalid (range 1-65535); explicit NSB=0 is valid (source ID 0, full channel ID retained) and proves no association; invalid NSB is reported without splitting/defaulting | L1-VIEW-004, 005, 007 |
| Explicit valid NSB versus absent/invalid NSB | Split only with valid declaration; otherwise retain uncertainty | L1-VIEW-005 |
| Multi-packet, truncated, XML or ambiguous setup record | Preserve assembly outcome; no false usable ASCII view | L1-CH10-001, 002, 004 |
| Malformed attribute among valid time metadata | Preserve input with diagnostics rather than empty success | L1-READ-001, 003 |
| Exact CLI consumer dependency feature set | Public time-view use builds in hosted CI | L1-VIEW-007; L1-REL-002, 004 |

All eventual association-proof fixtures must carry the actual source evidence
and its review; a fixture invented merely to make resolution succeed is not
proof. Standards-based positive and negative cases must be independent of
the implementation, including the known prototype regressions.

## Decisions recorded 2026-11-21

The owner may override every coordinator decision. Policy authority and
interpretation review completion are separate: coordinator direction below
does not by itself sign off an executable interpretation.

| Decision | Authority | Recorded outcome |
| --- | --- | --- |
| Interpretation reviews | Owner-decided, 2026-11-21; ADR-0033 | Agents draft with citations. One human owner sign-off plus the independent AI reviewer as a second, non-human check approves an interpretation |
| W1: workspace | Owner-decided, 2026-11-21; ADR-0035 supersedes ADR-0034 W1 | Virtual root; library `crates/irig106-tmats/`, CLI `apps/irig106-tmats-cli/`; shared lockstep workspace version and exact-version path dependency in workspace.dependencies |
| W2: prototype retirement | Coordinator-decided, 2026-11-21; owner may override | Remove the prototype in the restructure change; `prototype-0` retains history. Split an oversized PR or return to the owner |
| W3: host CLI integration | Coordinator-decided, 2026-11-21; owner may override | Both a host-callable `run(args, stdout, stderr) -> exit class` that never exits the process and individual command/render APIs; thin `main`, matching irig106-time |
| F1: duplicate SHA items | Owner-approved 2026-11-23 under ADR-0033 (INT-021); AI CONCUR at #30 head 13173b0; originally coordinator-decided 2026-11-21 | Reject as indeterminate, list every occurrence, preserve every byte, refuse stamping until fixed, and never claim positive verification |
| F7: configuration-change event | Owner-approved 2026-11-23 under ADR-0033 (INT-030); AI CONCUR at #30 head 13173b0; originally coordinator-decided 2026-11-21 | Require verified identification and report indeterminate meanwhile; never guess a packet type |

[ADR-0033](adr/0033-owner-signoff-and-independent-ai-interpretation-review.md)
supersedes the two-human rule. Record the draft author, owner sign-off and
independent AI check; preserve source-hash re-review, citations, analysis and
test obligations. Earlier accepted design labels do not establish that an
interpretation's executable rule has completed these checks.

[ADR-0034](adr/0034-coordinator-release-foundation-decisions.md) records the
coordinator decisions. Its W1 alone is superseded by
[ADR-0035](adr/0035-virtual-workspace-with-library-crate-and-cli-app.md), the
owner's virtual crates/apps layout. W2 prototype removal and W3 reusable CLI
library plus thin binary are unchanged; the full 0.1 scope remains binding.

The readiness gates apply to reader/validator behaviour tied to register
entries, including hand-written behaviour, not only generated registry rules.
Joey approved F1 (INT-021) and F7 (INT-030), 2026-11-23, under ADR-0033;
the independent AI check CONCURRED on both at PR #30 head `13173b0`.
Their semantic approval/review gates are complete; freshness, development
analysis and executable verification remain. F7's event identity is still
unverified, and prior-ordering/fragment-SRCC questions remain analysis work.
F1 remains in the full 0.1 checksum/stamping scope. See the
[owner approval record](research/2026-11-23-int021-int030-owner-signoff.md) and the historical
[review-gate note](research/2026-11-23-f1-f7-review-gates.md).

For pre-ADR-0033 entries INT-001 through INT-034, existing owner acceptance
with Review: pending is not completed review: the independent AI check is
still required before implementation. Preserve that owner acceptance; do not
grandfather the missing check or treat other open/coordinator entries as
owner-approved. Joey reconfirmed **INT-018** (projected G\SHA name, never
inside a value), **INT-019** (unterminated SHA is malformed) and **INT-020**
(upper-case digest digits), 2026-11-23, under ADR-0033. Independent AI CONCUR
on all three is tied to the register review at main `30e42a3`. Together with
F1/INT-021, these clear their interpretation-review blockers only; analysis,
source freshness and tests remain. See the [combined approval record](research/2026-11-23-int021-int030-owner-signoff.md).
INT-043 Option B is owner-decided (Joey, 2026-11-23): ASCII-digit designators
whose canonical digit string is 2 are algorithm 2, with a warning for every
noncanonical spelling and canonical 2- stamping. See the
[owner decision](research/2026-11-23-int043-owner-decision.md) and
[approval record](research/2026-11-23-int043-owner-signoff.md). The independent
AI recheck CONCURS on #32 head 8941ca1; INT-043 is approved under ADR-0033.
The per-occurrence noncanonical warning still appears when another reason
blocks verification; it supplies no authority to guess a key/exclusion.
Development analysis, freshness and executable tests remain outstanding.

INT-044 Option B is approved (Joey, owner decision, 2026-11-23; independent
AI CONCURS on #36 head `6f6e080`). Duplicate G\106 stays Ambiguous while
a separate, prominently labelled fallback uses unchanged INT-017 policy;
mixed recognised/unrecognised occurrences still use the ambiguity reason.
JSON carries machine code `ambiguous_g106` and numeric `candidates` separately
from its display label. ADR-0028 already allowed useful checks for missing
or unrecognised declarations; blocking duplicated good input would have
been less useful than handling those worse inputs. See the
[approval record](research/2026-11-23-int044-owner-signoff.md). Analysis,
source freshness and executable tests remain; INT-017's own review gate and
INT-034's assembly-scope decision are not cleared by this approval.

F1 deliberately leaves damaged recordings readable but without a positive
integrity verdict. Fixing duplicates requires an explicit action before
stamping; verification must not silently choose or consolidate occurrences.
A damaged name compatible with G\SHA also makes verification indeterminate.
ADR-0029 still permits an explicit repair removing a duplicate by its exact,
revision-bound item ID. Rebuild/re-read the edited input; stamp only after
that repair has resolved the ambiguity, potentially as the transaction's
last step. Refusal to stamp ambiguous input is not refusal to allow its repair.

F7 decides the uncertainty behavior, not the actual event identity. The latter
still needs verified evidence before the event-presence check is implementable.
These approvals do not mark requirements implemented or development evidence complete.
F2/F3 are owner-signed (Joey, 2026-11-28); final rule checks CONCUR at #87 e0a0cce; development/source/tests
still gate implementation.

## Normalization policy boundary

**Release scope — owner, 2026-12-14:** 0.1 keeps the no-implicit-change
boundary only. The actual normalization engine and its order/newline/counter
transformations are deferred to 0.2; no normalization engine is required or
provided by the 0.1 scope. L2-WRT-004 and L3-WRT-010 still protect 0.1 output;
L3-WRT-011 and the transformation requirements below retain their 0.2 scope.

L2-WRT-005/006 and L3-WRT-012–017 extend the explicit-normalization contract;
Joey signed INT-064 A+D / INT-065 A / INT-066 A on 2026-11-28, after
independent pre-check concurrences. The named built-in Chapter 9 group order,
v1 accompanies validated caller order; newline changes are layout-only to
explicit LF/CRLF, and counter rewrite requires contiguous distinct 1..k in
range. These policy choices are retained for 0.2; the dated owner deferral
supersedes the former 0.1 engine obligation. Source freshness, written
analysis/review and executable oracles remain prerequisites for that engine.

INT-061/062/063 A and INT-022–029/031–034 sign-offs are recorded in the
[verbatim owner record](research/2026-11-28-interpretation-owner-signoffs.md).
Q25 A precedence is recorded in INT-034 (FINAL CONCUR at #91 5f4f3c4); Q26 A report/show
policy is owner-signed in ADR-0039, with implementation/evidence still required.
Final rule checks CONCUR at #87 e0a0cce; analysis review and tests remain.

## Decomposition/readiness audit

The [post-#79 reassessment](research/2026-11-27-family2-unheld-queue-reassessment.md)
rechecks the scoped primary links and remaining partial contracts. The
identified unheld decomposition queue is exhausted. The
[current completion audit](research/2026-11-28-family2-completion-audit.md)
recommends documentary closure subject to exact-head and owner review plus
accepted handoff; it separates mechanical family-three work from component/
release readiness and starts neither restructure nor parser code here. The [earlier audit](research/2026-11-27-family2-coverage-audit.md)
is a dated snapshot; its missing lookup-state finding and batch estimate are
historical. Build/report implementation and assembly/resource design or
source gates remain explicit; a production flex port is now post-0.1 under
the owner's 2026-12-20 amendment. Normalization implementation is a dated 0.2
deferral, not an unreported 0.1 completion.
Documentation linkage and green prototype CI are not implementation evidence.
The owner extract decisions are already made and are recorded in
[ADR-0037](adr/0037-extract-destination-and-findings-policy.md), not a new
owner-decision gate; owner Q18 now selects strict refusal for listed
bad-data kinds/class, not informational notes (ADR-0038).

## Delivery and release gates

D1 growth/work acceptance is mandatory before tmats 0.1; see the
[whole-append design and growth policy](research/2026-12-01-bounded-suffix-framing-contract.md).
No separate D2 gate is created. The checklist is:

- Repair exact-one-slot growth in public OwnedSetupSequence::try_adopt and
  every supplied/core/public mapped append route. Land the reviewed repair
  before release, even if it is a separate PR from framed storage.
- For these existing flat stores, verify checked geometric growth and the
  stated total-linear header-move bound using actual work counters over many
  tiny/empty appends. Charge requested and actual capacity slack; reconcile
  the full old/new peak before retiring replaced backing. No exact-growth
  fallback near the budget limit, on overflow or after a refusal.
- Exercise pair/receipt/map growth and moves, capacity/root/page boundaries,
  near-limit atomic refusal, explicit relief/retry, full ledger/inventory
  equality and unchanged no-text buffers. Counter coverage must expose any
  remaining quadratic whole-path work; allocation counts alone are insufficient.
- Keep new framed R3b public reachability blocked until its stricter paged
  whole-transaction per-append bound and production adversarial counter tests
  are independently reviewed and merged. Model/framing-only tests do not
  certify this gate or the pre-existing public paths.


### Strict-route acceptance and next gate

The [R2d route gates](research/2026-12-03-strict-framed-append-integration-contract.md#8-remaining-r2d-sequence-and-first-public-gate)
are closed for the strict route: D1 and source-derived retirement/reuse were
accepted through #279; the public host and SAME-PR whole-binary tests/-crate
allocator gate landed in #282, merged `2381b8aa` (APPROVE at `09c8638b`, all
16 exact-head checks completed/success). Keep those production tests as
regressions, including alloc, alloc_zeroed and realloc; private models still
do not substitute for whole-host acceptance.

R3c is accepted through [#284](research/2026-12-08-paged-immutable-revision-handoff.md),
merged `d219177e` (APPROVE at `f254693e`, 16/16 exact-head checks). Its frozen
byte handoff does not confer aggregate completeness or usable operands.
Registry-independent paged R4/R5 is accepted through #286, merged
`73cb49a7` (APPROVE at `3b0358e1`, 16/16 exact-head checks), under #285.
Retain its [private structural assessment regressions](research/2026-12-08-paged-structural-assessments.md).
Registry-dependent assessment, public exposure and full provisional-consumer
acceptance remain open. Field assessment is explicitly Unavailable pending
the owner's hash-bound 731-row/733-card comparison review/export and the
existing activation gates. No Complete, governing or usable-field authority
follows from the structural slice.

The [checksum qualification contract](research/2026-12-08-checksum-qualification-contract.md)
is accepted through #287 (`b8a88848`). Its option-C
[domain/vector and CI-only flex qualification implementation](research/2026-12-09-checksum-qualification-implementation.md)
adds no hash kernel or new dependency. The standard SHA-256 kernel and
record-facing verify/stamp remain 0.1 implementation gates, with any new
dependency still requiring explicit owner approval. The production Rust flex
port is deferred beyond 0.1 (owner, 2026-12-20); all qualification evidence,
scripts and CI checks remain unchanged and frozen. Full R4/R5 acceptance, bounded time views,
writing, CLI, copy/traversal sample/reference evidence, platform/consumer, package/release
evidence and trusted-publishing.yml remain open. Qualification alone does not
close the full checksum gate.

Copy/traversal measurement has an accepted
[current-route contract](research/2026-12-12-copy-traversal-measurement-contract.md).
The [implementation](research/2026-12-12-copy-traversal-measurement-implementation.md)
has an accepted synthetic baseline from
[main run 48951386539](https://github.com/TelemetryWorks/irig106-tmats/actions/runs/48951386539)
at #297 merge `7ba220eb7a4fdcd4eff96d2d2e2d3d639e152cf8`: accepted_baseline
true, outcome Complete, all 36 cells Complete, parents recorded, release
flags verified, and the copy/allocation/inventory/work gates passed. Timings
remain report-only; no local timing or new floor. Owner-authorized 2026-12-14:
the timing job is on demand via workflow_dispatch, not main pushes; cheap
`Copy inventory and controls` stays per change. Run commands and comparison
instructions are in the [measurement guide](../scripts/measurement/README.md#on-demand-operation).
Green PR controls remain
separate from executed timing evidence. Sample/reference and full performance
acceptance stay open; this is not full L1-PERF-001 or release closure.

The [frozen paged replay contract](research/2026-12-09-paged-lossless-replay-contract.md)
is accepted through #290 (`901d9bb1`). The
[private implementation candidate](research/2026-12-09-paged-lossless-replay.md)
adds exact retained-text replay with separately paid controls, bounded sink
progress/errors and actual paged-source allocator tests. This is not a public
writer API or full 0.1 writing acceptance. The standalone writer now follows
[ADR-0045](adr/0045-write-to-interrupted-without-auto-retry.md): original errors,
including Interrupted, return immediately; callers own retry. The
[implementation and pre-release checks](research/2026-12-10-write-to-interrupted.md)
close current-adapter L3-WRT-007/008. A future public paged replay still must
carry or require cut/partial qualification (L3-WRT-005). The proposed
[public replay qualification contract](research/2026-12-10-public-replay-qualification-contract.md)
adds no implementation or acceptance: independent review, contract merge and
the coordinator's plain-English owner showing/authorization precede the
same-PR public implementation and allocator gate. Normalization and its counter
rewriting are deferred to 0.2; stamping and packet output retain their existing
separate scopes.

Follow the twelve-family sequence: scope/API contracts; derived requirements;
workspace decisions/layout; source store/scanner/recovery; lookup/writer/
extensions; CSDW/editions; assembly/session checks; bounded time view;
checksums; CLI; robustness/evidence/prototype retirement; release pipeline.
Each family may need multiple PRs, normally 300-600 changed lines including
requirements, tests and documentation. Keep tests and requirements ahead of
implementation; keep the full 0.1 gates visible throughout.

Use GitHub CI for builds, substantive tests, coverage and bounded fuzz or
benchmark evidence. Local checks stay lightweight; stop background jobs.
No release is justified by source inspection or a green prototype suite alone.

All real releases use Trusted Publishing through `trusted-publishing.yml`
and the protected `crates-io` environment. The sole first-upload exception is
the coordinator/owner CLI name-placeholder bootstrap in RELEASING.md under
the existing 2026-11-15 policy; CI never performs it or stores its token.
[RELEASING.md](RELEASING.md) governs the library/CLI lockstep,
package order, binaries, checksums, SBOMs and provenance. The
[inert engineering workflow](research/2026-12-09-trusted-publishing-engineering.md)
adds unsigned candidate checks only. Actual publication/signing/release jobs
remain unimplemented hard stops, with no write/OIDC permission or live upload
path. Owner setup/authorization and reviewed activation engineering remain
required; the workflow cannot publish even after registrations/settings change.

Every PR is handed to the independent reviewer with its exact commit head
before the owner merges. Changed heads require fresh review; no admin bypass,
force push or tool-attribution trailers.

## Remaining owner policy decisions — 2026-11-28

ADR-0038 records one-whole-part/index wildcard syntax and registry-only
pattern scope with ANY-name raw exact lookup; zero per-packet steady-state
non-setup host allocation; first-fragment order; original bbaggerman reference
at the [recorded exact pin](research/2026-11-28-owner-policy-signoffs.md#flex-qualification-pin);
archived L1 channel wording and Complete-only mixture; strict bad-data-class
refusal; Q22 progress now uses setup copy A (2026-11-29, ADR-0036):
owned budgeted setup text and no core blocks beyond the current packet;
explicit '-' stdin only; and dropping Criterion for ignored CI benchmarks.
These choices unblock dependent fixture expectations, not source/API proof,
reference vectors, development analyses/reviews or executable acceptance.
Std A is owner-decided and recorded separately through #59/ADR-0015.
Q25 A precedence is recorded separately, and Q26 A selects report/show
policy through ADR-0039; the 2026-12-13 Q-D/Q-F decisions now settle first-fatal
precedence and the byte-stdout stderr-result exception. See contract §8. No
release, dependency install or publication occurs here.

## std feature decision — 2026-11-28

Owner Q6 (Joey), recorded verbatim in ADR-0015's dated amendment: std is
kept, on by default and always required, "not a no_std promise". The exact
irigtime consumer declaration remains unchanged. L2-REL-002/003/004 and
L3-REL-002–008 require separate actual MSRV/WASM/platform/consumer evidence;
std-disabled is not a supported build. No manifest/workflow or release action
is performed here. Published types/core 0.2 APIs and crates.io-only release
evidence remain prerequisites; a prepublication CI override does not satisfy them.

## Q26 A report/show decision — 2026-11-28

ADR-0039 records Joey's choice verbatim and pins irigtime's --format text|json
spelling. The later 2026-12-13 Q-F decision explicitly excepts result-report
placement when stdout carries bytes, and Q-D settles first-fatal precedence;
those decisions are recorded in the CLI contract, not backdated into Q26.
CLI-002/006 and 0.1 raw/tree/R-channel show are unblocked for reviewed
development: text default; JSON on request; result stdout/operational stderr;
minimum versioned schema preserving finding identity, availability, qualifiers,
assumption/default/fallback, caller level and Quiet's suppression count (zero
included); additive minor/breaking major; exit 0–4 and complete JSON on 0/1,
with discarded output on 4. No new threshold, alias, wire artifact or expanded
0.2 resolved view is introduced by recording the policy. Schema/renderers,
source/analysis review and executable acceptance remain implementation work.

Owner-confirmed Q26 “matching irigtime” (Joey, 2026-11-28): ASCII-only JSON stdout with Unicode escapes/surrogate pairs
(ADR-0039; CLI section 4). Non-UTF-8 source-byte representation remains for
schema review.
Raw show/extract remain byte-exact; no ASCII-only text/diagnostic rule is added.


Owner setup copy A (2026-11-29, ADR-0036) permits SETUP TEXT ONLY to copy
from current-packet borrowed DATA into the existing aggregate managed budget.
It supersedes prior retained-core-credit reserve requirements for Q22, not
core packet finding/integrity ownership, release dependency gates, byte-exact
text or completeness/governance rules. Other data payloads stay zero-copy.

#275 review refinement: retirement STORAGE may have q>a, but DELIVERY work uses
only q_changed (channel-resolved, first-uncertain or terminal-closed relations).
Unchanged Q is never a traversal allowance. Require the static-4,096-Q / 65,536-
delivery counter gate and the explicitly normalized #274 observation-scope
oracle.
COORDINATOR DERIVATION from ADR-0043, confirmed by the coordinator on
2026-12-03, reported to the owner, NOT owner-approved.
Implementation waits for #275 approval and merge.

### Retirement gate: first catalog integration does not close it

The [producer-backed catalog integration](research/2026-12-03-producer-retirement-catalog.md) wires actual source-derived
newest-owner lookup, changed-Q publication and multi-owner seal arms into the
strict producer's one aggregate commit, with a frozen non-retiring real-reader
differential, independent native/i686 inventory and same-Pending refusal/unwind
tests. This is a private split after #277: no membership removal, reused-slot
producer acceptance, final Owner K or retirement reporting cutoff is enabled.
Those #278 component-only limits are historical: #279 accepted the full
retirement/reuse/reporting-cut evidence and #282 accepted the public host with
its whole-binary allocator test. #241 and #256 remain unchanged.

### Strict paged membership retirement (2b)

The [private retirement implementation](research/2026-12-03-strict-paged-membership-retirement.md) adds the ordered A/changed-Q/S
merge, sealed/terminal membership removal, free-first reuse with fresh scoped
logical identity, generation-qualified output and the exact #274 reporting-cut
oracle. It pins final Owner K on native/i686, R=0 independent inventory, the
4,096-Q/65,536-delivery end-to-end counter flood with Q>A, and two long histories
with 4,096 reuse cycles. Earlier catalog-only open-gate statements describe
#278's non-retiring head. #279 was approved at `6974158e` and merged
`deff7e10`; #282 subsequently closed the public-host/allocator gate.
#241 and #256 remain unchanged.

### Public-host contract and implementation acceptance

#280/#281's additive API contract and ADR-0044's scoped Send+Sync/one-input
choices were followed by #282's implementation review and merge. The owner's
2026-12-08 "Go ahead" authorized implementation, not release or wider policy.
There is no remaining contract-approval, owner-showing or first-public-host
implementation hold. The original same-PR allocator condition was satisfied;
keep it as an executable regression gate for later producer changes.

### Public core host accepted — 2026-12-08

#280 and #281 are approved/merged (through d89856c4); the owner authorized
implementation with "Go ahead" on 2026-12-08. The
[implementation record](research/2026-12-08-public-core-host-implementation.md)
records the public facade and its whole-host allocator gate in ONE PR.
#282 was approved at `09c8638b` and merged as `2381b8aa`; exact-head CI was
16/16 completed/success. No public stub or allocator deferral was used.

The new API is additive to #241; #256's flat routes/charges remain unchanged.
Premises resolve once; Host/views are Send + Sync without unsafe; one input per
Host and explicit active_limit are retained. Qualified trust-C, bounded summary
and retired reporting-cut views do not imply Complete/governing/usable values.
The same-PR tests count alloc, alloc_zeroed and realloc independently over real
reader/refill/projection/reduction/return traffic, with first transitions at zero
headroom and setup/deallocation pairing. Public return D1 counters and native/
i686 inventories supplement, rather than replace, that gate.

0.1.0 API compatibility was checked with cargo-semver-checks 0.52.0 against main
`d89856c4` under patch-level rules (235 passed) and the published placeholder
0.0.2 for the 0.1 minor step (208 passed). No required semver update was reported.
After 0.1, breaking API/core-pin/auto-trait changes require the 0.x major step
(e.g. 0.2), not a patch. The CHANGELOG explains which API to choose; no migration
away from CoreSetupCandidate is required. These checks do NOT close the other
semantic, CLI, time-view, testing or distribution obligations above, or authorize
release before the full documented 0.1 scope is accepted.
