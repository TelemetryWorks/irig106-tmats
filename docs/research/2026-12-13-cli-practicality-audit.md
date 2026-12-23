# CLI and 0.1 practicality audit — 2026-12-13

Docs-only audit authorized by Joey through the coordinator on 2026-12-13.
Base: main `c9eae991` (#299 merge). The seven CLI answers are recorded in the
[contract §8](2026-12-12-cli-command-schema-contract.md#8-owner-decisions-adr-0033--joey-2026-12-13).
They do not authorize implementation, dependency additions or release.
This audit makes recommendations, not scope changes. Existing 0.1 obligations
remain binding until the owner explicitly changes them. No requirement IDs,
test markers or readiness statuses are added or upgraded.

## How to read the verdicts

- **KEEP-0.1**: a cited clause describes the data/task served AND a concrete
  operator scenario exists. This does not mean the standard mandates our CLI
  spelling, implementation or UI; those are product policy.
- **DEFER**: no demonstrated user scenario, or speculative additional behavior.
  Where already required, this is a recommendation needing owner approval.
- **OWNER**: useful policy or a scope tradeoff not decided by an IRIG clause.
  Rows explicitly marked “settled” record existing policy, not a request to
  answer Q-A–G again. Open scope choices are collected near the end.

“None” means no applicable Ch9/10/11 standard requirement, not that the feature
is worthless. A diagnostic can serve a standard-defined fault while its exact
wording/severity remains policy. Proof is SOURCE INSPECTION of named existing
fixtures/tests, not a new execution claim. A component test is not an end-to-end
CLI demonstration; “missing CLI” is a real gap even when primitives exist.
Scenarios below are realistic tasks by roles, NOT claims that a named customer
has supplied those files or confirmed a workflow. No real recording was added,
opened or used for this audit. CLI implementation remains help/version only.

## Source verification

The following PDFs were SHA-256-checked against the archive
[manifest at 10719995d63426c2fe62d1548acb21ae0238b44c](https://github.com/TelemetryWorks/rcc-106-standards/blob/10719995d63426c2fe62d1548acb21ae0238b44c/manifest.toml).
Their cited pages were read from `pdftotext -layout`; footer numbers were checked.
Standard clause references below mean RCC **106-24R1, January 2025**, except
the explicitly identified historical-channel comparison, which links the
existing edition-pinned source audit separately.

| Archived source | SHA-256 | Printed-to-PDF viewer mapping |
| --- | --- | --- |
| [Chapter9.pdf](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf) | `dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb` | Main 9-N = viewer N+6. Appendix C-8 = viewer 208; do not apply the main-page offset to appendices. |
| [chapter10.pdf](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter10.pdf) | `bdf5ab59f6d2c2de3e83cd9687738f667ac11be59ec56c44a8537c6e83963c7d` | 10-N = viewer N+6. |
| [chapter11.pdf](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf) | `0f63792dcac39f6010df371ee0afc46a396017918f4155cba9ebab6c2d6d263e` | 11-N = viewer N+8. |

Important limits on what these sources prove:

- Ch9 §9.4.1 p.9-2 specifies a 7-bit ASCII physical file. Preserving damaged
  bytes and diagnosing them is our lossless-tool policy, not conformance of
  those bytes. Q-G's UTF-8 argument restriction does not reinterpret TMATS as
  UTF-8 or remove the library's arbitrary-byte raw lookup.
- Ch9 §9.5 p.9-4 requires only information essential to define the system;
  nonapplicable information need not be included, but supplied attributes must
  follow their specified format. KEEP-0.1 does not mean every attribute/group
  must occur in every setup, or permission to manufacture absent configuration.
- Ch9 §9.4.2 pp.9-2–3 supplies attribute delimiters, case insensitivity,
  ordering freedom, multiple entries and COMMENT. Ch9 §9.5.1(a), Table 9-1,
  p.9-5 supplies groups and index conventions; it does not require a tree UI.
- Ch9 §9.5.2, Table 9-2 p.9-10 defines G\106, and p.9-13 defines G\SHA's
  digest domain and algorithm-2 representation. It does not define our exit
  codes, trust policy, stamp transaction, overwrite rules or flex signature.
- Ch10 §10.5.1(a–b) p.10-17 requires initial setup then first dynamic time;
  p.10-18 describes multiple recordings/files. It does not supply general
  cross-file setup continuity, public record numbering or a timing benchmark.
- Ch11 §11.2.7.2 pp.11-50–51 defines Format 1, segmentation, FRMT, SRCC and
  RCCVER; no end-of-record marker or universal Complete/governing algorithm
  is defined there. Those conclusions need the signed interpretations.
- Ch11 §11.2.1.4 p.11-11 defines DATA checksum coverage, separately from
  G\SHA. Trust C is owner policy. The source does not require JSON, mmap,
  OIDC, a registry generator, a Rust API, allocator counters or a slot layout.

## Proof and sample catalogue

The links below are reused in each row to keep the inventory readable.
“Partial” always names the boundary it actually exercises.

| Evidence shorthand | Exists where; what it proves and does not prove |
| --- | --- |
| [Read] | [source.rs](../../crates/irig106-tmats/tests/source.rs), [framing.rs](../../crates/irig106-tmats/tests/framing.rs), [framing_findings.rs](../../crates/irig106-tmats/tests/framing_findings.rs), [comparison.rs](../../crates/irig106-tmats/tests/comparison.rs), [projection.rs](../../crates/irig106-tmats/tests/projection.rs), [groups.rs](../../crates/irig106-tmats/tests/groups.rs), [non_ascii.rs](../../crates/irig106-tmats/tests/non_ascii.rs), [encoding_marker.rs](../../crates/irig106-tmats/tests/encoding_marker.rs): in-repo synthetic byte/grammar cases, not a conforming recorder setup or CLI acceptance. The isolated `C-6\DCN :DMC;` case is described in TEST-DATA, but that exact case was not located in current Rust tests; its specific executable proof is missing. Appendix 9-E §E.9(c) p.E-12 (viewer 248) is the verified source, not a conforming annotated-file fixture. |
| [Query] | [literal_name_candidates.rs](../../crates/irig106-tmats/tests/literal_name_candidates.rs), [name_patterns.rs](../../crates/irig106-tmats/tests/name_patterns.rs), [index_tokens.rs](../../crates/irig106-tmats/tests/index_tokens.rs): raw matching, nested/canonical indices and explicit-definition pattern mechanics. Not reviewed source-driven registry or CLI flags. |
| [Wire] | [setup_data.rs](../../crates/irig106-tmats/tests/setup_data.rs), [setup_join.rs](../../crates/irig106-tmats/tests/setup_join.rs), [public_core_host.rs](../../crates/irig106-tmats/tests/public_core_host.rs), [trust guide fixtures](../../crates/irig106-tmats/src/phase_trust/guide_examples.rs): in-repo synthetic real-core wire, joins, refusals and trust readings. Bodies such as `A:b;` are grammar fixtures, not reviewed valid field inventories. |
| [Replay] | [replay.rs](../../crates/irig106-tmats/tests/replay.rs), [paged_replay.rs](../../crates/irig106-tmats/tests/paged_replay.rs), [private replay tests](../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/revision/replay/tests.rs): exact byte/sink-fault tests. Not a CLI extract or public qualified-replay implementation. |
| [Sum] | [domains.tsv](../../crates/irig106-tmats/tests/data/checksum/domains.tsv), [NIST source manifest](../../crates/irig106-tmats/tests/data/checksum/manifest.json), [checksum_domain.rs](../../crates/irig106-tmats/tests/checksum_domain.rs), [flex reference qualification](../../scripts/checksum/qualify_reference.py): in-repo independent domains/vectors and pinned reference; no production SHA kernel, Rust flex command, verify or stamp. |
| [CLI] | [lockstep.rs](../../apps/irig106-tmats-cli/tests/lockstep.rs): help/version, unknown-invocation and repeated mounted scaffold calls only. No other CLI command/flag acceptance exists. |
| [Plan] | [RELEASE-0.1 acceptance cases](../RELEASE-0.1.md#acceptance-cases-to-derive-before-code) and [TEST-DATA](../TEST-DATA.md): PLANNED time/default/association cases, not executed source-driven time views. |
| [Registry] | [comparison manifest](../../registry/comparison/comparison-manifest.json) and [registry plan](2026-11-29-reviewed-name-registry-plan.md): source material/work plan, not activated definitions or usable operands. Owner comparison review/export is still needed. |
| [Measure] | [measurement evidence](2026-12-12-copy-traversal-measurement-implementation.md): accepted synthetic 36-cell baseline, run 48951386539, not CLI timing, real sample timing or idmptmat equivalence. |
| [Build] | [.github/workflows/ci.yml](../../.github/workflows/ci.yml), [release engineering tests](../../scripts/release/test_engineering.py), [WASM qualification](2026-12-12-plain-library-wasm-qualification.md): existing build/packaging controls with explicit platform gaps; no release authorization, time consumer or published attestations. |

### Missing samples that would make the audit operational

These are proposed descriptive filenames, NOT existing files, promised owner
assets, downloads or new repository fixtures. Owner-supplied real material
stays outside Git/CI under [TEST-DATA policy](../TEST-DATA.md#policy). Ask the
owner for permission and a suitable local file later; do not fabricate one.
Synthetic counterparts may enter CI after independent fixture review.

| Sample shorthand | Exact proposed sample; provenance and task it would prove |
| --- | --- |
| [text] | `recorder-preflight.tmt`: owner-supplied, sanitized actual recorder export with R entries and a known expected channel list; currently MISSING. A source-cited synthetic equivalent can test syntax, not prove compatibility with an actual recorder. |
| [flight] | `setup-changes.ch10`: owner-supplied recording with a documented initial setup and later changes; currently MISSING. If no such authorized recording exists, use independently scheduled synthetic wire for corner cases and keep operational confirmation missing. |
| [time] | `time-inputs.tmt` plus matching `time-inputs.ch10`: owner-supplied configuration with declared TIMEIN fields/NSB and known intended use by irigtime; currently MISSING. Existing [Plan] is not this fixture. No association proof may be invented to make a positive case pass. |
| [sha] | `embedded-sha.tmt` plus expected matching, mismatch and duplicate variants: currently MISSING as a record-facing/CLI sample. In-repo [Sum] independently pins bytes/digests and could supply synthetic goldens after the kernel/verification gate; an actual export would separately test interoperability. |
| [vendor] | `vendor-extension.tmt`: owner-supplied V/X-bearing export with a documented originating-tool interpretation; currently MISSING. Synthetic unknown-name preservation exists in [Query]; it does not prove extension linking. |
| [cli cases] | Proposed small synthetic token/output cases for paths named `-`, native non-Unicode paths, missing/denied inputs, hardlink/symlink aliases, an existing output, short/failing sinks and text/JSON goldens. NOT present as full CLI tests; no real flight data is needed for these. |
| [legacy] | Same authorized `recorder-preflight.tmt` and `setup-changes.ch10`, plus pinned idmptmat/igDisplayTMATS output and tool identities. Currently MISSING. Access to comparison tools and permission to use samples must be confirmed; do not turn known legacy defects into the oracle. |

## CLI commands and mode options

The form flags --tree, --raw and --flex are audited in their respective rows.
Help/version aliases below cover those options as well as their invocations.
“Missing CLI” does not erase partial library evidence.

| 0.1 command / form | Standard basis served | Concrete user scenario | Proof and missing sample | Verdict / reason |
| --- | --- | --- | --- | --- |
| -h / --help; COMMAND --help | none — a tool convention | Flight-test engineer checks syntax before opening a recording. | [CLI] covers scaffold help; per-command help missing; needs [cli cases]. | OWNER — settled practical usability, not an IRIG requirement. |
| -V / --version | none | Analyst records which tool produced a result in a test report. | [CLI] pins both versions; no real sample needed. | OWNER — settled reproducibility policy. |
| show INPUT, R-channel summary | Ch9 §9.5.4 Table 9-4 TK1 p.9-48, CHE/DSI p.9-49, CDT p.9-50 | Preflight engineer compares recorder channel settings with the planned acquisition list. | Missing CLI and source-driven R view; [Read]/[Registry] partial; need [text]. | KEEP-0.1 — directly exposes recorder configuration; no claim of semantic readiness today. |
| show --tree | Ch9 §9.5.1(a), Table 9-1 p.9-5 | Instrumentation engineer locates repeated source/recorder groups without losing unknown attributes. | [Read]/[Query] partial; tree UI missing; need [text]/[vendor]. | KEEP-0.1 — a useful organization of defined groups; resolved graph remains later scope. |
| show --raw | Ch9 §9.4.1–2 p.9-2; Ch11 §11.2.7.2 p.11-50 | Analyst inspects the exact embedded configuration, including damage hidden by a semantic display. | [Replay] exact bytes; CLI missing; need [flight] plus damaged synthetic bytes. | KEEP-0.1 — inspect original setup, not an implied Complete verdict. |
| extract INPUT -o OUT | Ch10 §10.5.1(a) p.10-17; Ch11 §11.2.7.2 p.11-50 | Data analyst saves embedded TMATS for a decoder configuration review. | [Wire]/[Replay] partial; file extraction missing; need [flight], [cli cases]. | KEEP-0.1 — makes the mandatory embedded setup accessible. |
| checksum INPUT (SHA) | Ch9 §9.5.2 Table 9-2 G\SHA p.9-13 | Test-data custodian calculates the documented digest before exchanging configuration files. | [Sum] vectors/domains; kernel and CLI missing; need [sha]. | KEEP-0.1 — standard-defined digest, with actual implementation still owed. |
| checksum --flex | none — irig106lib compatibility, not IRIG's G\SHA | Legacy-tool operator compares an igDisplayTMATS signature with a migrated workflow. | [Sum] qualifies reference, not a Rust port/CLI; actual [legacy] workflow missing. | DEFER — owner, 2026-12-20: excluded from 0.1; later release unassigned. Preserve the reference evidence; no production port/CLI is required for 0.1. |
| verify INPUT | Ch9 §9.5.2 Table 9-2 G\SHA p.9-13 | Ground-system engineer checks whether an exchanged setup's embedded digest matches its bytes. | Domains/vectors in [Sum]; record-facing verifier/CLI missing; need [sha]. | KEEP-0.1 — practical use of the standard checksum, separate from DATA integrity. |
| stamp INPUT -o OUT | Ch9 §9.5.2 Table 9-2 G\SHA p.9-13 | Configuration engineer saves a newly revised configuration with a correct digest for delivery. | [Sum] partial; final-byte transaction/CLI missing; need [sha] and [cli cases]. | KEEP-0.1 — produces the defined checksum; not a general editing/normalization mandate. |

## Every remaining 0.1 option and token convention

| Option / convention | Standard basis served | Concrete user scenario | Proof and missing sample | Verdict / reason |
| --- | --- | --- | --- | --- |
| --record N | Ch11 §11.2.7.2 pp.11-50–51 defines later setup changes; none for 1-based numbering | Analyst explicitly selects the changed configuration instead of concatenating distinct setups. | [Wire] retains owners; selector CLI missing; need [flight]/[cli cases]. | KEEP-0.1 — selection serves real multiple-record data; Q-A settles byte-mode selection. |
| -o OUT | none for output-option syntax/policy; the artifact's standard basis is covered by the command rows | Analyst saves extracted/stamped bytes under a distinct filename. | [Replay] caller sink; CLI filesystem path missing; need [cli cases]. | OWNER — practical, settled delivery policy, consistent with -o - and --force; an artifact clause does not prescribe an output option. |
| --force (extract only) | none | Analyst deliberately overwrites an unrelated existing extraction destination. | Missing CLI identity/overwrite tests; need [cli cases]. | OWNER — ADR-0037 settled; no stamp permission and no known input alias bypass. |
| --strict (extract only) | Ch11 §11.2.1.4 p.11-11, §11.2.7.2 p.11-50 describe integrity/setup; none for six-class refusal policy | Custodian refuses export into an automated workflow when listed bad data is known. | [Wire] evidence only; CLI six-class mapping missing; need damaged [flight]/[cli cases]. | OWNER — settled Q18, not a standard-required refusal on findings. |
| --include comments,vendor,g / all | none — flex filters | Legacy-tool operator reproduces an existing flex invocation. | [Sum] reference cases; CLI/Rust flex missing; need [legacy]. | DEFER — owner, 2026-12-20: flex-only options are post-0.1; the existing option design/evidence is retained. |
| --level strict/warn/quiet | none — INT-056 caller policy | Time analyst explicitly assumes an otherwise eligible uncertain candidate and records the risk. | Only [Plan]; no time-choice CLI target selector or evaluated result yet; need [time]. | OWNER — levels are settled policy; showing a level without an actual caller choice is not an applied assumption. |
| --literal NAME | Ch9 §9.4.2 pp.9-2–3 named attributes | Engineer finds every exact raw attribute spelling, including an unknown vendor name. | [Query] raw-byte candidates; CLI missing; need [text]/[vendor]. | KEEP-0.1 — located inspection without registry guesses. |
| --pattern PATTERN | Ch9 §9.4.2 p.9-2 multiple entries; §9.5.1(a) p.9-5 indices; none for wildcard syntax | Engineer inspects a whole repeated channel-attribute family. | [Query] explicit definitions only; reviewed registry/CLI missing; need [text]. | KEEP-0.1 — useful query of defined repeats, gated on reviewed metadata. |
| --format text/json | none | Human analyst reads a report; automation consumes the same facts without scraping columns. | Schema doc only; renderer/goldens missing; need [cli cases]/[text]. | OWNER — Q26 settled, minimal stable machine interface is practical. |
| --memory-limit N; default 536870912 | none | Analyst bounds a scan on a workstation sharing memory with decoding tools. | ManagedBudget/[Wire] refusal tests; CLI option missing; need [cli cases]. | OWNER — Q-C settled; an allocation budget is not an IRIG file-size limit. |
| --active-limit N, required on recordings | none | Operator sets a known scan capacity and learns explicitly when it is insufficient. | [Wire] permanent-capacity refusal; CLI option/diagnostic missing; need [flight]/[cli cases]. | OWNER — Q-C settled; explicit setup friction should be tested with users, not removed by this audit. |
| -- option terminator | none | Analyst opens a path beginning with a dash without treating it as an option. | Missing product parser; need [cli cases]. | OWNER — practical conventional syntax; no IRIG derivation. |
| INPUT exactly - (even after --); ./- is a file | none | Analyst feeds a recording from another process while retaining explicit stdin intent. | Missing CLI streaming acquisition; need [cli cases], synthetic wire. | OWNER — Q23 settled; no implicit stdin or guessed alternate route. |
| -o -; ./- is an output file | none | Analyst pipes raw setup bytes to another tool and captures the report separately. | [Replay] supplied sinks only; CLI routing missing; need [cli cases]. | OWNER — Q-B/Q-F settled, report on stderr when bytes take stdout. |
| Canonical decimal CLI numbers | none — Ch9 value grammar is not CLI grammar | Script author notices a malformed selector rather than getting a guessed record. | Scalar library tests are not CLI parser tests; [cli cases] missing. | OWNER — deterministic interface policy, not TMATS number validation. |
| Native filesystem tokens via std only | none | Analyst opens a workstation path that cannot be represented losslessly as Unicode. | Missing OsString/PathBuf/args_os command tests; need [cli cases], no owner flight file. | OWNER — Q-E settled; std suffices, no path dependency needed. |
| UTF-8 NAME/PATTERN only; no query escapes | Ch9 §9.4.1 p.9-2 requires ASCII source; none for argument-token encoding | Engineer queries standard ASCII names while damaged original bytes remain inspectable via raw output. | [Query] arbitrary-byte library preservation; UTF-8 CLI refusal missing; [cli cases]. | OWNER — Q-G settled; do not confuse UTF-8 arguments with conforming UTF-8 TMATS. |
| Command-first grammar, no implicit aliases/repeats/equals form | none | Operator gets an unambiguous usage failure rather than silently ignored options. | Missing command token table; [cli cases]. | OWNER — keep a small parser; no argument-parser dependency. |
| Two-phase validation and accepted-prefix diagnostic format | none | Script author receives JSON for a final-mode conflict after selecting JSON, but text for an earlier malformed format. | Request/schema examples only; parser fault cases missing; [cli cases]. | OWNER — interface correctness, not a telemetry interpretation. |

## CLI obligations beyond individual flags

| Obligation | Standard basis served | Concrete user scenario | Proof and missing sample | Verdict / reason |
| --- | --- | --- | --- | --- |
| Route by first two bytes, not extension; no fallback reader | Ch11 §11.2.1.1(a) p.11-5 sync 0xEB25; none for heuristic dispatch | Analyst opens a mislabeled recording without decoding packet bytes as TMATS text. | [Wire] core packets; CLI selector missing; need [flight]/[cli cases]. | OWNER — content rule is settled product policy, not validation from sync alone. |
| Every setup, first-fragment order, no first-failed shortcut | Ch11 §11.2.7.2 pp.11-50–51 initial/changed setup | Engineer finds a later recorder change instead of seeing only the initial setup. | [Wire] owner order; final command enumeration missing; need [flight]. | KEEP-0.1 — essential operational inventory. |
| Exact bytes, malformed/unknown/duplicate items retained | Ch9 §9.4.1–2 p.9-2; none for accepting malformed input | Analyst compares an export with recorder-supplied bytes during fault investigation. | [Read]/[Replay]; command missing; [text]/damaged synthetic data. | KEEP-0.1 — preserve the artifact being inspected; no conformance claim for damage. |
| Disabled TIMEIN context in summary | Ch9 §9.5.4 Table 9-4 CHE p.9-49, CDT p.9-50, TTF/TFMT/TSRC pp.9-71–72 | Engineer spots a configured but disabled time input before a flight. | Only [Plan] for semantic summary; need [time]. | KEEP-0.1 — relevant recorder metadata, not a clock association. |
| Raw declarations separate; evaluated basis labelled | Ch9 §9.5.2 Table 9-2 G\106 p.9-10; Ch11 §11.2.7.2 RCCVER p.11-51 | Analyst explains edition-dependent readings without conflating TMATS and recording version. | [Wire] preserves CSDW; complete semantic view missing; need [text]/[flight]. | KEEP-0.1 — independent declarations are real data; fallback is labelled policy. |
| DATA state separate from G\SHA, NotChecked not Failed | Ch11 §11.2.1.4 p.11-11; Ch9 Table 9-2 G\SHA p.9-13 | Analyst distinguishes a packet-integrity problem from a configuration digest comparison. | [Wire]/[Sum] partial; CLI cross-product missing; [sha]/synthetic failed/not-checked DATA. | KEEP-0.1 — these are different checksum domains; trust C remains owner policy. |
| Qualification with replay; cut and ambiguity visible | Ch11 §11.2.7.2 p.11-50 segmentation; none for our closure/qualification API | Analyst receives an extract without mistaking a truncated setup for usable complete configuration. | [Replay]/[Wire] plus private snapshots; public replay/CLI missing; damaged [flight]. | KEEP-0.1 — report uncertainty; no need to expose internal machinery as user vocabulary. |
| Eleven structural unavailable reasons, registry pending per definition/capability | none for the eleven-state catalogue | Analyst distinguishes unsupported XML, missing bytes and an unevaluated field instead of seeing a false valid result. | Private assessment tests and schema doc; public CLI mapping missing; [text]/[flight]. | OWNER — honest availability is necessary; exact catalogue is an engineering contract, not standard taxonomy. |
| ASCII-only JSON with reversible source bytes, stable version | none | Integration script safely stores byte identities and survives additive report fields. | Schema examples only; encoder/compatibility suite missing; [cli cases]. | OWNER — Q26 settled; CLI wire format is not a new TMATS exchange format. |
| Findings codes/severity/locations and ambiguous_g106 candidates | Ch9 §9.4.2 p.9-2 attribute rules; G\106 p.9-10; none for codes/severities | Engineer locates the fault and distinguishes duplicate declarations from an applied fallback. | [Read] locations; full finding catalogue/JSON missing; [text]/synthetic duplicates. | OWNER — practical diagnosis; don't guess severity or registry validity. |
| Assumption/default/fallback distinct; Quiet count including zero | none for caller choices; Ch9 Table 9-4 TFMT default p.9-72 for that particular default | Time analyst sees whether a value was read, defaulted or assumed. | [Plan], not a CLI view; need [time]. | OWNER — signed uncertainty policy; preserve source findings even when suppressed on a choice. |
| Exit 0 success | none | Script confirms requested inventory/calculation and delivery completed. | [CLI] scaffold only; each command case missing; [cli cases]. | OWNER — Q26 settled; unavailable field facets need not fail a diagnostic show. |
| Exit 1 failed check | none | Custodian branches on actual digest mismatch/refusal, not a guessed severity threshold. | Missing verify/strict/stamp CLI; need [sha]/[cli cases]. | OWNER — Q26/Q-D settled; no false Mismatch for missing prerequisites. |
| Exit 2 usage | none | Script gets a syntax error before a file is opened. | [CLI] unknown invocation only; full grammar missing; [cli cases]. | OWNER — settled, parse errors do not execute. |
| Exit 3 input | none | Analyst learns scan/input capacity failed, not a fabricated clean EOF. | [Wire] limits; CLI I/O mapping missing; [cli cases]/[flight]. | OWNER — settled, retain actual processed extent. |
| Exit 4 output | none | Analyst discards a failed delivery even if a partial JSON document parses. | [Replay] sink failures; CLI/flush/format mapping missing; [cli cases]. | OWNER — settled, no successful delivery after an output failure. |
| First fatal operational class, usage wins | none | Script retains an input-failure classification when printing its diagnostic also fails. | Peer pin supports policy; TMATS runner tests missing; [cli cases]. | OWNER — Q-D settled; do not renumber or override later. |
| Report on stderr when stdout is bytes; otherwise result stdout | none | Analyst pipes an extract and saves a separate report without contaminating either stream. | Industry citations in contract §8; TMATS routing missing; [cli cases]. | OWNER — Q-F explicit exception, not an IRIG rule or permission to mix documents. |
| No input modification; alias/overwrite safety | none | Engineer preserves the authoritative recorder export while writing a derived copy. | [Replay] source immutability; filesystem alias/overwrite CLI missing; [cli cases]. | OWNER — settled safety policy; stamp cannot use extract's --force. |
| Short writes complete; Interrupted/error returned without retry | none | Pipeline operator receives the actual sink failure instead of a hung tool. | [Replay] original-cause and every-prefix tests; CLI propagation missing; [cli cases]. | OWNER — ADR-0045 settled; partial external bytes cannot be rolled back. |
| Mounted runner and thin main | none | irig106-cli integrator mounts TMATS without terminating its host process. | [CLI] scaffold repeated calls; real commands missing; [cli cases]. | OWNER — W3 settled reuse boundary, no framework needed. |
| mmap paths, borrowed DATA, setup copy once, finite limits | none for architecture; Ch11 §11.2.7.2 p.11-50 defines the payload sliced | Analyst scans a multi-gigabyte recording on a bounded-memory workstation. | [Wire]/[Measure] partial; CLI acquisition/mapping implementation missing and Cargo.lock has no mapping crate; need [flight]/[cli cases]. | OWNER — keep boundedness/source integrity; mmap itself needs an approved mechanism or an explicit policy change, not a hidden dependency. |

## Every RELEASE-0.1 L1 obligation

This expands EACH identifier in RELEASE-0.1's acceptance table, including the
bounded portions of VIEW-004–008. It does not silently promote their status or
bring the rest of those broader requirements forward. Follow-on rows cover
release-specific obligations not represented by a unique L1 identifier.

| Existing obligation | Standard basis served | Concrete user scenario | Proof and missing sample | Verdict / reason |
| --- | --- | --- | --- | --- |
| L1-READ-001, ordered original bytes | Ch9 §9.4.1–2 p.9-2 | Analyst preserves a recorder export for comparison and fault analysis. | [Read]/[Replay] primitive evidence; [text]. | KEEP-0.1 — source fidelity is foundational. |
| L1-READ-002, complete nested indices | Ch9 §9.4.2 p.9-2; §9.5.1(a) p.9-5 | Engineer locates a measurement entry instead of conflating its nested indices. | [Query] mechanics; actual registry activation missing; [text]/isolated Appendix C examples. | KEEP-0.1 — multiple-entry identities are standard structure. |
| L1-READ-003, located recoverable diagnostics | Ch9 §9.4.1–2 p.9-2 | Analyst identifies malformed/high-byte data without receiving an empty “success”. | [Read] syntax/byte notices; field/cardinality coverage missing; [text]/damaged variants. | KEEP-0.1 — diagnose rules actually evaluated, not guessed full validity. |
| L1-READ-004, ASCII case and unordered attributes | Ch9 §9.4.2 p.9-2 | Engineer compares equivalent exports from different tools. | [Read] comparison/projection; [text] for interoperability. | KEEP-0.1 — expressly defined behavior. |
| L1-READ-005, all groups/COMMENT | Ch9 §9.5.1(a) Table 9-1 p.9-5; §9.4.2 p.9-3 COMMENT | Engineer does not lose unfamiliar channel/conversion/vendor groups. | [Read] group recognition; full semantic registry missing; [text]/[vendor]. | KEEP-0.1 — recognizing groups need not pretend all fields are interpreted. |
| L1-READ-006, delimiters and blanks | Ch9 §9.4.2 p.9-2 | Engineer reads colon-bearing values without splitting them into fake attributes. | [Read] synthetic delimiters/blanks; standard-derived Appendix 9-E §E.9(c) p.E-12 sample exists in the pinned PDF, but its exact C-6 executable case is missing. | KEEP-0.1 — literal delimiters and preserved originals. |
| L1-READ-007, known suspect-delimiter diagnostic | Ch9 §9.4.2 p.9-2 gives delimiters; Appendix 9-C p.C-8 contains suspect colons; NO rule defines typo detection | none demonstrated on an actual recorder export; a maintenance engineer could use a warning if this fault occurs | Appendix C-8 is a real standard example, not proof of real-file prevalence; detector/CLI and owner sample missing. | OWNER — DECIDED 2026-12-14: keep the known Appendix C-8 diagnostic only in 0.1; no edit suggestion or repair/edit engine. Detailed contract and executable evidence remain required. |
| L1-CH10-001, Format-1 multi-packet setup | Ch11 §11.2.7.2 p.11-50 | Analyst reads a setup too large for one packet. | [Wire] fragment/join cases; [flight] for actual recording interoperability. | KEEP-0.1 — direct standard use. |
| L1-CH10-002, FRMT/SRCC/RCCVER and XML refusal | Ch11 §11.2.7.2 Fig.11-34 pp.11-50–51 | Analyst sees configuration changes and does not parse XML as code-name text. | [Wire] raw fields/trust; CLI semantic labels missing; [flight]. | KEEP-0.1 — expose actual CSDW facts. |
| L1-CH10-004, provenance/assembly/qualified outcome | Ch11 §11.2.7.2 p.11-50; §11.2.1.1(f) p.11-8 | Investigator traces damaged joined text back to its packets. | [Wire] plus source-map tests; full Complete/registry acceptance still missing; [flight]. | KEEP-0.1 — no guessed joins or concealed cuts; classification policy stays labelled. |
| L1-CH10-005, session checks | Ch11 §11.2.7.2 pp.11-50–51, §11.2.1.1(b) p.11-5 | Engineer identifies forbidden ASCII/XML mixing or missing setup-change evidence in the asserted recording scope. | [Wire] qualified evidence; full Complete/session/event checks missing; [flight]. | KEEP-0.1 — report only checks whose scope/event identity is actually established. |
| L1-CH10-006, RCCVER reading | Ch11 §11.2.7.2 RCCVER p.11-51 | Analyst distinguishes a recorded version code from an inferred edition. | [Wire] byte preservation; full edition view missing; [flight]. | KEEP-0.1 — do not relabel 0x0E as a newer code. |
| L1-EDN-001, any-edition byte reading | none for supporting all historical editions; baseline Ch9 §9.4.2 p.9-2 describes this edition only | Archive analyst opens an old setup without corrupting its bytes. | [Read] bytes; historical semantic source/coverage and actual old owner export missing. | OWNER — keep lossless reading; do not promise all-edition semantic validity from baseline tables. |
| L1-EDN-002, applied edition and fallback | Ch9 Table 9-2 G\106 p.9-10; Ch11 RCCVER p.11-51; none for fallback precedence | Analyst knows which rules were used when an export lacks a recognised edition. | [Registry]/basis contract only for full semantics; [text]/[flight] missing. | OWNER — signed fallback policy, not a standard equivalence between declarations. |
| L1-EDN-005, independent raw declarations | Ch9 Table 9-2 G\106 p.9-10; Ch11 §11.2.7.2 p.11-51 | Engineer avoids misdiagnosing differing declaration domains as a conflict. | [Wire] CSDW; complete declaration report missing; [text]/[flight]. | KEEP-0.1 — two genuinely different data items. |
| L1-VIEW-001, exact/pattern located lookup | Ch9 §9.4.2 p.9-2; §9.5.1(a) p.9-5 | Engineer queries a repeated field family and gets original values/locations. | [Query]; source-driven registry/CLI missing; [text]. | KEEP-0.1 — don't require semantic validation just to inspect bytes. |
| L1-VIEW-004, bounded effective values | Ch9 §9.5.4 Table 9-4 TFMT p.9-72 for the actual default | Time analyst separates explicit format A from an applicable default A. | [Plan], missing actual time-view fixture/implementation; [time]. | KEEP-0.1 — limited to reviewed time fields; no generic default engine required here. |
| L1-VIEW-005, declared NSB split | Ch9 Table 9-4 NSB p.9-33; Ch11 §11.2.1.1(b)(1) p.11-5 | Engineer distinguishes multiplexer source bits from the data-source channel ID. | [Plan]; scalar number primitives are not NSB semantics; [time] missing. | KEEP-0.1 — explicit recorder declaration, never guessed from channels. |
| L1-VIEW-006, bounded lookup uncertainty | Ch9 §9.4.2 p.9-2 single/multiple entries; none for our result-state enum | Time analyst sees duplicate/missing candidates instead of an arbitrary winner. | [Query] candidates; reviewed source-driven time result missing; [time]. | KEEP-0.1 — bounded lookup only, not the later full link graph. |
| L1-VIEW-007, bounded TIMEIN/channel formats | Ch9 Table 9-4 CDT p.9-50, SHTF p.9-51, TTF/TFMT/TSRC pp.9-71–72 | irigtime user obtains declared time metadata without hand-searching attributes. | [Plan] and table sources; API/consumer fixture missing; [time]. | KEEP-0.1 — concrete named consumer; not a time decoder. |
| L1-VIEW-008, bounded caller assumptions | none for caller-assumption policy | Analyst explicitly chooses an uncertain TIMEIN candidate and sees that assumption on every answer. | [Plan] only; [time]/choice result tests missing. | OWNER — settled INT-056–060; do not grow a positive association resolver without evidence. |
| L1-REG-006, interpretation register | none for the development/review process | Maintainer explains why an ambiguous boundary was classified a certain way. | [INTERPRETATIONS](../INTERPRETATIONS.md) and named source tests; not every outstanding rule is executed. | OWNER — necessary audit trail, not additional product interpretation authority. |
| L1-EXT-003, V grouping/X links | Ch9 §9.5.13 p.9-171; §9.5.14 p.9-172 | Tool integrator preserves vendor settings and associates an extension with its original item. | [Query] unknown-name preservation only; grouping/link semantics missing; [vendor]. | KEEP-0.1 — standard-defined associations; arbitrary vendor meaning remains unknown. |
| L1-WRT-001, byte-faithful output | Ch9 §9.4.1–2 p.9-2 describes the source artifact; none mandates byte-for-byte tool replay | Analyst extracts without silently changing the evidence. | [Replay]; public paged handoff/CLI still missing; [flight]/[text]. | OWNER — settled lossless policy, essential user protection. |
| L1-WRT-002, only explicit normalization | none — Ch9 §9.4.2 p.9-2 permits any attribute order; it does not mandate canonical output | Engineer expects inspection/extraction not to rewrite a configuration. | [Replay] unedited bytes; deferred engine proof remains missing for 0.2. | OWNER — DECIDED 2026-12-14: retain no implicit changes in 0.1, with no normalization engine; actual transforms move to 0.2. |
| L1-SUM-001, compute G\SHA | Ch9 Table 9-2 G\SHA p.9-13 | Custodian computes the exchange digest. | [Sum] only domains/vectors; kernel missing; [sha]. | KEEP-0.1 — actual standard checksum. |
| L1-SUM-002, verify and distinct negative states | Ch9 Table 9-2 G\SHA p.9-13; §9.4.2 p.9-2 case/delimiters; duplicate/malformed policy in INTs | Analyst distinguishes mismatch from absent/malformed/unavailable. | [Sum] partial; verifier missing; [sha]. | KEEP-0.1 — don't call inability to verify a mismatch. |
| L1-SUM-003, flex compatibility | none | Legacy operator compares an existing non-standard signature. | [Sum] pinned C/vector evidence; production port/CLI and [legacy] sample missing. | DEFER — owner, 2026-12-20: later-release obligation, not a 0.1 feature; retain all reference evidence/scripts/CI frozen and unchanged. |
| L1-SUM-004, verified final-byte stamp | Ch9 Table 9-2 G\SHA p.9-13; none for transaction/re-read mechanics | Engineer distributes a revised file whose embedded checksum actually matches. | [Sum] domains; transaction/stamp missing; [sha]/[cli cases]. | KEEP-0.1 — no general transformation engine is implied. |
| L1-IO-001, supplied bytes/writers, no hidden I/O | none | Host application controls local files, permissions and streaming errors. | [Read]/[Replay] supplied buffers/sinks; code inspection is not every future consumer proof. | OWNER — settled reusable library boundary. |
| L1-ROB-001, no panic/hang on bytes | none | Analyst diagnoses damaged recording data without hanging the ground tool. | [Read]/[Wire]/[Replay] finite adversarial cases; full CLI coverage missing. | OWNER — necessary product robustness; not a claim that arbitrary length is always admitted. |
| L1-ROB-002, lint bans | none | Integrator receives errors instead of library process termination or unsolicited output. | [Build] Clippy configuration; no new audit execution claim. | OWNER — useful enforcement of robustness, not telemetry syntax. |
| L1-ROB-003, 80% line coverage | none | Maintainer checks whether implementation areas have tests; percentage alone does not validate recorder semantics. | Missing fresh release coverage evidence in this audit; [Build] test success is not this percentage. | OWNER — existing numeric target; use scenario/mutant proof too, don't raise it as a substitute. |
| L1-CLI-001, content-based input | Ch10 §10.5.1(a) p.10-17; Ch9 §9.4.1 p.9-2; none for selector heuristic | Analyst handles standalone exports and embedded setup using one tool. | [Wire]/[Read]; acquisition route CLI missing; [text]/[flight]. | KEEP-0.1 — both are genuine standard carriers. |
| L1-CLI-002, three show forms | Ch9 §9.5.1(a) Table 9-1 p.9-5 and R Table 9-4 pp.9-48–51 | Engineer reads raw source, structure or channel settings as the task requires. | Components [Read]/[Query]; UI missing; [text]. | KEEP-0.1 — useful views of defined data, not three parser engines. |
| L1-CLI-003, every assembled record | Ch11 §11.2.7.2 pp.11-50–51 | Analyst finds in-flight changes rather than only the first setup. | [Wire] primitive; command enumeration missing; [flight]. | KEEP-0.1 — first-fragment order independent of finalization. |
| L1-CLI-004, extraction | Ch10 §10.5.1(a) p.10-17; Ch11 §11.2.7.2 p.11-50 | Analyst passes embedded TMATS to another ground-system tool. | [Replay] only; extraction missing; [flight]/[cli cases]. | KEEP-0.1 — fundamental practical operation. |
| L1-CLI-005, SHA/flex commands | Ch9 Table 9-2 G\SHA p.9-13 for SHA; none for flex | Custodian verifies/stamps standard digests; legacy operator may need flex. | [Sum], no full command; [sha]/[legacy]. | KEEP-0.1 — standard G\SHA commands; DEFER — flex clause beyond 0.1 under the owner decision, 2026-12-20. The requirement statement remains verbatim. |
| L1-CLI-006, text/JSON/exits | none | Analyst reads a report; automation consumes stable status and locations. | Reviewed schema only; [CLI] scaffold; [cli cases] missing. | OWNER — settled Q26/Q-D/Q-F; avoid a second serialized TMATS dialect. |
| L1-CLI-007, never edit input | none | Engineer preserves the source recording for evidence/reprocessing. | [Replay] source preservation; CLI path safety missing; [cli cases]. | OWNER — settled safe-output policy. |
| L1-CLI-008, sole core reader/copy policy | Ch11 §11.2.1.1 pp.11-5–10, §11.2.1.4 p.11-11, §11.2.7.2 p.11-50; none for crate boundaries | Analyst avoids inconsistent packet validation across tools on a large recording. | [Wire]/[Measure] component evidence; CLI actual mmap path missing; [flight]. | OWNER — architecture protects correctness, not a standard-mandated dependency. |
| L1-CLI-009, mounted host and direct API | none | Ecosystem integrator mounts tmats inside irig106-cli. | [CLI] scaffold mount only; real command APIs missing; [cli cases]. | OWNER — concrete ecosystem reuse; exact signatures still need review. |
| L1-PERF-001, synthetic/sample/reference measurement | none | Ground analyst needs scanning to remain usable as recording size grows. | [Measure] synthetic only; [legacy]/authorized sample comparison missing. | OWNER — measure honest workloads, don't invent a speed floor or call synthetic data a flight. |
| L1-REL-001, lockstep exact versions | none | Integrator reproduces which CLI/library pair produced results. | [CLI] exact-pin/version tests; no owner file needed. | OWNER — existing distribution policy. |
| L1-REL-002, MSRV 1.85/std | none | Integrator builds against the supported toolchain/feature set. | [Build] MSRV job; isolated time consumer missing. | OWNER — settled compatibility promise, no IRIG version link. |
| L1-REL-003, plain WASM build | none | none supplied for an actual browser/WASM consumer | [Build] library-only compile and WASI tests exist, not a product integration. | OWNER — keep required per-change WASM compilation. The BUILT job also runs 96 WASI binaries / 551 tests per mode, twice, with a pinned runtime; that is not merely a cheap compile check. Freeze/review that runtime weight as assessed below; no CI change here. |
| L1-REL-004, Windows/Linux/macOS | none | Flight-test team uses Windows workstations and Linux analysis hosts; developer uses macOS. | [Build] platform jobs; field deployment sample absent. | OWNER — existing portable-tool policy; OS success isn't semantic correctness. |
| L1-REL-005, dependency policy | none | Organization deploys the analysis tool without unreviewed runtime/supply-chain dependencies. | [Build] cargo-deny/package controls; no new dependency authorized. | OWNER — necessary release discipline, not a telemetry field rule. |
| L1-REL-006, SBOM/provenance | none | Receiving organization verifies what a distributed binary contains and how it was built. | [Build] unsigned engineering only; final signed/published release evidence missing. | OWNER — settled release promise; actual publication still requires setup/authorization. |

## Additional RELEASE-0.1 obligations and explicit boundaries

These rows cover the table's time-field details, consumer acceptance and the
later release/readiness sections, rather than treating them as hidden work.

| Obligation | Standard basis served | Concrete user scenario | Proof and missing sample | Verdict / reason |
| --- | --- | --- | --- | --- |
| TK1 actual channel ID, not entry index | Ch9 §9.5.4 Table 9-4 TRACK NUMBER/CHANNEL ID p.9-48 | Analyst aligns setup entries with recorded channel IDs. | [Plan]; entry-3/channel-42 view test missing; [time]. | KEEP-0.1 — real field identity. |
| CHE disabled entry retained | Ch9 Table 9-4 CHANNEL ENABLE p.9-49 | Engineer detects a disabled configured input. | [Plan], semantic view missing; [time]. | KEEP-0.1 — visibility is not permission to generate packets. |
| DSI context | Ch9 Table 9-4 DATA SOURCE ID p.9-49 | Engineer distinguishes source descriptions while comparing recorder entries. | [Plan]; source-driven view missing; [time]. | KEEP-0.1 — not a clock-reference field. |
| CDT TIMEIN identification | Ch9 Table 9-4 CHANNEL DATA TYPE p.9-50 | irigtime integrator enumerates declared time inputs. | [Plan]; field view/consumer missing; [time]. | KEEP-0.1 — direct metadata use. |
| SHTF | Ch9 Table 9-4 SECONDARY HEADER TIME FORMAT p.9-51 | Analyst understands the channel's declared secondary-header format. | [Plan]; view missing; [time]. | KEEP-0.1 — no timestamp decoding added. |
| TTF | Ch9 Table 9-4 TIME DATA TYPE FORMAT pp.9-71–72 | Analyst distinguishes time packet format from time representation. | [Plan]; view missing; [time]. | KEEP-0.1 — separate from TFMT. |
| TFMT, default applicability and source | Ch9 Table 9-4 TIME FORMAT p.9-72 | Analyst distinguishes declared/defaulted IRIG-A from unknown applicability. | [Plan]; actual explicit/default/missing tests missing; [time]. | KEEP-0.1 — retain exact edition/basis evidence. |
| TSRC | Ch9 Table 9-4 TIME SOURCE p.9-72 | Engineer sees internal/external/other source category without guessing its channel ID. | [Plan]; view missing; [time]. | KEEP-0.1 — no inferred clock association. |
| NSB, including explicit 0 and checked range | Ch9 Table 9-4 NUMBER OF SOURCE BITS p.9-33; Ch11 §11.2.1.1(b)(1) p.11-5 | Analyst separates multiplexer/source channel bits only when declared. | [Plan]; source-driven split missing; [time]. | KEEP-0.1 — an absent/invalid count is not a default 0. |
| Numeric field grammar, leading blanks/zeros and Invalid | Ch9 Table 9-4 TK1 p.9-48 and NSB p.9-33 supply ranges; none for the general ten-digit cap | Engineer spots an invalid channel declaration instead of silent clipping/repair. | Decimal primitive tests exist; reviewed time-row integration missing; [time]. | OWNER — INT-041/054/055 policy settled; don't substitute CLI numeric grammar. |
| Association uncertainty; per-query assumptions, no positive inference | none for a data-channel-to-clock link in the cited time rows | Analyst tells irigtime that a candidate clock is an assumption instead of accepting the first TIMEIN. | [Plan] only; no signed positive evidence source exists in 0.1; [time]. | OWNER — keep honest unestablished/conflicting states and settled caller policy; no resolver invented. |
| Exact isolated irigtime CLI dependency/features/public time API | none | irigtime maintainer consumes TMATS metadata without coupling the time library. | Missing isolated consumer fixture/build; workspace/WASM build is not it; [time]. | OWNER — concrete named consumer, existing 0.1 prerequisite. |
| Registry/usable operands and 731-row review/export | Ch9 §9.5 and Table 9-1 pp.9-4–5, per-field rows above; none for the generation process | Engineer relies on real field definitions rather than a plausible but wrong code map. | [Registry] source material; reviewed activation/semantic fixtures missing. | KEEP-0.1 — needed definitions/capabilities must be reviewed; broad later validation is not brought forward. |
| Full normalization engine: group order, line endings, counter rewrites | none for canonical order; Ch9 §9.4.2 p.9-2 allows arbitrary order | none demonstrated for a 0.1 CLI normalization user; there is no cleanup command in 0.1 | Signed rule docs exist; transformation/source/round-trip tests missing; request a real importer example if needed. | DEFER — OWNER DECIDED 2026-12-14: actual transformations are in 0.2; no-implicit-change safety remains in 0.1, with no engine. |
| General resolved graph/configuration timeline/XML interpretation | Ch9 §9.4.3 p.9-3 defines XML; §9.5.1(b) p.9-7 defines group relationships; no 0.1 need for full graph | Decoder developer would use these later, beyond the bounded metadata consumer. | Missing full implementation/fixtures; [vendor]/[time] could inform later work. | DEFER — already later scope; don't smuggle it into tree/summary. |
| Positive clock resolver or public live/provisional history export | none for a positive association source or an external history wire format | none in the final-traversal 0.1 CLI | Only private snapshots/contracts; no operational adopter/sample. | DEFER — preserve underlying uncertainty, don't add speculative user APIs. |
| Setup boundary, real terminal, cut/premature seal and one input | Ch11 §11.2.7.2 p.11-50; Ch10 §10.5.1 pp.10-17–18; none for time-seal policy | Analyst doesn't apply incomplete/new-file setup to data by accident. | [Wire] and private structural tests; complete semantics/CLI missing; [flight]. | KEEP-0.1 — policy-labelled boundaries are needed; file names/time/sequence cannot invent continuity. |
| Flat-store D1 growth repair and peak accounting | none for a growth algorithm | Library integrator appends many small fragments without quadratic copying or false budget acceptance. | [Measure]/flat-route tests expose partial work; #256 repair gate remains missing. | OWNER — a public route's safety debt remains a gate; strict-route acceptance does not excuse it. |
| Source freshness, independent review, development analyses | none for the process | Engineer can trace why a non-obvious interpretation was trusted. | Existing interpretation/research records; outstanding executable/source gates remain explicit. | OWNER — quality process; don't call document review product acceptance. |
| Real sample/idmptmat performance comparison | none | Maintainer checks performance on an authorized realistic recording and explains legacy semantic differences. | [Measure] synthetic only; [legacy] missing. | OWNER — bounded CI/authorized local samples, no private recordings in CI and no speedup from unequal work. |
| Package contents, binary artifacts/checksums, provenance and lockstep release | none for software publishing | Receiving analyst verifies/install the release and audits its contents. | [Build] dry-run/engineering artifacts; actual release evidence missing. | OWNER — settled release safeguards, not TMATS semantic features. |
| Release binary automation versus historical cargo-dist wording | none | Release maintainer produces reproducible installable binaries without multiplying release systems. | [RELEASING](../RELEASING.md) explicitly supersedes the old cargo-dist plan; [Build] is inert engineering. Actual release artifacts remain missing. | OWNER — follow current trusted-publishing protocol, not a new cargo-dist dependency or parallel workflow. |
| Trusted Publishing binding, protected environment/tag creation, authorization | none | Maintainer publishes only the intended reviewed release without a stored registry token. | Inert [Build] workflow; owner environment/binding/tag setup remains external and unproven here. | OWNER — retain no-publication locks until setup and separate authorization. |

## Engineering machinery: guarantee versus implementation weight

This judges the machinery ALREADY BUILT, not just possible future additions.
A passing adversarial test proves a defensive bound; it does not demonstrate
that an operational 0.1 workflow needs the generality being bounded. No [flight]
or [time] sample has yet supplied that evidence. The absence of such evidence
is not proof that the implementation is defective or permission to remove a
binding guarantee. It is a reason to stop treating the design's own complexity
as a reason for further investment.

**Modern versus edge-case workload.** The normal modern recording route has
Format 1 setup on channel 0. The [existing historical-channel source audit](2026-11-27-argument-contract-and-session-scope.md)
documents the 106-11 transition and earlier distributed-multiplexer case;
legacy cross-channel setup is not a demonstrated ordinary 0.1 workload.
Malformed/recovered traffic can also leave several superseded unsealed owners,
including on one channel, so this is not exclusively a legacy case. Sequential
modern setup changes STILL need distinct retained record identities and stale
reference rejection after reuse; those guards are not redundant. What lacks
an operational example is the large general concurrent-owner envelope and its
proof apparatus. Mandatory --active-limit exposes that architecture's capacity
choice to users: Q-C is binding, but the friction is a real cost, not a need
established by IRIG or a supplied recording.

Forward labels: **KEEP** means maintain the useful guarantee and its existing
focused evidence; **FREEZE** means retain safe behavior, fix defects and keep
regressions, but do not broaden the architecture/matrix without a demonstrated
scenario; **NO FURTHER INVESTMENT** holds an unimplemented proposal pending a
scope/API decision. These are recommendations only. They commission no rewrite,
remove no gate and change no accepted contract or CI schedule by themselves.

| Built machinery / design | User-facing guarantee protected | Does its EXISTING weight exceed demonstrated 0.1 scenarios? | Forward recommendation | Existing evidence / limit |
| --- | --- | --- | --- | --- |
| ManagedBudget, inventory, peak reservation/atomic refusal | A bounded scan refuses without corrupting prior results. | No for one ledger and full-peak checks: the explicit memory limit would otherwise be misleading, and admission faults are demonstrated. Per-control bookkeeping has upkeep, but a second accounting model would add more. | KEEP the single model and focused inventory/refusal tests; add no new budget abstraction. | Admission/[Wire] tests; real CLI acquisition/renderer inventory still missing. |
| Sole core reader, trust C, maps, no retained core credits | One packet interpretation, traceable bytes and continued reader progress. | No: reusing core removes a duplicate parser, and the evidence/maps answer the actual extraction task. This is not a case for another input framework. | KEEP; finish the CLI through this boundary, with no local checksum/packet-reader replacement. | [Wire]/[Measure] components; actual CLI file/stdin integration missing. |
| Paged multi-owner retirement, fresh IDs, stale-coordinate checks, pending-link catalog and 4096-owner envelope | Bounded archive access and correct record identity after slot reuse. | Yes for the broad concurrent-owner/index/catalog envelope and 4096-owner flood relative to demonstrated normal channel-0 use: no [flight] sample exercises it. Identity guards remain justified even for sequential modern changes. Q-C's mandatory capacity flag is an existing user cost of this design. | FREEZE generality and scale cases; KEEP IDs/stale rejection and current regressions. No new routing/storage design until a recording or defect justifies it; no rewrite is requested. | Synthetic retirement/flood tests prove bounds under constructed legacy/adversarial schedules, not ordinary flight demand. |
| R3c immutable handoff plus R4/R5 38 prepaid structural-version slots per owner | Bytes and cut/ambiguity facts refer to the same source, with no late allocation. | Yes for retaining/prepaying the whole version bank before any operational CLI consumer exists. Immutable source and one coherent current qualification are useful; the final-traversal CLI has not demonstrated a need for the bank's history/capacity. | FREEZE the bank/staging architecture and public history exposure; retain atomicity/qualification behavior and tests. No further version machinery before the minimum CLI consumes it. | Existing private snapshots and [Replay]; no source-driven registry/Complete result or [flight] consumer. |
| Nine-type #294 public replay qualification design (NOT implemented) | Qualifications and acknowledged-prefix/error evidence accompany replay. | The DESIGN is over-specified for the sole demonstrated intended CLI task; no caller sample justifies nine new public types or every internal facet. There is no built runtime weight to defend, and review of a contract is not evidence of demand. | NO FURTHER INVESTMENT in that shape before an owner/API review of a smaller handoff. Keep qualification with results and original error/progress; do not implement a bare success or silently change #294. | #294 is a reviewed, owner-held contract, not code or adopter evidence. |
| Counting alloc/alloc_zeroed/realloc, pairing and positive controls | Promised non-setup/view windows actually avoid hidden allocation. | No for the three-entry-point oracle and its sensitivity controls: a realloc-only defect is a demonstrated blind spot. Repeated harness implementations do carry maintenance cost; they are not extra user features. | KEEP one authoritative gate per actual route; freeze duplicate infrastructure and extend only to the first real CLI/public exposure. | Existing whole-source [Wire]/[Replay] tests; actual CLI windows still missing. |
| Catalog/freeze/snapshot subtotals, lookup guards and adversarial floods | Delivery does not rescan old records and publication is charged only to changed owners. | Yes: these layered counters audit the general bank/catalog design more than an observed 0.1 workload. They caught real mutants, but that demonstrates the machinery's bounds, not operational demand for all its layers. | FREEZE counters/flood matrix at accepted coverage; fix sensitivity defects, but add no further subtotal taxonomy or larger campaign without a concrete regression. | Existing unfiltered mutant evidence and synthetic gates; no operational [flight] comparison. |
| Per-file source-hash/copy-site attribution inventory and 36-cell paired measurement matrix | Extra setup copies cannot hide in existing capacity; measurements separate observer work. | Yes: broad source/lock/workflow hash upkeep makes ordinary source and dependency updates require manual inventory review. Thirty-six synthetic cells cover architecture combinations without a real sample/CLI baseline. The accepted baseline does not establish that this recurring burden is proportionate. | FREEZE inventory/matrix scope, maintain only changes necessary for existing gates, and put next evidence effort into authorized samples/CLI tasks. Do not expand or weaken the contract silently. | [Measure] accepted synthetic baseline; no CLI/sample timing. Nonallocating-copy sensitivity is real. |
| Built main-push repeated report-only timing job | Reports throughput changes without a speed gate. | Yes as recurring pre-CLI effort: it repeats synthetic architecture measurements while realistic command latency and sample/reference evidence remain missing. Its measured execution is bounded, but operational priority is not demonstrated. | FREEZE cell count and timing cadence; no new floor or campaign. If changing cadence is desired, seek a reviewed policy/workflow change; current CI stays intact. | [Measure] baseline; no empirical product performance budget or completed sample comparison. |
| Whole-host allocator/error mutants and independent byte oracles | Tests detect wrong bytes, false refusal, lost error identity and partial delivery. | Partly: exact bytes/error oracles directly serve the CLI, but the accumulated mutation campaigns across private layers exceed any demonstrated end-to-end command task. More kills alone are not product proof. | KEEP focused regressions; FREEZE general campaign growth and prioritize missing actual CLI/filesystem/schema faults. Existing required gates are not waived. | Existing library evidence; full [cli cases] missing. |
| Native/i686/WASM layout pins, Send/Sync and borrow compile controls | Declared accounting/lifetimes remain correct on supported targets. | No for focused target/loan controls: width/alignment and raw-pointer auto-trait failures were demonstrated. Pin upkeep is architecture cost, not a reason to add more public types. | KEEP current target/API safety controls; freeze additional target/type combinations without an adopter. | [Build]/[Wire] compile controls; this row excludes the separate full WASI execution cost below. |
| BUILT full WASI integration execution and Wasmtime pin maintenance | Tests library runtime portability beyond merely compiling plain WASM. | Yes: 96 binaries / 551 tests per mode, in two modes, plus six exclusions and a hash-pinned runtime exceed L1-REL-003's compile promise. No actual WASM consumer is supplied. Calling the whole job a cheap compile regression was inaccurate. | KEEP per-change WASM compilation; FREEZE runtime matrix/tool expansion. Recommend reviewing a lower cadence for full WASI execution, separately authorized; do not change the job in this audit. | [Build], #295 evidence; execution is meaningful but does not prove an actual application integration. |
| Reviewed full JSON schema/design and compatibility plan (encoder NOT built) | Scripts retain status/locations across versions without Debug serialization. | Partly: versioning and availability are directly practical; the specified record/fragment/item/qualification object graph is broad for an unimplemented channel-summary/extract UI with no script consumer sample. Design weight already exists even though runtime cost does not. | FREEZE schema growth; validate the minimum requested report with a user before first implementation. Any reduction of required schema fields needs contract review, not silent omission. | Reviewed schema only; encoder/goldens and script-consumer proof missing. |
| SHA domain/vectors plus four-profile pinned flex C qualification/sandbox | Correct checksum bytes and an honest legacy comparison. | Partly: independent SHA vectors/domains serve the standard command. The built 13-file C pin/preflight closure, four profiles and 1094 flex cases are substantial weight for a non-standard workflow with no [legacy] sample; the sandbox is necessary IF executing that C, not proof the feature is needed. | KEEP SHA evidence; FREEZE the existing flex qualification/evidence/scripts/CI unchanged. The owner deferred the production flex feature beyond 0.1 on 2026-12-20; no earlier port or qualification expansion is authorized. Never weaken external-code verification. | [Sum]; no production hash/flex command or legacy operational file. |
| Built inert release locks, exact policy checker, unsigned builder/dry-run chain | No unauthorized publication; candidate packages are attributable. | Partly: no-authority locks and dependency checks are warranted, but an elaborate future release pipeline before a usable CLI exceeds the immediate operator scenario. SBOM/provenance is an accepted release obligation, not a telemetry feature. | KEEP locks/checks; FREEZE pipeline architecture and new abstractions. Finish only required setup/evidence/activation when product and authority are ready. | Inert [Build]; no actual publisher setup or authorized release asserted. |
| Interpretation register and accumulated cross-file review/history documentation | Non-standard choices stay attributable. | Yes for the BUILT volume/duplication of policy and implementation-slice history relative to the still-unimplemented CLI. Decisions/citations are necessary; repeated policy copies and internal-stage records have imposed real consistency work without delivering an operator task. | KEEP authoritative decisions/citations; FREEZE further duplicate narratives. Link to the source of truth, preserve history, and spend effort on feature proof rather than another layer of process. | Existing records and the contradictions corrected in #299/#300; no claim that all runtime interpretations are complete. |

## Open OWNER scope items — recommendations only

These are NEW audit judgements, not unanswered Q-A–G. No implementation may
use them to reduce the accepted release scope without an owner decision.

| Scope question | Options, costs and recommendation |
| --- | --- |
| Legacy flex as a 0.1 blocker | DECIDED by owner, 2026-12-20: flex is excluded from 0.1 and deferred to an unassigned later release. Standard G\SHA stays in 0.1; all reference evidence/scripts/CI qualification are kept unchanged and frozen. |
| Actual normalization engine before 0.1 | DECIDED by owner, 2026-12-14: defer the actual engine to 0.2. Keep byte-faithful output and no implicit normalization in 0.1; retain the signed transformation policies for the later capability. No 0.1 normalization engine. |
| Suspect-colon heuristic as a release blocker | DECIDED by owner, 2026-12-14: the known Appendix C-8 case is a diagnostic only in 0.1. No automatic fix, replacement-edit suggestion or repair/edit engine. Precise finding/report contract review precedes implementation; no real-world prevalence is claimed. |
| Regular-file acquisition mechanism | Keep the CLI mmap requirement and separately review/approve a safe provider; or authorize std File input through the same core reader for 0.1. Recommend std File unless a concrete task requires mapping, with equivalent byte/extent/Q9 tests. There is no mapping implementation/dependency in the current scaffold. This changes existing acquisition policy, NOT Q-E's settled std-only native-path handling, and is not approved by this audit. |
| Existing engine/proof weight | Freeze the built general multi-owner/version/counter machinery, inventory/matrix expansion and full WASI matrix while retaining current safety behavior/regressions; or commission a simplification/expanded-capability effort. Recommend freeze and no further generality investment until actual CLI/sample evidence justifies it. This does not authorize a rewrite, gate removal, new default or CI cadence change. |
| Public replay API weight before code | DECIDED by owner, 2026-12-20: replay option A keeps #294's reviewed nine-type contract; B will not be pursued. This supersedes the audit's smaller-surface recommendation. Separate explicit implementation go-ahead remains pending ([decision](2026-12-20-smaller-replay-handoff-options.md#owner-decision--2026-12-20)). Qualifications, original errors and prefix evidence remain mandatory, never a bare success. |
| Evidence package for actual usability | Use only synthetic/library tests; or additionally obtain authorized [text], [flight], [time] and, if retained, [legacy] samples for operator confirmation outside CI. Recommend the latter, with synthetic counterparts for CI; missing access is an explicit proof gap, not permission to fabricate examples. |

## Owner scope decisions (2026-12-14)

These two owner decisions were relayed in the coordinator's 2026-12-19 plan.
They supersede the normalization and suspect-delimiter options above; no
verbatim owner quotation is supplied. They approve only the recorded scope,
not an implementation, public type, CLI schema change or release readiness.

- **Normalization:** the actual engine (ordering, line endings and counter
  rewriting) moves to 0.2. Version 0.1 keeps the no-implicit-change guarantee
  and byte-faithful writing, with no normalization engine. Existing signed
  transform policies remain applicable to the deferred capability.
- **Known Appendix C-8 diagnostic:** keep a located suspect-delimiter warning
  only for this case in 0.1. No auto-fix, replacement-edit suggestion or
  repair/edit engine. Ch9 §9.4.2 p.9-2 supplies literal framing; Appendix 9-C
  p.C-8 supplies the suspect example, not a general typo-repair mandate.
  Detailed finding/report contract review and executable proof still follow.
  The coordinator's 2026-12-19 plan explicitly says no edit suggestion for this
  diagnostic. That exclusion is 0.1 scope only; ADR-0007 and the later
  L1-WRT-004 policy remain. The Appendix exemplifies the pattern, rather than
  limiting detection to those literal fixture bytes.
  The question was "Should tmats 0.1 detect such typos?"; the owner-selected
  option, as relayed by the coordinator, was:

  > Warn on the known suspect-delimiter pattern, but never edit or repair the file. No general repair engine.

  The original specific suggestion payload remains a deferred 0.5 obligation,
  alongside ADR-0007/L1-WRT-004 and its own contract. Automatic repair is not
  authorized in any release; later explicit application remains caller-chosen.

At the 2026-12-14 scope decision, flex, mmap, the replay handoff and sample
items remained pending. The 2026-12-20 amendment below settles flex only;
other items retain their options/recommendations. No new specimen, sample
access or real-data confirmation is asserted. See [release scope](../RELEASE-0.1.md#owner-scope-amendments-2026-12-14)
and the corresponding dated L1/L2/L3 amendments; identifiers are retained.

## Owner checksum scope decision (2026-12-20)

The owner decision, relayed by the coordinator on 2026-12-20, excludes flex
from 0.1 and defers it to a later release, not assigned a version. Only the
standard G\SHA checksum feature stays in 0.1, with its existing compute,
verify and stamp obligations. This records the decision, not a new engineering
recommendation or a verbatim owner quotation.

All flex reference evidence, scripts and CI qualification are kept unchanged
and frozen; nothing is dropped and no existing check is removed. The
[ADR-0014 amendment](../adr/0014-tmats-checksums.md#owner-release-scope-amendment--2026-12-20)
and dated requirement/release/CLI notes record the same boundary. Historical
compatibility rules remain the later-release obligation. This approves no
port, SHA implementation/dependency or release, and does not answer mmap,
unassessed-class strict policy or sample questions. Replay option A was
subsequently recorded on 2026-12-20; separate explicit implementation go-ahead
remains pending ([decision](2026-12-20-smaller-replay-handoff-options.md#owner-decision--2026-12-20)).

## Owner freeze decisions (2026-12-14)

These owner decisions were relayed in the coordinator's 2026-12-15 assignment,
following this audit. They supersede the A–E investment/cadence recommendations
above; the built-weight assessment remains the dated audit, not a new feature
request. This records the authorized freeze only, not wider implementation,
release readiness, removal of safety gates or approval of unrelated OWNER
items. No verbatim owner quotation is supplied for these entries.

### Freeze A — paged multi-owner generality

Freeze concurrent-owner routing/storage generality, the pending-link catalog,
the existing 4096-owner envelope and flood-scale cases. Keep record identities,
stale-reference guards and **all** existing regressions. No new routing or
storage generality until a real recording or concrete defect justifies it.
The mandatory `--active-limit` from Q-C is a real CLI user cost and remains
binding; this freeze neither picks a default nor hides capacity refusal.
A pre-106-11 distributed-multiplexer multi-setup recording would reopen it;
none is fabricated or claimed available. The historical context and missing
[legacy sample](#missing-samples-that-would-make-the-audit-operational) remain
as assessed above. Malformed modern traffic can still leave several unsealed
owners, so identity guards remain useful even without that legacy sample.

### Freeze B — prepaid structural versions

Freeze the R4/R5 38-slot prepaid structural-version bank and its staging
architecture. The owner plans no new features for it. Do not unwind it; keep
atomicity, qualification behavior, immutable history and tests. A concrete
regression or demonstrated task may reopen the design through review, not
through speculative feature additions or a weaker capacity/atomicity gate.

### Freeze C — work counters

Freeze `crate::work_counter`, FreezeAudit and the catalog/snapshot subtotals.
Maintain correct existing instrumentation and all regressions, with **full
reference documentation** of units, increment sites, test readers/bounds,
non-test elision and update discipline. The
[work-counter reference](2026-12-14-work-counters.md) supplies that inventory.
No new counter kinds or subtotal taxonomy without a concrete regression.
This authorizes documentation and maintenance, not more observability design.

### Freeze D — copy/traversal cadence

Retain the accepted matrix, release flags, reports/artifacts, historical
baseline and cheap per-change inventory/controls. Timing is an on-demand tool,
not a main-push campaign. The authorized cadence change is in
[#302, merged as 04ee95ae](https://github.com/TelemetryWorks/irig106-tmats/pull/302).
Use `gh workflow run on-demand.yml --ref main -f copy_measurement=true`;
[the guide](../../scripts/measurement/README.md#on-demand-operation) covers
local smoke controls, evidence comparison and main/branch baseline labels.
Before-release or concrete regression/performance review can request a run;
matrix/campaign expansion needs reviewed justification, not a new speed floor.
No timing is authorized in an agent sandbox by this record.

### Freeze E — WASM and WASI cadence

Keep `Plain library (WASM)` compilation per change. Retain the full two-mode
WASI suite, hash-pinned Wasmtime, six exact exclusions and shared script;
full execution is on demand through the same #302 cadence change. Use
`gh workflow run on-demand.yml --ref main -f wasi_tests=true`.
The [WASM evidence/reproduction guide](2026-12-12-plain-library-wasm-qualification.md#run-the-retained-full-suite-on-demand)
keeps local commands and coverage gaps explicit. Recommend execution before
releases and after portability changes. An actual consumer or concrete defect
can justify reopening cadence/runtime coverage through review; no cron or
further tool/matrix expansion is authorized. Compilation is not time-consumer
acceptance, bindings or a claim that every WASI operation is supported.

## Owner summary (15 lines)

1. Practical: raw/tree/channel views, extraction and standard SHA verify/stamp.
2. Keep bounded TIMEIN/NSB metadata for irigtime; infer no clock association.
3. Most commands/options lack end-to-end CLI proof; library tests are partial.
4. Real recorder/flight samples are missing, not invented or placed in CI.
5. Q-A–G are settled; native paths use std and query tokens stay UTF-8.
6. Byte stdout keeps its report on stderr, explicitly authorized by the owner.
7. SHA domain/vector evidence is not a working checksum command.
8. Built owner/version/counter/inventory/WASI weight exceeds shown use: freeze.
9. Owner 2026-12-20: replay A keeps #294; separate implementation go-ahead pending.
10. Owner 2026-12-20: flex post-0.1; keep reference evidence/scripts/CI frozen.
11. Owner 2026-12-14: normalization engine in 0.2; 0.1 keeps no implicit changes.
12. Owner 2026-12-14: known C-8 diagnostic only; no repair/edit engine.
13. OWNER: require mmap or permit std File/core input? Recommend std File.
14. OWNER: synthetic-only or real samples? Recommend authorized samples too.
15. Keep safety guarantees/WASM compile; freeze expansion. No scope/code approval.

[Read]: #proof-and-sample-catalogue
[Query]: #proof-and-sample-catalogue
[Wire]: #proof-and-sample-catalogue
[Replay]: #proof-and-sample-catalogue
[Sum]: #proof-and-sample-catalogue
[CLI]: #proof-and-sample-catalogue
[Plan]: #proof-and-sample-catalogue
[Registry]: #proof-and-sample-catalogue
[Measure]: #proof-and-sample-catalogue
[Build]: #proof-and-sample-catalogue
[text]: #missing-samples-that-would-make-the-audit-operational
[flight]: #missing-samples-that-would-make-the-audit-operational
[time]: #missing-samples-that-would-make-the-audit-operational
[sha]: #missing-samples-that-would-make-the-audit-operational
[vendor]: #missing-samples-that-would-make-the-audit-operational
[cli cases]: #missing-samples-that-would-make-the-audit-operational
[legacy]: #missing-samples-that-would-make-the-audit-operational
