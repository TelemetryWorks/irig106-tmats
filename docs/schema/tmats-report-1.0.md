# tmats CLI JSON schema 1.0

Status: **PROPOSED normative documentation**, not implemented JSON output.
Read with the [command contract](../research/2026-12-12-cli-command-schema-contract.md).
Owner Q26/ADR-0039 fixes the report policy; this document proposes its exact
wire encoding. No Rust serialization API or dependency is approved. A matching
machine-readable schema and independent valid/invalid instances must land with
first implementation; Markdown alone is not schema-validation evidence.

## Owner checksum scope amendment (2026-12-20)

Only standard G\SHA calculation is in the initial 0.1/schema-1.0 checksum
shape. Flex and its --flex / --include grammar are post-0.1, with no later
release assigned. The later flex wire design is preserved below, not emitted
by a 0.1 producer. No schema producer exists yet; this narrows the initial
1.0 proposal, not a shipped format. Future additions still follow §1's
compatibility rules. Reference evidence/scripts/CI stay unchanged and frozen.

## 1. Encoding and compatibility

One JSON object per report, UTF-8 containing only ASCII bytes. Non-ASCII
CHARACTERS in labels/messages use `\uXXXX` escapes, with surrogate pairs for
supplementary characters. Reject unpaired surrogates. Source BYTES are never
decoded as Unicode or converted lossily; they use HexBytes below. Object key
order and whitespace are not significant; duplicate keys are invalid. Array
order is significant. No NaN/infinity, Rust Debug names or localization in
machine identifiers. Human messages/labels/layout are not matchable identities.

Every object field listed below is required unless marked optional. `null`
means the named value is unavailable/not applicable only where explicitly
allowed; it never means false, zero, absent source item or successful check.
Empty arrays mean a complete empty collection ONLY when its extent is complete.
Unknown collections must name an unavailable state and reason, not use `[]`
as proof of absence. No omitted required field substituted with a default.

`schema_version` is a STRING `MAJOR.MINOR`, initially `"1.0"`, with canonical
unsigned decimal components. Readers reject unsupported major versions and
malformed versions; for a supported major they may accept newer minor output
by ignoring unknown object members and retaining unknown code/status strings
as UNKNOWN, never as success. This rule applies recursively. Status/code
vocabularies are open for consumers; adding a value is minor only when the
old consumer can safely preserve it as unknown without changing the meaning
of existing facts. Changing required fields, types, units, numbering, null
meaning or outcome criteria for an EXISTING supported shape is major. Adding
a new command/mode (e.g. validate/diff), with its own payload requirements, is
explicitly MINOR when the common envelope/outcome and existing shapes are
unchanged. Older readers must recognize the envelope, retain the producer
outcome and treat the unknown command/mode as unsupported; they must not claim
to decode or successfully consume its result. Required members of that new
payload do not become requirements on an old consumer. Changing an existing
shape or the common envelope still requires major. Pin both cases in tests.
Published predecessor documents/fixtures are retained; schema version is not
the crate version. Breaking schema changes require breaking lockstep crate
releases. No producer emits a version whose constraints it does not satisfy.

### Shared scalar and byte types

| Type | Exact representation |
| --- | --- |
| Count | JSON integer 0..9007199254740991; only explicitly bounded catalogue counts such as ambiguous_g106 candidates. A producer outside this bound refuses rather than rounds. |
| Nat | STRING matching `0\|[1-9][0-9]*`, mathematical unsigned integer, no fixed-width truncation; used for all offsets, lengths, ordinals, IDs, resource counts and byte progress. |
| HexBytes | `{ "encoding": "hex", "data": "..." }`; data has even length, lower-case digits `[0-9a-f]`, exactly two per original byte. Empty bytes = empty string. No implicit text decoding. |
| Span | `{ "start": Nat, "length": Nat }`, half-open BYTE coordinates `[start,start+length)` in its explicitly named domain. Validate sum against the stated source extent. |
| Location | `{ "record": Nat or null, "text": Span or null, "packet_ordinal": Nat or null, "file": Span or null }`; record is 1-based; packet ordinal is 0-based core ordinal. All-null means genuinely unlocated. No guessed zero. A joined text span may need several Locations; do not invent one contiguous file span. |
| Reason | `{ "code": string, "label": string, "definition": HexBytes or null, "capability": string or null }`; code/label catalogue in §3. Definition/capability identify exactly what is pending, rather than a global registry-ready flag. |
| Facet | `{ "status": string, "value": typed value or null, "reasons": [Reason], "evidence": [Location] }`; each field below defines its value type. `available` requires a value; `unavailable`/`unknown` require null and a reason; `absent` requires null and actual evaluated absence. `invalid`/`ambiguous` keep originals in their enclosing occurrences, not a fabricated selected value. |

