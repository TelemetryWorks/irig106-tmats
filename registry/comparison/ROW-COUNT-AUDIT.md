# All-table row-count reconciliation (comparison aid, not vocabulary approval)

Scope: #157, owner storage answer **doc B APPROVED** (2026-11-29). This is a source-text inventory
check only: no HTML render/compression/build or source activation is performed.
The measured 27.6 MB HTML is approved for direct Git preservation (ADR-0040);
the former 25 MB storage stop is superseded. This inventory does not pass the
human comparison gate.

## What the earlier ~731 means

The earlier **~731 was an estimate**, not a saved, identified row inventory.
No per-table subtotal or list of 731 row IDs was retained with that estimate.
The compression measurement used a further **739-card sizing assumption**
(140 pages), also an extrapolation, not a row extractor output. Those numbers
must not be treated as source inventories or acceptance evidence.

Consequently **731 − 714 = 17 corrects the unsupported estimate**; it is NOT
an auditable list of 17 deleted attributes. We cannot honestly assign that
difference to specific old row IDs or tables. No table or source row was
intentionally removed to reduce the count. The table-by-table inventory and
specific boundary/spelling cases below replace the estimate. Completeness and
cell fidelity still require independent checking and the owner's rendered-cell
review; these counts alone do not pass either gate.

## Current table coverage and code-column re-count

Every table page is included. A primary row begins at a source Code Name cell
start. The stricter diagnostic count requires an immediately complete printed
group prefix; the actual comparison producer also retains visibly wrapped,
spaced or malformed-looking starts without repairing them. Other physical
code-column lines are retained continuations or context, not additional rows.

| Table | Printed pages | Strict complete-prefix starts | Current row starts | Other code-column lines |
|---|---|---:|---:|---:|
| 9-2 | 9-10–9-13 | 25 | 25 | 0 |
| 9-3 | 9-16–9-20 | 34 | 34 | 0 |
| 9-4 | 9-30–9-84 | 283 | 285 | 20 |
| 9-5 | 9-87–9-91 | 18 | 20 | 3 |
| 9-6 | 9-95–9-112 | 87 | 87 | 1 |
| 9-7 | 9-115–9-121 | 35 | 35 | 10 |
| 9-8 | 9-124–9-134 | 57 | 58 | 1 |
| 9-9 | 9-137–9-142 | 32 | 32 | 0 |
| 9-10 | 9-146–9-154 | 62 | 63 | 37 |
| 9-11 | 9-158–9-170 | 75 | 75 | 0 |
| **Total (10 tables / 133 pages)** | | **708** | **714** | **72** |

Add two whole-page H/V/X context cards (printed 9-171 and 9-172): **716 review
cards / 135 pages**, not 716 executable attributes. There are no separate H/V/X
attribute tables in the ten-table inventory, and no private vocabulary is
invented from that prose. Batch 1 is a subset: all 37 selected rows retain
identical cells; 39 of its 40 original rows match, with the out-of-scope CRC
boundary row expanded to the full table extent.

## The six concrete row starts that need a broader source inventory

These explain **708 + 6 = 714**, not the unsaved 731 estimate. Text below is
exactly the retained source line, including spaces/separators, with PDF yMin.
Wrapped continuations stay in the same row; no new grammar/alias is selected.

| Table | Printed page (PDF page) | yMin | Original primary line | Why the strict diagnostic misses it |
|---|---|---:|---|---|
| 9-4 | 9-47 (53) | 232.334000 | `R-\IDX\ITV` | The printed prefix has no occurrence placeholder; retain as printed. |
| 9-4 | 9-47 (53) | 291.014000 | `R-\IDX\ICV` | The printed prefix has no occurrence placeholder; retain as printed. |
| 9-5 | 9-88 (94) | 335.914000 | `M-` | Primary line is only M-; x\BB\DLN continues on the next line. |
| 9-5 | 9-90 (96) | 234.854000 | `M-` | Primary line is only M-; x\SI\DLN-n continues on the next line. |
| 9-8 | 9-130 (136) | 442.834000 | `B -x\RCWE-i-n` | An internal SP separates B and -x; preserve it, do not repair. |
| 9-10 | 9-152 (158) | 496.024000 | `Q-` | Primary line is only Q-; d\SNOMM\N-i- then n-m continue below. |

## All 72 non-primary code-column lines

This complete list makes the wrap/context treatment inspectable. It contains
66 index-suffix lines, four wrapped group/path continuation lines (two M and
two Q), and two cross-cell Recorder heading lines. These are source lines,
not 72 definitions and not a claim that 17 of them explain the old estimate.
They remain visible in the row cells or explicit full-page/table context.

