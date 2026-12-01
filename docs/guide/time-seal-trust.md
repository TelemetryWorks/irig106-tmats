# When a time packet can close setup text

These are **synthetic, hand-built Chapter 10 examples**, not captured recordings. The byte fixtures generate this document and assert tmats' actual local trust readings. They are not claimed CLI output or complete record-producer demonstrations.

A time boundary closes an extent of setup text. It does not prove that the text is complete, unique, governing or usable. A full seal still needs the labelled session/phase, original source inventory and every other signed guard. Integrity alone never makes admitted available text Incomplete. Nothing below deletes, repairs or relabels original bytes or findings.

A setup packet carries text. Its four-byte control word (CSDW) includes SRCC, the setup-change bit, and FRMT, the text-format bit. A readable SRCC=1 can matter only on the first fragment and does not by itself establish a seal. Here FRMT=0 means ASCII. We explicitly tell tmats which packet-format edition applies; it is not guessed from a byte in the recording.

There are three different checks: the primary-header checksum protects the header (including data type and length); a secondary-header checksum protects only that second header; a DATA checksum protects the control word, body and filler, excluding both headers. That is why a failed DATA check cannot erase the readable header ordering fact, while it can stop tmats from relying on the first SRCC bit.

The policy is [owner trust C / ADR-0042](../adr/0042-phase-trust-c.md). Physical byte/checksum citations: 106-24R1 Ch11 11.1 (little endian), primary-header fields in 11.2.1.1, secondary checksum 11.2.1.2 c, DATA checksum 11.2.1.4 p.11-11, setup CSDW 11.2.7.2 / Fig.11-34 pp.11-50–51, time Format1 11.2.3.2 / Fig.11-12/13/14 pp.11-22–24. See the [reviewed profile sources](../research/2026-12-01-representation-marker-guard-contract.md).

The printed recomputed checksums are fixture-authoring calculations that explain the bytes. Production tmats consumes core's original evidence; it never recomputes a checksum to turn NotChecked into Verified. `Present(true)` means the physically defined bit was read as 1, not that the text passed validation.

Reading the dumps: offsets are decimal in the tables and hexadecimal at the left of dump lines. Ranges are inclusive. Sync is numeric 0xEB25, stored as 25 EB. All primary header sums shown are good; flipping a stored sum bit would fail core's header check and would not produce the same delivered packet. The failed DATA/secondary rows show bad stored values alongside their good recomputed values.

All scenarios use an explicit 106-24R1 layout premise, setup channel 0, and following time channel 7. Oversoft time packets have only ten DATA bytes but unusually large all-zero filler to reach 524,292 bytes: deliberately unusual synthetic stress fixtures, not examples of normal time-packet size or a conformance endorsement. The stable-source adapter excludes in-place mutation; unchanged stamps cannot detect arbitrary same-size concurrent writes.

`true` below means only that named local dimension supports its proof. It is not a whole-phase seal, Complete or governing result. Failed and NotChecked stay distinct. Each example retains the original authorization, DATA state and secondary reading.

## 1. An ordinary small packet

WithinSoft supports the framing dimension. Good setup DATA also lets the first SRCC bit count.

**tmats local readings (asserted by the test):**

- Setup header Format1 ordering fact: `true`.
- Readable first SRCC: `Present(true)`; DATA trust: `Verified`; first-bit proof supported: `true`.
- Setup framing: `WithinSoft`; original DATA state: `Verified { width: 1, value: 60 }`.
- Setup secondary evidence: `None`.
- Following time framing: `WithinSoft`; marker local proof supported: `true`.
- Following time DATA/secondary checks: `Passed` / `NotApplicable`; original authorization: `WithinSoft`.

### Setup packet