Nat strings deliberately avoid IEEE-754 rounding of large file offsets.
`candidates` is a numeric Count, preserving the existing ambiguous_g106
obligation. Sizes are bytes, not KiB, characters, samples or clock ticks.
Hex is a reversible representation, not a repaired source or a display decoder.

## 2. Envelope, command data and operational diagnostics

| Report member | Type / meaning |
| --- | --- |
| `schema` | Literal `"tmats.cli.report"`. |
| `schema_version` | `"1.0"` under this proposal. |
| `versions` | `{ "cli": string, "library": string }`; actual build versions, no inferred equality. |
| `command` | Initial values `"show"`, `"extract"`, `"checksum"`, `"verify"` or `"stamp"`; show mode is in result. Unknown future command/mode is unsupported by an old reader, with the envelope/outcome still readable; it is never a decoded success. Help/version remain text-only standalone requests, not hidden schema variants. |
| `outcome` | `{ "status": "success" or "failed_check", "exit_code": 0 or 1 }`; agree with returned process class, independent of findings severity. |
| `input` | Input object below. |
| `selection` | `{ "requested_record": Nat or null, "records": [Nat], "complete": boolean }`; null means the reviewed default, not record zero. A successful full report has complete=true; records are the exact selected 1-based inventory numbers. |
| `resources` | `{ "managed_limit": Nat, "managed_charged": Nat, "active_limit": Nat or null, "core_retained_credits": Nat }`; null active limit only on standalone text; managed charge is the named Memory A ledger, not RSS or mmap size. |
| `records` | Array of Record objects in first-fragment order; distinct occurrences retained even when bytes match. |
| `result` | Exactly the command-specific shape below. |
| `diagnostics` | Array of operational Diagnostic objects, normally empty on success; source findings stay per record. |

