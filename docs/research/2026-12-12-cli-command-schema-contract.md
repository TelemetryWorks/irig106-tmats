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
environment defaults, shell expansion, printing or process exit. One command
per invocation; no abbreviation, case folding or trimming.

- Standalone `-h` or `--help`, and `-V` or `--version`, are complete requests.
  `COMMAND --help` is also a complete request. Other mixtures with help/version
  are usage errors, not permission to ignore trailing tokens.
- Options may precede or follow the single input operand. A value option takes
  exactly the NEXT token. No `--name=value`, combined short flags, implicit
  boolean values, or aliases beyond those listed. Repeated options refuse,
  even with the same value. Unknown options/subcommands refuse before I/O.
- `--` ends option recognition. Exactly one input operand is required for each
  0.1 command. A literal `-` means stdin only as that explicit operand; there
  is no implicit stdin. `-o -` means stdout. A path beginning with `-` is
  supplied after `--` (or as an output value). No implicit home/glob expansion.
- Numeric CLI values are nonempty ASCII decimal, canonical `0` or `[1-9][0-9]*`,
  checked without wrap; no sign, whitespace, suffix, exponent or leading zeros.
  `--record` starts at 1; limits may be 0. CLI numbers are not INT-055's field
  grammar. Overflow and missing/invalid values are usage errors.
- Flag/value words are exact ASCII. Path-token representation is Q-E below;
  neither proposal allows lossy conversion or trimming of paths.

### Command and applicability table

`INPUT` is a path or explicit `-`. Common report options are `--format text|json`
(default text), `--record N`, `--memory-limit N` (managed bytes), and
`--active-limit N` (recording-owner capacity). Limit defaults are Q-C.
Routing uses the first two logical bytes `25 eb`, irrespective of extension,
under L3-CLI-014. Failure on the recording route never retries as text.
A standalone input has one record, numbered 1; any other selection refuses.

| Request | Additional options | Output and criterion |
| --- | --- | --- |
| `show INPUT` | `--level strict|warn|quiet` | R-entry summary, retained time-view context, declarations, qualifications and findings; diagnostic inventory rather than a governing-description claim. |
| `show --tree INPUT` | `--level strict|warn|quiet`, one of `--literal NAME` / `--pattern PATTERN` | Physical group/path/occurrence tree with opaque/unavailable branches retained; an optional query returns every matching occurrence with original names/locations. |
| `show --raw INPUT` | none | Original selected text bytes only on stdout. No labels, separators, newline, JSON wrapper or checksum exclusion. Qualification report on stderr. Multiple-record policy is Q-A. |
| `extract INPUT -o OUT` | `--force`, `--strict` | Original selected text bytes at OUT; qualification/report on stdout for a file destination, stderr for stdout output. Selection is Q-A. Recording input required; a text input is an input-route error, not silently copied. |
| `checksum INPUT` | none | One SHA calculation result per selected record; a calculation is not verification. Exact G\SHA domain from the reviewed checksum contract. |
| `checksum --flex INPUT` | `--include LIST` | Explicit non-standard flex result, `OO-SSSSSSSS`, never substituted for G\SHA. LIST is `all` or comma-separated distinct `comments,vendor,g` in any order; absent LIST includes none. Empty/unknown/duplicate entries and mixing `all` with names refuse. |
| `verify INPUT` | none | Embedded G\SHA verification: match, mismatch, malformed, absent, duplicate/indeterminate or unavailable, preserving the library's reasons and every occurrence. |
| `stamp INPUT -o OUT` | destination flags pending Q-B | New final-byte-verified output, original input unchanged. Selected record only; no implicit batch rewriting of a recording. Destination policy is Q-B. |

`--raw` and `--tree` conflict. Query flags apply only to tree; `--literal`
preserves exact raw spelling, unknown/vendor names and duplicate occurrences.
`--pattern` accepts only whole-part/index `*` using reviewed metadata, never
partial globs/regex or a fallback to literal matching. Missing registry support
is Unavailable, not zero matches. Original and interpreted canonical names
remain distinct under INT-038; arguments are never normalized into source text.
`--include` without `--flex`, `--force` outside an approved destination mode,
`--strict` outside extract, and all other nonapplicable flags are usage errors.
No `--json`, `--fail-on`, `--in-place`, `--all` or implicit ambiguity override.
`--edition` belongs to the later validation request table; it is not accepted
and ignored by these 0.1 commands.

Raw show rejects an explicit `--format` of EITHER value: it is a byte mode.
Extract/stamp accept `--format` for the accompanying report ONLY; their output
file or stdout byte payload is never encoded. A byte payload on stdout moves
the entire report to stderr, with no results/diagnostics inserted in the bytes.
JSON on that report stream is ASCII-only as specified in the schema. Text
output is readable, not idmptmat-compatible; layout is not a stable API.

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
| 2 usage | `usage.unknown_command`, `usage.unknown_option`, `usage.invalid_value`, `usage.missing_operand`, `usage.conflict`, `usage.repeated_option` | No input or output opened. Diagnostic only; no execution. |
| 3 input | `input.open`, `input.read`, `input.configuration_required`, `input.record_not_found`, `input.wrong_route`, `input.capacity`, `input.budget`, `input.source_order` | Scan incomplete or selection impossible; report extent and original cause. Not a bad-data/mismatch verdict, clean EOF or successful full inventory. No silent rescan with looser limits. |
| 4 output | `output.open`, `output.exists`, `output.input_alias`, `output.identity_unproved`, `output.write`, `output.flush` | Output not successfully delivered; acknowledge any prefix, never roll it back or claim success even if bytes look complete. |

