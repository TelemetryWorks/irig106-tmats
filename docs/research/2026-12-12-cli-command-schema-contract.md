# CLI command tables and report-schema contract

Status: **PROPOSED — docs only**, based on main `0ffb29a3` (#298).
Independent review, an owner-facing summary and explicit owner go-ahead are
required before implementation. The owner questions in §8 are unanswered.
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

| Release | Commands and obligations |
| --- | --- |
| 0.1, required | help/version; show channel summary, tree, raw; extract; checksum SHA and explicit flex; verify; stamp; content-selected recording/text input; every record addressable; text/JSON reports; safe byte output; reusable mounted runner. |
| 0.1 prerequisites still open | Reviewed R-entry definitions and bounded time views for summary; reviewed registry-backed pattern matching; SHA kernel/verification/stamp and production flex compatibility; all-record command access; public replay qualification handoff; exact command/result APIs and implementation acceptance. |
| Later | validate, diff, resolved cross-group/channel graph, full configuration timeline, general semantic edits/normalization, counter rewriting, XML interpretation, implicit cross-file sessions, browser/WASM bindings. |

The prerequisite row is NOT a deferral of the required 0.1 commands. A build
that merely reports those commands unavailable cannot pass full 0.1 acceptance.
The owner's 731-row comparison review/export is still needed for definitions;
no guessed registry or private prototype data may fill that gap. The checksum
qualification has domains/vectors/reference evidence, not an approved SHA
kernel or production flex implementation. Any dependency still needs approval.

CLI computation uses reviewed library ports, not a second parser, packet
finder, checksum implementation or direct access to private assessments.
The existing #282 public Host stays unchanged under this contract; any needed
additive public ports require their own reviewed signatures and authorization.
The #294 public replay contract remains owner-held. Raw/extract implementation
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
  Whether to add a way to query arbitrary non-UTF-8 bytes in 0.1 is OPEN Q-G,
  separate from filesystem paths in Q-E; no hex query syntax is authorized yet.
  Under Q-G B ONLY, the proposed `--literal-hex HEX` / `--pattern-hex HEX`
  decode an even-length ASCII hexadecimal token (either hex case), no prefix
  or separators, once into bytes; no Unicode-escape interpretation. Empty
  literal bytes are allowed and empty patterns invalid. Guidance to use these
  flags is conditional on B being approved; under A the diagnostic states the
  query representation limitation without suggesting an unavailable option.
- Path-token representation is Q-E below; neither proposal allows lossy
  conversion or trimming of paths.

### Command and applicability table

`INPUT` is a path or explicit `-`. Common report options are `--format text|json`
(default text), `--record N`, `--memory-limit N` (managed bytes), and
`--active-limit N` (recording-owner capacity). Limit defaults are Q-C.
Routing uses the first two logical bytes `25 eb`, irrespective of extension,
under L3-CLI-014. Failure on the recording route never retries as text.
A standalone input has one record, numbered 1; any other selection refuses.

| Request | Additional options | Output and criterion |
| --- | --- | --- |
| `show INPUT` | `--level strict\|warn\|quiet` | R-entry summary, retained time-view context, declarations, qualifications and findings; diagnostic inventory rather than a governing-description claim. |
| `show --tree INPUT` | `--level strict\|warn\|quiet`, one of `--literal NAME` / `--pattern PATTERN`; ONLY if Q-G B is approved, also `--literal-hex HEX` / `--pattern-hex HEX` | Physical group/path/occurrence tree with opaque/unavailable branches retained; an optional query returns every matching occurrence with original names/locations. |
| `show --raw INPUT` | none | Original selected text bytes only on stdout. No labels, separators, newline, JSON wrapper or checksum exclusion. Accompanying report destination is Q-F; --format selects that report only. Multiple-record policy is Q-A. |
| `extract INPUT -o OUT` | `--force`, `--strict` | Original selected text bytes at OUT; qualification/report on stdout for a file destination, Q-F for stdout bytes. Selection is Q-A. Recording input required; a text input is an input-route error, not silently copied. |
| `checksum INPUT` | none | One SHA calculation result per selected record; a calculation is not verification. Exact G\SHA domain from the reviewed checksum contract. |
| `checksum --flex INPUT` | `--include LIST` | Explicit non-standard flex result, `OO-SSSSSSSS`, never substituted for G\SHA. LIST is `all` or comma-separated distinct `comments,vendor,g` in any order; absent LIST includes none. Empty/unknown/duplicate entries and mixing `all` with names refuse. |
| `verify INPUT` | none | Embedded G\SHA verification: match, mismatch, malformed, absent, duplicate/indeterminate or unavailable, preserving the library's reasons and every occurrence. |
| `stamp INPUT -o OUT` | destination flags pending Q-B | New final-byte-verified output, original input unchanged. Selected record only; no implicit batch rewriting of a recording. Destination policy is Q-B. |

`--raw` and `--tree` conflict. Enabled query flags conflict with one another
and apply only to tree; Q-G decides whether two hex flags join the two token
forms. Literal lookup preserves exact raw spelling, unknown/vendor names and
duplicate occurrences. Q-G B would add CLI query escape syntax, which ADR-0038
has NOT selected; calling it byte syntax does not remove that owner question.
Pattern lookup accepts only whole-part/index `*` using reviewed metadata, never
partial globs/regex or a fallback to literal matching. Missing registry support
is Unavailable, not zero matches. Original and interpreted canonical names
remain distinct under INT-038; arguments are never normalized into source text.
`--include` without `--flex`, `--force` outside an approved destination mode,
`--strict` outside extract, and all other nonapplicable flags are usage errors.
No `--json`, `--fail-on`, `--in-place`, `--all` or implicit ambiguity override.
`--edition` belongs to the later validation request table; it is not accepted
and ignored by these 0.1 commands.

Raw show, extract and stamp ALL accept `--format text|json` for their
accompanying report ONLY. No option encodes their byte payload. Q-F explicitly
asks where the report goes when stdout carries bytes: under recommended option
A it goes to stderr as an owner-authorized exception, NOT an interpretation
already permitted by Q26. Until Q-F is answered, that routing is a conditional
proposal and implementation remains blocked. With a file byte destination the
report stays on stdout. JSON reports are ASCII-only as specified in the schema.
Text output is readable, not idmptmat-compatible; layout is not a stable API.

Summary/tree always enumerate selected records in first-fragment file order,
not closure, retirement or latest-owner order. With no `--record`, show's
report modes include every record (already owner-approved); other commands'
defaults are Q-A. Public numbers are 1-based within the input, never active-slot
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

## 3. Destinations, errors and exit classes

Extract follows ADR-0037 exactly: unrelated existing output refuses without
`--force`; known input aliases refuse even with it; compare identity before
truncation through the SAME opened handle; no tempfile+rename. Stdout/pipes
are allowed without identity proof. Unproven regular-file identity requires
`--force`, reported as an override, never as proved identity. Shell redirection
is outside the tool's open/identity transaction. Stamp inherits NONE of these
permissions without Q-B. No input is ever edited in place.

| Class | Named cases / proposed stable diagnostic codes | State and result |
| --- | --- | --- |
| 0 success | Completed requested inventory/delivery/calculation; verify positively matches | Complete report, with all qualifications; findings alone do not turn inventory into a failed check. |
| 1 failed check | `check.refused`, `check.wrong_domain`, `check.mismatch`, `check.unavailable`, `check.strict_findings`, `check.stamp_not_verified` | Complete report including per-record unsuccessful results; no bytes written for a refused selection/strict check/stamp preparation. No severity-driven exit threshold. |
| 2 usage | `usage.unknown_command`, `usage.unknown_option`, `usage.invalid_value`, `usage.missing_operand`, `usage.conflict`, `usage.repeated_option` | No input or output file opened. Diagnostic only; no execution; under Q-D A a failed diagnostic write does not replace usage 2. |
| 3 input | `input.open`, `input.read`, `input.configuration_required`, `input.record_not_found`, `input.wrong_route`, `input.capacity`, `input.budget`, `input.source_order` | Scan incomplete or selection impossible; report extent and original cause. Not a bad-data/mismatch verdict, clean EOF or successful full inventory. No silent rescan with looser limits. |
| 4 output | `output.open`, `output.exists`, `output.input_alias`, `output.identity_unproved`, `output.write`, `output.flush` | When output is the first fatal failure under Q-D A, return 4; a prior usage/input failure retains 2/3. Acknowledge any prefix, never roll it back or claim success even if bytes look complete. |

The table names failure kinds; their precedence and command-success criteria
remain proposed under Q-D. We recommend first-fatal precedence because the
owner's Q26 direction is to match irigtime (ADR-0039); departing from its
accepted rule would need an explicit justification and owner choice. The
[pinned peer precedence](https://github.com/TelemetryWorks/irig106-time/blob/5899806ae684ed38d8cad8f422cabb3d47c6be0f/docs/analysis/Q-CLI-EXIT-2026-11-12.md#failure-precedence-accepted-2026-11-13-plan-q6):
syntax before acquisition, then the first fatal operational failure fixes 3
or 4; later failures are diagnostics and never replace it. Usage stays 2 even
if its diagnostic cannot be written; it never reaches input acquisition, as in
the [peer runner](https://github.com/TelemetryWorks/irig106-time/blob/5899806ae684ed38d8cad8f422cabb3d47c6be0f/apps/irig106-time-cli/src/lib.rs#L1750-L1793).
An input error followed by a failed stderr write therefore remains 3; an output error followed
by an input failure remains 4. Failed checks are semantic class 1, not fatal
operational errors; a subsequent first output failure takes 4. This peer rule
is evidence for a recommendation, NOT a TMATS owner answer: CLI.md §4 and
L3-CLI-076 explicitly left the tie rule open. No IRIG exit rule is inferred.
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
not a parser failure: under Q-C option A, a recording with no explicit active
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
stdout the proposed report stream is stderr ONLY under Q-F A; operational
diagnostics are members of that report, not a second interleaved document. On
2/3 stdout contains no result and stderr uses the diagnostic rule below. Class
4 makes all result output unusable: inspect exit status and discard it even if
it parses. Diagnostic delivery itself may fail; under Q-D A this never replaces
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
   a later format. Recognition of Q-G's hex flags is conditional on its answer.
2. If the entire token scan succeeds, perform order-independent WHOLE-REQUEST
   checks: operand count, required `-o`, conflicts, then applicability to the
   final command/mode, in that fixed category order and request-table order
   within each category. Use the format accepted by the completed scan for
   any such error. This accepts `checksum --include all --flex IN` regardless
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
JSON usage diagnostic after the scan. `tmats checksum --include all --flex
--format json IN` is valid, not a deferred diagnostic case.

Input/output diagnostics after a valid request use its selected/default report
format. JSON diagnostics are the schema's ONE diagnostic-only envelope on
stderr, without text preamble. Text diagnostics use a readable message and
stable code, not a JSON document. Diagnostic writes follow the no-retry rule;
if they fail, usage remains 2 and an established input/output failure retains
its first fatal class as proposed in Q-D A.
Help/version remain text-only, including errors in mixtures for which no
format pair has been accepted. Nothing in this rule authorizes the Q-F stderr
RESULT-report exception; that is a separate pending owner choice.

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
new Rust signature or library serialization trait. Non-Unicode paths and any
necessary extension to the String-token scaffold must be reviewed explicitly.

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
| Bytes and records | Raw wrapped/labelled/normalized, high bytes lost, empty contributors removed; cut/XML/ambiguous/DATA-failed bytes over-withheld by default extract; --strict accepts the six classes or refuses information alone; known alias allowed by --force or unrelated new output refused. |
| Source identity | Record reordering/deduplication, unavailable branch hidden, exact lookup canonicalized, wildcard guessed without registry; UTF-8 query normalized; under Q-G A, hex flags accepted or unrepresentable queries silently repaired; under Q-G B, arbitrary literal-hex bytes repaired, decoded pattern given different matching semantics, or valid hex flags refused; disabled TIMEIN filtered or DSI/order used as a clock association. |
| Schema | Missing/wrong version, incompatible change labelled minor, character/byte confusion, all 256 bytes not round-tripping hex, non-BMP escaping wrong, count/offset beyond 2^53 rounded, unknown optional field breaking a compatible reader; unknown status treated as Passed; a compatible new command/mode forces a major bump, breaks an old reader's envelope, or is treated as a decoded success by that reader. |
| Qualification | Cut lost beside Ambiguous; pending/Unknown flattened to clean/Complete; false Unavailable for available structural facts; missing reason treated as mismatch or vice versa; DATA and SHA status leakage in either direction; Format 4/flex accepted as G\SHA. |
| Choice/report parity | Default/declared/assumed/fallback swapped; Quiet count missing at 0 or counting fields rather than exact findings; suppression deletes source diagnostics; text and JSON select different facts or exits; basis ambiguity reason/candidate count lost. |
| I/O and exits | Wrong diagnostic format for any accepted-prefix/whole-request table case (including invalid, missing or repeated --format); nonapplicability checked before a later --flex or --raw establishes the final mode; raw report format changes payload or differs from extract's report rule; pending Q-F exception treated as settled; under recommended Q-D A, a failed usage diagnostic changes 2, input-then-output returns 4 or output-then-input returns 3; complete failed-check JSON omitted; input failure reported success/EOF; output failure returned 0/1; partial JSON trusted; retry on Interrupted, cause replaced, short writes lost, over-report after short write panics; external prefix rolled back or a fresh retry resumes implicitly. |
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

## 8. Owner questions (ADR-0033) — OPEN

These are proposed user-facing policies left by the earlier tables, not new
interpretations of Chapter 9. No owner answer or wider approval is inferred.
The coordinator should show the reviewed contract and these options before
asking permission to implement.

| Question | Options and recommendation |
| --- | --- |
| Q-A: selection when more than one setup record exists | A: summary/tree show all (already decided); checksum/verify report all independently; require --record N for raw show/extract/stamp on multi-record input (**recommended**). B: raw concatenation without separators, with boundary metadata only in the report; this is new combination policy. C: a new directory/batch-output grammar, requiring another table. A deliberately asks an exception to all-record show for the byte mode; do not assume that exception was already approved. Single-record inputs need no --record. |
| Q-B: stamp destination and overwrite | A: extend extract's ADR-0037 same-handle/no-alias/--force rules explicitly to stamp. B: allow only a new output file or stdout in 0.1, no --force; refuse every existing file/known alias (**recommended**, smaller permission surface). C: transactional temporary-file replacement, requiring separate identity/commit policy. In every option final bytes must verify before delivery; no in-place input edits. |
| Q-C: CLI resource defaults | A: require explicit --active-limit N on recordings, use the existing configurable managed-byte default (536870912 bytes) for --memory-limit (**recommended**; no new active-count default). B: owner chooses a finite active-limit default and recovery guidance. C: require both limits explicitly. The Host has no implicit active_limit; no age eviction, auto-growth beyond the limit or retry without caller relief. All configured/effective limits appear in the report. |
| Q-D: outcome criterion and competing failures | Use the proposed §3 criteria: multi-record calculation/verify is 1 if any selected result is unsuccessful; diagnostic show/extract findings alone do not fail it. Precedence A: usage wins before I/O (2 even if its diagnostic write fails); FIRST fatal operational failure fixes 3 or 4, later failures are diagnostics (**recommended** on the basis of the owner's Q26 match-irigtime direction and the pinned accepted peer rule cited in §3). B: any output failure overrides an earlier input failure; this DEPARTS from the peer by returning 4 instead of 3 if an input-error diagnostic cannot be written, and is not recommended. Both retain failed check 1 when no fatal operational error occurs, else success 0; neither permits a delivery failure to claim success. The owner may request a different explicit finding-kind criterion; no severity threshold is invented here. |
| Q-E: non-Unicode filesystem arguments | A: reject non-Unicode tokens explicitly in 0.1, preserving the current String-token host boundary. B: preserve native path tokens losslessly; flags remain ASCII (**recommended**); review an additive native-token host entry point before code, keeping the current entry point usable. No lossy conversion in either option. The [peer's native-token parser](https://github.com/TelemetryWorks/irig106-time/blob/5899806ae684ed38d8cad8f422cabb3d47c6be0f/apps/irig106-time-cli/src/args.rs#L80-L94) and [lossless path representation](https://github.com/TelemetryWorks/irig106-time/blob/5899806ae684ed38d8cad8f422cabb3d47c6be0f/docs/cli-report-schema.md#L51-L54) support B; they do not decide it for TMATS. |
| Q-F: report destination when stdout carries bytes | A: put the accompanying text/JSON RESULT report on stderr as an EXPLICIT exception to Q26/L2-CLI-019/L3-CLI-072 (**recommended**, no additional destination needed; qualification still accompanies delivery). B: no result report, only exit status and stderr operational diagnostics; not recommended and would need a separate reconciliation with L3-WRT-005's public qualification handoff, not an implicit waiver. C: a report-carrying run must send bytes to a named file, keeping the report on stdout; raw show would need a reviewed output-file request form. D: require a separate report destination; its flag/identity/delivery table must be reviewed before implementation. This applies uniformly to raw show and extract/stamp with -o -, and none is already owner-approved. |
| Q-G: arbitrary-byte query arguments in 0.1 | A: keep only UTF-8 NAME/PATTERN tokens, encoded without normalization; non-UTF-8 queries refuse explicitly. Cost: simpler parser/help, but a script cannot select every retained raw name in 0.1; the library's any-name raw lookup remains unchanged. B: add the proposed --literal-hex HEX / --pattern-hex HEX forms (**recommended** for lossless cross-platform querying). Cost: two additional flags, explicit byte-escape grammar, conflict/decoder/help tests and more CLI surface; this is NEW syntax requiring owner approval, not part of ADR-0038's prior decision. Both keep original bytes and reviewed-only wildcard metadata. |

The former Q-D option C, stopping at the first unsuccessful record, is
withdrawn because L2-CLI-010 requires retaining/reporting the complete selected
record inventory. A semantic failed check must not hide later records; actual
fatal acquisition failures still report their incomplete extent under §3.

Schema hex bytes, decimal-string offsets and display-only labels are engineering
proposals in this review, not claimed owner decisions. Existing owner decisions
on text/JSON, ASCII JSON, explicit stdin, no auto-retry and byte retention stand.
