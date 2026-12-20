# irig106-tmats — Architecture

> **Status: draft for review (design phase).** This document replaces the
> prototype's architecture notes (preserved at the git tag `prototype-0`).
> Section 2 records the architecture proposal **word for word** as it was
> made in the design discussion on 2026-09-25; later sections will refine it
> into modules, data flow, and interfaces. The decisions are recorded in
> `docs/adr/` (ADR-0020 and ADR-0021 capture this proposal, pending review). Use cases are in `docs/USE-CASES.md`.

Current code layout (ADR-0035): `crates/irig106-tmats` and
`apps/irig106-tmats-cli` under a virtual workspace. Version/help skeletons, checked byte spans
and owned source-only storage exist; the parser and the proposal below are
not implemented by them.

## 1. Direction from the project owner

> "I dont necessarily want to follow the legacy tools Pipeline sketch. Lets
> make our architecture better, faster, less error prone. What can we do
> better here?"

The "legacy tools pipeline sketch" is the one proposed in the owner's
ChatGPT conversation (recorded verbatim, with verification notes, in
`docs/research/2026-09-25-irig106org-tools.md`):

```text
Chapter 10 packet
      │
      ▼
TMATS packet 0x01
      │
      ▼
raw TMATS text
      │
      ▼
TMATS lexer/parser
      │
      ├── G records
      ├── R records
      ├── M records
      ├── P records
      ├── B records
      ├── C records
      ├── D records
      └── ...
      │
      ▼
structured TMATS model
      │
      ├── raw view
      ├── tree view
      ├── channel mapping
      └── semantic lookup
```

Its overall flow (packet → text → parse → model → views) is sound; its "one
record type per group" model is the design that failed in the prototype, and
is not adopted.

## 2. The proposal (verbatim, 2026-09-25)

### A better architecture than the legacy pipeline

Here's what `idmptmat` and `irig106lib` actually do, from their source:
1. Copy the packet's text.
2. Split it into lines with `strtok`, into fixed 2 KB buffers.
3. Make an upper-cased copy of every line.
4. Match each code name against hand-written, per-group decoder files (`i106_decode_tmats_r.c` and so on) into linked lists of C structs that hold only the fields someone thought to decode.
5. Walk those lists to print.

Every stage loses information or invites bugs. Unknown fields are dropped, the linked-list walk hangs (D1), the signature re-reads the text on its own path with its own bugs (D5, D6), only the first packet is read (D2), and the first error aborts.

Here's what I'd do instead, organised around one principle: **read the bytes once, never copy them, and let the spec's own tables drive everything else.**

```text
bytes ──► 1 scan ──► Document (immutable, one owned buffer)
                      ├─ items: [ {code span, value span, parsed key} ]   flat, in order
                      ├─ keys:  interned, case-folded structured code names
                      ├─ index: key → item ids   (built during the scan)
                      ├─ digest: G\SHA SHA-256   (computed during the same scan)
                      └─ diagnostics: [ {span, kind} ]   (never aborts)
                                │
     spec-cited registry ───────┼──► link graph (from the spec's "Links to/from")
     (static tables +           │
      user overlay)             ├──► typed views: Recorder, Channel, PcmFormat…
                                │     (borrow the document, parse values lazily)
                                ├──► validator (rules = registry data + policy)
                                └──► edits = patch list over the original bytes
                                      └──► writer: original bytes + patches
```

**Faster**
1. **One pass, no copies.** A byte scanner (`memchr` for `:` and `;`, vectorised) records spans into one owned buffer. There are no per-line allocations and no upper-cased copy of the file. Case-insensitivity is handled once, when each code name is folded into a compact key (group, occurrence, interned path, indices).
2. **Index while scanning.** Every lookup is a hash probe; pattern lookups like "every `R-1\TK1-n`" hit a secondary index. There are no linked lists to walk, which rules out the whole class of bug behind D1.
3. **Checksum during the same pass.** `G\SHA`'s excluded span is known at scan time, so the SHA-256 is computed on the fly without re-reading the file (fixing D5 and D6 by construction).
4. **Parse values only when asked.** Views hand back spans and decode numbers, keywords and dates only when someone reads them. Showing the raw text or a tree never parses a value.
5. **A static registry with no start-up cost.** It's generated as sorted, compile-time tables (binary search or a perfect hash), unlike the prototype's `OnceLock<HashMap>` built at runtime. User definitions sit in a small runtime overlay that's checked first.
6. **The CLI reads large recordings efficiently.** It memory-maps the file and skips from packet header to packet header, reading only `0x01` payloads, so finding every setup record in a multi-gigabyte file costs very little.

**Less error-prone**
7. **One source of truth, generated from the spec.** Views, links and validation all come from the spec-cited registry, whose "Links to / Links from / Allowed when / Range" fields are Chapter 9's own. The hand-written per-group decoders, where both the legacy code and the prototype went wrong, disappear.
8. **Values are bytes, not `str`.** A Latin-1 `°` can't fail a parse. Decoding is explicit (`as_str_lossy`, `as_latin1`) and happens at the view.
9. **Errors are data, with locations.** Reading never fails partway through; it returns the document plus diagnostics. "Strict" becomes a policy you apply to the diagnostics, not a separate parser mode, so there's no second code path to drift.
10. **Byte-faithful by construction.** Edits are a patch list over the original bytes, so output is the original with the patches applied. Undo, diffing and "did the checksum change?" all fall out of the patch list.
11. **Guard rails in the code:**
    - `#![forbid(unsafe_code)]`;
    - newtype IDs (`ItemId`, `Span`) so indices can't be mixed up;
    - no panicking indexing;
    - `#[non_exhaustive]` on public enums;
    - an immutable, `Send + Sync` document that's safe to share across threads.
