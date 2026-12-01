# Trust C guide: archived source audit

The guide is synthetic and hand-built. Its fixture generator checks actual
core/tmats readings and snapshots the complete rendered guide. This audit
records the sources read for the annotations; no source citation was supplied
from memory. Printed page numbers below differ from PDF viewer page numbers.

## Pinned sources

- [106-24R1 Chapter 11 archived PDF](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf): SHA-256
  `0f63792dcac39f6010df371ee0afc46a396017918f4155cba9ebab6c2d6d263e`,
  equal to the [historical CSDW inventory](2026-11-27-historical-csdw-layout-sources.md).
- [106-24R1 Chapter 9 archived PDF](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf): SHA-256
  `dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`,
  equal to [registry provenance](../../registry/source/g-p-df.provenance.json).

Both PDFs were downloaded, hashed and their relevant passages extracted and
read for this revision. Guide references link the archived PDF and target its
viewer page, while labels state the printed page.

| Verified passage | Printed page | PDF page | Application |
| --- | --- | --- | --- |
| Chapter 11 §11.1; Table 11-2 | 11-1; 11-3 | 9; 11 | Structural byte orientation and primary-header layout; general DATA retains native order |
| §11.2.1 c, Table 11-3 | 11-4 | 12 | Time packet maximum 524,288; large guide time fixtures exceed it deliberately |
| §11.2.1 e | 11-5 | 13 | Packets contain DATA; corroborating packet also contains DATA |
| §11.2.1.1 b(2) | 11-5 | 13 | Reserved channel 0; example 10 explicitly labels its non-conforming setup placement |
| §11.2.1.1 a–d | 11-5–6 | 13–14 | Sync, channel, packet/data lengths |
| §11.2.1.1 e, Table 11-4 | 11-6 | 14 | Data Type Version: Setup Record 09, Time Format 1 06 |
| §11.2.1.1 f–i | 11-8–9 | 16–17 | Sequence, flags, data type and RTC; flag bit 7, bits 3–2 and bits 1–0 kept separate |
| §11.2.1.1 j | 11-10 | 18 | Primary-header 16-bit word checksum |
| §11.2.1.2 a–c, Figure 11-4 | 11-10 | 18 | Secondary time, zero reserved word and byte-sum checksum coverage |
| §11.2.1.4; a–b | 11-11–12 | 19–20 | DATA/filler coverage and permitted filler values; optional 8-bit checksum |
| §11.2.3.2 a, Figure 11-12 | 11-23–25 | 31–33 | Time CSDW: ITS, DATE, FMT and SRC separately |
| Figure 11-13; §11.2.3.2 b, Table 11-16 | 11-25–26 | 33–34 | Three day-format words and units; chosen day 001 at 00:00:00.000 |
| §11.2.7.2 a, Figure 11-34 and RCCVER list | 11-50–51 | 58–59 | Setup FRMT bit 9, SRCC bit 8, RCCVER bits 7–0; 0E means RCC 106-22 |
| Chapter 9 §9.4.2 | 9-3 | 9 | Standalone COMMENT teaching snippet |

The setup and time fields are byte facts from these sources. Authorization
composition, first-SRCC proof and the distinction between a local trust reading
and a complete phase verdict are **tmats policy** under INT-045/051/034/052 and
[ADR-0042](../adr/0042-phase-trust-c.md), explicitly identified next to each
example's result. No edition is inferred from RCCVER, a checksum or successful
parsing. No calendar/clock lock, complete recording conformance or usable-record
claim is made.
