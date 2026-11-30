# Corrected all-table row-count audit — word-level anchors

The independent review of #157 at ae24bea5 found **17 real missing attributes**.
The earlier claim that 731 − 714 was merely an unsupported estimate correction
was wrong and is superseded. The line-xMin filter missed code words merged by
pdftotext into parameter/code/usage lines; following cells were attached to the
preceding card. **714 + 17 = 731 attribute rows**, plus two H/V/X context cards =
**733 review cards on 135 source pages**. No rows activate from this correction.

Source: 106-24R1 Chapter9.pdf SHA-256
`dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`;
pinned-tool bbox SHA-256
`a7d3e4af7eef98e13fd64bf075bcfde2beadde214cbb8267e72327e26ac89f92`.
The ten caption-derived table ranges cover 133 pages; H/V/X prose contributes
two whole context pages, not invented private attribute definitions.

## Table reconciliation

| Table/group | Printed pages | Old line-filter rows | Restored merged rows | Correct rows |
| --- | --- | ---: | ---: | ---: |
| 9-2 (G) | 9-10–9-13 | 25 | 0 | 25 |
| 9-3 (T) | 9-16–9-20 | 34 | 0 | 34 |
| 9-4 (R) | 9-30–9-84 | 285 | 6 | 291 |
| 9-5 (M) | 9-87–9-91 | 20 | 1 | 21 |
| 9-6 (P) | 9-95–9-112 | 87 | 3 | 90 |
| 9-7 (D) | 9-115–9-121 | 35 | 1 | 36 |
| 9-8 (B) | 9-124–9-134 | 58 | 0 | 58 |
| 9-9 (S) | 9-137–9-142 | 32 | 2 | 34 |
| 9-10 (Q) | 9-146–9-154 | 63 | 0 | 63 |
| 9-11 (C) | 9-158–9-170 | 75 | 4 | 79 |
| **Total** | **133 table pages** | **714** | **17** | **731** |

## All 17 restored source rows

The y coordinate below is the original **merged line** yMin. Each code name
now starts its own row, so its parameter/usage/definition no longer extend the
old preceding card. No printed name or wrap is repaired.

| Table | PDF / printed page | Original merged line yMin | Restored code cell start | Previously swallowed by |
| --- | --- | ---: | --- | --- |
| 9-4 | 45 / 9-39 | 303.014000 | `R-x\CGNM-n` | `R-x\CG\N` |
| 9-4 | 45 / 9-39 | 361.234000 | `R-x\CGSN-n` | `R-x\CG\N` |
| 9-4 | 45 / 9-39 | 463.144000 | `R-x\CGCN-n-m` | `R-x\CGCH\N-n` |
| 9-4 | 54 / 9-48 | 228.494000 | `R-x\TK1-n` | `R-x\MRC\SRM` |
| 9-4 | 55 / 9-49 | 289.214000 | `R-x\TK3-n` | `R-x\DSI-n` |
| 9-4 | 75 / 9-69 | 439.474000 | `R-x\VBR-n` | `R-x\CBR-n` |
| 9-5 | 96 / 9-90 | 319.618000 | `M-x\SI\MN-` | `M-` |
| 9-6 | 108 / 9-102 | 213.974000 | `P-d\MFW2-n` | `P-d\MFW1-n` |
| 9-6 | 108 / 9-102 | 429.994000 | `P-d\ISF2-n` | `P-d\ISF1-n` |
| 9-6 | 109 / 9-103 | 200.654000 | `P-d\IDC3-n` | `P-d\IDC1-n` |
| 9-7 | 123 / 9-117 | 371.314000 | `D-x\FP-y-n-m-e` | `D-x\WI-y-n-m-e` |
| 9-9 | 143 / 9-137 | 316.814000 | `S-d\MDT-i` | `S-d\SNA-i` |
| 9-9 | 143 / 9-137 | 404.194000 | `S-d\MDL-i` | `S-d\SNA-i` |
| 9-11 | 167 / 9-161 | 190.454000 | `C-d\BWT\N` | `C-d\FPF` |
| 9-11 | 172 / 9-166 | 361.954000 | `C-d\NPC` | `C-d\NPC1` |
| 9-11 | 173 / 9-167 | 391.114000 | `C-d\DP-n` | `C-d\DP\N` |
| 9-11 | 174 / 9-168 | 375.034000 | `C-d\PTM` | `C-d\DICP-n` |

The M row's code-word yMin is 322.114000; its enclosing line starts at 319.618000
because the usage quote has a taller box. Row bands use the code fragment's
actual box. Likewise two already-present C rows change coordinate IDs:
`C-d\BWTB-n` changes 231.518000 → 234.014000 and `C-d\BWTV-n` changes
275.198000 → 277.694000 (PDF p167); their formerly merged usage text is removed
from the label and assigned to usage. These are **not two more attributes**.

## Word coverage and retained continuations

