# irig106-tmats — Use Cases and Concept of Operations

> **Status: draft for review.** This is the first document of the design phase
> (see `docs/ROADMAP.md`). It says *who* uses the library, *for what*, and
> *where the library's responsibility ends*. Architecture, ADRs, and the
> L1/L2/L3 requirements are derived from it and come after it.
>
> Use-case identifiers (`UC-NN`) are stable labels for discussion and for the
> L1 requirements' rationale. They are not requirement IDs.

All Chapter 9 references are to RCC IRIG 106-23 Chapter 9 (July 2023) unless
stated otherwise; 106-24 changed only the CRC parameter in Table 9-6, and
106-24R1 did not change Chapter 9. Both are to be re-confirmed against the
`TelemetryWorks/rcc-106-standards` archive.

## 1. What TMATS is, in one paragraph

TMATS is the text description of a test's telemetry: where the data comes from
(data sources, §9.5.2), how it is transmitted (T, §9.5.3) or recorded (R,
§9.5.4), how it is multiplexed (M, §9.5.5), how PCM frames (P, §9.5.6), PCM
measurements (D, §9.5.7), buses (B, §9.5.8), message streams (S, §9.5.9), and
message structures (Q, §9.5.10) are laid out, how raw values become
engineering units (C, §9.5.11), plus airborne hardware (H, §9.5.12), vendor
attributes (V, §9.5.13), and extensions (X, §9.5.14). Every item is written as
`CODE\NAME-i-j:value;` (§9.4.2). Groups link to each other *by value*: a data
source ID ties G to T/R, a data link name ties R, M, and P to P/B/S/Q/D, and a
measurement name ties R/M/D/B/S to C (§9.5.1 b, Figure 9-1). A Chapter 10
recording carries its TMATS as the setup record (Computer-Generated Data
Format 1, data type `0x01`) at the start of the file.

## 2. Actors

| Actor | Who | What they want from TMATS |
|-------|-----|---------------------------|
| **Recording reader** | Software that opens a Chapter 10 file: `irig106-ch10-reader`, `irig106-studio`, range processing pipelines | Channel labels and data types, data-source grouping, the IRIG 106 edition, and a clear report when TMATS is missing or malformed |
| **Data decoder** | `irig106-decode` and downstream analysis tools | For a channel: its format definition (PCM frame, bus, message), its measurements, and each measurement's conversion to engineering units |
| **Recorder setup author** | Engineers and tools preparing a recorder; `irig106-write` when it emits a setup record | Build or edit TMATS, check it against the Chapter 10 recorder rules, and produce the setup-record payload |
| **TMATS author / editor** | Instrumentation engineers and TMATS editing tools | Open any TMATS file, change it without disturbing anything they did not touch, and see precise diagnostics |
| **Validator / QA** | Range acceptance, data-quality checks, CI for instrumentation configurations | Validate against a named IRIG 106 edition, with a policy they control, and a stable, machine-readable report |
| **Extender** | Programs, vendors, and ranges whose TMATS uses vendor (V) or extension (X) attributes, private conventions, or deliberately non-conforming content | Teach the library their attributes and rules, relax or tighten checks, and never lose their content |
| **Archivist / analyst** | Data centers comparing configurations across revisions, flights, or mid-recording setup changes | Compare two TMATS documents meaningfully and trace which revision applies to which data |
| **Time correlator** | `irig106-time` | Which channels carry time, in what format and from what source, and the recording-format version each setup record declares |
| **Catalogue builder** | `irig106-index`, search tools | Channel and measurement catalogues for each setup record, with which packets each record governs |

## 3. Inputs and outputs at the boundary

**Inputs the library accepts**

- Code-name (ASCII) TMATS bytes: a standalone file, or the text body of a
  setup record. Real files may contain non-ASCII bytes (for example Latin-1 °),
  CR/LF or bare LF line breaks, blanks around delimiters, and comments
  (`COMMENT:` and `\COM` items, §9.4.2).
