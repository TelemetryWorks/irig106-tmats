# Reviewed baseline name registry: implementation plan

Planning only, following #142's review and the coordinator's instruction to
plan the registry. No source row, generated table or runtime registry becomes
ready through this document. No new owner interpretation is selected.
Implement sequentially, one reviewed PR at a time; do not start concurrent
branches editing shared indexes.

## Contract and scope

Authorities: ADR-0004/0005/0022/0027/0033, INT-036/037/038/062, and
L3-REG-007–012. ADR-0033 supersedes ADR-0022's historical two-human rule.
Name vocabulary uses the **106-24R1 baseline**, with its actual applied basis
reported separately from an intended older edition (INT-044/017/062). No
renamed-code alias or document-present vocabulary fallback. Unknown/private
names remain raw and observable, not fabricated malformed or valid entries.

The enabling deliverable is a **reviewed name-definition catalogue**, not the
full value/condition/default/counter/link registry. A shape match never proves
value validity, counter membership, a usable field/record, a link or governance.
Full all-group value registry work stays in 0.2; edition deltas stay in 0.4.
A name-only executable capability must be explicit beside still-uninterpreted
value/range/condition/default/relationship capabilities. Retain the source row
and prose even when those capabilities cannot execute.

The #85 [Appendix inventory](2026-11-28-appendix9c-recognizer-inventory.md)
provides an independently reviewed minimum: 118 definition patterns, 357
distinct full literal names, 374 observed occurrences. Its companion CSV is a
source-fixed acceptance oracle, not executable metadata generated from the
matcher. The inventory does not cover all groups or the entire 0.1 vocabulary.
Its historical owner-held wording predates the later recorded sign-offs; use
current INT-061/062/063 and ADR-0038 decisions, not that obsolete hold.

Build the 0.1 coverage manifest from the Appendix minimum **plus** the release
subset in RELEASE-0.1 (its cited time-view rows and supporting dependencies),
release-required G edition/checksum fields and standalone COMMENT handling.
Standalone COMMENT retains its separate framing/cardinality contract; it is
not an invented G-group definition. List additional required rows explicitly
before claiming the manifest is complete. Keep deferred/unreviewed names and
recognizer gaps visible; do not infer their grammar from documents or aliases.
INT-062 decomposition must stay cannot-evaluate for unavailable vocabulary.

## Sequential review slices

| Slice | Deliverable | Independent acceptance / boundary |
|---|---|---|
| 1. Source catalogue and readiness contract | Small source-evidence slice: an initial G-name subset and P D/F exemplars selected from the existing ROADMAP first-registry recommendation; queue the remaining G/P rows in bounded follow-ups. Deliver a reproducible PDF-to-source-row extractor with --check, pinned tool/version, exact command, input SHA and output hashes (tool approval gate below). Generated rows retain parameter/code-name/usage/prose, table/page and source dependencies; compare them with rendered cells, including wraps. Never hand-transcribe or patch source artifacts. Define name-only readiness versus semantic capabilities and the explicit 0.1 coverage manifest. | Compare with the printed cells, not prototype tables. P names are the prototype regression family. Missing/duplicate source IDs, unavailable hashes and unaccounted in-scope rows fail visibly. No runtime activation or inferred values. |
| 2. Deterministic generation and static name metadata | Standard-library Python generator under scripts, checked-in Rust static metadata, --check drift gate, source/review/analysis/test linkage and readiness refusals. Begin with slice 1's reviewed source only. No build.rs or new Rust/Python library dependency; the separately approved extraction tool belongs to slice 1. | Deterministic bytes/order, real single backslashes, placeholder/arity/segment preservation, duplicate/overlap rejection and deliberately stale/unready inputs. Generate a second time and compare. Never silently refresh an approval by rehashing. |
| 3. Bounded vocabulary batches | Extend source evidence/static definitions in small table-related PRs, through all 118 Appendix shapes and then remaining manifest names. Wrapped code-name cells receive explicit source inspection. | Every CSV literal independently maps to its cited whole shape. Pin missing/extra indices/parts, literal digits, ASCII case, controls, high-byte refusal and large canonical indices. List missing manifest entries until the last batch. No full-Chapter-9 coverage claim. |
| 4. Registry-driven discovery and findings | Connect active name definitions to physical items, with raw item identity/order, located projection errors and per-token/canonical-group information. Reuse admitted captures/collections; reserve any new retained discovery/index metadata before allocation and reconcile actual capacity. | All in-scope names are scanned without callers supplying patterns. Unknown/unready names remain retained/distinct from demonstrated syntax failure. Exact repeats and all collision members survive. Global marker refusal and foreign-name scan diagnostics stay observable; avoid silently suppressing or multiplying source diagnostics through registry loops. Atomic refusal/retry and no double source/capture charge. Only here reassess whole-reader coverage of READ-029 within the declared vocabulary. |
| 5. Registry selection for Q4/Q5 | Typed whole-name-part/index wildcard selection over active reviewed definitions, then existing structural/bound-index matching. Any-name exact literal raw lookup stays separate. | One whole part/index per '*', no prefix/partial/regex acceptance, canonical bound index identity, exact arity and explicit unsupported coverage. Unknown/vendor names remain exact-literal accessible; private vocabulary is not inferred. No new CLI escaping/argument grammar chosen. |
| 6. Recognizer consumers | Feed the same reviewed whole-name vocabulary into the guarded INT-013/023 suggest-only detectors, then later typed views as their own reviewed slices. | All Appendix literal names as an independent coverage oracle; raw colon/equal replacement spans, false positives, unterminated suffix suppression, retained cut qualifications and no repaired framing/lookup items. S1 remains suspect pending the separate real-data review. Name readiness alone never enables value validation. |

