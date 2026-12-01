# When a time packet can close setup text

## Overview

A time seal fixes where a candidate's setup text ends so later fragments cannot be joined backward into it. This guide explains when a time packet can supply that boundary. Structural completeness, governing adoption and usable field values are assessed separately.

All examples below are **synthetic and hand-built**, not captured recordings. Their byte fixtures run through the actual core reader and source-bound tmats trust views, then snapshot-check this entire guide. Results are local trust readings, not claimed CLI output or complete record-producer demonstrations.

### Cases at a glance

Each outcome is conditional on the remaining source/session/phase guards. The first SRCC bit means the bit on the actual first fragment; a later fragment cannot repair it.

| Synthetic example | Situation | Setup SRCC proof | Following marker trust | Outcome |
| --- | --- | --- | --- | --- |
| 1. Ordinary small packets | Short setup and time packets | Supported locally | Supported locally | Local dimensions allow a boundary |
| 2. A following header confirms a large packet's end | Large time packet + next header | Supported locally | Supported locally | Following header corroborates framing |
| 3. The last packet ends at checked file EOF | Large final time packet + stable EOF | Supported locally | Supported locally | Checked exact EOF counts; label retained |
| 4. Large streaming delivery does not establish a seal | Large time packet + streaming permission | Supported locally | Withheld | Bytes retained; no positive sealing support |
| 5. Future size authorizations require review | Hypothetical future authorization | Supported locally | Current baseline supported; hypothetical future withheld | Unknown future kind needs review |
| 6. Failed DATA leaves ordering visible but withholds SRCC | Short setup and time packets | Withheld | Supported locally | Header order stands; failed DATA blocks SRCC |
| 7. Not checked is unavailable, not failed | Short setup and time packets | Withheld | Supported locally | Header order stands; NotChecked is unavailable |
| 8. No DATA checksum was declared | Short setup and time packets | Supported locally | Supported locally | No DATA check declared; other guards still apply |
| 9. A secondary-only failure does not cover the setup bit | Short setup and time packets | Supported locally | Supported locally | Secondary-only failure stays a separate finding |
| 10. The first setup packet also needs framing support | Large setup on ordinary soft-limit path | Withheld | Supported locally | Verified DATA does not replace setup framing |

### How to read the examples

**Standard says** labels describe bytes and requirements printed in the standard. **tmats policy** labels identify owner-approved choices (the [ADR-0042 trust C tables](../adr/0042-phase-trust-c.md), approved under [ADR-0033](../adr/0033-owner-signoff-and-independent-ai-interpretation-review.md)) and derivations recorded in ADR-0042 (examples 6 and 10). The first-SRCC framing composition in example 10 is a coordinator-ruled derivation layered on the owner's generic Q1 wording, not a separate row shown to the owner. The later ruling was reported to the owner without objection, but was not explicitly approved by the owner. The examples keep all original bytes, qualifications and findings; integrity alone never makes text Incomplete (INT-034/051).

We explicitly supply a 106-24R1 packet-layout premise. RCCVER describes the compliance release of following recorded data; it does not discover that premise or select a validation basis. Most examples use setup channel 0 and time channel 7. Example 10 deliberately uses non-conforming setup placement on channel 7, with time on channel 8, to exercise core's ordinary soft-limit path without a legacy allowance. A conforming 106-17+ setup on channel 0 uses core's setup allowance; this stress case is not an ordinary conforming recording. The channel-use standard reference appears beside that example's bytes.

Offsets are decimal in tables and hexadecimal at the left of dump lines; ranges are inclusive. Structural fields are little-endian. The chosen native order of the synthetic time words is little-endian too; general packet DATA otherwise retains its native order (§11.1, p. 11-1). Long zero filler is compressed as an exact repetition count. The large time-packet examples intentionally exceed the printed 524,288-byte time-packet limit by four bytes, so they are policy stress cases, not conforming-size examples.

The printed recomputed checksums are fixture-authoring calculations. Production tmats uses core's evidence and never recalculates a checksum to turn NotChecked into Verified. All illustrated primary-header sums match; the failed rows show a bad stored checksum next to its correct arithmetic sum. The snippets are not complete compliant recordings; minimum setup attributes, configuration-change event context, physical clock lock and calendar validity are not certified here.

### Glossary