- A Chapter 10 setup-record **payload** (the bytes after the packet header):
  the channel-specific data word (CSDW) followed by the TMATS body. The CSDW
  carries the Chapter 10 version and a setup-record-configuration-change flag,
  and in later editions a flag saying whether the body is code-name or XML
  TMATS. (Exact bit positions to be confirmed from Chapter 10/11 in the
  archive and recorded in `irig106-types`.)

**Outputs**

- A document that holds every attribute exactly as read, in order, with its
  source location.
- Structured views over it (groups, channels, links) for callers who do not
  want to handle code names.
- Diagnostics: parse problems, validation findings, and suggested edits.
- Serialized TMATS: byte-faithful by default, normalized on request.
- A setup-record payload for writing into a Chapter 10 file.

**The filesystem boundary**

The library never opens, maps, or writes a file. It reads from bytes and
writes to bytes or to any writer the caller supplies. Files belong to the
callers:

| Direction | What | Who does it | Release |
|-----------|------|-------------|---------|
| In | Open a Chapter 10 recording far enough to find its setup-record (`0x01`) packets, or read a TMATS text file | the `tmats` CLI (later `irig106-core`) | 0.1 |
| Out | Write TMATS text: byte-for-byte as read, or with edits applied | library produces the bytes; the CLI writes the file (`tmats extract -o`, `tmats stamp -o`) | 0.1 |
| Out | Create or modify TMATS content: edits, suggested fixes, a new document from a channel inventory | library (edit API, builder) | 0.5 |
| Out | Put TMATS into a Chapter 10 recording as a setup-record packet | library builds the setup-record payload (CSDW + text); `irig106-write` builds the packet and writes the file | payload builder with 0.5; packets in `irig106-write` |

Keeping the library free of I/O means the same calls work in the CLI, in
`irig106-studio`, in tests, and on data that never touches a disk, such as a
network stream.

**Outside the library's responsibility**

- Finding packets in a Chapter 10 file, reading packet headers, checksums,
  and multi-packet reassembly (`irig106-core`, `irig106-ch10-reader`).
- Decoding telemetry data itself (`irig106-decode`), time correlation
  (`irig106-time`), and writing packets (`irig106-write`).
- XML TMATS, DDML, and IHAL (§9.4.3, §9.6, §9.7) — deferred; the library
  recognizes an XML setup record and reports it as unsupported.
- Rendering diagnostics for a terminal or UI.

## 4. Use cases

Each use case lists the release that delivers it (see `docs/ROADMAP.md`).

### UC-01 Read TMATS without losing anything — *0.1*

**Actor:** every actor. **Trigger:** a caller has TMATS bytes.

1. The caller passes the bytes (or a setup-record payload, UC-02).
2. The library splits them into attributes, parses each code name into group,
   occurrence index, and path segments with all their indices (for example
   `D-1\MN-1-2`), and records each attribute's byte span.
3. Problems — a missing `:` or `;`, an unparseable code name, a duplicate
   single-entry attribute, non-ASCII bytes — become diagnostics attached to
   the affected attribute. Reading continues with the next attribute.

**Outcome:** a document holding every attribute in input order, including
unknown, vendor, extension, duplicate, and malformed ones, plus diagnostics.
Nothing is dropped, and an empty document is never returned in place of
diagnostics.

**Notes:** TMATS is case-insensitive and attributes may appear in any order
(§9.4.2); the document answers lookups case-insensitively but keeps the
original spelling.

### UC-02 Read TMATS from a Chapter 10 setup record — *0.1*

**Actor:** recording reader. **Trigger:** `irig106-core`, the `tmats` CLI, or
a reader has sliced the payloads of data type `0x01` packets (Chapter 11
§11.2.1.1–11.2.1.4).

1. The caller passes the setup-record fragments in file order, each with its
   provenance (offset, channel, sequence number, relative time counter).
   "A single setup record may span multiple consecutive packets" (Chapter 11
   §11.2.7.2, revised after team review T3).