The table's command-success criteria and simultaneous-failure precedence are
proposals for Q-D. Show can return 0 with clearly unavailable field facets;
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

On classes 0/1 the chosen JSON report stream contains ONE complete document,
not NDJSON. On 2/3 it is empty and stderr holds diagnostics. For raw output to
stdout, the report stream is stderr; operational diagnostics do not interleave
with that document. Class 4 makes all result output unusable: consumers must
inspect exit status and discard it, even if it parses. Delivery failure may
prevent the diagnostic itself being delivered. Reports/diagnostics never go
into a raw payload or a file containing extracted/stamped bytes.

All writers preserve legal short writes, return the ORIGINAL error (including
Interrupted/WouldBlock) immediately, never auto-retry, and detect WriteZero or
oversized counts before indexing. Built-in errors use nonallocating kinds.
Record acknowledged bytes/calls, and `prefix_is_exact:false` for dishonest
oversized counts. No arbitrary sink rollback. A new invocation starts at byte
zero; caller owns retry (ADR-0045, WRT-008). Any command-owned final flush is
explicit and its error is class 4, not silently retried or hidden in Drop.
This does not alter #291 replay's no-flush contract.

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
| Parsing | Unknown/trailing/repeated/conflicting tokens accepted; valid options or explicit '-' refused; source opened on usage error; lossy path/number repair; record 0/overflow accepted; full 1-based record selection rejected or slot-reuse misselection. |
| Bytes and records | Raw wrapped/labelled/normalized, high bytes lost, empty contributors removed; cut/XML/ambiguous/DATA-failed bytes over-withheld by default extract; --strict accepts the six classes or refuses information alone; known alias allowed by --force or unrelated new output refused. |
| Source identity | Record reordering/deduplication, unavailable branch hidden, exact lookup canonicalized, wildcard guessed without registry; disabled TIMEIN filtered or DSI/order used as a clock association. |
| Schema | Missing/wrong version, incompatible change labelled minor, character/byte confusion, all 256 bytes not round-tripping hex, non-BMP escaping wrong, count/offset beyond 2^53 rounded, unknown optional field breaking a compatible reader; unknown status treated as Passed. |
| Qualification | Cut lost beside Ambiguous; pending/Unknown flattened to clean/Complete; false Unavailable for available structural facts; missing reason treated as mismatch or vice versa; DATA and SHA status leakage in either direction; Format 4/flex accepted as G\SHA. |
| Choice/report parity | Default/declared/assumed/fallback swapped; Quiet count missing at 0 or counting fields rather than exact findings; suppression deletes source diagnostics; text and JSON select different facts or exits; basis ambiguity reason/candidate count lost. |
| I/O and exits | Complete failed-check JSON omitted; input failure reported success/EOF; output failure returned 0/1; partial JSON trusted; retry on Interrupted, cause replaced, short writes lost, over-report after short write panics; external prefix rolled back or a fresh retry resumes implicitly. |
| Work and memory | Host delivery allocates or scans archives for reports; uncharged renderer/workspace copy; budget refusal changes previous state; post-drop view/replay fails; read-only reports mutate assessment/version/terminal state. |

Each enabling implementation PR records nonzero baselines and separate lib,
integration and doc invocations, with per-run timeouts; do not claim private
mutants are reached by doctests. Pin schema versions/invalid fields and the
legacy mounted help/version behavior. No L1/L2/L3 completion markers here.

## 7. Semver and stop point

Initial proposed wire version is `1.0`. A compatible additive field/code/status
uses a minor increment only with the unknown-value rules in the schema;
shape/type/meaning/removal or a new required consumer field requires major.
Keep old schemas and compatibility fixtures. A breaking wire change requires
a breaking release of BOTH crates under ADR-0039 and lockstep release rules;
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
| Q-D: outcome criterion and competing failures | A: the criteria in §3; usage before I/O, then delivery failure 4 overrides input failure 3, which overrides failed check 1, else 0 (**recommended**). Multi-record calculation/verify is 1 if any selected result is unsuccessful; a diagnostic show/extract with findings is still 0 unless explicitly refused. B: findings affect show/extract exit too, requiring an explicit kind table, not a guessed severity threshold. C: stop at the first unsuccessful record instead of retaining every result. No option permits a delivery failure to claim success. |
| Q-E: non-Unicode filesystem arguments | A: reject non-Unicode tokens explicitly in 0.1, preserving the current String-token host boundary. B: preserve native path tokens losslessly; flags remain ASCII (**recommended**); review an additive native-token host entry point before code, keeping the current entry point usable. No lossy conversion in either option. |

Schema hex bytes, decimal-string offsets and display-only labels are engineering
proposals in this review, not claimed owner decisions. Existing owner decisions
on text/JSON, ASCII JSON, explicit stdin, no auto-retry and byte retention stand.