File offset 0; 44 bytes. Full primary header:

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 0–1 | Sync | 0xEB25 (25 EB on wire) |
| 2–3 | Channel | 0 |
| 4–7 | Packet length | 44 |
| 8–11 | DATA length | 17 |
| 12–12 | Header data-type revision | 0x09 |
| 13–13 | Sequence | 10 |
| 14–14 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 15–15 | Data type | 0x01 |
| 16–21 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 22–23 | Primary header checksum | stored 0xF66C; recomputed 0xF66C |

DATA at 24–40:

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | DATA part | Meaning |
| --- | --- | --- |
| 24–27 | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |
| 28–40 | TMATS text | COMMENT:demo; |

Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.

Filler at 41–42: **2 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 43: stored **3C**, recomputed **3C**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

### Following time packet

File offset 44; 36 bytes. Full primary header:

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 44–45 | Sync | 0xEB25 (25 EB on wire) |
| 46–47 | Channel | 7 |
| 48–51 | Packet length | 36 |
| 52–55 | DATA length | 10 |
| 56–56 | Header data-type revision | 0x06 |
| 57–57 | Sequence | 11 |
| 58–58 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 59–59 | Data type | 0x11 |
| 60–65 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 66–67 | Primary header checksum | stored 0x0761; recomputed 0x0761 |

DATA at 68–77:

```text
00000044: 11 00 00 00 00 00 00 00 00 00
```

Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.

Filler at 78–78: **1 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 79: stored **11**, recomputed **11**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

## 2. A following header confirms a large packet's end

NextHeader supports framing; the location of that following header stays in the evidence. The extra packet below is a structural corroboration, not setup text.

**tmats local readings (asserted by the test):**

- Setup header Format1 ordering fact: `true`.
- Readable first SRCC: `Present(true)`; DATA trust: `Verified`; first-bit proof supported: `true`.
- Setup framing: `WithinSoft`; original DATA state: `Verified { width: 1, value: 60 }`.
- Setup secondary evidence: `None`.
- Following time framing: `NextHeader { offset: 524336 }`; marker local proof supported: `true`.
- Following time DATA/secondary checks: `Passed` / `NotApplicable`; original authorization: `NextHeader { offset: 524336 }`.

### Setup packet

File offset 0; 44 bytes. Full primary header:

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 0–1 | Sync | 0xEB25 (25 EB on wire) |
| 2–3 | Channel | 0 |
| 4–7 | Packet length | 44 |
| 8–11 | DATA length | 17 |
| 12–12 | Header data-type revision | 0x09 |
| 13–13 | Sequence | 10 |
| 14–14 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 15–15 | Data type | 0x01 |
| 16–21 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 22–23 | Primary header checksum | stored 0xF66C; recomputed 0xF66C |

DATA at 24–40:

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | DATA part | Meaning |
| --- | --- | --- |
| 24–27 | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |
| 28–40 | TMATS text | COMMENT:demo; |

Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.

Filler at 41–42: **2 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 43: stored **3C**, recomputed **3C**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

### Following time packet

File offset 44; 524292 bytes. Full primary header:

```text
0000002C: 25 EB 07 00 04 00 08 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 49 07
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 44–45 | Sync | 0xEB25 (25 EB on wire) |
| 46–47 | Channel | 7 |
| 48–51 | Packet length | 524292 |
| 52–55 | DATA length | 10 |
| 56–56 | Header data-type revision | 0x06 |
| 57–57 | Sequence | 11 |
| 58–58 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 59–59 | Data type | 0x11 |
| 60–65 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 66–67 | Primary header checksum | stored 0x0749; recomputed 0x0749 |

DATA at 68–77:

```text
00000044: 11 00 00 00 00 00 00 00 00 00
```

Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.

Filler at 78–524334: **524257 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 524335: stored **11**, recomputed **11**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

### Structural following-header corroboration only

File offset 524336; 24 bytes. Full primary header:

```text
00080030: 25 EB 07 00 18 00 00 00 00 00 00 00 00 0C 00 02
00080040: 00 00 00 00 00 00 44 F9
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 524336–524337 | Sync | 0xEB25 (25 EB on wire) |
| 524338–524339 | Channel | 7 |
| 524340–524343 | Packet length | 24 |
| 524344–524347 | DATA length | 0 |
| 524348–524348 | Header data-type revision | 0x00 |
| 524349–524349 | Sequence | 12 |
| 524350–524350 | Flags | 0x00; secondary false; DATA checksum absent |
| 524351–524351 | Data type | 0x02 |
| 524352–524357 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 524358–524359 | Primary header checksum | stored 0xF944; recomputed 0xF944 |