2. The library's assembler decodes each fragment's CSDW (FRMT, SRCC, RCCVER;
   layout from `irig106-types`) and joins consecutive fragments into complete
   setup records by the reviewed boundary rule, with a map from every body
   byte back to its packet.
3. A complete code-name record is read as in UC-01. An XML record returns the
   CSDW information and an "XML not supported" result.

**Outcome:** complete setup records, each with a CSDW summary, a provenance
map, and its document. A recording can contain more than one setup record (a
configuration change during recording); each complete record is read on its
own, and UC-11 compares them. Session rules across records are reported: no
mixing of ASCII and XML, a configuration-change event packet before a record
with SRCC set, and setup records on channel `0x0000` from 106-17.

### UC-03 Find attributes by code name — *0.1*

**Actor:** every actor. **Trigger:** the caller knows the code name it wants.

The caller asks for `G\106`, `R-1\TK1-3`, or a pattern such as "every
`R-1\TK1-n`". Lookup is case-insensitive and does not depend on attribute
order. The answer is the original value text and its location; typed
interpretation is UC-05.

### UC-04 Determine the IRIG 106 edition — *0.1*

**Actor:** validator, recording reader. **Trigger:** any document.

Two declarations are reported, side by side and exactly as read: the **TMATS
edition** from `G\106` ("used to generate this TMATS file", two year digits,
Table 9-2 — so `24` means 106-24 or 106-24R1), and, per setup record, the
**recording-format version** from the CSDW ("to which the following recorded
data complies with", Chapter 11; "not declared" in 106-04 and 106-05
recordings). A difference between them is normal and is not a finding.
Unrecognised values are reported as such, never guessed.

The edition whose rules apply is then selected: a caller override; else the
edition `G\106` names; else a labelled fallback — RCCVER's edition, else the
baseline 106-24R1. The answer states the edition applied and its basis
(team review T6; ADR-0028; `docs/diagrams/edition-basis.svg`).

### UC-05 See channels and their definitions — *0.2*

**Actor:** recording reader, data decoder. **Trigger:** the caller needs to
interpret channel `N` of a recording.

1. The library finds the R-group channel whose channel ID (`R-x\TK1-n`)
   equals `N`, with its data type (`R-x\CDT-n`), data source, enabled flag,
   and data link name (`R-x\CDLN-n`).
2. It follows the links defined in §9.5.1 b and the attributes' "Links to /
   Links from" fields: from R to the P, B, S, or Q group with that data link
   name, from P to embedded P, D, and B groups, and from measurement names to
   C groups.
3. Links that cannot be resolved are reported, not silently skipped.

**Outcome:** a structured channel view — label, data type, data source, the
linked format definition, its measurements, and their conversions — which is
what `irig106-studio` needs for labels and data-source grouping and what
`irig106-decode` needs to decode PCM, bus, and message data.

### UC-06 Validate against an edition — *0.3*

**Actor:** validator/QA, recorder setup author. **Trigger:** a document and
an edition (UC-04 or explicit).

The library checks every attribute against the registry entry for that
edition, using the fields Chapter 9 defines for each attribute (§9.5.1 a):
*R/R Ch 10 Status*, *Allowed when*, *Required when*, *Links to*, *Links from*
(values that are keys must be unique), *Range* (enumerations, numeric
ranges, lengths, hexadecimal, binary patterns, IP addresses, dates), and
*Default*. It also checks that multiple-entry indices run from 1 to their
`\N` count "with no missing values" (§9.5.1 a) and that every link resolves.
A "Chapter 10 recorder" profile applies the R/R Ch 10 Status rules on top.
A value longer than a *recommended* maximum length (a Range given as a number
of characters) is a warning by default, never an error.
Every report names the edition applied and its basis (override, declared, or
fallback). A file declaring an edition the registry does not cover (before
106-04, or after the baseline) gets a **compatibility check** against 106-04
or the baseline, named as such, never "validated against" its own edition.