| Term | Meaning in this guide |
| --- | --- |
| CSDW | Channel-Specific Data Word: control bytes at the start of a packet's DATA. |
| SRCC | Setup Record Configuration Change: setup-CSDW bit 8. Positive update eligibility uses the actual first fragment. |
| FRMT | Setup-CSDW bit 9: 0 for Chapter 9 ASCII, 1 for XML. It differs from the time packet's FMT field. |
| RCCVER | Setup-CSDW bits 7–0: the release applying to following recorded data. It is separate from header Data Type Version and validation basis. |
| Secondary header | Optional 12-byte header after the mandatory 24-byte primary header; contains time, reserved bytes and its own checksum. |
| DATA checksum | Optional checksum over CSDW/body plus filler; it excludes both headers and itself. |
| Header checksum | Mandatory 16-bit sum of primary-header words, excluding its own word. |
| WithinSoft | Core delivered the packet within its ordinary size allowance. |
| NextHeader | Core corroborated an oversized packet's declared end with a following structural header. |
| Unconfirmed(ExactEof) | Core delivered the final packet at a stable, checked source end, without a following-header corroboration; the label stays visible. |
| StreamOptIn | The caller permitted oversized streaming delivery; trust C withholds positive phase-framing support. |
| NotChecked / Failed | NotChecked means verification was not performed; Failed means a declared check did not match. They remain distinct. |
| Ordering fact | The readable header says Format1; this alone is not a clean initial-prefix proof. |
| Phase | The initial-session or first-SRCC update context in which closure evidence is evaluated. |
| Seal | A boundary fixing the candidate text extent; it is not completeness, governing adoption or field usability. |

### Verified sources

Citations beside each breakout were checked against archived IRIG 106-24R1 PDFs, not recalled from memory. Chapter 11 SHA-256 is `0f63792dcac39f6010df371ee0afc46a396017918f4155cba9ebab6c2d6d263e`; Chapter 9 SHA-256 is `dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`. Printed pages differ from PDF page numbers; citation links target the PDF page. The [source audit](../research/2026-12-01-trust-guide-source-audit.md) records the inventory bindings and checked passages.

## Synthetic example 1: Ordinary small packets

A short setup packet is followed by a short time packet, and both declared DATA checksums match. The reader delivers both under its normal size allowance. The local trust checks support using the time packet as a boundary once the remaining phase requirements are met.

### Setup packet

File offset 0, packet length 44 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 44 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF66C; recomputed 0xF66C | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–27 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 28–40 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 41–42 | Filler | 2 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 43–43 | 8-bit DATA checksum | stored 3C; recomputed 3C; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### Following time packet

File offset 44, packet length 36 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 44–45 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 46–47 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 48–51 | Packet Length | 36 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 52–55 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 56–56 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 57–57 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 58–58 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 59–59 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 60–65 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 66–67 | Header Checksum | stored 0x0761; recomputed 0x0761 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000044: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 68–71 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 68–71 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 72–73 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 74–75 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 76–77 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 78–78 | Filler | 1 copy of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 79–79 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `Verified` |
| First-bit proof supported locally | `true` |
| Setup source framing | `WithinSoft` |
| Original setup DATA evidence | `Verified { width: 1, value: 60 }` |
| Original setup secondary evidence | `None` |
| Following time framing | `WithinSoft` |
| Marker proof supported locally | `true` |
| Marker DATA / secondary checks | `Passed` / `NotApplicable` |
| Original marker authorization | `WithinSoft` |

### Why

**tmats policy:** All local marker dimensions and the source's framing support are satisfied. The source-bound first-bit reading is supported too. Phase eligibility, exact extent closure and record qualification still require their respective producers.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Synthetic example 2: A following header confirms a large packet's end

A deliberately oversized time packet is followed by another complete time packet. The next header corroborates the declared end of the large packet, which matters to the reader's size authorization. tmats accepts that corroboration for framing and retains its offset; the packet still exceeds the standard's printed time-packet size limit.

### Setup packet

File offset 0, packet length 44 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 44 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF66C; recomputed 0xF66C | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–27 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 28–40 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 41–42 | Filler | 2 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 43–43 | 8-bit DATA checksum | stored 3C; recomputed 3C; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### Following time packet

File offset 44, packet length 524292 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
0000002C: 25 EB 07 00 04 00 08 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 49 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 44–45 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 46–47 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 48–51 | Packet Length | 524292 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 52–55 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 56–56 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 57–57 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 58–58 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 59–59 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 60–65 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 66–67 | Header Checksum | stored 0x0749; recomputed 0x0749 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000044: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 68–71 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 68–71 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 72–73 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 74–75 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 76–77 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 78–524334 | Filler | 524257 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 524335–524335 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

