# Single owner comparison document — 106-24R1 Chapter 9

All rows are **inactive; human comparison pending**. The owner-approved build
is an aid, not a vocabulary activation or semantic interpretation. The owner's
exported review will be committed later with its file hash and bindings. No
placeholder verdicts are signed, and AI/CI cannot pass this gate.

## Owner: open and review

1. Clone/pull this repository, then open [comparison.html](comparison.html) from
   your local `registry/comparison/` folder in a current browser (double-click,
   or browser **File → Open**). GitHub's source view is not the running sheet.
2. Enter **Reviewer** and **Date**. Under **Bind this HTML file**, select that
   same `comparison.html` once each sitting. It hashes the actual local file;
   the expected hash is in [comparison-hashes.json](comparison-hashes.json).
3. Use **Table**, **Find**, **Previous/Next** or row buttons. Compare the rendered
   PDF band against all extracted cells, including continuations/full-page context.
   Select **Compared — no discrepancy** or **Needs correction**, adding notes.
   Review all 733 cards (731 attribute rows plus two H/V/X context cards).

It is self-contained: no network requests, external fonts, scripts or images. It covers all ten attribute tables
(9-2 through 9-11), 731 source row starts on 133 pages, plus two complete H/V/X
context pages (733 review cards / 135 pages). These are source rows, not a count
of executable definitions. Wrapped code-cell lines remain wrapped, and context
is never promoted to private vocabulary. The independent word-level review
confirmed 731 attribute rows after finding 17 missing merged-line starts.
See [the corrected row-count audit](ROW-COUNT-AUDIT.md) for per-table counts,
the 17 restored attributes, word-level coverage and retained continuation/context
fragments. The old 714-row reconciliation was incorrect.

Use Table/Find and Previous/Next, then compare every rendered row band and its
continuations with all four extracted cells. Full-page disclosures expose
borders, notes and unassigned/cross-cell context. Usage/definition placement
retains original line coordinates; flattened lines are not parsed enumerations.
Unknown, malformed-looking or repeated source spellings are never repaired.

## Save progress across sittings

Progress autosaves immediately on verdicts, notes, reviewer/date and navigation,
under the exact PDF/rows/manifest identity in this browser.
Keep exported checkpoints as backups: file:// browser storage policies vary,
and another browser/computer will need an import. Enter reviewer/date and bind
this exact HTML file with the file picker before exporting/importing; this lets
the offline page compute its actual file SHA-256 without a circular embedded
self-hash. Import validates the ENTIRE row-ID/hash inventory, source/manifest/
HTML identity and verdicts before applying anything. A mismatch refuses without
replacing current progress. Notes are text, never HTML. Checkpoints retain the
pending-owner-record gate; UI marks cannot activate sources.

Use **Export checkpoint** at the end of every sitting. Save the downloaded
`tmats-all-tables-review.json` somewhere safe, with dated backup copies. Reopen the
same HTML in the same browser/profile to resume automatically. To move browsers,
computers or restore a backup: bind the exact HTML first, then choose the JSON
under **Import checkpoint**. This restores the current row, all verdicts/notes,
reviewer/date. A rejected import leaves current progress unchanged. Do not clear
saved progress or rely on private/incognito storage without an exported backup.

## Export the final owner review

When the counter shows **733/733 compared; 0 need correction**, confirm the
reviewer/date and export one final checkpoint. If any cells need correction,
export those findings instead; they must be fixed/re-generated/re-reviewed before
activation. Do not mark unresolved discrepancies as compared.

Send the actual exported JSON to the coordinator. It will be committed as
`registry/comparison/owner-review.json`, with its SHA-256 recorded in
`registry/comparison/owner-review.sha256` and its PDF/rows/manifest/HTML bindings
checked against the files here. These two owner files do not exist until the
owner supplies his review; no AI-generated placeholder or signed verdict is
included. The export deliberately says `pending_owner_record`: browser marks
and a successful export do not activate any registry rows. The owner review must
be recorded, and interpretation/freshness/other activation gates still apply.

## Reproducibility and provenance

`comparison-manifest.json` records PDF/raw/bbox/row, tool/environment, producer/UI
and original/compressed image hashes, plus every row ID/hash and batch-1 source
correspondence. `comparison-hashes.json` records actual HTML/manifest/row-file
SHA-256s. All 37 selected batch-1 rows must have identical cells; of all 40 old
rows, 39 match and the partial out-of-scope CRC boundary row expands. No prior
or new review is inferred from that correspondence.

Reproduce only with CI-produced evidence from the pinned PDF A environment:

```
python3 scripts/registry/all-tables.py --evidence EVIDENCE --output registry/comparison --check
```

`--check` re-parses the pinned-tool evidence, recompresses all rasters and
byte-compares all four generated files. CI re-fetches/verifies the PDF and
re-runs the pinned extraction/raster tool before this check. The only PNG
conversion is lossless grayscale where EVERY R=G=B pixel; color pages retain
original RGB. Original and encoded file hashes stay in the manifest. Generator
changes require regeneration and new hash bindings; never patch generated rows.
Old 716-card checkpoints cannot be imported into this corrected 733-card document;
its changed source-row/manifest/HTML hashes deliberately require a fresh review.
No LFS, Cargo/Python-library dependency or local PDF-tool install is needed.

Current corrected HTML: **27,744,141 bytes** (27.74 MB); exact hashes are in
`comparison-hashes.json`.

Owner **doc B** (2026-11-29; [ADR-0040](../../docs/adr/0040-preserve-single-owner-comparison-document.md))
authorizes the measured 27.6 MB HTML directly in Git, superseding the former
25 MB storage stop; no further compression is required. This is not a runtime
TMATS input limit. The PR records the exact size/hash and fixed CI artifact link.
Artifacts alone expire; checked-in HTML/manifest/rows/hashes preserve this aid.

Producer/UI checks are recorded in [VALIDATION.md](VALIDATION.md); they do not
replace the owner's cell comparison.