**Outcome:** a report of findings, each with a stable rule identifier, a
severity, the attribute and its location, and the Chapter 9 citation.

### UC-07 Extend or relax the rules — *0.3*

**Actor:** extender. **Trigger:** a program's TMATS uses attributes or
conventions the standard does not define, or deliberately breaks a rule.

1. The extender supplies additional attribute definitions (new V-group
   vendor attributes, X-group extensions, or private codes) and overrides of
   built-in ones, from a file or in code.
2. The extender sets a policy: change a rule's severity, disable it, or add
   custom rules.
3. Validation (UC-06) runs with the layered registry and policy.

**Outcome:** the extender's TMATS validates on their terms, and the report
says which findings were changed by policy. Content the library does not
understand is still preserved (UC-01).

### UC-08 Keep vendor and extension attributes attached — *0.1 read, 0.5 edit*

**Actor:** extender, TMATS author. **Trigger:** a document with V or X groups.

V attributes (`V-x\acr\attribute-string`, §9.5.13) are grouped by data source
and vendor acronym. X attributes (`X-x\ORGANIZATION\ORIGCODE\EXTENSION_CODE-i-j-m-n`,
§9.5.14) are linked to the attribute they extend by matching group, code, and
leading indices. When an edit renumbers the extended attribute, its
extensions are renumbered with it, as §9.5.14 asks of editors.

### UC-09 Write TMATS back out — *0.1*

**Actor:** TMATS author, recorder setup author. **Trigger:** a document to
serialize.

By default the output reproduces the input bytes exactly, including order,
spelling, line breaks, and comments, with the caller's edits (UC-10) applied
in place. On request, a normalized form is produced (canonical order,
consistent line endings, recomputed `\N` counters); normalization is always
explicit.

### UC-10 Edit a document — *0.5*

**Actor:** TMATS author, recorder setup author. **Trigger:** the caller wants
to change TMATS.

The caller sets, inserts, removes, or renumbers attributes. The document keeps
everything else untouched, keeps X-group links intact (UC-08), and can
re-validate the result.

A set of edits is one **transaction**: it is validated as a whole, applied
atomically as a new revision (or not at all), the derived state is rebuilt,
and the emitted bytes are re-read and verified. Each edit names its target
by an item ID from the current revision or by code name; overlapping edits,
IDs from another revision, ambiguous duplicates, and renumbering onto an
index in use are rejected with a finding, and the document is unchanged.
Owner-signed INT-022 (Joey, 2026-11-28) refuses removal while X extensions
attach; a cascade is a separate explicit edit, still 0.5 scope (F2; ADR-0029).

### UC-11 Compare two documents — *0.2*

**Actor:** archivist/analyst, recording reader. **Trigger:** two revisions of
a configuration, or two setup records from one recording.

The comparison is by attribute (case-insensitive code names, order ignored),
reports added, removed, and changed attributes, and handles repeated items
such as comments. For setup-record changes it says whether anything a decoder
depends on (channels, formats, measurements, conversions) changed.

### UC-12 Get fix suggestions and apply the chosen ones — *0.5*

**Actor:** TMATS author, validator. **Trigger:** a validation report.

Where a fix is unambiguous, a finding carries a suggested edit (for example
"`R-1\N` says 8 but channels 1–6 are defined; possible fix: set `R-1\N` to 6").
The library never applies a suggestion by itself; the caller picks
suggestions and applies them through UC-10. Counter mismatches are always
reported, because the declared count may be the true value (truncated input).

### UC-13 Generate TMATS from a channel inventory — *0.5*

**Actor:** recorder setup author, `irig106-write`. **Trigger:** a list of
channels (IDs, data types, and what is known about each).

The library produces a minimal document with G and R groups and format-group
stubs whose content satisfies the Chapter 10 recorder rules for the chosen
edition, using the correct keywords (for example `R-x\CDT-n` data type
mnemonics, not numeric codes). When the inventory supplies everything the
edition requires, the output passes UC-06. Otherwise the result is an
**incomplete draft** with a finding for each missing input — never
presented as valid, never filled with invented values (team review T7).