Each slice needs reviewed design/evidence and tests before its implementation.
Generator and discovery contracts may be split further if their diff is large.
The sequence is not permission to introduce a second packet reader, to bypass
Q22's core prerequisite, or to add dependencies.

## Source and readiness mechanics to review in slices 1–2

Use a source layer with the archived Chapter9.pdf identity and SHA-256 already
recorded by #85 (dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb),
plus exact edition/table/parameter/code-name/page identity and the full extracted
row/definition prose. Re-download/check bytes and inspect rendered wrapped
cells when implementing; this plan does not certify fresh extraction.
Slice 1 must **implement the source extractor**, not merely transcribe cells.
It is separate from slice 2's source-to-Rust generator. The proposed route is
Poppler's `pdftotext -raw`, orchestrated by standard-library Python; Python
alone is not proposed as a PDF parser. Tool approval is pending below.

The extractor's reproducibility record must contain:

- the tool/version and pinned distribution or environment identity, plus any
  extraction-script revision and parser configuration;
- the exact argv/command and locale/environment, with input archive identity
  and verified PDF SHA-256;
- hashes of the raw extracted text and canonical source-row output, with
  documented encoding/field boundaries and per-row page/text correspondence;
- a rerunnable --check that actually repeats PDF extraction and row production
  with that approved toolchain and compares outputs/hashes; checking generated
  Rust alone is insufficient, and a missing/mismatched tool is a refusal.

For example, the PDF text stage is `pdftotext -raw Chapter9.pdf Chapter9.raw.txt`;
the actual approved version/environment, complete command record and output
hashes must accompany the implementation, not be invented by this plan.
Keep checked-in rows extractor-produced and never hand-edited. Independently
compare them with rendered table cells, especially wrapped code-name columns;
retain comparison evidence. If extraction loses/merges a cell, fix and test the
extractor then rerun it, or leave the affected row unavailable. Interpretation
files and review notes must not patch the generated source layer. Human PDF
comparison verifies extraction; it does not become an alternative row producer.

ADR-0004 mentions `pdftotext -raw`, and the historical owner-direction record
section 16 explains its use as a reason for offline generation. These are
historical tool references, not a newly pinned extraction-tool approval.
The tool choice is now owner-approved under PDF A below. The extractor and
PDF-to-row --check remain CI-only, with a pinned tool/environment; no local
install or project dependency is required. Source-to-Rust generation separately
consumes checked-in extraction output. Approval of the tool does not certify
an extractor, generated cells, human comparison or runtime readiness.

### Owner decision: PDF A (2026-11-29)

Relayed owner direction, verbatim:

> OWNER 2026-11-29: 'PDF A': approves Poppler pdftotext as a CI-only, pinned, development-only extraction tool (not a project dependency). Record it verbatim (ADR-0022 / the registry plan). Conditions per the reviewer:
> - pin the CI runner image and the exact poppler-utils version (or a digest-pinned container);
> - --check refuses if the tool version differs;
> - record PDF, raw-text and output-row hashes;
> - human comparison of rendered cells;
> - never hand-patch rows.

