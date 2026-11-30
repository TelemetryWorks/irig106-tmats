---
status: accepted
date: 2026-11-29
decision-makers: Joey (owner)
---

# 0040 — Preserve the single owner comparison document in Git

Owner decision, 2026-11-29: **'doc B'**. Commit the single all-table comparison
HTML at the measured 27.6 MB to the repository; no further compression is needed.
This supersedes the earlier approximately 25 MB storage stop for this document.
Preserve the reproducible generator, manifest/hashes, autosave and import/export
checkpoints. Commit the owner's exported review later. All source rows remain
inactive until that review is recorded; producing the document does not pass the
human-comparison gate.

Implementation correction (#157 independent review): the complete inventory is
731 attribute rows plus two H/V/X context cards (733 total), not the former
714/716 claim. Correcting column-split extraction regenerates the document and
its hashes; the exact current size is recorded in comparison/VALIDATION.md. The
owner's quoted 27.6 MB was the earlier storage measurement, not a row-count or
human-comparison approval. The doc B storage decision and inactive gate stand.

Owner confirmation relayed 2026-11-30: **'27.7 OK'**, confirming preservation of
the corrected **27,744,141-byte** comparison document (#157 at 56213a1). The owner
now reviews that single document; all rows stay inactive until his exported
review is recorded. The 733-card document rejects old 716-card checkpoints;
earlier progress must be redone rather than imported under new hashes.