### UC-14 Handle non-conforming TMATS gracefully — *0.1 onward*

**Actor:** every actor. **Trigger:** real-world TMATS that breaks the standard
(wrong keywords, missing required attributes, bad counters, odd bytes).

Reading always succeeds as far as the bytes allow (UC-01). Validation reports
problems without stopping. Views (UC-05) return what can be resolved and
say what cannot. The caller decides what is fatal.

### UC-15 Compute and verify the TMATS checksum (`G\SHA`) — *0.1*

**Actor:** recorder setup author, validator/QA, recording reader.
**Trigger:** the caller wants to know whether TMATS is intact, or to stamp it.

Chapter 9 Table 9-2 defines `G\SHA`, "Message Digest / Checksum" (present from
106-15 onward): an algorithm designator, a hyphen, and hex digits, with SHA2-256
written as `2-` followed by 64 hex characters. Chapter 6 §6.2.3.11 f (the
recorder `.TMATS CHECKSUM` command) fixes the calculation: SHA-256 per FIPS
180-4 over the entire TMATS, discarding only the text from `G\SHA` through the
following semicolon, reported as `2-` plus 64 lower-case hex characters.

1. **Compute:** the library hashes the original bytes (UC-01 keeps them
   exactly), excluding the `G\SHA` item if present.
2. **Verify:** it compares the result with the embedded `G\SHA` value and
   reports match, mismatch, absent, unknown algorithm designator, or
   malformed value.
3. **Stamp:** on request it produces a *suggested edit* that inserts or updates
   `G\SHA` (UC-10/UC-12); it never rewrites the checksum on its own. The
   stamp is the last step of the edit transaction and hashes the **final**
   bytes outside the item, so a line break written with the item is
   included; the result is verified (ADR-0029).
4. **Policy:** `G\SHA` is recognised in any letter case, never inside a
   value; an item with no following semicolon is malformed; upper-case hex
   that matches is a match with a warning. F1 is owner-approved,
   2026-11-23 (INT-021; coordinator origin ADR-0034): duplicate `G\SHA` items are
   indeterminate; list every occurrence, preserve all bytes, never claim
   positive verification, and refuse stamping until fixed.

**Why the lossless design matters here:** the digest covers raw bytes, so any
normalization (reordering, case changes, line endings) invalidates it. After
an edit (UC-10), the report says the stored checksum no longer matches and
offers the stamp edit.

These are integrity checks, not cryptographic signatures: there is no key, so
they detect accidental change, not tampering.

### UC-16 Compute the irig106.org "flex signature" — *post-0.1, opt-in*