Before row assignment the producer splits each merged line at configured column
boundaries using original word boxes. Unchanged single-cell line boxes stay
unchanged for batch-1 comparison. Each code-region word matching the start regex
must start its own anchor; a missing or multiply-owned witness is a refusal,
independent of the table-count check. The PDF has 730 such direct word starts;
the remaining row is the spaced `B -x\RCWE-i-n` code-cell fragment. Wrapped `M-`,
`Q-` and the two literal `R-\IDX` starts remain retained as printed.

All non-start code-column fragments below are retained, including wrapped index/
path suffixes and headings, never interpreted as new definitions. The inventory
now sees word fragments previously hidden inside cross-column lines. Original
merged lines, exact fragments and original word coordinates are also kept in
`pages[].merged_lines` in the HTML payload. No source text is hand-patched.

| Table | PDF / printed page | Fragment yMin | Non-start code-column fragment |
| --- | --- | ---: | --- |
| 9-4 | 48 / 9-42 | 357.514000 | `n` |
| 9-4 | 48 / 9-42 | 473.944000 | `n` |
| 9-4 | 52 / 9-46 | 240.374000 | `n-m` |
| 9-4 | 52 / 9-46 | 299.294000 | `n-m` |
| 9-4 | 52 / 9-46 | 341.434000 | `n-m` |
| 9-4 | 54 / 9-48 | 213.974000 | `contained on` |
| 9-4 | 60 / 9-54 | 389.554000 | `m` |
| 9-4 | 60 / 9-54 | 447.754000 | `m` |
| 9-4 | 61 / 9-55 | 115.424000 | `with multiple` |
| 9-4 | 61 / 9-55 | 226.814000 | `m` |
| 9-4 | 61 / 9-55 | 298.334000 | `n-m` |
| 9-4 | 62 / 9-56 | 450.034000 | `m` |
| 9-4 | 63 / 9-57 | 456.424000 | `m` |
| 9-4 | 63 / 9-57 | 499.984000 | `m` |
| 9-4 | 64 / 9-58 | 172.064000 | `m` |
| 9-4 | 64 / 9-58 | 215.774000 | `n-m` |
| 9-4 | 65 / 9-59 | 128.384000 | `n-m` |
| 9-4 | 65 / 9-59 | 172.064000 | `n-m` |
| 9-4 | 65 / 9-59 | 215.774000 | `n-m` |
| 9-4 | 65 / 9-59 | 341.434000 | `m` |
| 9-4 | 65 / 9-59 | 414.154000 | `n-m` |
| 9-4 | 78 / 9-72 | 519.613320 | `Council. IRIG Serial` |
| 9-4 | 90 / 9-84 | 315.134000 | `tape/storage` |
| 9-5 | 94 / 9-88 | 349.714000 | `x\BB\DLN` |
| 9-5 | 96 / 9-90 | 248.654000 | `x\SI\DLN-n` |
| 9-5 | 96 / 9-90 | 335.914000 | `n` |
| 9-5 | 96 / 9-90 | 394.114000 | `for each` |
| 9-6 | 108 / 9-102 | 272.174000 | `set must be` |
| 9-6 | 108 / 9-102 | 285.974000 | `have the` |
| 9-6 | 117 / 9-111 | 303.254000 | `m` |
| 9-7 | 123 / 9-117 | 200.654000 | `n` |
| 9-7 | 123 / 9-117 | 243.614000 | `n-m` |
| 9-7 | 123 / 9-117 | 286.454000 | `e` |
| 9-7 | 123 / 9-117 | 483.784000 | `m-e` |
| 9-7 | 124 / 9-118 | 129.224000 | `m-e` |
| 9-7 | 124 / 9-118 | 243.134000 | `m-e` |
| 9-7 | 124 / 9-118 | 298.814000 | `word length,` |
| 9-7 | 124 / 9-118 | 312.614000 | `is 1.` |
| 9-7 | 126 / 9-120 | 315.614000 | `m` |
| 9-7 | 126 / 9-120 | 372.754000 | `m` |
| 9-7 | 126 / 9-120 | 442.354000 | `m` |
| 9-7 | 127 / 9-121 | 143.504000 | `m` |
| 9-7 | 127 / 9-121 | 243.134000 | `contain a` |
| 9-7 | 127 / 9-121 | 256.934000 | `channel or a` |
| 9-7 | 127 / 9-121 | 270.734000 | `changes that are` |
| 9-7 | 127 / 9-121 | 284.534000 | `the measurement` |
| 9-8 | 139 / 9-133 | 228.254000 | `e` |
| 9-8 | 140 / 9-134 | 113.384000 | `to describe` |
| 9-8 | 140 / 9-134 | 127.184000 | `indicates to` |
| 9-9 | 144 / 9-138 | 435.514000 | `of elements` |
| 9-9 | 144 / 9-138 | 449.314000 | `fixed or variable` |
| 9-9 | 146 / 9-140 | 449.554000 | `the data` |
| 9-9 | 146 / 9-140 | 463.384000 | `point format` |
| 9-9 | 146 / 9-140 | 477.184000 | `to interpret the` |
| 9-9 | 148 / 9-142 | 313.814000 | `to describe` |
| 9-9 | 148 / 9-142 | 327.634000 | `indicates to transpose` |
| 9-10 | 154 / 9-148 | 198.734000 | `n` |
| 9-10 | 154 / 9-148 | 254.414000 | `m` |
| 9-10 | 154 / 9-148 | 297.254000 | `m` |
| 9-10 | 154 / 9-148 | 340.234000 | `m` |
| 9-10 | 154 / 9-148 | 383.074000 | `m` |
| 9-10 | 154 / 9-148 | 426.034000 | `m` |
| 9-10 | 154 / 9-148 | 510.780000 | `i-n` |
| 9-10 | 155 / 9-149 | 198.734000 | `n-m` |
| 9-10 | 155 / 9-149 | 328.354000 | `n-m` |
| 9-10 | 155 / 9-149 | 371.314000 | `m-o` |
| 9-10 | 155 / 9-149 | 414.154000 | `m-o` |
| 9-10 | 155 / 9-149 | 471.424000 | `m-o-p` |
| 9-10 | 156 / 9-150 | 129.224000 | `m-o-p` |
| 9-10 | 156 / 9-150 | 172.064000 | `m-o-p` |
| 9-10 | 156 / 9-150 | 241.574000 | `o-p` |
| 9-10 | 156 / 9-150 | 297.254000 | `to describe the` |
| 9-10 | 156 / 9-150 | 340.714000 | `n` |
| 9-10 | 156 / 9-150 | 383.554000 | `n` |
| 9-10 | 157 / 9-151 | 508.380000 | `m` |
| 9-10 | 158 / 9-152 | 129.224000 | `m` |
| 9-10 | 158 / 9-152 | 198.734000 | `i-n-m` |
| 9-10 | 158 / 9-152 | 254.414000 | `n-m-o` |
| 9-10 | 158 / 9-152 | 296.294000 | `n-m-o` |
| 9-10 | 158 / 9-152 | 339.154000 | `n-m-o` |
| 9-10 | 158 / 9-152 | 382.114000 | `n-m-o` |
| 9-10 | 158 / 9-152 | 424.954000 | `n-m-o` |
| 9-10 | 158 / 9-152 | 509.820000 | `d\SNOMM\N-i-` |
| 9-10 | 158 / 9-152 | 523.620000 | `n-m` |
| 9-10 | 159 / 9-153 | 129.224000 | `m-o` |
| 9-10 | 159 / 9-153 | 212.534000 | `n-m-o` |
| 9-10 | 159 / 9-153 | 269.654000 | `m-o` |
| 9-10 | 159 / 9-153 | 342.154000 | `n-m-o` |
| 9-10 | 159 / 9-153 | 385.114000 | `n-m-o-p` |
| 9-10 | 159 / 9-153 | 427.954000 | `n-m-o-p` |
| 9-10 | 159 / 9-153 | 485.224000 | `m-o-p-e` |
| 9-10 | 160 / 9-154 | 129.224000 | `m-o-p-e` |
| 9-10 | 160 / 9-154 | 172.064000 | `m-o-p-e` |
| 9-10 | 160 / 9-154 | 241.574000 | `m-o-p-e` |
| 9-10 | 160 / 9-154 | 297.254000 | `to describe the` |
| 9-11 | 167 / 9-161 | 510.540000 | `of three entries` |
| 9-11 | 171 / 9-165 | 372.034000 | `for the n` |
| 9-11 | 172 / 9-166 | 201.254000 | `n+1` |
| 9-11 | 172 / 9-166 | 449.314000 | `n+1` |
| 9-11 | 172 / 9-166 | 460.648000 | `are the` |
| 9-11 | 173 / 9-167 | 449.314000 | `all n` |
| 9-11 | 174 / 9-168 | 128.384000 | `all n constants` |
| 9-11 | 174 / 9-168 | 345.154000 | `the events` |

**103 retained non-start code-column fragments.** They contain no additional
start-word witnesses; all 730 matching code words are already anchored. The
producer refuses an unanchored matching word rather than labelling it context.

## Batch 1 and checkpoint bindings

All 37 selected batch-1 G/P-D/F source cells remain identical. Of all 40 original
batch-1 rows, 39 still match; the out-of-scope CRC boundary row retains its prior
full-table expansion. The manifest records each original row hash and its unified
row ID. The restored P rows are on PDF pages 108/109, outside batch-1 pages 101–104.

Regeneration changes rows, manifest and HTML hashes, so old 716-card checkpoints
must be rejected, not silently imported or called a complete review. The owner
reviews the corrected 733-card document; no prior owner verdict is fabricated.
Doc B still authorizes direct Git preservation, not human approval or activation.
