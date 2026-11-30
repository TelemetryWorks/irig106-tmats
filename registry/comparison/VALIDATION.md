# Corrected producer and UI validation — not an owner comparison

The independent review of #157 ae24bea5 found 17 real missing attributes in the
previous aid. Its reproducibility checks passed but did not prove completeness;
the prior 714/716 reconciliation was wrong. Corrected extraction anchors on word
fragments within actual columns before assigning cells. No owner review file or
human verdict is created here, and all source rows remain inactive.

The corrected inventory is 731 attribute starts in ten tables plus two H/V/X
context cards: 733 cards / 135 source pages. The original PDF/bbox/pinned amd64
raster evidence is unchanged. All 37 selected batch-1 cells still match; 39 of
all 40 old rows match and CRC keeps its prior boundary expansion. The manifest
contains that full correspondence. ROW-COUNT-AUDIT.md identifies the 17 restored
rows, the two existing C-row coordinate/label corrections, and all continuations.

25 Python tests pass, including the 17 literal merged source lines, complete
three-row reassignment oracles for each, and a word-witness refusal independent
of expected table counts. Every matching code-column word must start its own
anchor, not disappear into context or another row. The producer records original
merged lines, exact cell fragments and original word coordinates in its payload.

Regeneration changes rows/manifest/HTML identities. Earlier 716-card checkpoints
must be rejected; they never certify this corrected document. Browser and CI
checks below are functional/reproducibility evidence only, not cell-by-cell
human comparison, registry activation or release acceptance.

Corrected HTML: **27,744,141 bytes**, SHA-256
`f9cd00854b27a7e85352cf6c91de382b63786dca759f56a1946389bafc2cda2c`.
A second producer `--check` from the same pinned-CI evidence reproduced all four
files byte-identically; independent file SHA checks agree with the sidecar.

Actual Chromium file:// checks on the corrected document: 0/733 initial progress
and the correct ten table counts; TK1 has its own code, usage and track/channel
definition; M-x\SI\MN- splits parameter/code/usage and retains its wrapped suffix;
C-d\BWT\N starts on p167, not on the preceding page's C-d\FPF card. The new
733-row checkpoint's HTML/manifest/rows hashes match the actual files. QA state
survives reload and a real import restores it after mutation. An old 716-card
checkpoint refuses without changing current progress. All QA exports remained
outside Git, and browser QA state was removed afterward. No owner verdicts were
created or committed.

Five focused mutation probes are killed: original unsplit-line behavior,
misclassified code fragments, guarding only the first word of a merged line,
silently ignoring an unanchored word, and assigning the new cells to the previous
card. Existing PNG/tool/pin/no-activation behavior is unchanged.

The 392 workspace tests, formatting, trace and diff checks pass; runtime crate
behavior and all CI/CodeQL job names are unchanged.

Follow-up after #157 merge: a mixed parameter/column-straddling-word fixture now
pins that only the straddling word remains page context while its valid neighbor
stays a parameter. The review's W3 mutant and an ignored-right-boundary variant
are killed. This changes tests only; producer, generated file hashes and owner
review bindings remain unchanged. Owner confirmation **'27.7 OK'** is recorded
in ADR-0040; human comparison and row activation remain pending.
