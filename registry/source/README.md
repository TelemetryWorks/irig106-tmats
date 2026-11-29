# G and P D/F source extraction — PDF A slice 1

This is a **source-only** catalogue, not executable registry metadata. Human
comparison of rendered cells is **PENDING**. No row enables name recognition,
value validation, a default, range, counter, link, lookup or X decomposition.
Owner PDF A permits the maintenance tool, not activation of extracted rows.

## Source and scope

IRIG 106-24R1 Chapter 9, Table 9-2 General Information Group, printed
pp. 9-10–9-13 (PDF pages 16–19), and Table 9-6 PCM Format Attributes Group,
printed pp. 9-95–9-98 (PDF pages 101–104). Input PDF SHA-256:
`dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`.
The producer records the archive URL. It generates 40 source records:
25 G rows and 12 P D/F rows selected as source-only, plus DLN/TF/CRC records
explicitly outside this slice. Out-of-scope records are boundary/context
fragments, not claims to complete definitions (CRC continues on p. 9-99).

`g-p-df.rows.jsonl` is produced only by the CI extractor. Each line records
exact code-cell identity, page/table, parameter/code/usage/definition cells
and source-only/out-of-scope status. Each cell is a list of
`[PDF page, xMin, yMin, xMax, yMax, extracted line text]` records. Coordinates
are Poppler's original point strings. Text joins original word text with SP;
line boundaries remain explicit. This is extracted PDF text, not PDF file-byte
identity or a semantic interpretation. No case, spelling or field-content
correction is applied. The full raw and bbox text remain CI evidence artifacts.

`scope.json` declares source-selection geometry and an independently listed
Code Name inventory. Table/printed-page identity, missing/extra/duplicate code
cells, unsupported wraps, unassigned text and crossed/missing cells refuse.
Coordinates select cells; they never supply replacement source text. Vertical
row anchors allow a documented 3-point font-top difference, independently
pinned by synthetic boundary fixtures. Configured merged headings and the
G data-source note are retained separately in provenance as table context,
not silently folded into usage or dropped. Cross-page continuation stays with
the preceding row until the next code-cell anchor. Human comparison must
check these boundaries before readiness. Extending this scope requires fresh
source inspection and independently reviewed selection/coverage fixtures.

## Reproduction and hashes

PDF extraction runs **only in GitHub CI**. No local Poppler install or project
dependency is required. The new `Registry source extraction` job builds
`scripts/registry/Dockerfile`: official Debian base pinned by amd64 digest,
Debian/security snapshot 20261101T000000Z, exact poppler-utils
22.12.0-2+deb12u3, and `pdftotext version 22.12.0`. The snapshot prevents an
old package disappearing from a rolling archive. The host runner is
ubuntu-24.04; extraction tools execute in the pinned container, not the host.
Existing CI/CodeQL job names, including required Admission overflow (i686),
are unchanged.

The wrapper checks dpkg and pdftotext versions BEFORE extraction. The driver
also checks the emitted version record and consistency of the pinned recipe,
wrapper and scope. Any mismatch refuses. It verifies the PDF hash before the
tool call. Commands are recorded with LC_ALL=C:

```
pdftotext -raw /input/Chapter9.pdf /output/Chapter9.raw.txt
pdftotext -bbox-layout /input/Chapter9.pdf /output/Chapter9.bbox.html
```

`g-p-df.provenance.json` records PDF, raw-text, bbox and output-row SHA-256;
tool/package versions and tool binary hash; installed-package-list hash;
container/snapshot; producer/config/recipe/wrapper hashes; exact argv/locale;
and pending human comparison/runtime-unready status. Hashes cover exact
UTF-8 bytes; row JSON uses sorted keys, compact separators and one LF per
record. No ambiguous field concatenation or implicit whitespace/case folding.

CI first produces candidate artifacts, uploads raw/bbox/tool/package records
and rendered G/P pages, then runs:

```
python3 scripts/registry/extract-source.py --check --output registry/source
```

Every --check fetches/verifies the PDF and invokes the pinned tool again in a
fresh directory before comparing both checked-in artifacts byte for byte.
Missing baselines or drift fail without overwriting them. To update a source
revision, download the CI-produced `generated/` artifacts, verify their hashes,
and commit those bytes unchanged. Never hand-patch rows/provenance. A failed
cell comparison means fixing the extractor/configuration, rerunning CI and
reviewing the resulting source change, or keeping the row unavailable.

## Acceptance boundary