Input: `{ "kind": "text" or "recording", "origin": "path" or "stdin",
"path": Path or null, "wire_bytes": Nat, "inventory_complete": boolean,
"terminal": string, "report_scope": "retained_first_facts" }`.
Terminal is `clean`, `nonclean` or `not_applicable`; nonclean never hides its
cause/evidence in diagnostics. Report scope explicitly preserves ADR-0043's
reporting cutoff and the accepted exclusions, not an archive-wide reassessment.
Path is `{ "encoding": "posix-bytes" or "windows-utf16le", "data": HexBytes }`,
preserving native units (Windows data length multiple of two), no Unicode
repair or portable-file-identity claim. Owner Q-E B requires lossless native
path tokens using Rust std only; query-token restrictions are separate.
Encoding labels align with the [pinned peer path contract](https://github.com/TelemetryWorks/irig106-time/blob/5899806ae684ed38d8cad8f422cabb3d47c6be0f/docs/cli-report-schema.md#L51-L54);
no other peer envelope or revision convention is copied. For stdin path=null;
path is not a source ID.

### Command-specific result shapes

Raw show accepts `--format json` for this accompanying report exactly as
extract/stamp do; their byte payloads stay unchanged. Report placement for byte
stdout follows owner Q-F A (Joey, 2026-12-13): carry the raw result report on
stderr as an explicit exception to Q26/L2-CLI-019/L3-CLI-072. A file payload's
report stays on stdout. The owner answer does not authorize implementation.

All fields shown are required. `entries` are in selected record order; every
entry contains `record: Nat` and `status: "success"|"refused"|"unavailable"`
plus `reasons:[Reason]` and `diagnostics:[Diagnostic]`. Non-assessment command
refusals use their diagnostic code, never a new structural Reason. A refusal/unknown never masquerades as an empty success.

| Command / mode | Additional result members / entry members |
| --- | --- |
| show summary | `mode:"summary", entries:[{ record, status, reasons, channels: Collection<Channel> }]`. Channel = `{ identity: Location, raw_path: HexBytes, id:Facet<Nat>, data_type:Facet<string>, enabled:Facet<boolean>, data_source:Facet<HexBytes>, time:Collection<TimeField> }`. TimeField = `{ name:HexBytes, field:Facet<HexBytes>, interpretation:Facet<string> }`; retain disabled TIMEIN context and the original field locations. No resolved clock association. |
| show tree | `mode:"tree", entries:[{ record, status, reasons, nodes:Collection<Node>, query:Query or null }]`. Node = `{ ordinal:Nat, parent:Nat or null, kind:"group"\|"path"\|"item"\|"opaque", raw_name:HexBytes, raw_region:Span, items:[Nat], binding:Facet<string> }`. Node ordinals are 0-based within this record's node array; parent must precede child; unavailable grouping remains explicit with every source item retained. Query = `{ mode:"literal"\|"pattern", bytes:HexBytes, matches:Collection<Nat> }`, item ordinals refer to that record's physical items. Owner Q-G A permits UTF-8 NAME/PATTERN tokens only; no query escape syntax. The HexBytes report value preserves the exact UTF-8 query bytes, not an alternative CLI input syntax. |
| raw show | `mode:"raw", entries:[{ record, status, reasons, delivery:Delivery }]`. Raw payload goes to its byte sink, never into this accompanying qualification report. |
| extract | `mode:"extract", entries:[{ record, status, reasons, delivery:Delivery, strict_preflight:StrictPreflight or null }]`. Original text goes to its byte sink; strict_preflight is null only when --strict was not requested. The conditional unassessed-class policy is open in the preflight contract. |
| checksum | `mode:"sha", entries:[{ record, status, reasons, calculation:Calculation }]`. Calculation = `{ status:"calculated"\|"refused", domain:"g_sha", value:string or null, reasons:[Reason], refusal:Diagnostic or null }`. Calculated value is `2-` + 64 lower-case hex. A refused value is null and refusal names the command cause (e.g. check.wrong_domain); calculated has refusal=null. Raw calculated is never verified. Flex mode/domain and its included filters are not 0.1 fields. |
| verify | `entries:[{ record, status, reasons, verification:Verification }]`. Verification = `{ status:"match"\|"mismatch"\|"absent"\|"malformed"\|"indeterminate"\|"unavailable", embedded:Collection<HexBytes>, calculated:string or null, reasons:[Reason] }`. Duplicate items remain separate; no positive result or stamp eligibility from choosing the first. Mismatch requires a defined comparison; missing prerequisite is unavailable. |
| stamp | `entries:[{ record, status, reasons, final_verification:Verification, delivery:Delivery }]`. Success requires final-byte verification match and successful delivery; verification without delivery is not command success. |

**Retained post-0.1 flex design — owner scope amendment, 2026-12-20:**
`mode:"flex"` with `Calculation.domain:"flex"`, the non-standard
`OO-SSSSSSSS` value and flex-only `included:[string]` are deferred, not part
of the initial 0.1/schema-1.0 checksum shape. In the later proposal included
lists comments,vendor,g in that fixed order when enabled; all expands to all
three. These names/order/value rules are preserved, not a new standard
checksum or an approved future schema version. No included filter is accepted
or emitted for standard SHA. A future flex mode needs its own reviewed schema
extension under §1; it is not silently activated in 1.0. Requests using the
postponed flags in 0.1 follow the existing usage-2 diagnostic rule, not a
calculated/refused flex envelope. Wrong-domain protections against using a flex
value as G\SHA remain; deferral never makes the domains interchangeable.

Collection<T> = `{ "status":"available"|"unavailable", "items":[T],
"reasons":[Reason] }`. Available means enumeration complete, not semantically
usable. Unavailable may contain known items but cannot prove absence/completeness;
at least one reason is required. `Facet<T>` denotes the shared Facet with its
value type restricted to T, not a wire property named T.

Delivery = `{ "status":"delivered"|"refused"|"error", "acknowledged_bytes":Nat,
"write_calls":Nat, "prefix_is_exact":boolean, "error":Diagnostic or null }`.
Refused before writing means zero bytes/calls and exact prefix; delivered means
the full selected text/final stamped bytes. Oversized sink counts make prefix
inexact; acknowledged bytes count only previously accepted honest progress.
ErrorKind is not an origin tag: library WriteZero/InvalidData may share it with
a sink error. Counts/prefix evidence distinguish progress, not a wrapped cause.
The mounted API preserves the original io::Error; JSON cannot preserve pointer
identity or reconstruct an arbitrary error object. Cause messages are display.

### Strict extraction preflight

Initial schema-1.0 addition proposed by the [strict-preflight contract](../research/2026-12-20-strict-extract-preflight-contract.md),
not implemented output. **OWNER-PENDING:** the contract's §2 question asks
whether unassessed classes permit delivery (A), block it (B), or follow a
reviewed cause split (C). None is adopted. The conditional branches below
cannot be implemented before that answer and final contract review.
Each **extract** entry requires strict_preflight: null when --strict was not
requested, otherwise StrictPreflight:

`{ "decision":"no_known_blocker"|"refused"|"unavailable",
"snapshot_ordinal":Nat or null, "checks":[StrictClassCheck], "reasons":[Reason] }`.

StrictClassCheck = `{ "class":string,
"reading":"finding"|"no_finding"|"unavailable",
"evidence":[Location], "reasons":[Reason] }`.
There are exactly six checks, in this order, with these initial class strings:

1. `data_checksum_mismatch`
2. `secondary_header_failure`
3. `cut`
4. `ambiguous`
5. `unsupported_leading_marker`
6. `invalid_decimal`

A finding is demonstrated membership in that class. No_finding means none
observed in the completed retained-facts scope; unavailable means unassessed,
never Passed, Missing, Invalid or proven absence. Known findings survive
another unassessed reading. Keep the original fragment/phase readings and
qualifications, not only this reduction. Actual existing structural reasons
(e.g. pending_reviewed_registry) populate reasons where applicable. A class
unassessed because DATA is NotChecked retains that original fragment reading;
do not invent an eleventh-plus-one structural Reason to fit it here. Its
reasons array may be empty when no catalogue reason applies. Evidence retains
actual text/packet locations; unknown positions stay null, never guessed zero.

Decision refused requires completed inspection with a known finding and uses entry.status=refused,
entry diagnostic check.strict_findings, outcome failed_check/1 and
Delivery `{ "status":"refused", "acknowledged_bytes":"0",
"write_calls":"0", "prefix_is_exact":true, "error":null }`.
All known strict classes are reported, not just the first one. This is a
policy refusal, not a new I/O error or structural Reason.

Decision no_known_blocker requires completed source inspection and no
known hit. With no unassessed row, delivery is permitted without claiming
Complete/valid/governing data. **Eligibility with unassessed rows is pending
an owner answer:** A permits delivery and exit 0 if payload/report succeed;
B requires unavailable/1 with no payload; C follows its reviewed cause split.
No draft recommendation is a producer default or owner decision. Every
unassessed reading/qualification remains explicit; none becomes a pass.
No SHA or Complete prerequisite is invented by this schema.

Decision unavailable is fixed when source binding or inspection cannot
complete, even if some known findings were collected first. It retains the
actual existing source reason, entry.status=unavailable, check.unavailable
and refused Delivery with zero payload progress. Unvisited checks remain
unavailable, never no_finding; known hits remain findings. Open owners have
snapshot_ordinal=null and bytes_not_frozen.

If the owner selects B or the blocking branch of C, unavailable also covers
a completed inspection with an unassessed class and no known hit. Retain its
actual prerequisite reason or original unperformed reading (e.g. fragment
DATA NotChecked). Do not invent a structural Reason for this policy block;
the catalogue-reasons array may be empty when the original class/packet
reading supplies the basis and no catalogue reason applies. C's typed cause
split and any needed additional wire representation require explicit review.
These class-policy branches are pending, not adopted schema behavior.
Ordinary input/budget fatal failures still use the class-3 diagnostic-only
rule, not a fabricated complete failed-check envelope.

The inspection itself precedes ANY payload or report write. Once refused,
no payload destination is opened/created/truncated or called, including an
empty write; the complete refusal report may then be emitted on its existing
Q-F report stream. A report-output failure still yields 4 unless an earlier
usage/input 2/3 already wins under Q-D. Class 1 is not a fatal 3/4 latch.
Other command entries, non-strict extraction eligibility, source findings,
trust C and Qualification.registry_pending (currently unavailable through
either proposed replay API) are unchanged. Class membership is never
inferred from severity, display text or a pending-registry/SHA reason.

### Diagnostics (stderr on classes 2/3/4)

This JSON envelope applies ONLY when JSON was selected by a complete,
valid, non-repeated `--format json` pair accepted during token scanning. The
command contract's two phases and format table are normative: a local scan
error stops immediately and uses its accepted prefix; order-independent
operand/required-output/conflict/applicability checks follow a successful FULL
scan and use that scan's selected format. Default/accepted text uses readable
text diagnostics, not JSON. An invalid/missing initial format value or an
unknown option before it leaves text selected; a rejected repeated pair never
changes the first accepted choice. A missing INPUT/-o or final-mode conflict
AFTER a full scan uses the accepted JSON format. No look-ahead past a local
error and no input I/O is allowed to choose formatting. After valid parsing,
input/output errors use that request's report format.

The diagnostic-only envelope is `{ "schema":"tmats.cli.diagnostic",
"schema_version":"1.0", "versions":{...}, "command":string or null,
"exit_code":2|3|4, "diagnostics":[Diagnostic] }`. Exactly one such document,
no text preamble. Diagnostic = `{ "code":string, "message":string,
"locations":[Location], "io_kind":string or null, "cause":string or null,
"inventory_complete":boolean, "retained_records":[Nat],
"acknowledged_bytes":Nat or null, "write_calls":Nat or null,
"prefix_is_exact":boolean or null }`. Initial codes are the exact §3 command
contract table; future codes follow the open-code compatibility rule. `io_kind`
is an explicitly mapped lower_snake_case standard I/O kind, not Debug; unknown
future kinds map to `other` with the message retained. Non-I/O failures use null.
No secrets, raw process environment, full payload copies or backtrace dump.
Escaping/encoding obeys §1. A diagnostic write failure may leave incomplete or
no stderr. Under owner decision Q-D A, the first fatal operational class stays
authoritative: an input failure followed by a diagnostic-write failure stays 3;
a first output failure is 4; usage remains 2 even if its diagnostic fails.
No result report is delivered for class 3.
Consumers discard all result bytes on 4, including a visually complete JSON
object. This is TMATS's 2026-12-13 owner choice, supported by the peer citation.

## 3. Record, qualifications and reasons

Record = `{ "number":Nat, "first":Location, "text_length":Nat,
"fragments":Collection<Fragment>, "items":Collection<Item>,
"declarations":Declarations, "qualification":Qualification,
"findings":[Finding], "suspect_delimiter_coverage":Collection<Nat>,
"choices":[Choice], "choice_level":string,
"suppressed_bad_data_findings":Nat }`.
Fragment = `{ "ordinal":Nat, "text":Span, "source":[Location],
"data_checksum":string, "secondary_checksum":string, "framing":Reading }`.
Fragment ordinal is 0-based within record; empty fragments are retained. Core
checksum readings are `passed`, `failed`, `not_checked`, `absent`, `unavailable`;
no calculation here overwrites them. Framing Reading = `{ "status":string,
"label":string, "offset":Nat or null }`, matching ADR-0042: WithinSoft/NextHeader
Passed, NextHeader exact offset, ExactEof Supported labelled `unconfirmed, last
packet`, stream opt-in Withheld. Unknown future reading is not Passed.

Item = `{ "ordinal":Nat, "raw":Span, "name":Span or null,
"value":Span or null, "terminator":Span or null }`, 0-based physical-item
order including raw-only/malformed regions; no invented parsed item for an
unterminated suffix. Each span is in original assembled record text, not
relative to a pair. Names/values for tree/query come from those spans as
HexBytes when requested; byte order, spelling and duplicates remain source facts.

Declarations = `{ "tmats": { "raw":Collection<HexBytes>, "reading":Facet<string> },
"recording_format": { "raw":Collection<HexBytes>, "reading":Facet<string> },
"basis": { "status":"not_evaluated"|"evaluated", "edition":string or null,
"kind":"override"|"declared"|"fallback"|"compatibility"|null,
"reason":string or null, "candidates":Count or null } }`.
G\106 and RCCVER are different declarations, not an automatic conflict or a
layout premise. `ambiguous_g106` is the stable basis reason, with numeric
candidate count, including mixed recognised/unrecognised duplicates. Evaluated
basis follows ADR-0028/INT-044; not_evaluated leaves edition/kind/reason/count
null and never claims a compatibility check actually ran.

Qualification = `{ "snapshot_ordinal":Nat or null, "structure":string, "aggregate":string,
"structural_split":boolean or null, "cuts":[Location], "premature_seal":Facet<boolean>,
"closure":Facet<string>, "closure_terminal":ClosureTerminal or null, "reasons":[Reason], "registry_basis":string,
"registry_pending":Collection<Pending>, "sha":ReadingWithReason,
"qi":ReadingWithReason, "governing":ReadingWithReason }`.
Structure vocabulary is `no_substantive_attributes`, `closed_terminated`, `cut`, `unknown`,
`unavailable`. Aggregate is `ambiguous` or `unavailable`; **no Complete
claim from the current structural slice**. A future reviewed Complete result
needs its real prerequisites and schema compatibility review, never termination
alone. Cut remains fully blocking alongside Ambiguous (INT-034/048); source
uncertainty is not replaced by a boolean false. Frozen snapshots have the actual
ordinal and split bool; open/refused sources have null for both, no closure,
and their actual unavailable reason. `cuts` contains independently known cut
locations; an empty array does NOT establish absence of loss. Closure values
are `time_seal` or `terminal` with their actual cited basis; ClosureTerminal =
`{ "status":"clean"|"nonclean", "evidence":[Location], "cause":Diagnostic or null }`.
It is non-null only for an actual terminal closure; a later input terminal
never becomes an older seal's closure. No report import/authentication or stable
serialized owner identity is promised by a snapshot ordinal. `registry_basis` is display-only,
currently `none/pending`, never parsed as a machine identity. Pending =
`{ "definition":HexBytes, "capability":string, "reason":Reason }`, per reviewed
request, not invented full-registry enumeration. If that enumeration itself
cannot be performed, the collection is unavailable, never empty-ready.

ReadingWithReason = `{ "status":string, "reason":Reason or null }`.
Current SHA is unavailable with its real reason. Some reason exactly when
unavailable; future evaluated Passed/Failed have null, following the merged
#294 contract, not an always-required reason or the unreviewed enum draft.
QI/governing keep their distinct missing prerequisites. Raw calculation does
not clear any of these. DATA is only in fragments above, not a SHA alias.

The following is the COMPLETE initial structural reason catalogue. Labels
render exactly as in #285 (the em dash is escaped in ASCII JSON). No reason
is added to the library by this wire mapping. Operational diagnostic codes
are a separate namespace; a reason is never a generic Failed/Mismatch.

| Wire code | Private counterpart | Exact label |
| --- | --- | --- |
| pending_reviewed_registry | PendingReviewedRegistry | Unavailable — pending reviewed registry |
| bytes_not_frozen | BytesNotFrozen | Unavailable — bytes not frozen |
| xml_format | XmlFormat | Unknown — XML completeness not assessed |
| unsupported_format | UnsupportedFormat | Unavailable — unsupported setup format |
| format_unavailable | FormatUnavailable | Unavailable — setup format unavailable |
| unsupported_encoding_marker | UnsupportedEncodingMarker | Unavailable — unsupported leading encoding marker |
| leading_proof_unavailable | LeadingProofUnavailable | Unavailable — leading-loss proof unavailable |
| required_source_unavailable | RequiredSourceUnavailable | Unavailable — required source bytes or bounds unavailable |
| sha_prerequisites_unavailable | ShaPrerequisitesUnavailable | Unavailable — sealed-domain SHA prerequisites unavailable |
| qi_prerequisites_unavailable | QiPrerequisitesUnavailable | Unavailable — byte-identity exception prerequisites unavailable |
| governing_prerequisites_unavailable | GoverningPrerequisitesUnavailable | Unavailable — governing target or adoption proof unavailable |

Reasons stay ordered as the structural/replay contract: pending, leading proof,
SHA, QI, governing, then the applicable format reason, with only applicable
members. Never suppress a cut because a higher-level aggregate is unavailable.
XML Unknown differs from unsupported/unavailable format; BytesNotFrozen differs
from pending definitions. Missing definitions/capabilities cannot establish
absence, validity, NonAmbiguous, usable operands or a governing description.

## 4. Findings and caller choices

Finding = `{ "code":string, "severity":"information"|"warning"|"error"|"unavailable",
"class":"bad_data"|"information"|"unavailable", "message":string,
"locations":[Location], "basis":string }`. Codes are explicit wire mappings,
not enum Debug strings or registry code-name guesses. Severity unavailable
means no reviewed severity assignment exists; it is not an error threshold.
Class is separately derived from signed policy, never from severity. One source
finding can have several provenance locations, with no fake contiguous span.

Initial physical-framing mappings (INT-035/036, Chapter 9 106-24R1
§9.4.1/9.4.2, p.9-2) are:

| Wire code | Source kind | Severity / class |
| --- | --- | --- |
| framing.missing_colon | MissingColon | unavailable / unavailable until a reviewed classification supplies it |
| framing.empty_code_name | EmptyCodeName | unavailable / unavailable until reviewed classification |
| framing.missing_terminator | MissingTerminator | unavailable / unavailable until reviewed classification; does not by itself invent an INT-045 packet cut |
| framing.empty_region_run | EmptyRegionRunInformation | information / information |

Before implementation acceptance, commit a reviewed mapping row for EVERY
additional emitted source finding (integrity, character, marker, assembly,
field and edition), with its source interpretation and exact severity/class.
An unmapped kind is a readiness failure; do not silently drop it, serialize
Debug, mint registry identities, or pass a placeholder code off as coverage.
Adding a code later follows §1, not automatic reclassification of old findings.
Extract's strict eligibility uses its typed six-class policy, independently
of these severity assignments. This schema does not settle open classifications.

### Suspect-delimiter warning

Proposed initial schema-1.0 mapping, **not implemented**; governed by the
[warning-only contract](../research/2026-12-20-suspect-delimiter-diagnostic-contract.md)
and the owner's 2026-12-14 scope amendment. It is a heuristic from INT-013
and Appendix 9-C p.C-8, not a standard-mandated error or evidence of intent.

| Wire code | Meaning | Severity / class |
| --- | --- | --- |
| syntax.possible_semicolon_typed_as_colon | Located suspicion at an interior value colon followed by a positively recognized complete name and its own colon | warning / unavailable (bad-data classification is not established by this suspicion) |

For this code only, Finding also requires `suspect_delimiter` =
`{ "item":Nat, "colon":Span, "following_name":Span,
"following_colon":Span, "suspect":true }`. Spans are in original assembled
text; both colon spans have length `"1"`. The following-name extent excludes
edge layout but includes internal omitted controls. No projected offsets.
`locations` maps the candidate colon, following name and following colon,
in that order, with each one's provenance pieces in original order. Unknown
packet/file coordinates remain null; never invent a continuous file span.
The extra member is not required for other finding codes.

The decoded `message` string is ``possible `;` typed as `:` ``;
equivalent legal JSON escaping is allowed. Tests compare the decoded value,
not a particular spelling of backtick escapes. `basis` is `INT-013; suspect S1`.
The latter is a display label, not machine-readable registry identity.
No replacement/edit/suggestion member exists in 0.1. The specific suggestion
payload remains deferred to 0.5 under ADR-0007/L1-WRT-004 and its own contract;
no automatic application is authorized in any release.

Record's `suspect_delimiter_coverage` is a Collection<Nat> of indices into
that same Record.findings array, referencing exactly these warnings, in order.
Available means complete enumeration within the declared active reviewed
vocabulary, not universal name coverage or absence of typos. If required
recognition is pending, status is unavailable with the existing
pending_reviewed_registry Reason, per definition/capability where known;
known warning indices may remain. No reviewed vocabulary cannot yield an
available empty collection. Open recording bytes use bytes_not_frozen;
format/source refusal keeps its actual existing reason, never a new one.
Operational resource exhaustion follows the operational-error contract,
not a fabricated empty successful collection. Qualification.registry_pending
names the relevant definition/capability (`suspect_delimiter_name_recognition`)
where known, without modifying a structural snapshot or marking it ready.

The class is deliberately unavailable pending a separately reviewed bad-data
classification; severity is the already selected warning. This alone does
not enter INT-056's bad-data suppression set or ADR-0037's six strict-extract
classes, change exits, or establish Invalid/Ambiguous/Complete. Quiet retains
source findings. Text and JSON report identical warning facts and qualifications.

Choice = `{ "kind":string, "level":"strict"|"warn"|"quiet",
"status":"accepted"|"refused", "basis":"explicit"|"default"|"fallback"|"assumed",
"value":HexBytes or null, "source":[Location], "reason":string or null,
"suppressed_bad_data_findings":Nat }`.
Kind names the reviewed query/choice, not a guessed target or remembered clock.
Explicit/default/fallback/assumed are distinct; a cited default has its citation
in reason. Assumed always keeps its label and the target's invalid/ambiguous/
unavailable states. Record `choice_level` is the requested/default level even
when choices is empty. Quiet's count is the exact Warn bad-data set suppressed
from choice-attached findings of any severity; the record count is its total,
including 0. Source findings remain in Record.findings and field results.
Text always prints `suppressed: N bad-data findings` for Quiet, not “clean”.

## 5. Independent schema examples and implementation pins

For the synthetic original bytes `41 3a ff 3b`, HexBytes is exactly
`{"encoding":"hex","data":"413aff3b"}`. This is not the character string
`"A:\u00ff;"` and never changes raw replay. A Location in assembled text
`{"record":"1","text":{"start":"2","length":"1"},"packet_ordinal":null,
"file":null}` does not pretend the standalone file is packet 0.
A basis fragment `{"status":"evaluated","edition":"106-24R1",
"kind":"fallback","reason":"ambiguous_g106","candidates":2}` retains
numeric candidates independently of the human label. These are typed FRAGMENTS,
not full report goldens or claims that those bytes establish semantic validity.

Full implementation goldens must independently specify every required envelope
and payload field for text/recording, every command, all 11 reasons, exact raw
bytes, input/usage/output failure, Quiet=0 and >0, and version evolution. Validate
both accepted documents and mutations rejecting wrong type/version/missing
fields; exercise an old reader with new minor fields/status codes and a new command/
mode: the envelope remains readable but the unknown result is unsupported,
never consumed as successful. Pin default-text and accepted-prefix JSON
diagnostics (including invalid/repeated/missing --format and deferred whole-
request failures), Q-G A query rejection/preservation cases, dash/./- source
identity, and report placement according to owner decision Q-F A.
No fixture generated by the production renderer is its own oracle. Raw output
is separately byte-compared; JSON encoding acceptance never replaces that test.