No DATA checksum is declared; no checksum-success is inferred.

## 3. The last packet ends exactly at checked file EOF

Unconfirmed(ExactEof) supports framing, with that label kept. The reader checked the stable source's end; this is not an arbitrary truncated end.

**tmats local readings (asserted by the test):**

- Setup header Format1 ordering fact: `true`.
- Readable first SRCC: `Present(true)`; DATA trust: `Verified`; first-bit proof supported: `true`.
- Setup framing: `WithinSoft`; original DATA state: `Verified { width: 1, value: 60 }`.
- Setup secondary evidence: `None`.
- Following time framing: `ExactEof`; marker local proof supported: `true`.
- Following time DATA/secondary checks: `Passed` / `NotApplicable`; original authorization: `Unconfirmed(ExactEof)`.

### Setup packet

File offset 0; 44 bytes. Full primary header:

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 0–1 | Sync | 0xEB25 (25 EB on wire) |
| 2–3 | Channel | 0 |
| 4–7 | Packet length | 44 |
| 8–11 | DATA length | 17 |
| 12–12 | Header data-type revision | 0x09 |
| 13–13 | Sequence | 10 |
| 14–14 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 15–15 | Data type | 0x01 |
| 16–21 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 22–23 | Primary header checksum | stored 0xF66C; recomputed 0xF66C |

DATA at 24–40:

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | DATA part | Meaning |
| --- | --- | --- |
| 24–27 | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |
| 28–40 | TMATS text | COMMENT:demo; |

Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.

Filler at 41–42: **2 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 43: stored **3C**, recomputed **3C**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

### Following time packet

File offset 44; 524292 bytes. Full primary header:

```text
0000002C: 25 EB 07 00 04 00 08 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 49 07
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 44–45 | Sync | 0xEB25 (25 EB on wire) |
| 46–47 | Channel | 7 |
| 48–51 | Packet length | 524292 |
| 52–55 | DATA length | 10 |
| 56–56 | Header data-type revision | 0x06 |
| 57–57 | Sequence | 11 |
| 58–58 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 59–59 | Data type | 0x11 |
| 60–65 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 66–67 | Primary header checksum | stored 0x0749; recomputed 0x0749 |

DATA at 68–77:

```text
00000044: 11 00 00 00 00 00 00 00 00 00
```

Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.

Filler at 78–524334: **524257 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 524335: stored **11**, recomputed **11**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

## 4. A caller allows a large streaming packet

StreamOptIn keeps the delivered bytes but does not support sealing. This is a trust limitation, not a damaged-packet or malformed-input verdict.

**tmats local readings (asserted by the test):**

- Setup header Format1 ordering fact: `true`.
- Readable first SRCC: `Present(true)`; DATA trust: `Verified`; first-bit proof supported: `true`.
- Setup framing: `WithinSoft`; original DATA state: `Verified { width: 1, value: 60 }`.
- Setup secondary evidence: `None`.
- Following time framing: `WithheldStreamOptIn`; marker local proof supported: `false`.
- Following time DATA/secondary checks: `Passed` / `NotApplicable`; original authorization: `StreamOptIn`.

### Setup packet

File offset 0; 44 bytes. Full primary header:

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 0–1 | Sync | 0xEB25 (25 EB on wire) |
| 2–3 | Channel | 0 |
| 4–7 | Packet length | 44 |
| 8–11 | DATA length | 17 |
| 12–12 | Header data-type revision | 0x09 |
| 13–13 | Sequence | 10 |
| 14–14 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 15–15 | Data type | 0x01 |
| 16–21 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 22–23 | Primary header checksum | stored 0xF66C; recomputed 0xF66C |

DATA at 24–40:

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | DATA part | Meaning |
| --- | --- | --- |
| 24–27 | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |
| 28–40 | TMATS text | COMMENT:demo; |

Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.

Filler at 41–42: **2 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 43: stored **3C**, recomputed **3C**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

### Following time packet

File offset 44; 524292 bytes. Full primary header:

```text
0000002C: 25 EB 07 00 04 00 08 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 49 07
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 44–45 | Sync | 0xEB25 (25 EB on wire) |
| 46–47 | Channel | 7 |
| 48–51 | Packet length | 524292 |
| 52–55 | DATA length | 10 |
| 56–56 | Header data-type revision | 0x06 |
| 57–57 | Sequence | 11 |
| 58–58 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 59–59 | Data type | 0x11 |
| 60–65 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 66–67 | Primary header checksum | stored 0x0749; recomputed 0x0749 |

