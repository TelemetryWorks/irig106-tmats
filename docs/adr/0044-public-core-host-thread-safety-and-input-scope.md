---
status: accepted
date: 2026-12-04
decision-makers: Joey (owner)
---

# 0044 — Thread-safe public core host, one input per Host in 0.1

Under [ADR-0033](0033-owner-signoff-and-independent-ai-interpretation-review.md),
the coordinator supplied these owner choices dated **2026-12-04**:

- Q-A: **"THREAD-SAFE"**.
- Q-B: **"ONE INPUT PER HOST"** for 0.1.

The date is supplied by the coordinator; its time zone is not separately
specified. The decision record is
`coordination-work/owner-decisions-2026-11-28.md` (outside this repository).
These quotes record only the two choices, not approval of the wider #280
contract, its implementation or its allocator evidence.

Host and every public view must be Send + Sync, matching #241, with conditional
bounds for generic reader-facing types. Replace the private raw pointers used
only for identity comparison with plain IDs or address values, preserving
identity checks. The crate remains `#![forbid(unsafe_code)]`: no unsafe impl.
Compile tests must pin Send + Sync on Host and every public view.

For 0.1, one Host accepts one input, with no cross-file continuity.
[INT-045](../INTERPRETATIONS.md#int-045) does not infer a session from a file
boundary. A future continue-with-next-file API would require an explicit caller
assertion and would be additive in a later 0.x release. Directory, name and time
metadata are caller-side hints at most, never an inferred continuity assertion.

## Q-B standard audit: RCC 106-24R1

**Standard text and field inventory**, verified against the archived PDFs:

| Provision and printed pages | What it defines; what it does not establish |
| --- | --- |
| [Chapter 10 §10.5.1 a–c, pp. 10-17–18](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter10.pdf#page=23), Figure 10-9 | The multiple-file clause means "one or more types of data are recorded simultaneously in separate files": parallel recording, not a sequential file chain. Each compliant recording file starts with Computer-Generated Format 1 setup packet(s), then a time packet as the first dynamic packet. The following page permits multiple recordings on the media, each containing one or more compliant files. It does not specify setup carryover between files. |
| [Chapter 10 §10.5.2 a–c/g and Tables 10-6/10-7, pp. 10-19–22](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter10.pdf#page=25) | Table 10-7's file-entry fields (pp. 10-20–21) describe name, storage location/size, create/close date/time, time type and reserved bytes. There is no previous/next-file or recording-membership field. Table 10-6's forward/reverse links join directory blocks, not recording files. Item g, p. 10-22, explicitly says "there is no presumed temporal ordering of file entries". Traversing the directory is not a temporal continuity proof. |
| [Chapter 10 §10.11.4, especially §10.11.4.1 b and §10.11.4.2 b, pp. 10-38–39](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter10.pdf#page=44) | The download naming convention uses filennnn with create/close times; unavailable on-board times may use host system time. These are naming conventions, not a setup-continuity signal. A sequential-looking name or matching time does not establish carryover. |
| [Chapter 11 §11.2.1.1 f, Sequence Number, pp. 11-7–8 (item f is on p. 11-8)](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=16) | The counter belongs to each channel "in a session (e.g., recording)", wraps after 0xFF, and is "not required to start at 0x00" for the first packet of that channel. Neither a starting value nor apparent +1 across files identifies a shared recording/session or setup continuity. |
| [Chapter 11 §11.2.7.4 e, Tables 11-31/11-32 and (Optional) Root Index File Size, pp. 11-59–60](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=67) | The file-size field is required for a recording split across multiple media, channel extraction or time slicing, so original file size permits index-offset recalculation/replacement. This is offset bookkeeping, not a setup-continuity declaration or previous/next-file link. It does not turn §10.5.1's parallel-file clause into a sequential carryover rule. |

**Audit conclusion (not a quotation or wider owner approval):** the standard
defines neither a requirement for nor an in-band signal of setup continuity
across files. Splitting storage across media and recalculating offsets are not
rules for carrying a setup into the next file. The one-input API is the owner's
0.1 choice; any future multi-file API must require an explicit caller assertion,
not a guess from directory order, naming, times or sequence counts. This preserves
[the Chapter 10 guide §6.9](../TMATS-IN-CHAPTER-10.md#69-a-recording-in-several-files)
and INT-045's distinction between a file boundary and an asserted session start.

### Verified archive pins

SHA-256 of each downloaded PDF was checked against the archive's
[manifest at 10719995d63426c2fe62d1548acb21ae0238b44c](https://github.com/TelemetryWorks/rcc-106-standards/blob/10719995d63426c2fe62d1548acb21ae0238b44c/manifest.toml).
Printed pages were checked individually: Chapter 10 printed 10-N is PDF page
N+6; Chapter 11 printed 11-N is PDF page N+8. Links above target those viewer
pages, not the printed numbers.

| Archived PDF | SHA-256 |
| --- | --- |
| RCC 106-24R1 chapter10.pdf | `bdf5ab59f6d2c2de3e83cd9687738f667ac11be59ec56c44a8537c6e83963c7d` |
| RCC 106-24R1 chapter11.pdf | `0f63792dcac39f6010df371ee0afc46a396017918f4155cba9ebab6c2d6d263e` |

Implementation still waits for #280 contract approval and merge.
