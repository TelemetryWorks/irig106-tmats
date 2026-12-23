# CLI command tables and report-schema contract

Status: **Reviewed docs-only contract**, approved through #299 at `129936b7`,
merged `c9eae991`. Original base: main `0ffb29a3` (#298). Joey's seven owner
decisions, relayed by the coordinator on 2026-12-13, are recorded in §8.
They settle those questions, not implementation or wider release readiness.
The owner authorized the [practicality audit](2026-12-13-cli-practicality-audit.md),
not code; explicit implementation go-ahead remains required.
No new public Rust signature, dependency, command implementation, requirement
identifier, test marker or release-readiness claim is introduced here.

Authority: [CLI design](../CLI.md), L2-CLI-001–021 and L3-CLI-052–078,
[ADR-0039 / owner Q26](../adr/0039-text-json-reports-and-exit-classes.md),
[extract policy](../adr/0037-extract-destination-and-findings-policy.md),
[lookup, stdin and strict policies](../adr/0038-owner-lookup-streaming-and-cli-policies.md),
[edition basis](../adr/0028-edition-declarations-and-validation-basis.md),
and [ADR-0045](../adr/0045-write-to-interrupted-without-auto-retry.md).
This supplies the missing request tables and wire representation; it does
not reopen the accepted text/JSON choice, five exit classes or byte retention.
Normative schema: [report 1.0](../schema/tmats-report-1.0.md).

## 1. Scope and readiness

**Release-scope amendment — owner, 2026-12-20:** flex is excluded from 0.1
and deferred to a later release, unassigned. Only standard G\SHA checksum
commands ship in 0.1. All flex reference evidence/scripts/CI qualification
remain unchanged and frozen. Retained flex grammar below is post-0.1 design,
not an accepted 0.1 request. This approves no implementation or dependency.

| Release | Commands and obligations |
| --- | --- |
| 0.1, required | help/version; show channel summary, tree, raw; extract; checksum standard G\SHA only; verify; stamp; content-selected recording/text input; every record addressable; text/JSON reports; safe byte output; reusable mounted runner. |
| 0.1 prerequisites still open | Reviewed R-entry definitions and bounded time views for summary; reviewed registry-backed pattern matching; SHA kernel/verification/stamp; all-record command access; public replay qualification handoff; exact command/result APIs and implementation acceptance. |
| Later | flex compatibility (--flex / --include; release unassigned), validate, diff, resolved cross-group/channel graph, full configuration timeline, general semantic edits/normalization, counter rewriting, XML interpretation, implicit cross-file sessions, browser/WASM bindings. |

The prerequisite row is NOT a deferral of the required 0.1 commands. A build
that merely reports those commands unavailable cannot pass full 0.1 acceptance.
The owner's 731-row comparison review/export is still needed for definitions;
no guessed registry or private prototype data may fill that gap. The checksum
qualification has domains/vectors/reference evidence, not an approved SHA
kernel or production flex implementation. Standard SHA remains a 0.1 gate;
production flex is post-0.1 under the amendment above. Existing qualification
continues unchanged; any dependency still needs approval.

CLI computation uses reviewed library ports, not a second parser, packet
finder, checksum implementation or direct access to private assessments.
The existing #282 public Host stays unchanged under this contract; any needed
additive public ports require their own reviewed signatures and authorization.
Replay option A was recorded on 2026-12-20, retaining #294 unchanged;
its separate explicit implementation go-ahead remains pending
([decision](2026-12-20-smaller-replay-handoff-options.md#owner-decision--2026-12-20)).
Raw/extract implementation
must carry its qualification with the result; reaching private #291 replay
from the CLI is not an alternative public qualification handoff.

## 2. Exact proposed token grammar

These are proposed engineering rules for review, not descriptions of the
current help/version scaffold. Parse only caller-supplied tokens, with no I/O,
environment defaults, shell expansion, printing or process exit. The command
word MUST be the first token, except the standalone help/version requests
below. Thus `tmats --format json show IN` is a usage error with no I/O. One
command per invocation; no abbreviation, case folding or trimming.

- Standalone `-h` or `--help`, and `-V` or `--version`, are complete requests.
  `COMMAND --help` is also a complete request. Other mixtures with help/version
  are usage errors, not permission to ignore trailing tokens.
- Options may precede or follow the single input operand. A value option takes
  exactly the NEXT token. No `--name=value`, combined short flags, implicit
  boolean values, or aliases beyond those listed. Repeated options refuse,
  even with the same value. Unknown options/subcommands refuse before I/O.
- `--` ends option recognition. Exactly one input operand is required for each
  0.1 command. An operand exactly `-` ALWAYS means stdin, including after
  `--`; an `-o` value exactly `-` ALWAYS means stdout. There is no implicit
  stdin. Name a real file called `-` as `./-` (input or output); `--` does
  not change this stream convention. Other paths beginning with `-` go after
  `--` (or as an output value). No implicit home/glob expansion.
- Numeric CLI values are nonempty ASCII decimal, canonical `0` or `[1-9][0-9]*`,
  checked without wrap; no sign, whitespace, suffix, exponent or leading zeros.
  `--record` starts at 1; limits may be 0. CLI numbers are not INT-055's field
  grammar. Overflow and missing/invalid values are usage errors.
- Command/option names and enumerated value words (format, level, include)
  are exact ASCII. NAME/PATTERN are Unicode tokens encoded as their exact UTF-8
  bytes, with no normalization, folding or trimming; they may contain high
  bytes. Non-Unicode NAME/PATTERN tokens refuse without lossy conversion.
  Q-G A restricts 0.1 query arguments to UTF-8 NAME/PATTERN; there is no byte
  escape query form. Diagnostics state that limitation without suggesting
  removed flags. Ch9 §9.4.1 p.9-2 requires 7-bit ASCII TMATS: accepting a UTF-8
  token for literal inspection does not make non-ASCII source conforming.
  All retained source bytes and the library's any-name raw lookup are unchanged.
- Q-E B requires native path tokens to remain lossless using Rust std only
  (OsString, PathBuf, args_os); no new dependency, lossy conversion or trimming.

### Command and applicability table

`INPUT` is a path or explicit `-`. Common report options are `--format text|json`
(default text), `--record N`, `--memory-limit N` (managed bytes), and
`--active-limit N` (recording-owner capacity), required explicitly on recordings.
Under Q-C A the managed-byte default is 536870912; no active-count default exists.
Routing uses the first two logical bytes `25 eb`, irrespective of extension,
under L3-CLI-014. Failure on the recording route never retries as text.
A standalone input has one record, numbered 1; any other selection refuses.

| Request | Additional options | Output and criterion |
| --- | --- | --- |
| `show INPUT` | `--level strict\|warn\|quiet` | R-entry summary, retained time-view context, declarations, qualifications and findings; diagnostic inventory rather than a governing-description claim. |
| `show --tree INPUT` | `--level strict\|warn\|quiet`, one of `--literal NAME` / `--pattern PATTERN` (UTF-8 arguments only, Q-G A) | Physical group/path/occurrence tree with opaque/unavailable branches retained; an optional query returns every matching occurrence with original names/locations. |
| `show --raw INPUT` | none | Original selected text bytes only on stdout. No labels, separators, newline, JSON wrapper or checksum exclusion. Accompanying report is on stderr under Q-F A; --format selects that report only. Q-A A requires --record N for multi-record input. |
| `extract INPUT -o OUT` | `--force`, `--strict` | Original selected text bytes at OUT; qualification/report on stdout for a file destination, stderr for stdout bytes (Q-F A). Q-A A requires --record N for multi-record input. Recording input required; a text input is an input-route error, not silently copied. |
| `checksum INPUT` | none | One SHA calculation result per selected record; a calculation is not verification. Exact G\SHA domain from the reviewed checksum contract. |
| `verify INPUT` | none | Embedded G\SHA verification: match, mismatch, malformed, absent, duplicate/indeterminate or unavailable, preserving the library's reasons and every occurrence. |
| `stamp INPUT -o OUT` | no --force (Q-B B) | New final-byte-verified output, original input unchanged. Selected record only; no implicit batch rewriting of a recording. Only a new output file or stdout; existing files/aliases refuse (Q-B B). |

`--raw` and `--tree` conflict. The two query flags conflict with one another
and apply only to tree. Literal lookup preserves exact raw spelling, unknown/
vendor names and duplicate occurrences. Q-G A adds no query escape syntax;
non-UTF-8 query arguments refuse while their source bytes remain retained.
Pattern lookup accepts only whole-part/index `*` using reviewed metadata, never
partial globs/regex or a fallback to literal matching. Missing registry support
is Unavailable, not zero matches. Original and interpreted canonical names
remain distinct under INT-038; arguments are never normalized into source text.
`--force` outside an approved destination mode,
`--strict` outside extract, and all other nonapplicable flags are usage errors.
No `--json`, `--fail-on`, `--in-place`, `--all` or implicit ambiguity override.
`--edition` belongs to the later validation request table; it is not accepted
and ignored by these 0.1 commands.

`--flex` and `--include` are also **not accepted in 0.1**: each is a local
usage.unknown_option error (class 2) before input/output acquisition, never a
no-op, calculated/refused flex result or fallback to SHA. The accepted-prefix
--format rule still applies. The following design is retained for a later
release only; its option-combination/default/format rules are not dropped:

| Post-0.1 request | Later options | Preserved behavior, not 0.1 grammar |
| --- | --- | --- |
| `checksum --flex INPUT` | `--include LIST` | Explicit non-standard flex result, `OO-SSSSSSSS`, never substituted for G\SHA. LIST is `all` or comma-separated distinct `comments,vendor,g` in any order; absent LIST includes none. Empty/unknown/duplicate entries and mixing `all` with names refuse. |

In that later mode, --include without --flex is a usage error; valid flag
order is independent (e.g. checksum --include all --flex INPUT). These tokens
remain invalid for 0.1 even though their future grammar is documented.

Raw show, extract and stamp ALL accept `--format text|json` for their
accompanying report ONLY. No option encodes their byte payload. Q-F A sends the
result report to stderr when stdout carries bytes, as the explicit owner
exception to Q26/L2-CLI-019/L3-CLI-072 recorded in §8. With a file byte destination
the report stays on stdout. JSON reports are ASCII-only as specified in the schema.
Text output is readable, not idmptmat-compatible; layout is not a stable API.

Summary/tree always enumerate selected records in first-fragment file order,
not closure, retirement or latest-owner order. With no `--record`, show's
report modes include every record. Q-A A also reports checksum/verify per
selected record independently; raw show/extract/stamp require --record N on
multi-record input. A single-record input needs no explicit selector. Public numbers are 1-based within the input, never active-slot
coordinates. Range misses are `input.record_not_found` after input traversal.
There is no successful empty selection substituted for an unavailable inventory.

### Interpretation and strict extraction

`--level` records the INT-056 caller-choice level, Warn by default. It applies
only if a reviewed query actually makes an otherwise eligible caller choice;
ordinary physical inventory does not become an assumed description. Each
choice is labelled separately; no remembered per-session adoption, selection
of a clock from order/DSI, or synthetic association. This contract adds no
caller-target/clock-selection flags. A Quiet report always includes the exact
`suppressed: N bad-data findings` marker, including 0; source findings/field
states stay readable. `--level` never defeats INT-031/048 cuts or other gates.

Extract's separate `--strict` is NOT INT-056 Strict and is NOT a severity
threshold. It refuses on the ADR-0037/Q18 listed bad-data kinds/class: DATA
mismatch, secondary-header failure, retained cut, established ambiguity,
unsupported leading marker and INT-055 Invalid. Informational notes alone do
not refuse. The implementation must provide the reviewed typed mapping to
these classes; no additional kind may be admitted to this list by guessing.
Default extraction preserves bytes under all these findings and reports them;
success says only that the selected bytes were delivered. Semantic checksum/
stamp gates remain the library's INT-031 and checksum prerequisites, not
extract's permissive byte-access policy.

The [draft strict-preflight contract](2026-12-20-strict-extract-preflight-contract.md)
specifies the six-class source inspection before any payload destination effect,
with unassessed facts retained and no added severity/Complete/SHA gate. Whether
an unassessed class permits delivery is an OPEN owner question there, not a
derivation from Q18. The draft port and conditional behavior require the owner
answer, final review and implementation authorization; no option is adopted.

## 3. Destinations, errors and exit classes

Extract follows ADR-0037 exactly: unrelated existing output refuses without
`--force`; known input aliases refuse even with it; compare identity before
truncation through the SAME opened handle; no tempfile+rename. Stdout/pipes
are allowed without identity proof. Unproven regular-file identity requires
`--force`, reported as an override, never as proved identity. Shell redirection
is outside the tool's open/identity transaction. Stamp does not inherit
extract's overwrite permissions: Q-B B permits only a new file or stdout, refuses existing files
and aliases, and supplies no --force for stamp. No input is edited in place.

| Class | Named cases / proposed stable diagnostic codes | State and result |
| --- | --- | --- |
| 0 success | Completed requested inventory/delivery/calculation; verify positively matches | Complete report, with all qualifications; findings alone do not turn inventory into a failed check. |
| 1 failed check | `check.refused`, `check.wrong_domain`, `check.mismatch`, `check.unavailable`, `check.strict_findings`, `check.stamp_not_verified` | Complete report including per-record unsuccessful results; no bytes written for a refused selection/strict check/stamp preparation. No severity-driven exit threshold. |
| 2 usage | `usage.unknown_command`, `usage.unknown_option`, `usage.invalid_value`, `usage.missing_operand`, `usage.conflict`, `usage.repeated_option` | No input or output file opened. Diagnostic only; no execution; under Q-D A a failed diagnostic write does not replace usage 2. |
| 3 input | `input.open`, `input.read`, `input.configuration_required`, `input.record_not_found`, `input.wrong_route`, `input.capacity`, `input.budget`, `input.source_order` | Scan incomplete or selection impossible; report extent and original cause. Not a bad-data/mismatch verdict, clean EOF or successful full inventory. No silent rescan with looser limits. |
| 4 output | `output.open`, `output.exists`, `output.input_alias`, `output.identity_unproved`, `output.write`, `output.flush` | When output is the first fatal failure under Q-D A, return 4; a prior usage/input failure retains 2/3. Acknowledge any prefix, never roll it back or claim success even if bytes look complete. |

The table names failure kinds and command-success criteria. Their priority
follows Q-D A, decided by Joey on 2026-12-13 to match irigtime. The
[pinned peer precedence](https://github.com/TelemetryWorks/irig106-time/blob/5899806ae684ed38d8cad8f422cabb3d47c6be0f/docs/analysis/Q-CLI-EXIT-2026-11-12.md#failure-precedence-accepted-2026-11-13-plan-q6):
syntax before acquisition, then the first fatal operational failure fixes 3
or 4; later failures are diagnostics and never replace it. Usage stays 2 even
if its diagnostic cannot be written; it never reaches input acquisition, as in
the [peer runner](https://github.com/TelemetryWorks/irig106-time/blob/5899806ae684ed38d8cad8f422cabb3d47c6be0f/apps/irig106-time-cli/src/lib.rs#L1750-L1793).
An input error followed by a failed stderr write therefore remains 3; an output error followed
by an input failure remains 4. Failed checks are semantic class 1, not fatal
operational errors; a subsequent first output failure takes 4. This peer rule
was the basis of the recommendation; §8 now records TMATS's owner answer.
The earlier CLI.md §4 / L3-CLI-076 tie-rule hold is resolved by Q-D A. No IRIG
exit rule is inferred.
Show can return 0 with clearly unavailable field facets;
a requested calculation/query that cannot be performed returns 1, never an
empty success or guessed digest. Verify's absent/malformed/duplicate or missing
prerequisite is non-success with its distinct status, NOT checksum mismatch.
A carrier outside the reviewed domain, including Format 4, is unconsumed and
never corroborates a Format 1 record. DATA state is passed through unchanged;
NotChecked is Unavailable, never Failed. Absent DATA satisfies ADR-0042's DATA
condition without inventing Passed. No flex/SHA result changes DATA or vice
versa. No raw calculation clears pending registry or SHA prerequisite facets.

Usage precedes acquisition. A condition known only AFTER content routing is
not a parser failure: under Q-C A, a recording with no explicit active
limit returns `input.configuration_required` (class 3), before Host admission
or output acquisition, without guessing a capacity or claiming a scan occurred.
The same syntactic request can be valid for standalone text.
Proposed selection/reporting is final traversal
first, then delivery; on input class 3 no output file is truncated and stdout
contains no result report. Stderr may contain a structured input diagnostic
with `inventory_complete:false` and retained record numbers, never a fabricated
full result. This does not imply an uncharged full-wire/text/report buffer:
retained owned text and a bounded renderer ride the existing managed limits.
Large stdin must obey the finite acquisition contract; no implicit spill,
private recording fixture or unbounded whole-input fallback is authorized.

On classes 0/1 a JSON report uses ONE complete document, not NDJSON. For byte
stdout the report stream is stderr under owner decision Q-F A; operational
diagnostics are members of that report, not a second interleaved document. On
2/3 stdout contains no result and stderr uses the diagnostic rule below. Class
4 makes all result output unusable: inspect exit status and discard it even if
it parses. Diagnostic delivery itself may fail; Q-D A never replaces
an already established class 3. Reports/diagnostics never enter a raw payload
or a file containing extracted/stamped bytes.

All writers preserve legal short writes, return the ORIGINAL error (including
Interrupted/WouldBlock) immediately, never auto-retry, and detect WriteZero or
oversized counts before indexing. Built-in errors use nonallocating kinds.
Record acknowledged bytes/calls, and `prefix_is_exact:false` for dishonest
oversized counts. No arbitrary sink rollback. A new invocation starts at byte
zero; caller owns retry (ADR-0045, WRT-008). Any command-owned final flush is
explicit; its failure participates in Q-D's first-fatal rule (class 4 when no
earlier fatal input failure), never silently retried or hidden in Drop. This
does not alter #291 replay's no-flush contract.

### Diagnostic format, including syntax failures

Parsing has two phases, both before I/O or execution:

1. Scan tokens left to right, stopping at the first LOCAL error: unknown option,
   invalid/overflowing value, missing option value, repeated option or invalid
   token representation. Diagnostic format starts as TEXT. A complete, valid,
   non-repeated `--format json|text` pair in the accepted prefix sets it; a
   failing pair never changes it. Do not scan beyond a local error to discover
   a later format. Q-G A supplies no query escape flags to recognize.
2. If the entire token scan succeeds, perform order-independent WHOLE-REQUEST
   checks: operand count, required `-o`, conflicts, then applicability to the
   final command/mode, in that fixed category order and request-table order
   within each category. Use the format accepted by the completed scan for
   any such error. This accepts `show --literal COMMENT --tree IN` regardless
   of flag order. Nonapplicability of --level to raw show is checked here, not
   while encountering --raw or --level. Both `show --level warn --raw --format
   json IN` and its option permutations therefore produce a JSON usage
   diagnostic. Missing input or required -o after --format json does too.

This formatting state is not a partially executable request and permits no
input/output acquisition on class 2. Complete help/version requests retain
§2's text-only rule; invalid mixtures follow these same error phases.

| Tokens after `tmats show` | Diagnostic format on the stated usage failure |
| --- | --- |
| `--format xml IN` or `--format` | Text: no format pair accepted. |
| `--unknown --format json IN` | Text: error before the pair. |
| `--format json --unknown IN` | JSON: earlier pair accepted. |
| `--format json --format text IN` or `--format json --format` | JSON: repeated/missing second pair never changes the first. |
| `--format text --format json IN` | Text: repeated pair never changes the first. |
| `--level warn --raw --format json IN` (either option order) | JSON: nonapplicable level is a whole-request failure after the full scan. |
| `--format json` | JSON: missing input is a whole-request failure. |

`tmats extract --format json IN` likewise reports missing required -o as a
JSON usage diagnostic after the scan. `tmats show --literal COMMENT --tree
--format json IN` is valid. By contrast, 0.1 `tmats checksum --flex --format
json IN` fails locally with a text usage.unknown_option diagnostic;
`tmats checksum --format json --include all IN` fails with a JSON usage
diagnostic because that format pair was already accepted. Neither opens input
or emits a flex result.

Input/output diagnostics after a valid request use its selected/default report
format. JSON diagnostics are the schema's ONE diagnostic-only envelope on
stderr, without text preamble. Text diagnostics use a readable message and
stable code, not a JSON document. Diagnostic writes follow the no-retry rule;
if they fail, usage remains 2 and an established input/output failure retains
its first fatal class under owner decision Q-D A.
Help/version remain text-only, including errors in mixtures for which no
format pair has been accepted. Nothing in this rule authorizes the Q-F stderr
RESULT-report exception; Q-F A is its separate owner authorization.

## 4. Wire schema and readable reports

[Schema 1.0](../schema/tmats-report-1.0.md) is the normative documentation
artifact under docs/schema. It defines the envelope, command payloads, raw
byte representation, field availability, qualifications, findings, caller
choices and diagnostics. Implementation must ship its matching machine-readable
schema and independently specified goldens in the SAME PR as first JSON output;
no serialization dependency is approved here. Do not serialize Rust Debug.
Both CLI/library versions are required; `schema_version` is independent.

Text uses the SAME command-result model. Every record has its number, first
packet offset (or explicit standalone label), qualification, cut and pending
capabilities visible; a success line never replaces these. Display raw names
from the source, never an interpreted key as if read. Unknown/duplicate branches
stay distinct. Full diagnostic inventory is not full semantic usability.
RCCVER and G\106 raw/read declarations stay separate; no layout inference or
conflict merely from their difference. If an edition basis is evaluated,
show its override/declared/fallback/compatibility label and reason prominently;
`ambiguous_g106` retains numeric candidates. If not evaluated, say so rather
than inventing a fallback evaluation. No registry-dependent rule is run until
its definition AND capability are active in reviewed static metadata.

The recording report states its observation extent and ADR-0043 reporting
cutoff; it is not a reconstructed archive of every later event. It preserves
the existing three exclusions without broadening them. See the
[structural contract](2026-12-08-paged-structural-assessment-contract.md) and
[public host contract](2026-12-04-public-core-host-api-contract.md).

## 5. Resources, mounting and public boundaries

The mounted runner returns a classification; only standalone main exits.
Parser and direct command paths share computation. This contract chooses no
new Rust signature or library serialization trait. Q-E B fixes native path
handling using Rust std. Any additive mounted API extending the String-token
scaffold still requires signature review before implementation; path-losslessness
itself is no longer an open policy choice.

Use the current memory-mapped path acquisition/core reader policy, copied
setup text once and other DATA zero-copy (ADR-0036). Stdin's explicit route
retains the same finite acquisition/limit evidence; no mmap claim for a pipe.
All tmats-owned admitted controls/text/derived buffers are inventoried under
Memory A. Report sinks' external allocations/RSS and mmap virtual size are
not relabelled as managed heap. Charges, model, configured limit, actual
accepted extent and capacity refusal remain distinct in reports.

Host D1 delivery and Q9 zero alloc/alloc_zeroed/realloc non-setup windows must
hold with rendering disabled and through the real CLI route; rendering cannot
silently trigger archive/assessment/replay scans inside delivery. Post-scan
report traversal is explicit, with work linear in visited output facts and
emitted bytes, no repeated full-history lookup per item. Q22 views/replay work
after reader/pool teardown with zero retained core credits. Reporting requires
no extra text copy/coalescing. CLI formatting/sink allocation is a separate,
measured phase, not a claim that all command output allocates zero. Public raw
replay still needs #294's same-PR whole-host allocator qualification. Existing
copy/traversal timing evidence does not measure or qualify this new renderer.

## 6. Acceptance and two-sided must-fail probes

Implementation requires finite independent token tables, synthetic wire/text,
byte vectors built before admission, typed result facts independent of the
renderer, parsed schema validation, text expectations and writer faults. Never
use two renderers agreeing, a production-generated golden or registry guesses
as the oracle. No private recordings or new test/benchmark dependencies.

| Area | Must fail in both directions |
| --- | --- |
| Parsing | Command not first accepted; dash stream operand after -- treated as a file or ./- treated as a stream; -o ./- refused or -o - treated as a file; unknown/trailing/repeated/conflicting tokens accepted; valid options or explicit '-' refused; source opened on usage error; lossy path/number repair; record 0/overflow accepted; full 1-based record selection rejected or slot-reuse misselection. |
| Deferred flex scope | Accept --flex/--include in 0.1, ignore them or fall back to SHA; emit a flex calculation instead of usage class 2; require a production flex port for 0.1; delete or weaken retained reference qualification. |
| Bytes and records | Raw wrapped/labelled/normalized, high bytes lost, empty contributors removed; cut/XML/ambiguous/DATA-failed bytes over-withheld by default extract; --strict accepts the six classes or refuses information alone; known alias allowed by --force or unrelated new output refused. |
| Source identity | Record reordering/deduplication, unavailable branch hidden, exact lookup canonicalized, wildcard guessed without registry; UTF-8 query normalized; under Q-G A, a removed query escape accepted, unrepresentable queries silently repaired, or valid UTF-8 query tokens over-refused; disabled TIMEIN filtered or DSI/order used as a clock association. |
| Schema | Missing/wrong version, incompatible change labelled minor, character/byte confusion, all 256 bytes not round-tripping hex, non-BMP escaping wrong, count/offset beyond 2^53 rounded, unknown optional field breaking a compatible reader; unknown status treated as Passed; a compatible new command/mode forces a major bump, breaks an old reader's envelope, or is treated as a decoded success by that reader. |
| Qualification | Cut lost beside Ambiguous; pending/Unknown flattened to clean/Complete; false Unavailable for available structural facts; missing reason treated as mismatch or vice versa; DATA and SHA status leakage in either direction; Format 4/flex accepted as G\SHA. |
| Choice/report parity | Default/declared/assumed/fallback swapped; Quiet count missing at 0 or counting fields rather than exact findings; suppression deletes source diagnostics; text and JSON select different facts or exits; basis ambiguity reason/candidate count lost. |
| I/O and exits | Wrong diagnostic format for any accepted-prefix/whole-request table case (including invalid, missing or repeated --format); nonapplicability checked before a later --tree or --raw establishes the final mode; raw report format changes payload or differs from extract's report rule; Q-F's byte-stdout exception applied to ordinary result stdout; under Q-D A, a failed usage diagnostic changes 2, input-then-output returns 4 or output-then-input returns 3; complete failed-check JSON omitted; input failure reported success/EOF; output failure returned 0/1; partial JSON trusted; retry on Interrupted, cause replaced, short writes lost, over-report after short write panics; external prefix rolled back or a fresh retry resumes implicitly. |
| Work and memory | Host delivery allocates or scans archives for reports; uncharged renderer/workspace copy; budget refusal changes previous state; post-drop view/replay fails; read-only reports mutate assessment/version/terminal state. |

Each enabling implementation PR records nonzero baselines and separate lib,
integration and doc invocations, with per-run timeouts; do not claim private
mutants are reached by doctests. Pin schema versions/invalid fields and the
legacy mounted help/version behavior. No L1/L2/L3 completion markers here.

## 7. Semver and stop point

Initial proposed wire version is `1.0`. A compatible additive field/code/status
uses a minor increment only with the unknown-value rules in the schema;
shape/type/meaning/removal or a new required field in an EXISTING supported
shape requires major. A new command or mode, including later validate/diff, is
a MINOR addition if the common envelope/outcome and all existing shapes retain
their meaning. An old reader exposes the envelope but returns unsupported for
the unknown command/mode, never claims it decoded the result or succeeded at
that task, even when the producer outcome is success. Its new payload members
may be required ONLY for that new shape; existing readers are not required to
understand it. Keep old schemas and compatibility fixtures. A breaking wire
change requires a breaking release of BOTH crates under ADR-0039 and lockstep release rules;
for 0.x this means the next 0.x minor. An unreleased 0.1 contract revision is
still reviewed explicitly, not silently shipped under an unchanged schema.

The implementation must compare public Rust surface/rustdoc JSON and run
cargo-semver-checks against merged main, document any approved additive CLI
APIs, and add CHANGELOG entries. This PR changes no API or dependencies and
claims no semver tool run. Review approval alone is not owner authorization.

## 8. Owner decisions (ADR-0033) — Joey, 2026-12-13

Relayed by the coordinator on 2026-12-13; the supplied date has no separately
specified local time zone. The following are the supplied answers, not a claim
of implementation approval, release readiness or approval of audit deferrals.

> Q-A: A, require --record N for raw show/extract/stamp on multi-record input.
>
> Q-B: B, stamp writes only a new file or stdout in 0.1; no --force; refuse existing files and aliases.
>
> Q-C: A, recordings require explicit --active-limit N; --memory-limit defaults to 536870912.
>
> Q-D: A, usage wins (2); the first fatal operational failure fixes 3 or 4 (irigtime Q-CLI-EXIT).
>
> Q-E: B, keep native path tokens losslessly using only Rust std (OsString/PathBuf/args_os); no new dependency.
>
> Q-F: A, the result report goes on stderr when stdout carries bytes, as an explicit exception to Q26/L2-CLI-019/L3-CLI-072.
>
> Q-G: A, UTF-8 NAME/PATTERN only in 0.1; refuse non-UTF-8 queries.

Q-A retains report-mode show's existing all-record default and the independent
checksum/verify results; no first-failed-record shortcut. Under Q-G the extra
query escape proposal is removed. Q-G rationale: owner accepted coordinator
recommendation (Joey, 2026-12-13); engineering rationale: Ch9 §9.4.1 p.9-2
requires 7-bit ASCII. This rationale is not a verbatim owner statement. The
library's any-name raw lookup remains unchanged. Retaining malformed/high
bytes for lossless replay does not assert their conformance.
The audit verifies the [hash-pinned page](2026-12-13-cli-practicality-audit.md#source-verification).

Q-F rationale: owner accepted coordinator recommendation (Joey, 2026-12-13);
engineering rationale: the industry convention separates stdout payload bytes
from the accompanying stderr report. This rationale is not a verbatim owner
statement or an IRIG rule. The owner explicitly authorizes this exception;
these industry examples support its practicality, not the shape of our JSON
or their retry/overwrite policies:

| Industry example | Verified source / limited claim |
| --- | --- |
| curl -o - | [curl manual, --output and progress](https://curl.se/docs/manpage.html#-o): payload goes to stdout; diagnostics/progress use stderr. |
| GNU tar -cvf - | [GNU tar manual, chapter 3, “Invoking GNU tar,” verbose-output discussion](https://www.gnu.org/software/tar/manual/tar.html) (live manual, no fixed version/page claim): listing moves to stderr when archive bytes use stdout. |
| gzip -c -v | [gzip manual, -c and -v](https://manpages.debian.org/trixie/gzip/gzip.1.en.html): stdout payload with verbose information. Lightweight observation of installed gzip 1.12 on synthetic text confirmed distinct stdout compressed bytes and stderr ratio; no TMATS product test is claimed. |
| zstd -c -v | [zstd v1.5.7 options](https://github.com/meta/zstd/blob/v1.5.7/programs/zstd.1.md) and [display routing](https://github.com/meta/zstd/blob/v1.5.7/programs/fileio_common.h#L32-L35): compressed bytes use stdout; normal display uses stderr. |
| ffmpeg pipe output | [pipe:1 output](https://ffmpeg.org/ffmpeg-protocols.html#pipe) and [default stderr logging](https://ffmpeg.org/ffmpeg.html#Generic-options): binary output and human logs are separated. |

The former Q-D option C, stopping at the first unsuccessful record, remains
withdrawn under L2-CLI-010. These seven questions are closed; new practicality
judgements are listed separately in the [audit](2026-12-13-cli-practicality-audit.md).
No new Rust dependency or public signature is approved here. Schema hex source
BYTES remain a JSON representation, not a CLI query-escape mechanism.
