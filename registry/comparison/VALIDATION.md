# Producer and UI validation — not an owner comparison

Validated 2026-11-30 for owner doc B. No owner review file or human verdict is
created by this validation; every source row remains inactive.

- HTML: 27,578,361 bytes, SHA-256
  `e446e9b175d93589bf14097b296714c4a4bc0a71b7e507067441ac8fdca6a226`.
- 714 attribute starts across ten tables plus two H/V/X context cards; 135
  embedded source pages. All 37 selected batch-1 cells match; the full 40-row
  source correspondence is in the manifest. See ROW-COUNT-AUDIT.md.
- Re-running `all-tables.py --check` from the saved pinned-CI evidence produces
  byte-identical HTML, rows, manifest and hashes. Independent file SHA checks
  agree with comparison-hashes.json; all runtime/owner gates remain pending.
- The 20 Python extractor/geometry/filter/PNG/color/pin/refusal tests pass.
- Actual Chromium file:// validation: HTML binding computes the exact expected
  SHA; reviewer/date, a verdict, literal HTML-like notes and navigation autosave;
  reload restores them, preserving the current row. Fresh HTML binding is
  required again before checkpoint export/import.
- A real exported JSON binds all 716 row IDs/hashes and the exact PDF/rows/
  manifest/HTML hashes. Actual file-input import restores the previous checkpoint
  after progress is changed. Wrong HTML, unknown row ID (without a hash), wrong
  row hash, duplicate row ID, wrong manifest, invalid verdict and incomplete row
  inventory all refuse without changing the existing progress.
- The page-spanning P-d\D3 row renders both bands; the final H/V/X context card
  renders as context. Test notes/verdicts used an explicit AUTOMATED QA identity,
  stayed outside the repository, and were removed from browser storage afterward.

This is functional/reproducibility evidence only. It is not cell-by-cell human
comparison, an interpretation sign-off, registry activation or release acceptance.

The merged-main workspace's 392 Rust tests, formatting, trace and diff checks
also pass. Rust source behavior is unchanged by this comparison-document work.