DATA at 68–77:

```text
00000044: 11 00 00 00 00 00 00 00 00 00
```

Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.

Filler at 78–524334: **524257 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 524335: stored **11**, recomputed **11**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

## 5. A future authorization needs review

No current core 0.3.0 byte stream can produce a future Rust enum variant. These real-reader bytes demonstrate the ordinary baseline only. The production unknown-case fallback is separately exercised: UnavailableFuture does not support framing. No current packet or admission label is overwritten to simulate that future.

**tmats local readings (asserted by the test):**

- Setup header Format1 ordering fact: `true`.
- Readable first SRCC: `Present(true)`; DATA trust: `Verified`; first-bit proof supported: `true`.
- Setup framing: `WithinSoft`; original DATA state: `Verified { width: 1, value: 60 }`.
- Setup secondary evidence: `None`.
- Following time framing: `WithinSoft`; marker local proof supported: `true`.
- Following time DATA/secondary checks: `Passed` / `NotApplicable`; original authorization: `WithinSoft`.

**Hypothetical future case, not a current-reader outcome:** production fallback = `UnavailableFuture`, supports framing = `false`. The normal bytes still reported WithinSoft above; the test does not fabricate a new PacketInfo or overwrite its label.

### Setup packet

File offset 0; 44 bytes. Full primary header:

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 0–1 | Sync | 0xEB25 (25 EB on wire) |
| 2–3 | Channel | 0 |
| 4–7 | Packet length | 44 |
| 8–11 | DATA length | 17 |
| 12–12 | Header data-type revision | 0x09 |
| 13–13 | Sequence | 10 |
| 14–14 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 15–15 | Data type | 0x01 |
| 16–21 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 22–23 | Primary header checksum | stored 0xF66C; recomputed 0xF66C |

DATA at 24–40:

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | DATA part | Meaning |
| --- | --- | --- |
| 24–27 | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |
| 28–40 | TMATS text | COMMENT:demo; |

Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.

Filler at 41–42: **2 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 43: stored **3C**, recomputed **3C**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

### Following time packet

File offset 44; 36 bytes. Full primary header:

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 44–45 | Sync | 0xEB25 (25 EB on wire) |
| 46–47 | Channel | 7 |
| 48–51 | Packet length | 36 |
| 52–55 | DATA length | 10 |
| 56–56 | Header data-type revision | 0x06 |
| 57–57 | Sequence | 11 |
| 58–58 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 59–59 | Data type | 0x11 |
| 60–65 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 66–67 | Primary header checksum | stored 0x0761; recomputed 0x0761 |

DATA at 68–77:

```text
00000044: 11 00 00 00 00 00 00 00 00 00
```

Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.

Filler at 78–78: **1 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 79: stored **11**, recomputed **11**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

## 6. Failed setup DATA: order stands, SRCC proof does not

