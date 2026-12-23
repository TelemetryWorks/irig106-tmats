# Suspect-delimiter diagnostic: warning-only 0.1 contract

Date: 2026-12-20. **Draft for review; docs only.** This specifies the
finding/report boundary requested after #304. It implements nothing and is
not permission to implement. The owner's explicit go-ahead is still required.
No new requirement, interpretation, test marker or readiness claim is added.

## 1. Authority, source and release boundary

The [owner scope notes](../L1-REQ.md#l1-read-007), merged in #304 at
`760bac1ac3c4fae83347f1d1e06e71c99092bf86`, govern this contract:
0.1 delivers a located warning only. The specific replacement-edit payload
and its proposal/resource tests remain **deferred 0.5 obligations** under
[ADR-0007](../adr/0007-suggested-edits-not-automatic-repair.md) and
L1-WRT-004, requiring their own contract. No automatic repair/application is authorized in any release.
There is no replacement byte, patch, fix hint, edit suggestion, apply command,
normalization or general repair engine in this diagnostic. The message names
a suspicion, not an instruction to change the file.

Source is IRIG 106-24R1 Chapter 9, January 2025,
[archived Chapter9.pdf](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf),
SHA-256 `dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`.
The hash and these printed pages were checked for this draft:

| Source | What it establishes | What it does not establish |
| --- | --- | --- |
| §9.4.1, p.9-2 (PDF page 8) | 7-bit ASCII; interpretation of nonprintables, refined by approved INT-036/037 | Permission to discard retained bytes or transcode input |
| §9.4.2, p.9-2 (PDF page 8) | A colon separates name and data; a semicolon terminates data; ASCII case insensitivity and intentional blanks | A colon terminator, recovery at a name-looking string, or a typo detector |
| Appendix 9-C, p.C-8 (PDF page 208) | Literal colon-ended text exemplifies the suspect pattern | Proof of intent or prevalence in real recordings |
| Table 9-2, PROGRAM NAME row, p.9-10 | Complete `G\PN` name used in the synthetic acceptance cases below | Validity of any enclosing COMMENT or a complete record |
| Table 9-7, NUMBER OF MEASUREMENT LOCATIONS / NUMBER OF FRAGMENTS / WORD POSITION rows, p.9-117 | Complete D MML/N, MNF/N and WP shapes in the [source-fixed inventory](2026-11-28-appendix9c-recognizer-inventory.md) | Acceptance of shortened index lists or arbitrary private grammar |
| Appendix 9-E §E.6.b item h, p.E-4 (PDF page 240) | The expression `A<B \|\| B<<C ? D : E` legitimately contains a colon | A typo at that colon or permission to evaluate the expression in this scanner |
| Appendix 9-E §E.9(c), p.E-12 (PDF page 248) | The literal `C-6\DCN :DMC;` has a blank before its name delimiter | A warning at an ordinary attribute's actual delimiter |
| Table 9-11, MEASUREMENT NAME row, p.9-158; ALGORITHM row, p.9-167 | Complete `C-d\DCN` and `C-d\DPA` shapes used in the synthetic wrappers below | Evaluated expression semantics or a registry-readiness claim |

The warning is project policy (INT-013, ADR-0026), **not an IRIG requirement
or proof of malformed data**. Read the [historical derivation](2026-11-27-suspect-terminator-requirements.md)
with #304's dated scope amendments. Do not rewrite its accepted history.
The separate line-break proposal carried forward on 2026-11-21 is outside
this contract. A newline alone never triggers this diagnostic.

## 2. Exact trigger and coverage

Input is immutable standalone document text, or an R3c frozen revision bound
to its producer, owner and never-reused logical ID under a live borrow.
An active slot, guessed source, raw owner number or matching bytes cannot
substitute for that binding. Open recording owners are unavailable
(`BytesNotFrozen`); running this query never freezes an owner. Standalone
text uses its actual immutable document borrow, not a fabricated packet source.

Use the existing INT-035 physical regions. Only an already framed,
semicolon-terminated attribute with an actual name/value colon is eligible.
Inspect its raw value range, excluding its terminator. Missing-colon regions,
empty/layout regions and **all unterminated suffixes** are not candidate
values. Their existing findings remain. A terminated item in cut-qualified
text can be inspected under the existing INT-031 access rules; the warning
retains the cut and never makes the record usable.

For each consecutive pair of raw colons `c,d` within one eligible value:

1. Treat `c` as a candidate suspect terminator and `d` as the possible
   following name's own delimiter. They must both be inside that same value.
   The actual item's name/value colon is never `c`.
2. Apply INT-036 code-name projection to the intervening raw interval
   `[c+1,d)`: omit `00..1f` and `7f` for recognition, trim SP at name edges,
   retain internal SP for validity checking, and preserve all source positions.
   Optional blanks mean SP, with the existing omitted-control rules; never
   Unicode whitespace. An unsupported marker at assembled-text offset zero blocks interpreted
   recognition before omission (INT-037). A high byte in this candidate-name
   interval prevents positive recognition; it is not stripped. High bytes
   elsewhere in the value do not fabricate or erase this local evidence.
3. Require positive **whole-name** recognition against active, reviewed,
   static definition shapes. The projected interval must be exactly one
   complete name: correct group/occurrence, literal parts and every required
   index position. ASCII case folding and canonical decimal identity follow
   INT-036/038. No integer-width limit or range/value validation is inferred.
   Prefixes, internal spaces, extra/missing indices or trailing material fail.
4. On positive recognition, emit exactly one warning at raw `[c,c+1)` with
   the recognized name's raw extent and `[d,d+1)` as evidence. Then continue
   from `d`; a chain can yield several warnings without overlapping searches
   or synthesized fields. Empty text after `d` is allowed; recognizing a name
   does not validate its following value.

No search crosses a semicolon, an item boundary or EOF. Packet/pair boundaries
inside the same frozen value are transparent: the same raw bytes produce the
same warnings at every fragmentation seam, including empty contributors.

Recognition is the consumer stage of the [registry plan](2026-11-29-reviewed-name-registry-plan.md),
not a shortcut around its source/review/export gates. The independent
[Appendix literal CSV](2026-11-28-appendix9c-literal-names.csv) and pattern table
are minimum readiness evidence, not a registry generated by this detector.
They include D MML/N (three total indices), MNF/N (four) and WP (five).
No guessed V/X/private decomposition or generic group-looking-name fallback.

Coverage is explicit: available means all eligible values were inspected
against the declared active reviewed vocabulary, **not all conceivable names**.
Pending definition/capability coverage yields unavailable coverage with
`PendingReviewedRegistry`, per definition and capability where known; known
warnings may still be reported. No active reviewed vocabulary means
unavailable, not a successful empty scan. Unsupported/XML/unavailable formats
and leading-proof/source failures use the existing #285 reasons; do not add
a structural Reason or collapse them into pending. An unknown extension name
is not proven invalid merely because it is outside the declared vocabulary.
The report's active vocabulary is the library version's checked-in static
metadata, not a runtime registry. Readiness is per definition and recognition
capability; a name-only match never enables semantic assessment.
Resource exhaustion is an operational refusal, distinct from unavailable
recognition and from a complete empty result. Never silently truncate warnings.

## 3. Finding and schema 1.0 handoff

One diagnostic holds the source binding, original physical item ordinal,
raw candidate-colon span, raw following-name extent (edge layout excluded,
internal omitted controls included) and following-colon span. All are checked
half-open **assembled-text byte** coordinates. Projected offsets are not raw
offsets. Packet provenance is mapped piece by piece using the same revision;
unknown file positions stay unknown. There is no invented contiguous file
span across contributors, nor a serialized address standing in for identity.

This is a private scanner/report port: **no new public Rust type, method,
enum variant or trait is proposed**. Do not add a variant to the existing
public `FramingFindingKind` (which is not non-exhaustive). It describes physical
framing, not this heuristic. Immutable evidence can be consumed by the future
CLI without a public detector API. Any later public exposure requires a
separate reviewed semver contract and owner authorization; #282 and the
replay handoff remain unchanged. Replay option A was recorded on 2026-12-20;
its separate explicit implementation go-ahead remains pending
([decision](2026-12-20-smaller-replay-handoff-options.md#owner-decision--2026-12-20)).
Private borrows/control objects
must preserve ADR-0044 Send + Sync; rendering introduces no shared mutation.

The [schema 1.0 mapping](../schema/tmats-report-1.0.md#suspect-delimiter-warning)
fixes these facts, not Rust enum Debug names:

- `code`: `syntax.possible_semicolon_typed_as_colon`;
- `severity`: `warning`;
- `class`: `unavailable` (classification into the signed bad-data choice set
  is not established by a suspect heuristic; this is not unavailable severity);
- `message`: decoded string value ``possible `;` typed as `:` ``;
  equivalent legal JSON escaping is allowed, not byte-pinned;
- `basis`: `INT-013; suspect S1` (a display basis, not a registry hash);
- `locations`: ordered mapped pieces for the candidate colon, following name
  and following colon; standalone locations carry text coordinates and null
  packet/file coordinates;
- code-specific `suspect_delimiter`: `{item, colon, following_name,
  following_colon, suspect:true}`, with Nat ordinal and Span fields as in
  schema 1.0. No suggestion/replacement member exists.

For literal synthetic `COMMENT:before: G\PN:x;`, source length is 23,
item ordinal 0, item `[0,23)`, value `[8,22)`, warning colon `[14,15)`,
following name `[16,20)`, following colon `[20,21)`. These are fixed fixture
coordinates, not expected spans obtained from the production detector.
At the CLI boundary record numbering is 1-based; item ordinals remain 0-based.

`Record.findings` retains warnings in source order alongside all independent
findings. `suspect_delimiter_coverage` is a `Collection<Nat>` whose items
reference these warning indices in that record's findings array. Its status
and existing reasons make unavailable coverage visible even when no warning
was recognized. The field is an initial schema-1.0 contract addition, not
implemented output or an alteration of existing source-field semantics.

Text prints the message, source location and `suspect S1` label; JSON retains
identical facts and qualifications. Neither asserts writer intent, Complete,
Invalid, Ambiguous or governing status. Zero warnings is not validation success.
This warning alone does not change exit status, clear registry/SHA reasons,
change DATA integrity (trust C), trigger `extract --strict`'s six-class refusal
or enter INT-056's bad-data suppression set. Quiet source inventory retains it.
No new flag, operational diagnostic code or error threshold is introduced.
Byte-stdout reports still follow owner Q-F A; a warning never enters raw output.

## 4. Work, memory and immutable behavior

Detection is an explicit query, never delivery-time work or an admission,
seal, terminal or assessment-version trigger. It must not stage a new R4/R5
snapshot, use another prepaid structural slot, alter catalog membership or
change `core_host::Host`'s public surface. Do not add counter kinds/subtotals
to the frozen work-counter taxonomy for this feature.

Use a forward raw cursor, retaining only adjacent colon coordinates and
bounded recognizer state; do not flatten a paged revision or copy its payload.
With N scanned raw bytes, R active static shapes and p contributor pairs,
recognition work is bounded by O(R*N + p*(L+1)), including empty contributors.
Adjacent-colon intervals are disjoint; do not restart a suffix scan from every
byte or rewalk prior input history. Provenance emission is additional work
proportional to actual warning/evidence pieces and directory paths, and must
be measured separately rather than hidden in the recognition bound.
Implementation must derive constants from its actual algorithm before claiming
a tighter bound; no new speed floor is selected here. Producer D1 is unchanged.

Memory A covers scanner/workspace control, borrowed backing retention and any
caller-retained warnings/report buffers. Static read-only metadata is labelled
separately; do not charge/copy a source twice. Any required mutable workspace
is admitted explicitly under the same aggregate budget before querying;
reserve/prepare/validate/one-commit, with actual capacities checked and unchanged
state on refusal. No delayed first-query growth or drop-based credit refund.
The implementation must pin actual layout/charge; this document invents no size.

Q9: steady non-setup delivery retains zero alloc/alloc_zeroed/realloc. After
workspace admission, the first diagnostic iteration and its evidence mapping
must allocate zero on all three entry points, with a realloc-only positive
control and zero-headroom first-call test. Caller-selected report retention
and sink buffers are separately charged/measured, never silently excluded.
Q22: retained text and diagnostics remain queryable after core reader/buffer/
pool teardown, with no core credit retained or borrowed as scratch. Include
seam-heavy source maps, unchanged ledger/inventory and unchanged snapshots.
Source bytes, spans, item order, lookups, replay and every checksum byte domain
must be byte-identical before/after iteration, refusal and unwind.

## 5. Independent acceptance and two-sided must-fail probes

This table specifies future tests, not executed evidence. Expected source
bytes and spans must be literal, independently authored data. Do not build
expected candidates with the recognizer, production frames or warning renderer.
Each case also asserts original bytes, physical frames, existing findings,
qualification and raw replay unchanged. Use synthetic and in-repo material
only; no real recording or access permission is implied.

| Case / control | Required behavior / mutant killed |
| --- | --- |
| `COMMENT:before: G\PN:x;` and `COMMENT:before:G\PN:x;` | One warning at the literal interior colon; optional SP cannot become mandatory. |
| Lowercase `g\pn`, surrounding SP, internal omitted CR/LF in `G\P\r\nN` | Same recognition, raw evidence locations preserved; omission/character notices remain independent. Never report projected positions as raw. |
| `COMMENT:a:G\PN:x:G\PN:y;` | Two warnings at the independently listed interior colons, source ordered; no deduplication or early stop. |
| Empty following value, e.g. `COMMENT:a:G\PN:;` | One warning; do not require nonempty/valid following data. |
| Time `COMMENT:12:30:00;`, URL `COMMENT:http://example;`, partial `COMMENT:a:G\P:x;` | No targeted warning; colon or group-prefix presence alone is insufficient. |
| Single-colon derived expressions: `C-1\DPA:A<B \|\| B<<C ? D : E;` and `C-1\DPA:A?B:C;` | No warning. Literal item/value spans are [0,28)/[8,27) and [0,14)/[8,13); the only value-colon spans are [24,25) and [11,12). The actual delimiter [7,8) cannot be paired with them. First expression comes from E.6.b item h, p.E-4, in a synthetic C DPA wrapper; the short form is the existing L1-READ-007/ADR-0026 synthetic negative, not a claimed verbatim standard record. |
| Nested ternary: `C-1\DPA:A ? B : C ? D : E;` (synthetic) | No warning. Item [0,26), value [8,25), value colons [14,15) and [22,23); intervening raw [15,22) is ` C ? D `, not a complete name. Kills two-value-colons-implies-warning; do not evaluate the expression. |
| Ordinary E.9(c) attribute: `C-6\DCN :DMC;` | No warning. Item [0,13), raw name [0,8), meaningful name [0,7), actual delimiter [8,9), value [9,12), terminator [12,13). The trailing SP is not a candidate or value byte. Literal source: p.E-12, formula-style block. |
| E.9(c) name in lookahead: `COMMENT:a: C-6\DCN :DMC;` (synthetic wrapper) | With C DCN recognition active, one warning at [9,10); item [0,24), value [8,23), following name [11,18), trailing SP [18,19) excluded, following colon [19,20). Pending C DCN recognition instead gives unavailable coverage, never silent available-empty output. Kills failing-to-trim-trailing-SP and treating that SP as the delimiter; source still unchanged. |
| Missing/extra indices for D MML/N, MNF/N and WP; trailing junk and internal SP | No recognition for a malformed full shape; keep separate known syntax/character findings. No guessed arity. |
| Actual delimiter `G\PN:x;`, real boundary `COMMENT:a;G\PN:x;`, line break without interior colon | No targeted warning; no cross-item/name-delimiter/line-break detector. |
| Unterminated `COMMENT:a:G\PN:x` | No targeted warning; retain MissingTerminator; EOF is not a fabricated semicolon. |
| Known intentional text `COMMENT:example: G\PN:x;` | Still warns, marked suspect; the heuristic cannot know intent. This is an acknowledged possible false positive, never proof the input is wrong. |
| Leading marker; high byte inside lookahead; pending/inactive definition; private extension | No fabricated positive recognition, no successful complete-empty result for unavailable coverage. Preserve source and all actual reasons. |
| High byte elsewhere in a value, with a later readable complete name | Do not turn a local recognition check into silent whole-value filtering; retain non-ASCII findings independently. |
| Same terminated value at every raw pair split, with empty contributors | Same warning offsets/evidence and exact piecewise provenance; reverse order, wrong base or skipped pair mutants fail. |
| Cut/structural-Ambiguous/DATA Failed or NotChecked source with an eligible terminated item | Existing access policy and qualification stay; the diagnostic never repairs, upgrades integrity or itself refuses permitted inspection. |
| Literal Appendix C-8 transcription | Independently enumerate the 18 locations from the [fixture plan](../TEST-DATA.md#appendix_9c_example_reports_suspected_semicolons), verify full-name coverage against the separate CSV; report omissions as unready, never silently pass on a subset. Synthetic/standard-derived evidence only; S1 is not closed. |
| Detection/refusal/unwind followed by raw view, checksum-domain and replay comparison | No byte insertion/deletion, new item, edit payload, implicit fix or SHA exclusion change. |
| Text/JSON, Warn/Quiet and extract strict | Same source warnings; fixed wire code/coordinates, unavailable coverage and suspect label survive. No severity-derived exit/refusal or suppression. |
| Missing metadata/source, zero-headroom and bounded repeated-colon workload | Refusal or unavailable coverage is observable, not no-warning success; no allocation, hidden coalescing, history scan or silent truncation. |

Run separate nonzero library, integration and doc baselines with per-run
timeouts. For each applicable mutant, record the scope and exact test that
kills it; run the three scopes separately and disclose which private mutants
are unreachable to doctests rather than claiming doc kills. Positive controls
must prove allocator, source-map and work assertions are sensitive. Heavy work
belongs in GitHub CI, with run IDs. No dependency addition is authorized.

## 6. Decisions and implementation stop

No new owner policy question is raised: warning-only 0.1, no auto-repair,
deferred suggestions, trust C and the S1 hold are already recorded. The wire
mapping and private query design above are engineering proposals for review.
They do not activate pending registry definitions or authorize new public API.
If review finds a new policy choice, record neutral options under ADR-0033
before implementation. Real-recording S1 confirmation, registry readiness,
CLI implementation and any later edit contract remain independent gates.

After this docs-only PR is reviewed, **stop for the owner's explicit
implementation go-ahead**. No detector, fixture test, CLI flag or behavior is
implemented here. The next coordinator-plan item starts only after merge is
confirmed, not merely after approval.