**Standard size limit:** [IRIG 106-24R1 Chapter 11, §11.2.1 c, Table 11-3, p. 11-4](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=12) lists a maximum of 524,288 bytes for a time packet. This 524,292-byte stress fixture exceeds that limit by four bytes. Its reader authorization and local trust result do not assert standards conformance; it is retained to explain the owner's boundary policy.

### Additional time packet whose header corroborates the end

File offset 524336, packet length 36 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00080030: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0C 01 11
00080040: 00 00 00 00 00 00 61 08
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 524336–524337 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 524338–524339 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 524340–524343 | Packet Length | 36 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 524344–524347 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 524348–524348 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 524349–524349 | Sequence Number | 12 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 524350–524350 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 524350–524350 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 524350–524350 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 524350–524350 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 524350–524350 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 524351–524351 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 524352–524357 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 524358–524359 | Header Checksum | stored 0x0861; recomputed 0x0861 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00080048: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 524360–524363 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 524360–524363 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 524360–524363 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 524360–524363 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524360–524363 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524360–524363 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524364–524365 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524366–524367 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524368–524369 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 524370–524370 | Filler | 1 copy of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 524371–524371 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `Verified` |
| First-bit proof supported locally | `true` |
| Setup source framing | `WithinSoft` |
| Original setup DATA evidence | `Verified { width: 1, value: 60 }` |
| Original setup secondary evidence | `None` |
| Following time framing | `NextHeader { offset: 524336 }` |
| Marker proof supported locally | `true` |
| Marker DATA / secondary checks | `Passed` / `NotApplicable` |
| Original marker authorization | `NextHeader { offset: 524336 }` |

### Why

**tmats policy:** NextHeader is an accepted phase-framing authorization. The corroborating header offset remains in the original evidence; it does not insert that packet into TMATS text.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Synthetic example 3: The last packet ends at checked file EOF

The large time packet is the final packet in a stable, seek-checked source, and its declared end matches the checked file size. That supplies a known end without a following header. tmats accepts this framing evidence while keeping the Unconfirmed(ExactEof) label; this is a synthetic size-stress case, not a normal-size time packet.

### Setup packet

File offset 0, packet length 44 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 44 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF66C; recomputed 0xF66C | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–27 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 28–40 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 41–42 | Filler | 2 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 43–43 | 8-bit DATA checksum | stored 3C; recomputed 3C; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### Following time packet

File offset 44, packet length 524292 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
0000002C: 25 EB 07 00 04 00 08 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 49 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 44–45 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 46–47 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 48–51 | Packet Length | 524292 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 52–55 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 56–56 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 57–57 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 58–58 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 59–59 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 60–65 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 66–67 | Header Checksum | stored 0x0749; recomputed 0x0749 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000044: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 68–71 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 68–71 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 72–73 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 74–75 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 76–77 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 78–524334 | Filler | 524257 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 524335–524335 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

**Standard size limit:** [IRIG 106-24R1 Chapter 11, §11.2.1 c, Table 11-3, p. 11-4](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=12) lists a maximum of 524,288 bytes for a time packet. This 524,292-byte stress fixture exceeds that limit by four bytes. Its reader authorization and local trust result do not assert standards conformance; it is retained to explain the owner's boundary policy.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `Verified` |
| First-bit proof supported locally | `true` |
| Setup source framing | `WithinSoft` |
| Original setup DATA evidence | `Verified { width: 1, value: 60 }` |
| Original setup secondary evidence | `None` |
| Following time framing | `ExactEof` |
| Marker proof supported locally | `true` |
| Marker DATA / secondary checks | `Passed` / `NotApplicable` |
| Original marker authorization | `Unconfirmed(ExactEof)` |

### Why

**tmats policy:** Trust C accepts the stable, seek-checked exact end while retaining Unconfirmed(ExactEof). Required phase/session and source-inventory proof is still separate.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Synthetic example 4: Large streaming delivery does not establish a seal

The caller permits a large packet through the streaming reader, which does not perform the seek-checked corroboration used in the previous examples. Its checksum can still match. tmats keeps the bytes and StreamOptIn label but withholds framing support for a seal; it does not call the packet damaged.

### Setup packet

File offset 0, packet length 44 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 44 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF66C; recomputed 0xF66C | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–27 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 28–40 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 41–42 | Filler | 2 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 43–43 | 8-bit DATA checksum | stored 3C; recomputed 3C; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### Following time packet