**Release scope — owner, 2026-12-20:** excluded from 0.1 and deferred to a
later release, unassigned. The use case and its reference evidence remain;
no flex port, flag or output mode is part of 0.1. See the
[ADR-0014 amendment](adr/0014-tmats-checksums.md#owner-release-scope-amendment--2026-12-20).

**Actor:** analysts comparing configurations; users of irig106.org tools.
**Trigger:** the caller needs a signature compatible with `igDisplayTMATS` /
`irig106lib`.

This is **not** part of IRIG 106. `irig106lib` (`enI106_Tmats_Signature`,
BSD-3-Clause) defines it: a Fletcher-32 checksum of each upper-cased
`code:value;` line, **summed** over lines (so attribute order does not matter),
excluding by default comments, V-group attributes, G-group attributes, and a
fixed list of R-group recorder-identity and point-of-contact attributes; flags
include each class, and the result is written `OO-SSSSSSSS` (opcode = flags and
algorithm version, then the signature). Its purpose is a stable fingerprint of
the *data-describing* content that ignores comments, contacts, and recorder
identity. The library reproduces it exactly, including its exclusion list, and
labels it non-standard everywhere it appears.

### UC-17 Inspect TMATS from the command line (`tmats`) — *0.1 onward*

Owner Q26 A (2026-11-28), recorded in ADR-0039, removes the presentation
hold for 0.1 raw/tree/R-channel-summary show and CLI-002/006. Reports default
to readable text; --format json requests the versioned JSON contract. Raw
payloads remain byte-exact, and later resolved-link views stay later scope.

**Actor:** every human actor; CI scripts. **Trigger:** someone has a Chapter 10
file or a TMATS text file and wants to look at it.

A command-line tool, `tmats`, built on this library, replaces and extends
irig106.org's `idmptmat` (whose source is published in the RCC 123 Chapter 10
Programmers' Handbook) and the viewing parts of `igDisplayTMATS`:

| Command | Does | Delivered |
|---------|------|-----------|
| `tmats show FILE` | Channel summary (default): channel ID, data type, enabled, data source — `idmptmat -c` | 0.1 from R-group items; 0.2 with resolved links (UC-05) |
| `tmats show --tree FILE` | Hierarchy: data sources → recorders → channels, then every group by occurrence and code path — `idmptmat -t` | 0.1 |
| `tmats show --raw FILE` | The TMATS text exactly as stored — `idmptmat -r` | 0.1 |
| `tmats extract FILE.ch10 -o OUT` | Write the setup-record TMATS bytes to a file | 0.1 |
| `tmats checksum FILE` | Print the `G\SHA` value (UC-15) | 0.1 |
| `tmats verify FILE` | Check the embedded `G\SHA`; exit status reflects the result | 0.1 |
| `tmats stamp FILE -o OUT` | Write a copy with `G\SHA` inserted or updated | 0.1 |
| `tmats checksum --flex [--include ...] FILE` | irig106.org flex signature (UC-16), retained for a later release | Post-0.1; owner 2026-12-20 |
| `tmats validate FILE` | TMATS text rules: syntax, required fields, valid values, duplicates and cross-references (UC-06/07); recording or text input by content | 0.2+ increments |
| `tmats diff A B` | Compare two documents (UC-11) | 0.2 |

Input is detected by content (a Chapter 10 file starts with the packet sync
pattern; anything else is treated as TMATS text). Unlike `idmptmat`, which
reads only the first packet, `tmats` reports every complete setup record in a
recording, assembling records that span several packets (UC-02). Output is plain text by default and machine-readable (JSON) on
request, with documented exit codes so scripts can rely on it.

The tool ships from this repository as a second crate, `irig106-tmats-cli`
(binary `tmats`), at **the same version as the library, always**. It is a
focused TMATS tool: the complete, ecosystem-wide command-line tool is
`irig106-cli`, which uses this library (and may mount `tmats`' commands as a
subcommand). A GUI view belongs in `irig106-studio`, using the same library
calls.

### UC-18 Check a recording's packets against its setup records — *0.2*

Per the [2026-11-27 roadmap direction](ROADMAP.md#small-increments-after-01-owner-direction-2026-11-27),
recording/setup cross-check tooling belongs to `irig106-validator`, not a
`tmats check` command. The TMATS library support described below remains
separate from `tmats validate`, which checks TMATS text rules and accepts
recording or text input through content-based routing. The 0.1 scope stays
unchanged; this placement does not set a release version for the other tool.

**Actor:** recording reader, validator/QA. **Trigger:** a tool walks a
recording and wants to know whether its data agree with its configuration.

The tool hands the library plain summaries of the packets (channel ID, data
type, offset, sequence number, relative time counter) through its joining
loop (`docs/TMATS-IN-CHAPTER-10.md` section 4.2). Against the setup record
that governs each packet, the library reports packets on channels the
record does not define, packets on disabled channels, packets whose data
type is not the channel's, packets that no setup record governs, enabled
channels that carry nothing, and misuse of channel `0x0000`
(L1-CH10-007; sections 3.3 and 6).

### UC-19 Follow the configuration through a recording — *0.2*

**Actor:** recording reader, data decoder, archivist/analyst, catalogue
builder. **Trigger:** a recording carries more than one setup record.

The library lists every complete setup record in file order with its
provenance, CSDW summary, kind (first, repeat, change), findings, and, for a
change, what differs from the record it replaces; identical records share
one description. It answers which record governs a given file offset or
time (L1-CH10-008; section 5).

### UC-20 Find the time channels and their formats — *0.2*

**Actor:** time correlator, data decoder. **Trigger:** a consumer needs to
correlate relative time with absolute time.

The library reports the channels whose data type is TIMEIN with their time
data type format, time format, and time source; each channel's
secondary-header time format; and the measurements that are PCM, network,
or 1553 time words (L1-VIEW-007; section 3.8).

## 5. Consumer notes

- **`irig106-ch10-reader`** reports only TMATS presence and payload size
  today. With UC-02/04/05 it can report the edition, channel labels, and
  TMATS findings in a detail mode.
  By default it should also report, in one line, when a later setup record
  changes the configuration (open question 3, resolved).
- **`irig106-studio`** wants channel labels, data-source grouping, and the
  edition (UC-04, UC-05). The changes it needs are recorded in that
  repository, `docs/TMATS-ISSUES.md`.
- **`irig106-decode`** needs UC-05's full chain (format, measurements,
  conversions) for PCM, analog, and discrete data.
- **`irig106-write`** needs UC-09/UC-13 and the setup-record payload builder.
- **`irig106-ch10-reader`**'s Windows guide currently tells users to extract
  TMATS bytes with other tools; `tmats extract` (UC-17) replaces that advice.
- **irig106.org tools** (`idmptmat`, `igDisplayTMATS`, `irig106lib`) are
  reference points, not authorities: see `docs/TEST-DATA.md` for the defects
  found in them.

## 6. Quality attributes

- **Faithful:** round trips are byte-identical by default; nothing is dropped.
- **Standard-aligned:** every definition and rule cites edition, table, and
  row; behaviour the standard does not define is either configurable or
  reported, never invented.
- **Fast enough to be invisible:** TMATS is kilobytes to a few megabytes and
  read once per recording. Owned standalone input and borrowed core DATA
  are separate paths: assembly accepts non-contiguous spans directly without
  payload coalescing (ADR-0036). Lookups are constant-time, and typed values
  are parsed only when asked for.
  Benchmarks on real files guard this.
- **Extensible:** layered definitions, policies, and rules (UC-07).
- **Robust:** never panics on any input; fuzzed.
- **Small dependency footprint:** no terminal renderers or bindings in the
  core crate.

## 7. Open questions for review

1. ~~Should one library call accept a whole Chapter 10 file and find the setup
   record itself?~~ **Resolved (owner, 2026-09-25): no.** "The library should
   not, the simple test CLI should be able to open the file enought to read
   the tmats packet or a tmats file." The library never touches the
   filesystem in either direction; see "The filesystem boundary" in
   section 3.
2. ~~Chapter 9 marks some ranges as a *recommended* maximum length. Should
   exceeding them be a warning by default?~~ **Resolved (owner,
   2026-09-25): yes, a warning.** It is only a recommendation, so it never
   fails validation by default; the severity policy (UC-07) can silence or
   raise it (UC-06).
3. ~~For UC-11, is a mid-recording setup-record change something
   `irig106-ch10-reader` should surface by default?~~ **Resolved (owner,
   2026-09-25): yes**, as one line naming what changed, because a change that
   affects decoding matters for every packet after it. This library provides
   the comparison (UC-11) and `tmats` reports every setup record (UC-17);
   the default display is a request to `irig106-ch10-reader`, recorded there
   when that repository is next worked on.
4. ~~Which real-world TMATS sources should the test corpus include first?~~
   **Resolved (owner, 2026-09-25):** the irig106.org vendor sample
   recordings first (widest spread of vendor quirks), then the owner's
   program files as they become available (`docs/TEST-DATA.md`).