This clears only the extraction-tool choice. Slice 1 must record the actual
pin/version/command/hashes, enforce mismatch refusal and retain human comparison
as a separate pending gate until evidence exists. Existing CI and CodeQL job
names, including required Admission overflow (i686), must remain unchanged.

A manual-transcription fallback is **not selected**. If reproducible extraction
cannot work, a deviation from ADR-0022's never-hand-edited source-layer rule
would require an explicit ADR-0033-gated owner decision, independent double-entry
or rendered-cell comparison evidence, and a documented source/review trail
before use. Merely labelling a hand-transcribed file as extracted is prohibited.

Document a stable hash encoding with explicit field boundaries that includes
all cited dependencies, including supporting prose. A missing hash, changed
source or edition, unregistered dependency, pending approval or incomplete
applicable verification prevents the affected capability executing as ready.
Keep old evidence historical. Do not claim a reviewed shape confers approval
on untouched semantic fields, or that a test name is passing evidence.

Proposed internal metadata separates group, occurrence presence, ordered
literal parts, exact per-part index arity and citations/readiness references.
Preserve printed placeholder spelling in source; positional shape identity
uses INT-004 only for definition-table references, never file index values.
Use checked-in static arrays, no runtime initialization or per-query catalogue
allocation; expose bounded metadata views and explicit coverage/basis.
Concrete internal file schema and const-construction changes are reviewed in
slices 1–2, not fixed as a new architecture by this note.

Especially pin #85's D MML/N (three total indices), MNF/N (four), WP (five),
and distinct C CO versus CO-n shapes. Literal keyword numerals are not index
slots. Do not accept shortened XML annotations or M1 as a reconstructed M-1.
A coverage comparison must not derive its expected names from generated Rust.

## Completion gates and current trace qualification

#142 implements READ-029 **only over admitted collections formed with explicit
caller-supplied reviewed patterns**. Its test marker is not proof of automatic
whole-reader discovery. The generated matrix counts test artifacts; current
scope is this note, the requirement's scope note and TEST-DATA. L2-READ-012
remains partial, and no REG marker is added by this plan.

Before claiming registry-driven readiness: all manifest rows accounted for,
source/review/freshness/development gates pass, generated output matches,
independent Appendix/extra-row oracles pass, discovery/retention/refusal cases
pass, and remaining omissions are explicit. Core/Q22, record qualifications,
value semantics, report catalogue and release prerequisites remain separate.

The vocabulary/baseline, G/P starting scope and extraction-tool choice are
owner-approved. PDF A clears the source-producing slice to start; reproducibility,
source fidelity and human-comparison gates still precede readiness. Any ambiguous source shape, unsupported
overlap or needed interpretation gets
raised under ADR-0033 before activation; no heuristic fallback. This plan adds
no requirement IDs and leaves current coverage at 26/487.


## Owner compare A — 2026-11-29

Relayed owner direction, verbatim:

> 'compare A': the owner will do the 40-row comparison later today. Keep the rows inactive until his exported review is recorded.

This is a scheduled human review, not acceptance or a timer-based activation.
Keep every row inactive until the exported review tied to the sheet/manifest
hashes is recorded; AI review and passing CI do not replace it. Setup copy A
implementation proceeds independently under its own plan/ADR-0036 amendment.


## Earlier standing direction — compare A for every batch (2026-11-29; sheet granularity SUPERSEDED)

Relayed owner direction, verbatim:

> OWNER 2026-11-29: he likes the HTML comparison sheet and intends to personally review ALL tmats registry tables, not just batch 1 (compare A for every batch). For each future vocabulary batch: produce the same reproducible sheet as a CI artifact with a stable link, keep the rows inactive until his exported review is recorded with its hashes, and keep the sheets reasonably sized (one per batch or per table). Record this as standing owner direction in the registry plan.

The per-batch/per-table sheet granularity in that earlier relay is
**SUPERSEDED** by the later single-document direction below. The owner-review,
reproducibility, hash-bound export, inactivity and other readiness gates still
stand. The earlier quote remains historical; it is not the current sheet plan.

## Later owner direction — ONE all-tables document (2026-11-29)

Relayed owner direction, verbatim:

> OWNER 2026-11-29 (refines the previous note): instead of per-batch sheets, he wants ONE single comparison document covering ALL tmats registry tables, preserved in the repo. Please:
> (1) assess extracting ALL Chapter 9 attribute tables up front (not batch by batch), plus row count and coverage;
> (2) estimate the size of one HTML with all crops embedded, and propose how to keep it in the repo: commit it directly if it stays reasonable (e.g. under ~25 MB, with compressed crops), or commit the reproducible generator, inputs manifest and hashes plus the owner's review file, with the HTML published as a release asset. NO Git LFS or new dependencies without asking;
> (3) the review must survive across sittings: the sheet saves progress/export, and his exported review file (row verdicts plus sheet/manifest hashes) is committed;
> (4) batch-1 rows stay inactive until he reviews; he may now review them within the single document instead.
> Send me a short plan with numbers before building. Don't merge.

**Single-document build APPROVED by Joey, 2026-11-29** (verbatim relay below).
The 40-row aid remains historical; batch-1 rows are included in the unified
comparison with exact source-cell correspondence in its manifest. The pure
corrected word-coordinate inventory resolves to 731 row starts on 133 table
pages, plus two H/V/X context cards/pages (733 review cards). Independent review
of #157 ae24bea5 identified 17 real rows hidden in cross-column PDF lines; the
prior 714-row reconciliation was wrong.
The [row-count audit](../../registry/comparison/ROW-COUNT-AUDIT.md) records every
table subtotal, all 17 restored rows and the word-level coverage/continuation
ledger. Original words are split by column before row anchors or cell assignment.
All rows stay inactive; no executable registry is generated by this aid.

Relayed owner direction, verbatim:

> (1) 'build it': build the single all-tables comparison document per your plan: ~731 rows across all 10 Ch9 attribute tables plus H/V/X context, lossless-compressed (~24 MB), committed to the repo if under ~25 MB (otherwise stop and ask), with autosave plus import/export checkpoints keyed to row IDs and hashes, and the owner's exported review committed later. Rows stay inactive until reviewed. Batch-1 rows are included.

The generator uses source Code Name anchors and preserves every wrapped line
and cross-cell/context line; it never repairs a printed name into executable
vocabulary. Lossless grayscale is used only where every original R=G=B;
colored pages remain RGB. The former 25,000,000-byte storage stop is superseded
by owner doc B below; preserve the measured 27.6 MB HTML in Git. No LFS or dependency is added. Autosave is
bound to source/row/manifest hashes; exported checkpoints include row IDs and
hashes plus the exact HTML and manifest hashes. The owner's review is committed
later, never fabricated by the generator or auto-promoted to activation.

**Storage APPROVED — doc B (owner, 2026-11-29).**
[ADR-0040](../adr/0040-preserve-single-owner-comparison-document.md) records the
changed storage decision. Relayed owner direction, verbatim:

> OWNER 2026-11-29: 'doc B'. Commit the single comparison document at 27.6 MB to the repo now (no further compression needed). Finish #157: the generator, manifest/hashes, the HTML committed, autosave plus import/export checkpoints, and a clear README section for the owner: how to open it, how progress is saved, how to export the final review file and where it goes. Mark #157 ready (not draft) and report the head. Rows stay inactive until his exported review is recorded. Don't merge.

The standing requirements that remain current are:

- The owner personally reviews all registry tables, using one reproducible
  comparison document and a fixed CI run/artifact link tied to its exact head.
- Rows remain inactive until the exported owner review is recorded with its
  source/row, sheet, manifest and export hashes. Initial G/P rows may be reviewed
  within the unified document; no scheduled time, AI check or CI result passes
  the human gate. Source-only artifacts remain unready meanwhile.
- Review progress must survive multiple sittings, with resumable saved/exported
  verdicts. Commit the owner's exported review and its hash bindings.
- Preserve the document in the repository according to the reviewed size/storage
  plan: direct reasonable-size HTML, or repository generator/input manifest/
  hashes/review with the HTML as a release asset. No LFS/new dependencies without
  approval. Fixed artifact URLs have retention limits; do not represent them
  alone as permanent repository preservation.
- Source freshness, interpretation/analysis, independent-review and executable
  verification gates remain separate; human cell comparison does not approve
  value semantics or enable an unready interpretation. No rows activate here.