File offset 44, packet length 524292 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
0000002C: 25 EB 07 00 04 00 08 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 49 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 44–45 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 46–47 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 48–51 | Packet Length | 524292 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 52–55 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 56–56 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 57–57 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 58–58 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 59–59 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 60–65 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 66–67 | Header Checksum | stored 0x0749; recomputed 0x0749 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000044: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 68–71 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 68–71 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 72–73 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 74–75 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 76–77 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 78–524334 | Filler | 524257 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 524335–524335 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

**Standard size limit:** [IRIG 106-24R1 Chapter 11, §11.2.1 c, Table 11-3, p. 11-4](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=12) lists a maximum of 524,288 bytes for a time packet. This 524,292-byte stress fixture exceeds that limit by four bytes. Its reader authorization and local trust result do not assert standards conformance; it is retained to explain the owner's boundary policy.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `Verified` |
| First-bit proof supported locally | `true` |
| Setup source framing | `WithinSoft` |
| Original setup DATA evidence | `Verified { width: 1, value: 60 }` |
| Original setup secondary evidence | `None` |
| Following time framing | `WithheldStreamOptIn` |
| Marker proof supported locally | `false` |
| Marker DATA / secondary checks | `Passed` / `NotApplicable` |
| Original marker authorization | `StreamOptIn` |

### Why

**tmats policy:** Explicit streaming permission allows delivery, but trust C withholds its use as positive phase-framing evidence. A matching DATA checksum does not supply the missing boundary corroboration.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Synthetic example 5: Future size authorizations require review

A future core release could introduce another authorization kind. No bytes can make current core 0.3.0 emit a nonexistent enum variant, so the packets below show the ordinary baseline. The separately tested production fallback withholds an unknown future kind; no packet evidence is overwritten to manufacture that outcome.

### Setup packet

File offset 0, packet length 44 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 44 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF66C; recomputed 0xF66C | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–27 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 28–40 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 41–42 | Filler | 2 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 43–43 | 8-bit DATA checksum | stored 3C; recomputed 3C; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### Following time packet

File offset 44, packet length 36 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 44–45 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 46–47 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 48–51 | Packet Length | 36 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 52–55 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 56–56 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 57–57 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 58–58 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 59–59 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 60–65 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 66–67 | Header Checksum | stored 0x0761; recomputed 0x0761 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000044: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 68–71 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 68–71 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 72–73 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 74–75 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 76–77 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 78–78 | Filler | 1 copy of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 79–79 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `Verified` |
| First-bit proof supported locally | `true` |
| Setup source framing | `WithinSoft` |
| Original setup DATA evidence | `Verified { width: 1, value: 60 }` |
| Original setup secondary evidence | `None` |
| Following time framing | `WithinSoft` |
| Marker proof supported locally | `true` |
| Marker DATA / secondary checks | `Passed` / `NotApplicable` |
| Original marker authorization | `WithinSoft` |

Hypothetical future qualification: the separately tested production fallback is `UnavailableFuture`, supports framing `false`. Current core reports WithinSoft for the actual baseline bytes above; no new variant or PacketInfo was fabricated.

### Why

**tmats policy:** A new authorization kind is withheld until reviewed. Current core cannot emit that future kind; the source-bound baseline and production fallback result are kept separate here.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Synthetic example 6: Failed DATA leaves ordering visible but withholds SRCC

Only the setup packet's stored DATA checksum is intentionally wrong. Its checked primary header still identifies Format1, so the ordering fact remains visible. tmats retains the readable SRCC=1 and failed checksum, but does not use that bit to establish update eligibility; a good following time packet cannot repair the missing proof.

### Setup packet

File offset 0, packet length 44 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 44 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF66C; recomputed 0xF66C | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–27 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 28–40 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 41–42 | Filler | 2 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 43–43 | 8-bit DATA checksum | stored 3D; recomputed 3C; mismatch | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### Following time packet

File offset 44, packet length 36 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 44–45 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 46–47 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 48–51 | Packet Length | 36 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 52–55 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 56–56 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 57–57 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 58–58 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 59–59 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 60–65 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 66–67 | Header Checksum | stored 0x0761; recomputed 0x0761 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000044: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 68–71 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 68–71 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 72–73 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 74–75 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 76–77 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 78–78 | Filler | 1 copy of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 79–79 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `Failed` |
| First-bit proof supported locally | `false` |
| Setup source framing | `WithinSoft` |
| Original setup DATA evidence | `Mismatch { width: 1, stored: 61, computed: 60 }` |
| Original setup secondary evidence | `None` |
| Following time framing | `WithinSoft` |
| Marker proof supported locally | `true` |
| Marker DATA / secondary checks | `Passed` / `NotApplicable` |
| Original marker authorization | `WithinSoft` |

