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