12. **Proven, not asserted:**
    - fuzzing from the first commit;
    - property tests: the scan never panics, a round trip is byte-identical, and the index agrees with the item list;
    - the D1–D7 regression tests;
    - semantic comparison against `idmptmat` on real files, run locally.

**Better for users**
13. **Every setup record, as a sequence:** `SetupRecords` yields each one in turn, each with its CSDW facts.
14. **Stable machine output:** the CLI's JSON is a documented schema, so scripts and `irig106-cli` can rely on it.
15. **Performance budget:** a benchmark suite on the sample recordings from day one, reporting throughput next to `idmptmat` on the same files. I'd set the numeric target after the first measurement, not guess it now.

Each of these becomes an ADR and part of `docs/ARCHITECTURE.md`, which is the next design document.

## 3. The architecture in pictures

Hand-authored SVGs in `docs/diagrams/`; they follow GitHub's light or dark
theme on their own. Each shows one mechanism.

![irig106-tmats in the TelemetryWorks ecosystem](diagrams/system-context.svg)

*Context.* The `tmats` CLI is the only part that opens files: it
uses core to find packets and borrows its non-contiguous DATA spans, then hands
the fragments (or a standalone TMATS file's bytes) to the library, whose
assembler joins fragments into complete setup records (section 6). CLI and library are one
workspace released in lockstep; the sibling crates, including the complete
`irig106-cli`, depend on the library; shared types come from
`irig106-types`; ADR-0036 requires the single packet reader in
`irig106-core`. Header-only PacketFacts (irig106-types), core PacketInfo sideband evidence
and borrowed DATA spans pass into
current-packet CSDW/text slicing, then owner-budgeted setup-text copies
for assembly (owner setup copy A, ADR-0036).

![Legacy pipeline compared with irig106-tmats](diagrams/legacy-vs-new.svg)

*What changes.* The legacy path copies and upper-cases the text, decodes only
the fields someone hand-wrote, walks linked lists, and re-reads the text for
the checksum; each red box is where it loses data or has a defect (D1–D7).
The new path scans once into a lossless document and derives everything
else from it and from the spec registry.

![Data flow through irig106-tmats](diagrams/data-flow.svg)

*Data flow* (updated for T1, section 4). The Document and the registry meet
in the effective-value resolver and the condition evaluator; views and the
validator read everything through them. The registry holds source text and
reviewed interpretations, with the user's overlay checked first. The link
graph is built before validation, and validation runs four passes. The only
paths that change anything are amber: the user's overlay and the caller's
choice of suggested edits. The writer is the original bytes plus the chosen
patches.

![One buffer, spans, keys, and an index](diagrams/document-model.svg)

*Document model.* The bytes are kept once; each item is a pair of spans plus a
parsed, case-folded key; an index maps keys and patterns to items; the
`G\SHA` digest covers every byte except the `G\SHA` item (Chapter 6
§6.2.3.11 f) and is computed in the same pass.

![How TMATS groups link by value](diagrams/link-graph.svg)

*Link graph.* The ties between groups that Chapter 9 §9.5.1 b defines, each
labelled with the attribute value that carries it. The link graph and the
channel views (UC-05) are built from these, as recorded in the registry from
three sources — the "Links to:" and "Links from:" fields and the ties of
§9.5.1 b (section 8); X attributes attach to the attribute they extend
(§9.5.14). The H group has no table to transcribe: the standard defines only
`H\TA`, which "ties the H group to the G group", and `H\ST-n`, and reserves
the rest for organisations (§9.5.12).

![Edits are patches; the checksum is suggested](diagrams/edits-and-checksum.svg)

*Edits and the checksum.* A chosen edit becomes a patch over the original
bytes, and the writer copies every other byte unchanged. The checksum of the
result no longer matches the stored `G\SHA`, so the library reports it stale
and suggests a stamp edit; `G\SHA` changes only if the caller applies that
suggestion (`tmats stamp` does this on request).

The owned-document model above is a standalone construction/materialization
path. ADR-0036's assembler consumes borrowed span-backed DATA directly;
creating one contiguous owned Document is not a prerequisite for slicing or
assembly. Copy CSDW-stripped setup text into managed owned storage as fragments arrive;
retain source-range provenance without core owners beyond the current packet. Concrete lifetime/API integration is implementation work.

## 4. Refinement T1: executable registry, validation passes, effective values

From the team design review, priority T1 (`docs/ROADMAP.md`, "Team design
review"; text in `docs/research/2026-09-26-team-design-review.md`). Applied
2026-09-26 at the owner's direction; recorded in ADR-0022 and ADR-0023. The
shape of the architecture is unchanged — bytes → single scan → lossless
Document → views and validator ← registry. Two components are deepened and
one is added. This section **amends points 4, 5, 7, and 9 of section 2**,
which stays as the verbatim record of the original proposal.

### 4.1 Registry: source text plus reviewed interpretations (amends point 5)

Each registry entry has two layers:

- **Source layer** — the Chapter 9 table row exactly as printed: parameter
  name, code-name pattern, the usage-attribute text, and the definition prose,
  with its citation (edition, table, page). Produced by the table extractor;
  never edited by hand. Prose-only facts survive here, such as `C-d\DPNO`'s
  "Default is 1." (Table 9-11), which has no `Default:` field.
- **Interpretation layer** — what the code executes: Allowed-when and
  Required-when as expressions in a small, defined **condition language**;
  the default and its origin (a `Default:` field or the prose); typed ranges;
  links. Each interpretation records its **draft author, owner sign-off and
  independent AI review** (owner decision, 2026-11-21; ADR-0033), the
  review dates, a note wherever it is not literal (for example "`C\DCT` in
  `C-d\DPNO`'s condition means `C-d\DCT` of the same occurrence"), and a
  **hash of the source text** it interprets.

Both layers are generated into the static tables of point 5; conditions are
compiled, so the registry still has no runtime set-up cost. The user overlay
supplies entries of the same shape.

![Building the registry](diagrams/registry-pipeline.svg)

*Building the registry.* The extractor produces the source layer from the
archived edition; agents draft interpretations with citations, an independent
AI reviewer checks them, and the owner signs each; the generator compiles
both into checked-in tables. Four CI checks
guard it (a fifth, on relationships, was added by T5 — section 8.2): every table code name and prose default is in the registry
(completeness); every source row is interpreted or explicitly marked "not
yet interpreted"; an interpretation whose source text hash changed is
flagged for re-review; and every interpretation records owner sign-off and
an independent AI check under ADR-0033.

### 4.2 Condition semantics

Defined once, not per rule:

- **Occurrence scope.** Each condition declares whether its operands refer to
  the same occurrence, a linked occurrence, or the whole document.
- **Links.** A condition may follow a registry link (for example from a D
  group to the P group it describes); the link graph is therefore built
  before conditions are evaluated.
- **Missing or invalid dependencies.** A condition whose operand is missing
  or invalid evaluates to **cannot evaluate**, reported as its own finding —
  never silently true or false.
- **Defaults.** Each condition declares whether it sees defaulted values or
  only explicit ones.

The **condition evaluator** implements these rules and returns true, false,
or cannot-evaluate, with the operands it used.

### 4.3 Effective values (amends point 4)

Views and the validator read values through an **effective-value resolver**
between the Document and the registry. Every read returns one of five
states, and the stored bytes are never changed (ADR-0002):

| State | Carries |
|-------|---------|
| Explicit | the value and its location in the bytes |
| Defaulted | the default and the citation it came from |
| Missing | nothing present and no default |
| Invalid | the raw text and why it failed |
| Ambiguous | the conflicting candidates (for example disagreeing duplicates) |

Values are still parsed only when asked for.

### 4.4 Validation in four passes (amends point 7)

Validation runs four passes, in order, each over the Document, the link
graph, and the registry through the condition evaluator and the resolver:

1. **Present attributes** — each is known, allowed where it appears, and
   within its range and type.
2. **Presence** — every Required-when and R/R Ch 10 Status rule is evaluated
   for each occurrence it applies to. This pass reports attributes that are
   absent, such as a missing `G\106` ("Required when: Always", Table 9-2);
   a pass over present attributes alone cannot.
3. **Counters and indices** — each `\N` counter agrees with its entries, and
   indices run "with no missing values" (§9.5.1 a).
4. **Relationships** — links resolve and key values are unique.

Every finding names its pass. Severity policy, user rules, and the Chapter 10
recorder profile apply as before (ADR-0006). Diagnostics gain one kind,
**cannot evaluate** (amends point 9).

### 4.5 Cost

The presence pass iterates registry rules per group occurrence rather than
only the attributes present. The rules are compiled and static and TMATS
documents are small, so the cost is expected to be negligible; the benchmarks
of point 15 measure it.

## 5. Refinement T2: derived parameters (Appendix 9-E)

From the team design review, priority T2 (`docs/ROADMAP.md`). Applied
2026-09-26 with the owner's decision on scope; recorded in ADR-0024. It adds
one component to the read-through layer, a dependency graph beside the link
graph, and a scanner rule (**amends point 1 of section 2**).

### 5.1 Scope

The library **parses, validates, and describes** derived parameters;
`irig106-decode` **evaluates** them. Evaluation needs measurement values over
time, trigger timing, and numeric policy (division by zero, the `pow` error
conditions of Table E-9), none of which this I/O-free library sees
(ADR-0010). Engineering-unit conversion and the interpretation of
floating-point bit patterns (Appendix 9-D) stay with `irig106-decode` for the
same reason (NR-007).

### 5.2 The derived-expression component

For every C group whose `C-d\DCT` is `DER`:

- **Formula style** (`C-d\DPAT` = `A`): a hand-written lexer and parser for
  the Appendix 9-E grammar. Precedence and associativity follow Table E-6
  exactly — which differs from C: `& ^ |` bind tighter than `* / %`, and
  `+ -` tighter than `<< >>` — cross-checked against the Yacc declarations of
  the appendix's grammar figures, which agree with the table. Tokens follow
  §E.4–E.5: measurement names of alphanumerics and `$ _ .`, names quoted with
  `"` or `'`, decimal, hexadecimal (`0x…`), and scientific constants,
  case-insensitive throughout.
- **Function style** (`C-d\DPAT` = `N`): a binder that pairs the operator,
  function, or custom-algorithm name in `C-d\DPA` with the ordered inputs
  `C-d\DP-n` and constants `C-d\DPC-n` (order carries meaning; for division
  the first input is the dividend, §E.9.b).
- **Output**: an interpretable description — an expression tree or a bound
  call — whose nodes carry spans back to the `C-d\DPA` bytes, the trigger
  (`C-d\DPTM`, or the single input when there is one input and no trigger,
  §E.9.c), and the number of occurrences (`C-d\DPNO`, read as an effective
  value with its prose default of 1).
- **Validation** (in the four passes of section 4.4): syntax errors with
  locations; arity of the functions Table E-9 lists; names not in that
  "selected" list reported as custom algorithms (a warning); inputs and
  constants used only in the style that allows them; unresolved measurement
  names; cycles among derived measurements.
- **Errata**, read through the owner sign-off and independent AI interpretation review: `==` is the
  equality operator (the grammar is the machine-readable source), and `= =`
  as printed in Table E-3 is accepted with a warning.

### 5.3 Dependencies

Derived measurements appear only in the C group and may depend on telemetry
measurements (R, M, D, B, S groups) and on other derived measurements
(§E.1, §E.5; §E.9.d chains `XA` → `XB` → `XC` → `DMD`). The read-through
layer holds a **derivation graph** beside the link graph: for each derived
measurement, what it reads, resolved to its defining group, with cycle
detection. Consumers get evaluation order from it without re-parsing.

![Derived parameters: parsed and described here, evaluated in irig106-decode](diagrams/derived-parameters.svg)

*Derived parameters.* Both styles become one description with a trigger and a
derivation graph; validation reports syntax, arity, custom algorithms,
unresolved names, and cycles; `irig106-decode` evaluates, while
`irig106-studio` and `tmats` display. The evaluator exists only in the tests.

### 5.4 Scanner rule (amends point 1)

A colon may appear inside a value: Appendix 9-E's own example is
`A<B || B<<C ? D : E` (§E.6.b), so `C-1\DPA:A?B:C;` is valid. **The first
colon of an attribute ends the code name; every later colon belongs to the
value**, which ends at the semicolon (semicolons are not allowed in data
items, §9.4.2). Blanks around the code name are ignored for interpretation
and kept in the bytes — the standard's own example `C-6\DCN :DMC;`
(§E.9.c) has one before the colon.

**Owner scope amendment — 2026-12-14:** the colon-for-semicolon pattern
exemplified by Appendix C-8 can produce a located suspect warning in 0.1,
not a replacement-edit suggestion or an alternate delimiter. No repair/edit
engine is included; §7.5 applies this release boundary. ADR-0007 and the
later L1-WRT-004 policy remain in force for later edits. The
[ADR-0026 amendment](adr/0026-counter-scopes-link-namespaces-and-comparison.md#owner-scope-amendment--2026-12-14-01-diagnostic-only)
preserves the original decision record and documents this 0.1 override.

### 5.5 Proving the precedence

A **reference evaluator exists only in the test suite** and never ships. It
proves the parser's precedence by computing values: for example
`2 + 3 & 1` must equal `2 + (3 & 1)`, not `(2 + 3) & 1` as in C. Every
expression and TMATS example in Appendix 9-E (§E.6.b e–h, §E.9.a–d, both
styles) is a test fixture, with one precedence test per level of Table E-6.

## 6. Refinement T3: setup-record packets versus complete setup records

From the team design review, priority T3 (`docs/ROADMAP.md`). Applied
2026-09-26 with the owner's decision that the assembler lives in the library;
recorded in ADR-0025. It adds an assembler in front of the scanner and
specifies how core supplies DATA and tmats slices its CSDW/text spans (ADR-0036).

### 6.1 The problem

"A single setup record may span multiple consecutive packets. When spanning
multiple packets, the sequence counter shall increment in the order of
segmentation of the setup record, n+1" (Chapter 11 §11.2.7.2, 106-24R1). Each
fragment's packet body begins with its own CSDW. Reading each packet on its
own — as UC-02 first said — would split a valid record, break any attribute
that crosses a packet boundary, and compute `G\SHA` over the wrong bytes.

![One setup record, three packets: slicing and assembly](diagrams/setup-record-assembly.svg)

*Slicing and assembly.* One record spans three consecutive `0x01` packets
whose sequence numbers roll over from `0xFF` to `0x00`. Each packet is sliced
by its header, optional secondary header, and Data Length; filler and data
checksum are never included. The assembler joins the fragments into one
complete record with a provenance map; only complete records are scanned,
and `G\SHA` covers the assembled body. The acceptance test
`multi_packet_setup_record_is_assembled` uses exactly this stream.

### 6.2 Division of work

| Stage | Owner | Input → output |
|-------|-------|----------------|
| Packet finding/trust and DATA spans | `irig106-core`, consumed by the CLI | acquired source → header-only PacketFacts + borrowed DATA spans + unchanged PacketInfo sideband |
| Setup CSDW/text slicing | TMATS adapter/assembler | current-packet DATA prefix/text spans → managed owned setup text |
| Assembly | **the library** (no I/O) | managed owned setup fragments + owned provenance → logical candidate records; no retained core credits |
| Reading | the library (scanner, section 2 point 1) | complete record → Document |

The assembler takes bytes and provenance, never files, so it is consistent
with ADR-0010 and reusable unchanged by `irig106-ch10-reader`,
`irig106-studio`, and `irig106-core`.

### 6.3 Core-owned DATA boundary (ADR-0036)

Core is the single reader and owns packet finding, bounds/trust and header/
secondary checksum evidence. The CLI consumes header-only PacketFacts plus borrowed DATA spans and
PacketInfo integrity/trust sideband ALONGSIDE those facts; tmats does not reconstruct packet/header/trailer extents or
choose RDG-008 byte/word secondary-checksum readings. All core evidence,
including data NotChecked, passes through unchanged. Packet data-checksum
verification is a core feature request scheduled by the owner, with no local
fallback. Chapter 11's 24/12-byte headers and body/filler/checksum facts are
reference facts, not another CLI implementation.

TMATS takes the first four logical DATA bytes as CSDW and the remaining
bytes as text, even when either crosses block boundaries. Core DATA already
excludes headers, filler and checksum. No whole-DATA coalescing is required.
Input owners keep core blocks alive during the current packet only; setup text
is copied/charged before retention, while other data payloads remain zero-copy.

### 6.4 Assembly contract (the library)

- **In:** core DATA in file order as borrowed non-contiguous spans, with
  header-only PacketFacts, DATA-derived CSDW and PacketInfo sideband/provenance — file
  offset, channel ID, sequence number, relative time counter, the CSDW fields
  (FRMT, SRCC, RCCVER), and the data-type version.
- **Out:** candidate records with logical TMATS concatenation over managed
  owned setup-text fragments (no retained core blocks), one
  CSDW summary, and a **provenance map** from every body offset back to its
  packet and offset, so every diagnostic can name the packet it came from.
- **Boundary rule** (reviewed interpretations, because the standard defines
  no end-of-record marker): fragments are joined while they are consecutive
  data type `0x01` packets within each channel, independently, whose sequence
  numbers increase by one modulo 256 and whose CSDWs agree on FRMT/RCCVER.
  INT-011's owner clarification (reconfirmed 2026-11-23; AI CONCURS on #38 at c623b15) makes
  other-channel packets provenance/information only, never a stop condition;
  a same-channel intervening packet stops that channel's joining. Retain
  each run's START reason alongside its stop evidence for leading-truncation
  review. Core-owned channel-0 conformance (setup only on 0 from 106-11, with
  later channel-0 content restrictions) is separate from joining; owner Q16. Each
  joined run is then **complete**, **incomplete**, or **ambiguous**, with the
  evidence that decided it — the body's final byte, gaps, CSDW changes,
  repeated single-entry attributes (ADR-0031, INT-034). Only complete records
  govern by default; uncertainty is reported, never guessed.
- **Checksums:** standard `G\SHA` uses the assembled body in 0.1. Flex
  compatibility over that body is deferred beyond 0.1 (owner, 2026-12-20).
  Keep its reference evidence/scripts/CI frozen and unchanged; the
  [ADR-0014 amendment](adr/0014-tmats-checksums.md#owner-release-scope-amendment--2026-12-20) changes
  release scope, not the accepted later compatibility semantics.

Completeness follow-up (2026-11-23): INT-034's "followed by another packet"
means SAME-CHANNEL. An otherwise complete boundary-ending EOF run remains
complete with its labelled basis. PROVISIONAL open-run observations never
stop joining. Joey signed explicit versioned provisional snapshots with
visible invalidation on 2026-11-28 (INT-034), without automatic governance or
cut-text use. INT-028/031 preserve independent takeover/access gates.
Q25 A precedence is recorded in INT-034 with FINAL CONCUR at #91 5f4f3c4;
Q26 report/show policy is recorded in ADR-0039. The coordinator reading of Q26 “matching irigtime” (2026-11-28), pending
owner confirmation, is ASCII-only JSON with Unicode escapes/surrogate pairs; raw/extract bytes remain unchanged (CLI section 4).
Finite aggregate open-run retention and a typed limit error are required;
accounting, numeric policy and recovery details remain review work. See the
[batch 15 draft](research/2026-11-23-completeness-contracts-draft.md).

### 6.5 Session rules and edition codes

Across the complete records of one recording: ASCII and XML are never mixed
("It is not permissible to have both ASCII and XML Chapter 9 TMATS attributes
in the same session"); a record with SRCC = 1 is preceded by a
configuration-change event packet; from 106-17, setup records are on channel
`0x0000`. RCCVER defines `0x07` (106-07) to `0x0E` (106-22) and reserves the
rest; each code reads as its table states — `0x0E` "RCC 106-22", with the
labelled note that 106-23 to 106-24R1 assign no newer code — and reserved
values as unknown (ADR-0032);
RCCVER declares what the recorded data complies with, not the TMATS edition;
section 9 keeps the two apart (ADR-0028).

### 6.6 Channel IDs

`R-x\NSB` gives the number of high-order channel-ID bits that identify a
multiplexer source (Chapter 11 §11.2.1.1 b). Channel views (UC-05) split
channel IDs accordingly.

## 7. Refinement T4: counters, keys, links, and comparison

From the team design review, priority T4 (`docs/ROADMAP.md`). Applied
2026-09-26 at the owner's direction; recorded in ADR-0026. It makes the
interpretation layer (section 4.1) declare counters and links precisely, and
gives passes 3 and 4 of section 4.4 exact rules. The shape of the
architecture is unchanged.

### 7.1 Counter declarations

Every `\N` counter in the registry declares:

- the **code pattern and index position it governs** — `D-x\MML\N-y-n`
  governs the location index `m` of `D-x\MNF\N-y-n-m` and of the other
  `-y-n-m` attributes;
- its **parent scope**, the indices held fixed — `D-x\MNF\N-y-n-m` counts
  the fragments `e` of one location `m` of one measurand `n` in measurement
  list `y` (as in `D-x\WFP-y-n-m-e`), so contiguity
  is checked separately for every parent-index combination (106-24R1
  Chapter 9 has 49 such nested counters, for example `Q-d\NSF\N-i-n-m-o`);
- whether its indices run **from 1 to N "with no missing values"**
  (§9.5.1 a), or carry a cited exception. The one exception found is the X
  group: "The values of "x" in "X-x" are not necessarily contiguous"
  (§9.5.14).

Pass 3 checks each counter against its entries per parent combination. A
condition naming a counter without indices ("Allowed when: D\MNF\N > 1") uses
the occurrence scope of section 4.2.

### 7.2 Link declarations and resolution

Every link in the registry declares:

- its **source** attribute and its **target namespace** — the key
  attributes it may resolve to, built from both the "Links to:" and the
  "Links from:" fields of Chapter 9. The two sides do not always agree:
  `R-x\CDLN-n` lists "Links to: P-d\DLN, B-x\DLN, S-d\DLN", while
  `Q-d\DLN` lists "Links from: R-x\CDLN". Each disagreement is settled in a
  reviewed interpretation (ADR-0022), never by the code;
- a **selector** where targets overlap. `B-x\DLN` is linked from both
  `R-x\CDLN` and `P-d\DLN`, so bus data carried in a PCM stream shares the P
  group's data-link name, and a recorder channel naming it matches both. The
  channel data type (`R-x\CDT-n`) of the same channel selects the group;
- its **cardinality** — exactly one, at most one, or many.

The link graph (section 4.2) resolves every link to one of three results, and
no link is silently dropped or silently chosen:

| Result | Meaning |
|--------|---------|
| Resolved | exactly one candidate remains after the selector |
| Unresolved | no candidate (L1-VIEW-003) |
| Ambiguous | several candidates remain; all are listed, none is chosen |

An ambiguous link makes every value read through it ambiguous (section 4.3).

![How a link resolves](diagrams/link-resolution.svg)

*Link resolution.* A recorder channel's data-link name matches a P group and,
ignoring case, the B group of bus data carried in that PCM stream; the
channel-type selector keeps P, so the link resolves. Two P groups with the
same name leave two candidates: the link is ambiguous, both are listed, and
pass 4 reports the duplicate key. A name with no key is unresolved. `P-1\DLN`
and `D-1\DLN` holding the same value is the link itself, not a conflict.

### 7.3 Key uniqueness

"Any attribute with a Links from: is a key and must be unique in the TMATS
file" (§9.5.1 a) cannot mean that every key differs from every other:
`P-d\DLN` and `D-x\DLN` are both keys and are linked **because** they hold the
same value. A key is unique **among the values of the same attribute**, in
the scope the registry declares — the whole document for `P-d\DLN`, one
parent occurrence for a nested key. Equal values across linked attributes
are the link, not a conflict. Pass 4 reports duplicate keys, and links into
a duplicated key are ambiguous rather than resolved to the first match.

### 7.4 Comparison rules

"For alphanumeric data items, including keywords, either upper or lower case
is allowed; TMATS is not case sensitive" (§9.4.2). Code names, keywords, and
link values are compared with **ASCII case folding**; the stored bytes keep
the original spelling. Blanks inside values are significant (they are
compared as written).

### 7.5 A colon where a semicolon is meant (suspect)

The standard's own example contains 18 attributes ended with `:` instead of
`;` (Appendix 9-C, page C-8, 106-17 onward), for example
`D-1\MML\N-1-1:2: D-1\MNF\N-1-1-1:1: D-1\WP-1-1-1-1:14;`. Under the rule of
section 5.4 this is one attribute whose value holds the next two. The scanner
keeps it exactly so and, when a colon inside a value is followed by a
complete code name and its own colon, reports **"possible `;` typed as `:`"**
as a located warning only in 0.1 (owner scope amendment, 2026-12-14), with no
replacement-edit suggestion or repair/edit engine. Later releases retain
ADR-0007 and L1-WRT-004; this is not a permanent suggestion prohibition.
A colon in a derived expression (`C-1\DPA:A?B:C;`) is not followed by a code name and is not
reported. The owner holds this finding **suspect** until it is checked
against real recordings (`docs/ROADMAP.md`, "Suspect findings", S1).

## 8. Refinement T5: the interpretation register and three-source relationships

From the team design review, priority T5 (`docs/ROADMAP.md`). Applied
2026-09-26 with the owner's decision to start the register now; recorded in
ADR-0027. It adds a register beside the registry and a third input to the
registry generator.

### 8.1 The interpretation register

`docs/INTERPRETATIONS.md` lists every place where the standard is
inconsistent, incomplete, or silent and the design had to choose: the
sources quoted verbatim, the behaviour, the reason, the design status
(accepted or suspect), owner sign-off and independent AI review (ADR-0033), and a focused test.
Tests name their entry (`/// Interpretations: INT-NNN`), and the trace
matrix lists each entry with its tests. Code relies only on listed
interpretations. When the registry's interpretation files exist, the
register is generated from them.

The registry pipeline diagram (section 4.1) shows where the register sits:
interpretations are written and reviewed in the interpretation layer, the
register is their human-readable index, and CI check 5 requires a register
entry for every relationship that only some of its sources state.

### 8.2 Relationships from three sources

Chapter 9 claims that "All valid paths are documented in "Links to:" and
"Links from:" attributes" (§9.5.1 b). They are not:

| Relationship | "Links to:" | "Links from:" | §9.5.1 b | Register |
|--------------|-------------|---------------|----------|----------|
| `R-x\CDLN-n` → `Q-d\DLN` | omits Q | lists R | (h) states it | INT-001 |
| sub-channel and network names → B, S, Q | no field | not listed | (g), (h) state it | INT-002 |
| `P-d\DLN` → `B-x\DLN` | "B-d\DLN" | lists P | (e) states it | INT-004 |
| `H\TA` → `G\TA` | no table | no table | not listed; §9.5.12 states it | INT-006 |

The registry generator takes the union of the three sources as candidates,
uses only reviewed definitions, and fails when a relationship that only some
sources state has no register entry. The resulting declarations feed the
link resolution of section 7.2 unchanged.

### 8.3 What the extractor reports

The table extractor never assumes the tables are complete. Besides the
coverage count (ROADMAP coverage item 1) it reports: links naming code names
no table defines; conditions naming unknown attributes or keywords (the Q
group's `FBCIN`, INT-007); and attributes defined only in prose (`H\TA`,
`H\ST-n`).

### 8.4 The H group

"The only H group attributes defined in this standard are" `H\TA` and
`H\ST-n`; the rest is reserved "for those instrumentation organizations that
choose to use the TMATS standard in this way" (§9.5.12), and §9.7 says the
group "has never been implemented", IHAL having taken its purpose. `H\TA`
and `H\ST-n` are built in, `H\TA` links to `G\TA`, and every other H
attribute is organisation-defined: supplied through the user overlay like
the V group (ADR-0008) and preserved, reported as undefined, when no
definition is given.

## 9. Refinement T6: edition declarations and the validation basis

From the team design review, priority T6 (`docs/ROADMAP.md`). Applied
2026-09-26 with the owner's choice of a labelled fallback; recorded in
ADR-0028, which partly supersedes ADR-0016.

### 9.1 Two declarations, two questions

| Declaration | Where | What it says | Reading |
|-------------|-------|--------------|---------|
| TMATS edition | `G\106` (Table 9-2) | "Version of RCC IRIG 106 standard used to generate this TMATS file. The last 2 digits of the year should be used." | candidate editions (`24` → 106-24 or 106-24R1), or "unrecognised" (INT-014, INT-015) |
| Recording-format version | setup-record CSDW, RCCVER (Chapter 11) | "which RCC release version applies and to which the following recorded data complies with" | one edition as its table states (`0x0E` "RCC 106-22", noted as unchanged through 106-24R1), reserved, or "not declared" before 106-07 (INT-012, INT-016; ADR-0032) |

Both are kept exactly as read and reported side by side, per document and
per setup record. Neither is rewritten from the other, and a difference
between them is **not a finding** by default — TMATS written to one edition
may describe a recording that complies with another. A user rule may flag
it (ADR-0006).

### 9.2 The validation basis

![Two declarations, and the rules actually applied](diagrams/edition-basis.svg)

*Choosing the rules.* An override wins. Otherwise the edition `G\106` names
is validated if the registry covers it (106-04 to 106-24R1), or given a
compatibility check, named as such, if it does not. Otherwise — `G\106`
missing or unrecognised — a labelled fallback applies: the edition RCCVER
reads as (for `0x0E`, the newest it covers, INT-017), else the baseline
106-24R1. The report always states the rules applied and their basis:
**override**, **declared**, or **fallback** with its reason.

### 9.3 Compatibility checks

A file declaring an edition the registry does not cover — `G\106` = `96`, or
an edition after the baseline — is never reported as "validated against"
that edition. The library runs a **compatibility check** against 106-04 (for
older files) or the baseline (for newer ones) and names it so in every
report, which reconciles ADR-0016's "unknown editions are not guessed" with
its useful checking of old files.

## 10. Refinement T7: edit transactions and the checksum stamp

From the team design review, priority T7 (`docs/ROADMAP.md`). Applied
2026-09-26 with three questions left open for the owner (F1–F3); recorded
in ADR-0029, which refines ADR-0007 and ADR-0014. Point 10 of section 2
(edits as a patch list, byte-faithful output) stands; this section defines
what an edit may target, how a set of edits is applied, and how the stamp is
computed.

![An edit set is one transaction; the stamp is its last step](diagrams/edit-transaction.svg)

*Transactions and the stamp.* A set of edits is validated as a whole,
applied atomically as a new revision, the derived state it affects is
rebuilt, and the emitted bytes are re-read and verified; any rejection
refuses the whole set. A stamp is the last step and hashes the final bytes,
including any line break the insertion added.

### 10.1 What an edit targets

An edit names an item by an **item ID bound to one document revision**, or
by code name. The whole set is rejected, with a finding naming the edits and
items involved, when:

| Case | Rule |
|------|------|
| Overlapping edits | two edits touch the same bytes or the same item; inserts at one position keep the set's order |
| Stale item ID | the ID belongs to another revision; it is never re-targeted |
| Duplicate attributes | a code name matches several items and the edit names neither one item nor "every occurrence" |
| Renumbering collision | the target index is in use and the same set does not move its occupant (a swap is validated as a whole) |
| Extensions of a removed attribute | **open — follow-up F2** |

Counters change only when the set says so; otherwise the transaction's
findings suggest the counter edit (ADR-0007).

### 10.2 The transaction

1. **Validate** the whole set: targets, the rules of 10.1, and well-formed
   new text (code names parse; values contain no `;`, §9.4.2).
2. **Apply** it atomically, producing a new revision; the original is
   untouched, and on any failure nothing changes.
3. **Rebuild** the derived state it affects: index, link graph, derivation
   graph, effective values. The first implementation rebuilds in full; the
   benchmarks decide whether incremental rebuilding is worth it.
4. **Verify** by re-reading the emitted bytes: they must hold exactly the
   intended attributes, and a stamped checksum must verify.

### 10.3 The stamp

The digest excludes only the text "from "G\SHA:" to the following ";"
(inclusive)" (Table 9-2; Chapter 6 §6.2.3.11 f). Anything written around the
item — a line break added on insertion — is hashed, so the stamp is the
**last step of a transaction**: emit the final bytes with the `G\SHA` item in
place, using the document's own separator and line ending; compute SHA-256
over every byte outside the item; write the value inside the item, which
cannot change the digest; verify.

### 10.4 `G\SHA` policy

| Case | Behaviour | Register |
|------|-----------|----------|
| `g\sha` in another case | it is the code name (§9.4.2); the same text inside a value is not (D6) | INT-018 |
| no following semicolon | error; verification "malformed"; a terminator is suggested | INT-019 |
| upper-case hex that otherwise matches | a match, with a warning ("lower-case", Chapter 6) | INT-020 |
| two or more items | **coordinator-decided, 2026-11-21; owner may override:** indeterminate; list every occurrence, preserve bytes, refuse stamping until fixed, never claim positive verification | INT-021; ADR-0034 |

### 10.5 The generator

With sufficient input, generated TMATS validates for the selected edition.
With insufficient input the generator returns an **incomplete draft** and a
finding for each missing input; it never presents the draft as valid and
never invents values (L1-WRT-006, UC-13).

### 10.6 Open follow-ups

F1 is coordinator-decided (2026-11-21; ADR-0034), subject to owner override.
F2 (removing an attribute that X extensions point to) and F3 (suggesting `:` where `=` was typed, as in Chapter 6's
`.TMATS WRITE` example `G\DSI\N=18;`) are open in `docs/ROADMAP.md`,
"Follow-ups for the owner". Until each is decided, the implementation
chooses no behaviour for it.

## 11. Components from the consumer contracts

`docs/TMATS-IN-CHAPTER-10.md` (follow-up F4) defines what the library gives
the rest of Chapter 10 processing; applying it (follow-up F8) adds these
components, all pure functions over data the caller supplies (ADR-0010):

- **The packet check** (L1-CH10-007; UC-18) — takes packet summaries, plain
  `irig106-types` data, and the governing description; reports unknown and
  disabled channels, wrong data types, ungoverned packets, silent channels,
  and misuse of channel `0x0000`.
- **The configuration timeline** (L1-CH10-008; UC-19) — built from the
  complete setup records in file order; classifies each (first, repeat,
  change), shares one description among identical records, reports what
  changed using the attribute comparison (L1-WRT-005), and answers which
  record governs a file offset or time.
- **The channel-type table** (L1-VIEW-009; INT-024) — the reviewed
  correspondence between `R-x\CDT-n` with its data-type-format attribute and
  the packet data types of Chapter 11 Table 11-4.
- **The time view** (L1-VIEW-007; UC-20) and **labelled assumptions**
  (L1-VIEW-008) for what a caller supplies that the TMATS does not give.

The loop that joins the packet reader, this library, and the decoder lies
outside the library, in each tool (ADR-0030; `docs/diagrams/joining-loop.svg`).
Consumers share each description by reference; only the setup record's
TMATS body is copied, once (`docs/TMATS-IN-CHAPTER-10.md` section 4.13).

## 12. Decisions this architecture must honour

Recorded as ADRs in `docs/adr/` (0001–0019, 0022–0029 accepted): the lossless ordered attribute store as the
single source of truth; owned standalone documents plus borrowed core DATA
for zero-extra-copy assembly (ADR-0036); the
layered, spec-cited registry generated by a script (no `build.rs`);
registry-driven validation with severity policy and user rules; no automatic
repair (suggested edits, explicit apply); first-class V and X groups; shared
ecosystem types from `irig106-types`; the two-crate lockstep workspace
(`irig106-tmats` and `irig106-tmats-cli`, binary `tmats`); the ONE Chapter
10 reader in core, consumed by the CLI (ADR-0036); `G\SHA`
over the original bytes and the flex signature as a labelled compatibility
option (post-0.1 under the owner's 2026-12-20 scope amendment); no I/O in the library; the edition strategy; the two-layer registry
with reviewed interpretations and defined condition semantics (ADR-0022);
validation in four passes over effective values (ADR-0023); derived
parameters parsed, validated, and described here and evaluated in
`irig106-decode` (ADR-0024); setup records assembled from their packet
borrowed DATA spans in the library, with packet finding/checksum evidence
owned by core and logical CSDW/text slicing in tmats (ADR-0036); counters with declared scopes, links with declared namespaces,
selectors, and cardinality, keys unique per attribute, and case-insensitive
comparison of code names, keywords, and link values (ADR-0026); an
interpretation register, relationships generated from three sources, and the
H group's two built-in attributes (ADR-0027); the TMATS edition and the
recording-format version kept apart, with every validation report naming the
edition applied and its basis (ADR-0028); edits as validated, atomic,
verified transactions over targets bound to a revision, with the checksum
stamp hashing the final bytes (ADR-0029; F1 coordinator-decided by ADR-0034, F2/F3 open). The original
proposal is captured in ADR-0020 and ADR-0021 (proposed).

## 13. To be written

- Module structure and public API sketch (document, scanner, keys and
  index, registry and overlay, link graph, condition evaluator,
  effective-value resolver, derived-expression parser and derivation graph,
  views, validator, edits and writer, checksums,
  Chapter 10 setup-record assembler, packet check, configuration timeline,
  channel-type table, superseded prototype CLI packet reader).
- The condition language's grammar and the interpretation file format.
- Data flow per use case (UC-01 … UC-17).
- Error and diagnostic model; JSON output schema for the CLI.
- Performance and memory budget, set after the first benchmark.