| Table | Printed page (PDF page) | yMin | Original line |
|---|---|---:|---|
| 9-4 | 9-41 (47) | 449.314000 | `Recorder-Reproducer Ethernet Interface Publishing Links` |
| 9-4 | 9-42 (48) | 473.944000 | `n` |
| 9-4 | 9-42 (48) | 357.514000 | `n` |
| 9-4 | 9-43 (49) | 115.424000 | `Computer-Generated Data Packet, User-Defined Definition` |
| 9-4 | 9-46 (52) | 240.374000 | `n-m` |
| 9-4 | 9-46 (52) | 299.294000 | `n-m` |
| 9-4 | 9-46 (52) | 341.434000 | `n-m` |
| 9-4 | 9-54 (60) | 447.754000 | `m` |
| 9-4 | 9-54 (60) | 389.554000 | `m` |
| 9-4 | 9-55 (61) | 226.814000 | `m` |
| 9-4 | 9-56 (62) | 450.034000 | `m` |
| 9-4 | 9-57 (63) | 456.424000 | `m` |
| 9-4 | 9-57 (63) | 499.984000 | `m` |
| 9-4 | 9-58 (64) | 172.064000 | `m` |
| 9-4 | 9-58 (64) | 215.774000 | `n-m` |
| 9-4 | 9-59 (65) | 128.384000 | `n-m` |
| 9-4 | 9-59 (65) | 341.434000 | `m` |
| 9-4 | 9-59 (65) | 414.154000 | `n-m` |
| 9-4 | 9-59 (65) | 172.064000 | `n-m` |
| 9-4 | 9-59 (65) | 215.774000 | `n-m` |
| 9-5 | 9-88 (94) | 349.714000 | `x\BB\DLN` |
| 9-5 | 9-90 (96) | 248.654000 | `x\SI\DLN-n` |
| 9-5 | 9-90 (96) | 335.914000 | `n` |
| 9-6 | 9-111 (117) | 303.254000 | `m` |
| 9-7 | 9-117 (123) | 200.654000 | `n` |
| 9-7 | 9-117 (123) | 286.454000 | `e` |
| 9-7 | 9-117 (123) | 243.614000 | `n-m` |
| 9-7 | 9-117 (123) | 483.784000 | `m-e` |
| 9-7 | 9-118 (124) | 129.224000 | `m-e` |
| 9-7 | 9-118 (124) | 243.134000 | `m-e` |
| 9-7 | 9-120 (126) | 372.754000 | `m` |
| 9-7 | 9-120 (126) | 442.354000 | `m` |
| 9-7 | 9-120 (126) | 315.614000 | `m` |
| 9-7 | 9-121 (127) | 143.504000 | `m` |
| 9-8 | 9-133 (139) | 228.254000 | `e` |
| 9-10 | 9-148 (154) | 198.734000 | `n` |
| 9-10 | 9-148 (154) | 254.414000 | `m` |
| 9-10 | 9-148 (154) | 297.254000 | `m` |
| 9-10 | 9-148 (154) | 340.234000 | `m` |
| 9-10 | 9-148 (154) | 383.074000 | `m` |
| 9-10 | 9-148 (154) | 426.034000 | `m` |
| 9-10 | 9-148 (154) | 510.780000 | `i-n` |
| 9-10 | 9-149 (155) | 198.734000 | `n-m` |
| 9-10 | 9-149 (155) | 328.354000 | `n-m` |
| 9-10 | 9-149 (155) | 471.424000 | `m-o-p` |
| 9-10 | 9-149 (155) | 371.314000 | `m-o` |
| 9-10 | 9-149 (155) | 414.154000 | `m-o` |
| 9-10 | 9-150 (156) | 129.224000 | `m-o-p` |
| 9-10 | 9-150 (156) | 172.064000 | `m-o-p` |
| 9-10 | 9-150 (156) | 241.574000 | `o-p` |
| 9-10 | 9-150 (156) | 340.714000 | `n` |
| 9-10 | 9-150 (156) | 383.554000 | `n` |
| 9-10 | 9-151 (157) | 508.380000 | `m` |
| 9-10 | 9-152 (158) | 129.224000 | `m` |
| 9-10 | 9-152 (158) | 198.734000 | `i-n-m` |
| 9-10 | 9-152 (158) | 254.414000 | `n-m-o` |
| 9-10 | 9-152 (158) | 296.294000 | `n-m-o` |
| 9-10 | 9-152 (158) | 509.820000 | `d\SNOMM\N-i-` |
| 9-10 | 9-152 (158) | 523.620000 | `n-m` |
| 9-10 | 9-152 (158) | 339.154000 | `n-m-o` |
| 9-10 | 9-152 (158) | 382.114000 | `n-m-o` |
| 9-10 | 9-152 (158) | 424.954000 | `n-m-o` |
| 9-10 | 9-153 (159) | 129.224000 | `m-o` |
| 9-10 | 9-153 (159) | 212.534000 | `n-m-o` |
| 9-10 | 9-153 (159) | 269.654000 | `m-o` |
| 9-10 | 9-153 (159) | 342.154000 | `n-m-o` |
| 9-10 | 9-153 (159) | 385.114000 | `n-m-o-p` |
| 9-10 | 9-153 (159) | 427.954000 | `n-m-o-p` |
| 9-10 | 9-153 (159) | 485.224000 | `m-o-p-e` |
| 9-10 | 9-154 (160) | 129.224000 | `m-o-p-e` |
| 9-10 | 9-154 (160) | 172.064000 | `m-o-p-e` |
| 9-10 | 9-154 (160) | 241.574000 | `m-o-p-e` |

## Reproduction and source identity

This audit reads the existing CI-produced bbox; it invokes no local PDF tool,
changes no generator/selection config, and does not build the held document.
Source: **106-24R1 Chapter 9, Tables 9-2–9-11**, and §§9.5.12–9.5.14 context.

- Chapter9.pdf SHA-256: `dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`.
- Chapter9.raw.txt SHA-256: `c241e660d4cab5c21bad47ec9bae61e36e0a5e80426b96ed76dbe024d81c58fb`.
- Chapter9.bbox.html SHA-256: `a7d3e4af7eef98e13fd64bf075bcfde2beadde214cbb8267e72327e26ac89f92`.

The table ranges/columns are recorded in `scripts/registry/all-tables.py`.
The diagnostic compares two start predicates on every code-column body line:
`^[GTRMPDBSQC](?:-[a-z])?\\` (strict) and
`^[GTRMPDBSQC](?:\s*-|\\)` (comparison producer).
This is a re-count of the same pinned text evidence, not independent rendered-cell
verification. Physical continuation/context lines are everything else in that column below
the Code Name header and above PDF y=550. Re-running `extract(bbox)` yields
714 table rows and two context cards; sum of per-table page ranges is 133.
Do not turn that mechanical check into a human-review or runtime-readiness claim.