### Why

**tmats policy:** DERIVED ordering fact: DATA excludes the primary header, so the readable Format1 type still counts for prefix ordering (INT-045/051/034). The failed DATA qualification withholds positive SRCC proof (trust C / INT-052), without deleting text or inventing Incomplete.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Synthetic example 7: Not checked is unavailable, not failed

The fixture checksum is correct, but the reader is deliberately configured not to verify DATA. This matters because matching numbers in a teaching calculation are not reader verification. tmats reports NotChecked, keeps the Format1 ordering fact, and withholds SRCC eligibility as unavailable; the following time packet declares no DATA checksum to keep this example focused on the setup packet.

### Setup packet

File offset 0, packet length 44 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 6C F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 44 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF66C; recomputed 0xF66C | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–27 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 28–40 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 41–42 | Filler | 2 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 43–43 | 8-bit DATA checksum | stored 3C; recomputed 3C; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### Following time packet

File offset 44, packet length 36 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 00 11
0000003C: 00 00 00 00 00 00 60 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 44–45 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 46–47 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 48–51 | Packet Length | 36 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 52–55 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 56–56 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 57–57 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Packet Flags | 0x00 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 58–58 | Flags bits 1–0 | 00: no DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 59–59 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 60–65 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 66–67 | Header Checksum | stored 0x0760; recomputed 0x0760 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000044: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 68–71 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 68–71 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 72–73 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 74–75 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 76–77 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 78–79 | Filler | 2 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| — | DATA checksum | Absent (zero checksum bytes); flags bits 1–0 are 00 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g / 11.2.1.4, pp. 11-9 / 11-11](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `NotChecked` |
| First-bit proof supported locally | `false` |
| Setup source framing | `WithinSoft` |
| Original setup DATA evidence | `NotChecked` |
| Original setup secondary evidence | `None` |
| Following time framing | `WithinSoft` |
| Marker proof supported locally | `true` |
| Marker DATA / secondary checks | `NotApplicable` / `NotApplicable` |
| Original marker authorization | `WithinSoft` |

### Why

**tmats policy:** NotChecked is unavailable evidence, distinct from a failed check. tmats does not recompute the checksum to overrule core. Header ordering remains readable; the positive first-bit proof stays withheld.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Synthetic example 8: No DATA checksum was declared

The setup header declares no DATA checksum. That is absence of an applicable check, not a successful verification and not an unchecked declared checksum. With the other local guards satisfied, tmats allows the readable first SRCC bit to count; the following time packet is checked independently.

### Setup packet

File offset 0, packet length 44 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 00 00 2C 00 00 00 11 00 00 00 09 0A 00 01
00000010: 00 00 00 00 00 00 6B F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 44 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x00 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 00: no DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF66B; recomputed 0xF66B | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–27 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 28–40 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 41–43 | Filler | 3 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| — | DATA checksum | Absent (zero checksum bytes); flags bits 1–0 are 00 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g / 11.2.1.4, pp. 11-9 / 11-11](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### Following time packet

File offset 44, packet length 36 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
0000002C: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
0000003C: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 44–45 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 46–47 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 48–51 | Packet Length | 36 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 52–55 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 56–56 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 57–57 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 58–58 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 58–58 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 59–59 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 60–65 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 66–67 | Header Checksum | stored 0x0761; recomputed 0x0761 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000044: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 68–71 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 68–71 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 68–71 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 68–71 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 72–73 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 74–75 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 76–77 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 78–78 | Filler | 1 copy of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 79–79 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `NotApplicable` |
| First-bit proof supported locally | `true` |
| Setup source framing | `WithinSoft` |
| Original setup DATA evidence | `Absent` |
| Original setup secondary evidence | `None` |
| Following time framing | `WithinSoft` |
| Marker proof supported locally | `true` |
| Marker DATA / secondary checks | `Passed` / `NotApplicable` |
| Original marker authorization | `WithinSoft` |

### Why

**tmats policy:** No declared DATA checksum means no applicable DATA check, rather than verification success. The literal bit may count when framing and the other phase guards are satisfied.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Synthetic example 9: A secondary-only failure does not cover the setup bit

The setup packet has a secondary header whose checksum is intentionally wrong; its reserved bytes are zero and its DATA checksum is good. The two checks cover different bytes. tmats retains the secondary failure separately and still allows the first SRCC bit to count, because that bit is in the DATA CSDW rather than the secondary header.

### Setup packet

File offset 0, packet length 56 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 00 00 38 00 00 00 11 00 00 00 09 0A 81 01
00000010: 00 00 00 00 00 00 F8 F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 56 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x81 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 1: secondary header present | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF6F8; recomputed 0xF6F8 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### Secondary header hex

```text
00000018: 00 00 00 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–31 | Secondary Time | 00 00 00 00 00 00 00 00; Chapter 4-format fixture value 0 | [IRIG 106-24R1 Chapter 11, §11.2.1.2 a, Figure 11-4, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |
| 32–33 | Reserved | 00 00; zero as required | [IRIG 106-24R1 Chapter 11, §11.2.1.2 b, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |
| 34–35 | Secondary Header Checksum | stored 0x0001; recomputed byte sum 0x0000; mismatch | [IRIG 106-24R1 Chapter 11, §11.2.1.2 c, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

**Standard says:** this checksum covers the secondary-header bytes, excluding its checksum word. The setup CSDW is outside that coverage. **tmats policy:** preserve core's selected failed reading and the alternative raw reading; do not choose a different checksum interpretation (ADR-0036 / core RDG-008).

#### DATA hex

```text
00000024: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000034: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 36–39 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 36–39 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 36–39 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 36–39 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 36–39 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 40–52 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 53–54 | Filler | 2 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 55–55 | 8-bit DATA checksum | stored 3C; recomputed 3C; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### Following time packet

File offset 56, packet length 36 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000038: 25 EB 07 00 24 00 00 00 0A 00 00 00 06 0B 01 11
00000048: 00 00 00 00 00 00 61 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 56–57 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 58–59 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 60–63 | Packet Length | 36 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 64–67 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 68–68 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 69–69 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 70–70 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 70–70 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 70–70 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 70–70 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 70–70 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 71–71 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 72–77 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 78–79 | Header Checksum | stored 0x0761; recomputed 0x0761 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000050: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 80–83 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 80–83 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 80–83 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 80–83 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 80–83 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 80–83 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 84–85 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 86–87 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 88–89 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 90–90 | Filler | 1 copy of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 91–91 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `Verified` |
| First-bit proof supported locally | `true` |
| Setup source framing | `WithinSoft` |
| Original setup DATA evidence | `Verified { width: 1, value: 60 }` |
| Original setup secondary evidence | `Some(SecondaryIntegrity { stored: 1, byte_sum: 0, word_sum: 0, reserved: 0 })` |
| Following time framing | `WithinSoft` |
| Marker proof supported locally | `true` |
| Marker DATA / secondary checks | `Passed` / `NotApplicable` |
| Original marker authorization | `WithinSoft` |

### Why

**tmats policy:** The failed secondary check does not cover the setup CSDW; the applicable DATA check passes. Preserve the separate secondary finding and allow this first-bit dimension, without changing any other phase rule.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Synthetic example 10: The first setup packet also needs framing support

This deliberately non-conforming reader-admission stress case puts a 106-24R1 setup packet on channel 7. That placement takes core 0.3.0's ordinary soft-limit path with legacy setup allowance disabled; it is not normal conforming setup placement. The reader delivers it under StreamOptIn, and DATA is Verified with SRCC=1 still readable. tmats nevertheless withholds the positive first-bit proof because its source framing is withheld; the following short time packet on channel 8 cannot replace that source proof.

### Setup packet

File offset 0, packet length 524292 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00000000: 25 EB 07 00 04 00 08 00 11 00 00 00 09 0A 01 01
00000010: 00 00 00 00 00 00 53 F6
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 0–1 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 2–3 | Channel ID | 7 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7 | Packet Length | 524292 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 8–11 | Data Length | 17 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12–12 | Data Type Version | 0x09; listed current version for type 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 13–13 | Sequence Number | 10 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 14–14 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 14–14 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 15–15 | Data Type | 0x01: Computer-Generated Data Format 1 / Setup Record | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 22–23 | Header Checksum | stored 0xF653; recomputed 0xF653 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
00000018: 0E 01 00 00 43 4F 4D 4D 45 4E 54 3A 64 65 6D 6F
00000028: 3B
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 24–27 | Setup CSDW | 0E 01 00 00; little-endian word 0x0000010E | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 31–10 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 9: FRMT | 0 = Chapter 9 ASCII | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bit 8: SRCC | 1 = setup configuration changed | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34, p. 11-50](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 24–27 | CSDW bits 7–0: RCCVER | 0x0E = RCC 106-22; distinct from Data Type Version | [IRIG 106-24R1 Chapter 11, §11.2.7.2 a, Figure 11-34 p. 11-50; value list p. 11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58) |
| 28–40 | TMATS text | COMMENT:demo; (ASCII teaching snippet) | [IRIG 106-24R1 Chapter 9, §9.4.2, p. 9-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=9) |

The physical layout premise is explicitly 106-24R1. The printed RCCVER value describes compliance of following recorded data; it does not discover or select the layout premise or a validation basis. **tmats policy:** keep the literal version and separate its meaning/basis under INT-012/016/017 and ADR-0028.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 41–524290 | Filler | 524250 copies of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 524291–524291 | 8-bit DATA checksum | stored 3C; recomputed 3C; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

**Standard says:** [IRIG 106-24R1 Chapter 11, §11.2.1.1 b(2), Reserved Channel ID, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) reserves channel 0 for Format 1 setup / Format 4 streaming configuration records as of 106-17. This example deliberately places its 106-24R1 setup packet on channel 7 and is a **non-conforming reader-admission stress case**, not normal setup placement. A conforming 106-17+ setup on channel 0 uses core's setup allowance. This StreamOptIn first-setup row therefore concerns legacy/non-conforming placement or a policy where that allowance does not apply; it is not the normal conforming channel-0 path.

### Following time packet

File offset 524292, packet length 36 bytes.

**Standard says:** the version-1 primary header is 24 bytes; its fixed field positions and little-endian structures are defined by [IRIG 106-24R1 Chapter 11, §11.2.1.1, Packet Header, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) and [IRIG 106-24R1 Chapter 11, §11.1, General byte orientation, p. 11-1; Table 11-2, p. 11-3](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=9).

#### Primary header hex

```text
00080004: 25 EB 08 00 24 00 00 00 0A 00 00 00 06 0B 01 11
00080014: 00 00 00 00 00 00 62 07
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 524292–524293 | Packet Sync Pattern | 25 EB = 0xEB25 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 a, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 524294–524295 | Channel ID | 8 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 b, p. 11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 524296–524299 | Packet Length | 36 bytes, including headers/body/trailer | [IRIG 106-24R1 Chapter 11, §11.2.1.1 c, pp. 11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 524300–524303 | Data Length | 10 bytes; excludes filler/checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 d, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 524304–524304 | Data Type Version | 0x06; listed current version for type 0x11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 e, Table 11-4, p. 11-6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 524305–524305 | Sequence Number | 11 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 f, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 524306–524306 | Packet Flags | 0x01 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 524306–524306 | Flags bit 7 | 0: secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 524306–524306 | Flags bits 6 / 5 / 4 | 0 / 0 / 0: IPTS time source 0 = Packet header 48-bit RTC; no RTC-sync or overflow flag asserted | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, pp. 11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) |
| 524306–524306 | Flags bits 3–2 | 00: Chapter 4 secondary-time selector; inactive when secondary header absent | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 524306–524306 | Flags bits 1–0 | 01: 8-bit DATA checksum | [IRIG 106-24R1 Chapter 11, §11.2.1.1 g, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 524307–524307 | Data Type | 0x11: Time Data Format 1 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 h, Table 11-4, p. 11-6; field text p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 524308–524313 | Relative Time Counter | 00 00 00 00 00 00 (fixture counter value 0) | [IRIG 106-24R1 Chapter 11, §11.2.1.1 i, p. 11-9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=17) |
| 524314–524315 | Header Checksum | stored 0x0762; recomputed 0x0762 | [IRIG 106-24R1 Chapter 11, §11.2.1.1 j, p. 11-10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |

#### DATA hex

```text
0008001C: 11 00 00 00 00 00 00 00 01 00
```

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 524316–524319 | Time CSDW | [11, 00, 00, 00]; word 0x00000011 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 524316–524319 | CSDW bits 31–16 | Reserved = 0 | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; field definitions pp. 11-24–25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31) |
| 524316–524319 | CSDW bits 15–12: ITS | 0000 = IRIG TCG freewheeling reading | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-12 p. 11-23; ITS definitions p. 11-24](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=32) |
| 524316–524319 | CSDW bits 11–8: DATE | 0000; bit 9=0 day format, bit 8=0 non-leap-year indication; bits 11–10 reserved zero | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, Figure 11-13 and DATE definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524316–524319 | CSDW bits 7–4: FMT | 0x1 = IRIG-A | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, FMT definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524316–524319 | CSDW bits 3–0: SRC | 0x1 = External | [IRIG 106-24R1 Chapter 11, §11.2.3.2 a, SRC definitions, p. 11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524320–524321 | Day-format word 1 | 00 00: TSn=0, Sn=0, Hmn=0, Tmn=0 (seconds / fractional seconds) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524322–524323 | Day-format word 2 | 00 00: THn=0, Hn=0, TMn=0, Mn=0 (hours / minutes) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| 524324–524325 | Day-format word 3 | 01 00: HDn=0, TDn=0, Dn=1 (day 001) | [IRIG 106-24R1 Chapter 11, §11.2.3.2 b, Figure 11-13 p. 11-25; Table 11-16 p. 11-26](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |

The synthetic native word order is little-endian. These annotations describe the chosen bytes; tmats' trust view does not decode calendar/UTC values or establish clock lock. **tmats policy:** marker checks and clock availability remain separate under INT-045.

#### Trailer annotation

| File byte offsets (inclusive) | Field | Bytes or meaning | Standard reference |
| --- | --- | --- | --- |
| 524326–524326 | Filler | 1 copy of 00, exactly (compressed hex notation) | [IRIG 106-24R1 Chapter 11, §11.2.1.4 a, filler purpose p. 11-11; permitted values p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |
| 524327–524327 | 8-bit DATA checksum | stored 12; recomputed 12; match | [IRIG 106-24R1 Chapter 11, §11.2.1.4 / 11.2.1.4 b, coverage p. 11-11; 8-bit field p. 11-12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19) |

**Standard says:** a declared DATA checksum includes CSDW/body and filler, excluding the primary header, optional secondary header and checksum itself. A secondary checksum has separate coverage.

### What tmats reports

| Local result | Reported reading |
| --- | --- |
| Per-packet Format1 header fact used for prefix ordering | `true` |
| First setup SRCC | `Present(true)` |
| Setup DATA trust | `Verified` |
| First-bit proof supported locally | `false` |
| Setup source framing | `WithheldStreamOptIn` |
| Original setup DATA evidence | `Verified { width: 1, value: 60 }` |
| Original setup secondary evidence | `None` |
| Following time framing | `WithinSoft` |
| Marker proof supported locally | `true` |
| Marker DATA / secondary checks | `Passed` / `NotApplicable` |
| Original marker authorization | `WithinSoft` |

### Why

**tmats policy:** DERIVED composition; not separately shown to the owner as a decision row. The later coordinator ruling was reported to the owner without objection, not explicitly approved. The coordinator ruled that Q1's framing dimension applies to any packet used in the phase proof. Together with INT-045's untrusted-first-SRCC guard, this supplies the framing requirement on the bit's source. Verified DATA does not replace source-framing support. The DATA-absent row also remains subject to all other guards.

Project references: [ADR-0042 trust C](../adr/0042-phase-trust-c.md), [INT-045 phase/marker guards](../INTERPRETATIONS.md#int-045), [INT-034 source/integrity distinction](../INTERPRETATIONS.md#int-034), [INT-051 integrity findings](../INTERPRETATIONS.md#int-051), and [INT-052 SRCC evidence](../INTERPRETATIONS.md#int-052). The source-framing requirement for the first bit is the [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition). These are project trust decisions; the standard's byte layouts and checksum coverage do not themselves select this composition.

## Keeping this guide checked

The fixture builder is `crates/irig106-tmats/src/phase_trust/guide_examples.rs`. Its snapshot test builds every byte, runs the actual core reader and source-bound tmats trust views, asserts the policy outcomes, and compares this complete document. Regenerate deliberately with `TMATS_UPDATE_TRUST_GUIDE=1 cargo test -p irig106-tmats --lib generated_time_seal_guide`; ordinary tests only compare and fail on drift. The future row tests the production fallback separately; dispatch of a nonexistent future core enum cannot be exercised at this pin. Phase transitions, witness storage, actual host allocation/work gates and record qualification remain separate implementation/review steps.