Standard-library Python tests may run locally; they use synthetic XML and fake
version probes, never a real local PDF tool. Tests pin cell locations/order,
wrapped parameters, font-top alignment, source continuation, retained context,
code inventory errors, version/digest refusal, real --check invocation and
no-overwrite drift. Independent baseline fixtures pin the G/P name set,
prototype regression meanings as source prose, and D3/D7 continuation.
No Rust/runtime registry code, dependency or new L3 marker is added; coverage
stays 26/487.

A human must compare every selected row's parameter, code, usage and definition
against the rendered cells, including continuations, merged table notes and
column boundaries. Record reviewer/date and exact source/row hashes in separate
review metadata before activation. Agent inspection, passing extraction tests,
tool approval or a source-only PR merge do not fabricate that evidence. Generated
source cells remain immutable; interpretations and reviews form a separate
layer under ADR-0022/0033. Static Rust generation and readiness enforcement
follow in their own small reviewed slices.

Initial baseline origin: [CI 46281587767](https://github.com/TelemetryWorks/irig106-tmats/actions/runs/46281587767)
at producer commit `8764ea109ac300ab1f2309cfbb5a6cf4bd7bfc3d`, artifact
`registry-source-evidence/generated/`. Both committed baseline files were copied
byte for byte from that artifact; producer/config/recipe/wrapper hashes were
checked against the committed inputs. The subsequent rerun check must pass
against these files before this PR is ready for review.

## Owner comparison sheet

The CI artifact **registry-cell-comparison** contains a self-contained
`comparison-sheet.html` and a hashed manifest. Download/unzip it and open the
HTML file in a browser; no server, login, dependency or network request is
needed. It covers every source record (40 initially), including the three
explicitly out-of-scope fragments. All eight full PDF pages are embedded at
144 dpi. Each row has rendered PDF bands beside its extracted four cells,
continuation-page sections, full-page links and retained table-context notes.
The image bands come from original PDF Code Name anchors, not captured cell
extents, so omitted tail text is not cropped out by the extraction itself.
Final-row bands extend to the table-body limit rather than the last extracted
glyph. Crops remain navigation aids: full pages must also be checked for text
missing from Poppler's own text layer, row boundaries and supporting notes.

Usage enumeration sub-tables are **not parsed enums**. Extracted line x/y
coordinates remain authoritative for later interpretation; flattened line
order alone must not pair labels and descriptions. The sheet preserves spatial
line placement for usage/definition, shows coordinates on hover, and labels
this as extracted text rather than PDF rendering. Parameter/code text retains
line boundaries. A line outside the image band/column refuses sheet generation.

Select a comparison outcome and enter any cell/page discrepancy for each row.
Enter the human reviewer/date and use **Save review JSON** before closing.
Marks are not auto-saved. The exported draft binds source/row/image hashes,
records all rows even when filtered, and always keeps human_gate pending owner
record. It neither declares approval nor activates anything. The owner must
relay acceptance or corrections tied to these exact hashes; any correction is
made in the extractor/configuration and regenerated in CI, never by patching
rows. No source-only or runtime-ready state changes in this comparison slice.

The comparison slice refreshes provenance from CI run
[46283040475](https://github.com/TelemetryWorks/irig106-tmats/actions/runs/46283040475)
at producer `10f0eeab08c517c96b4793f73660e2b763cbee3c`: the producer now computes
summary counts and the rendering wrapper uses 144 dpi. Source-row bytes and
PDF/raw/bbox hashes remain unchanged; the CI-produced provenance is copied
without hand editing. The comparison sheet's separate manifest hashes its
HTML, embedded rasters, generator and each source row.


Owner compare A (2026-11-29) schedules the human review later that day; it does
not pass the gate. Rows remain inactive until the owner's exported review is
recorded with the sheet/manifest hashes. Setup-text ownership work is independent
of this pending source comparison and does not activate the catalogue.


The later owner direction (2026-11-29) **SUPERSEDES per-batch/per-table sheets**
with ONE all-tables comparison document. Its implementation/storage plan is
PENDING: assess all-table row coverage and embedded HTML size, propose before
building, and preserve progress across sittings plus a committed exported owner
review with hashes. This existing 40-row sheet remains an aid, not the all-table
document. Initial rows stay inactive and may be reviewed within the unified
document instead. Reproducible CI/fixed links, source/row/sheet/manifest/export
hash bindings and the separate freshness/interpretation/test gates still apply;
AI/CI cannot replace the owner. See the registry plan for both verbatim relays.