The header still says Format1, so its ordering fact stands. The stored DATA checksum differs from the recomputed sum. The readable SRCC=1 is retained but cannot establish eligibility; the otherwise good following time packet cannot supply that missing first-fragment proof.

**tmats local readings (asserted by the test):**

- Setup header Format1 ordering fact: `true`.
- Readable first SRCC: `Present(true)`; DATA trust: `Failed`; first-bit proof supported: `false`.
- Setup framing: `WithinSoft`; original DATA state: `Mismatch { width: 1, stored: 61, computed: 60 }`.
- Setup secondary evidence: `None`.
- Following time framing: `WithinSoft`; marker local proof supported: `true`.
- Following time DATA/secondary checks: `Passed` / `NotApplicable`; original authorization: `WithinSoft`.

### Setup packet

File offset 0; 44 bytes. Full primary header:

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 0–1 | Sync | 0xEB25 (25 EB on wire) |
| 2–3 | Channel | 0 |
| 4–7 | Packet length | 44 |
| 8–11 | DATA length | 17 |
| 12–12 | Header data-type revision | 0x09 |
| 13–13 | Sequence | 10 |
| 14–14 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 15–15 | Data type | 0x01 |
| 16–21 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 22–23 | Primary header checksum | stored 0xF66C; recomputed 0xF66C |

DATA at 24–40:

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | DATA part | Meaning |
| --- | --- | --- |
| 24–27 | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |
| 28–40 | TMATS text | COMMENT:demo; |

Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.

Filler at 41–42: **2 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 43: stored **3D**, recomputed **3C**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

### Following time packet

File offset 44; 36 bytes. Full primary header:

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 44–45 | Sync | 0xEB25 (25 EB on wire) |
| 46–47 | Channel | 7 |
| 48–51 | Packet length | 36 |
| 52–55 | DATA length | 10 |
| 56–56 | Header data-type revision | 0x06 |
| 57–57 | Sequence | 11 |
| 58–58 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 59–59 | Data type | 0x11 |
| 60–65 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 66–67 | Primary header checksum | stored 0x0761; recomputed 0x0761 |

DATA at 68–77:

```text
00000044: 11 00 00 00 00 00 00 00 00 00
```

Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.

Filler at 78–78: **1 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 79: stored **11**, recomputed **11**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

## 7. Setup DATA was not checked

The reader was deliberately configured not to verify DATA. The result is NotChecked / Unavailable, not Failed. Header ordering still stands, but SRCC cannot establish eligibility. The following time packet declares no DATA checksum, so it has no unchecked applicable DATA check to obscure this example.

**tmats local readings (asserted by the test):**

- Setup header Format1 ordering fact: `true`.
- Readable first SRCC: `Present(true)`; DATA trust: `NotChecked`; first-bit proof supported: `false`.
- Setup framing: `WithinSoft`; original DATA state: `NotChecked`.
- Setup secondary evidence: `None`.
- Following time framing: `WithinSoft`; marker local proof supported: `true`.
- Following time DATA/secondary checks: `NotApplicable` / `NotApplicable`; original authorization: `WithinSoft`.

### Setup packet

File offset 0; 44 bytes. Full primary header:

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 0–1 | Sync | 0xEB25 (25 EB on wire) |
| 2–3 | Channel | 0 |
| 4–7 | Packet length | 44 |
| 8–11 | DATA length | 17 |
| 12–12 | Header data-type revision | 0x09 |
| 13–13 | Sequence | 10 |
| 14–14 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 15–15 | Data type | 0x01 |
| 16–21 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 22–23 | Primary header checksum | stored 0xF66C; recomputed 0xF66C |

DATA at 24–40:

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | DATA part | Meaning |
| --- | --- | --- |
| 24–27 | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |
| 28–40 | TMATS text | COMMENT:demo; |

Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.

Filler at 41–42: **2 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 43: stored **3C**, recomputed **3C**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

### Following time packet

File offset 44; 36 bytes. Full primary header:

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 00 11
0000003C: 00 00 00 00 00 00 60 07
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 44–45 | Sync | 0xEB25 (25 EB on wire) |
| 46–47 | Channel | 7 |
| 48–51 | Packet length | 36 |
| 52–55 | DATA length | 10 |
| 56–56 | Header data-type revision | 0x06 |
| 57–57 | Sequence | 11 |
| 58–58 | Flags | 0x00; secondary false; DATA checksum absent |
| 59–59 | Data type | 0x11 |
| 60–65 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 66–67 | Primary header checksum | stored 0x0760; recomputed 0x0760 |

DATA at 68–77:

```text
00000044: 11 00 00 00 00 00 00 00 00 00
```

Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.

Filler at 78–79: **2 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

No DATA checksum is declared; no checksum-success is inferred.

## 8. There is no setup DATA checksum

Absent means no DATA checksum was declared, not a successful verification. The literal SRCC bit can count. The following time packet is still checked independently.

**tmats local readings (asserted by the test):**

- Setup header Format1 ordering fact: `true`.
- Readable first SRCC: `Present(true)`; DATA trust: `NotApplicable`; first-bit proof supported: `true`.
- Setup framing: `WithinSoft`; original DATA state: `Absent`.
- Setup secondary evidence: `None`.
- Following time framing: `WithinSoft`; marker local proof supported: `true`.
- Following time DATA/secondary checks: `Passed` / `NotApplicable`; original authorization: `WithinSoft`.

### Setup packet

File offset 0; 44 bytes. Full primary header:

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 00 01
00000010: 00 00 00 00 00 00 6B F6
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 0–1 | Sync | 0xEB25 (25 EB on wire) |
| 2–3 | Channel | 0 |
| 4–7 | Packet length | 44 |
| 8–11 | DATA length | 17 |
| 12–12 | Header data-type revision | 0x09 |
| 13–13 | Sequence | 10 |
| 14–14 | Flags | 0x00; secondary false; DATA checksum absent |
| 15–15 | Data type | 0x01 |
| 16–21 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 22–23 | Primary header checksum | stored 0xF66B; recomputed 0xF66B |

DATA at 24–40:

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | DATA part | Meaning |
| --- | --- | --- |
| 24–27 | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |
| 28–40 | TMATS text | COMMENT:demo; |

Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.

Filler at 41–43: **3 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

No DATA checksum is declared; no checksum-success is inferred.

### Following time packet

File offset 44; 36 bytes. Full primary header:

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 44–45 | Sync | 0xEB25 (25 EB on wire) |
| 46–47 | Channel | 7 |
| 48–51 | Packet length | 36 |
| 52–55 | DATA length | 10 |
| 56–56 | Header data-type revision | 0x06 |
| 57–57 | Sequence | 11 |
| 58–58 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 59–59 | Data type | 0x11 |
| 60–65 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 66–67 | Primary header checksum | stored 0x0761; recomputed 0x0761 |

DATA at 68–77:

```text
00000044: 11 00 00 00 00 00 00 00 00 00
```

Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.

Filler at 78–78: **1 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 79: stored **11**, recomputed **11**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

## 9. Only the setup secondary-header checksum fails

The secondary checksum covers secondary-header bytes, not the setup CSDW. Its failed reading remains visible as a separate finding. The setup DATA checksum is good, so SRCC can count. No alternative secondary word checksum is selected.

**tmats local readings (asserted by the test):**

- Setup header Format1 ordering fact: `true`.
- Readable first SRCC: `Present(true)`; DATA trust: `Verified`; first-bit proof supported: `true`.
- Setup framing: `WithinSoft`; original DATA state: `Verified { width: 1, value: 60 }`.
- Setup secondary evidence: `Some(SecondaryIntegrity { stored: 107, byte_sum: 106, word_sum: 9796, reserved: 4660 })`.
- Following time framing: `WithinSoft`; marker local proof supported: `true`.
- Following time DATA/secondary checks: `Passed` / `NotApplicable`; original authorization: `WithinSoft`.

### Setup packet

File offset 0; 56 bytes. Full primary header:

```text
00000000: 25 EB 00 00 38 00 00 00 11 00 00 00 09 0A 81 01
00000010: 00 00 00 00 00 00 F8 F6
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 0–1 | Sync | 0xEB25 (25 EB on wire) |
| 2–3 | Channel | 0 |
| 4–7 | Packet length | 56 |
| 8–11 | DATA length | 17 |
| 12–12 | Header data-type revision | 0x09 |
| 13–13 | Sequence | 10 |
| 14–14 | Flags | 0x81; secondary true; DATA checksum 8-bit |
| 15–15 | Data type | 0x01 |
| 16–21 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 22–23 | Primary header checksum | stored 0xF6F8; recomputed 0xF6F8 |

Secondary header (raw timestamp/reserved bytes, then checksum word):

```text
00000018: 01 02 03 04 05 06 07 08 34 12 6B 00
```

Secondary checksum at 34–35: stored 0x006B (107), recomputed byte sum 0x006A (106). This FAILED reading is retained.

DATA at 36–52:

```text
00000024: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000034: 3B
```

| File byte offsets (inclusive) | DATA part | Meaning |
| --- | --- | --- |
| 36–39 | CSDW | bits 31–10 reserved; bit 9 FRMT=0; bit 8 SRCC=1; bits 7–0 raw version 0E |
| 40–52 | TMATS text | COMMENT:demo; |

Setup CSDW = 0E 01 00 00 (little-endian 0x0000010E): bit 8 SRCC=1, bit 9 FRMT=0 (ASCII); low byte 0E is retained literally. Text = `COMMENT:demo;`. The layout premise is explicit 106-24R1, not inferred from that byte.

Filler at 53–54: **2 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 55: stored **3C**, recomputed **3C**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

### Following time packet

File offset 56; 36 bytes. Full primary header:

```text
00000038: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
00000048: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Stored value |
| --- | --- | --- |
| 56–57 | Sync | 0xEB25 (25 EB on wire) |
| 58–59 | Channel | 7 |
| 60–63 | Packet length | 36 |
| 64–67 | DATA length | 10 |
| 68–68 | Header data-type revision | 0x06 |
| 69–69 | Sequence | 11 |
| 70–70 | Flags | 0x01; secondary false; DATA checksum 8-bit |
| 71–71 | Data type | 0x11 |
| 72–77 | Relative time counter | 00 00 00 00 00 00 (not a UTC claim) |
| 78–79 | Primary header checksum | stored 0x0761; recomputed 0x0761 |

DATA at 80–89:

```text
00000050: 11 00 00 00 00 00 00 00 00 00
```

Time Format1 DATA: its own CSDW is 11 00 00 00, followed by six zero bytes in the supported day-format shape. These are not setup SRCC/FRMT bits. No calendar, UTC, clock-lock or time-value validity is claimed.

Filler at 90–90: **1 copies of 00**, exactly (compressed hex notation). Every one of these bytes is included in a declared DATA checksum.

8-bit DATA checksum at 91: stored **11**, recomputed **11**. It covers CSDW/body/filler, excluding both headers and the checksum itself.

## Keeping this guide checked

The fixture builder is `crates/irig106-tmats/src/phase_trust/guide_examples.rs`. Its snapshot test constructs every byte, runs the real core reader and source-bound tmats trust views, asserts the policy results, and compares this entire document. To regenerate deliberately: `TMATS_UPDATE_TRUST_GUIDE=1 cargo test -p irig106-tmats --lib generated_time_seal_guide`. Ordinary test runs only compare and fail on drift. The future-authorization case tests the actual production default helper, explicitly separate from the ordinary current-reader byte outcome. Dispatch of a nonexistent future core enum variant cannot be exercised at runtime with this pin; that is not claimed coverage. Phase transitions, witness storage, actual host allocation/work gates and record classification remain separate implementation/review steps.
