# R2b: source-bound join operands and time-marker guard readings

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Status: independently APPROVED as #248 at `639e2fc4`, merged `612c6bc3`.
Concrete contract after R2a #247 APPROVE at
`4848fd2d`, merged `7cd63fe0`. Follows the independently approved
[R2 construction contract](2026-12-01-phase-closure-evidence-contract.md).
Review this table before code. No public API, time-value decoder, phase engine,
record classification, governing authority or registry activation is added.

## 1. Authority and source verification

[INT-011](../INTERPRETATIONS.md#int-011) supplies per-channel joining with
literal decoded FRMT/version agreement; the existing SetupJoinFields contract
explicitly compares wire fields, not equivalent edition policies.
[INT-012](../INTERPRETATIONS.md#int-012),
[INT-016](../INTERPRETATIONS.md#int-016) and
[INT-017](../INTERPRETATIONS.md#int-017) separately govern version reporting
and fallback. [INT-045](../INTERPRETATIONS.md#int-045) supplies guarded marker
eligibility, channel-use reporting and initial/mid-session closure.
[INT-051](../INTERPRETATIONS.md#int-051) prohibits silent integrity quarantine;
marker guard failure does not make retained setup text missing or cut.
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md) keeps packet
finding/checksums in core and time interpretation in its consumer boundary.

All 14 local archived chapter PDFs were freshly SHA-256 checked against the
[historical source inventory](2026-11-27-historical-csdw-layout-sources.md#primary-source-fingerprints).
The tables below use those exact copies, including archived 106-13 `e3740c7a…`
and 106-20 `e66370ce…`, not the differently paginated copies in the older
[initial-boundary proposal](2026-11-23-initial-time-boundary-proposal.md).
Printed pages, headings, CSDW fields and body figures were read from extracted
text. No raster comparison, real recording test or implemented decoder is
claimed. PDF tools and extracted text remain outside the repository.

### Exact profile/type and body sources

For 07–15 the time section is §10.6.3.2; from 17, Format1/2 use
§11.2.3.2/§11.2.3.3 respectively. Figure numbers are edition-specific.

| Exact context | Header time-type table and printed page | Format1 CSDW/body figures, printed pages | Format2 CSDW/body figures, printed pages |
| --- | --- | --- | --- |
| 106-04/05 | No positive marker support selected by INT-045's checked 07+ scope | Retain original packets; this restriction is not a claim that these editions have no time format | No positive support inferred |
| 106-07 | Table10-7 p.10-35: 11 defined, 12–17 reserved | Fig.10-22 / 10-23–24, pp.10-47–48; ordering p.10-46 | Reserved |
| 106-09 | Table10-7 p.10-32: 11 defined, 12–17 reserved | Fig.10-22 / 10-23–24, pp.10-44–45 | Reserved |
| 106-11 | Table10-7 p.10-33: 11 defined, 12–17 reserved | Fig.10-26 / 10-27–28, pp.10-44–45 | Reserved |
| 106-13 | Table10-10 p.10-30: 11 defined, 12–17 reserved | Fig.10-19 / 10-20–21, pp.10-44–45 | Reserved |
| 106-15 | Table10-10 p.10-27: 11 defined, 12–17 reserved | Fig.10-19 / 10-20–21, pp.10-41–42 | Reserved |
| 106-17 | Table11-4 p.11-6: 11/12 defined | Fig.11-11 / 11-12–13, pp.11-20–23 | Fig.11-14 / 11-15–16, pp.11-23–24 |
| 106-19 | Table11-4 p.11-6: 11/12 defined | Fig.11-12 / 11-13–14, pp.11-22–24 | Fig.11-15 / 11-16–17, pp.11-25–26 |
| 106-20 | Table11-4 p.11-6: 11/12 defined | Fig.11-12 / 11-13–14, pp.11-22–24 | Fig.11-15 / 11-16–17, pp.11-25–26 |
| 106-22 | Table11-4 pp.11-6–7: 11/12 defined | Fig.11-12 / 11-13–14, pp.11-23–26 | Fig.11-15 / 11-16–17, pp.11-26–27 |
| 106-23 | Table11-4 pp.11-6–7: 11/12 defined | Fig.11-12 / 11-13–14, pp.11-23–26 | Fig.11-15 / 11-16–17, pp.11-26–27 |
| 106-24 | Table11-4 pp.11-6–7: 11/12 defined | Fig.11-12 / 11-13–14, pp.11-23–26 | Fig.11-15 / 11-16–17, pp.11-26–27 |
| 106-24R1 | Table11-4 pp.11-6–7: 11/12 defined | Fig.11-12 / 11-13–14, pp.11-23–26 | Fig.11-15 / 11-16–17, pp.11-26–27 |

The same header table rows print current **Data Type Version** values: for 11,
03 in 07/09/11/13 and 06 in 15 and later; for 12, 08 from 17. Keep those source
literals in the marker descriptors as a separate format-revision support
check. They are not setup CH10VER/RCCVER codes or inferred edition names.
Initial executable support requires the actual time packet's header revision
to match its exact selected row; other revisions remain inspectable with an
unavailable binding, not a packet-invalid verdict. This is an API-support
restriction, not a new conformance/recovery rule or a selector of the context.

All type values in this table are hexadecimal. The 22+ table spans pages:
11 is on p.11-6 and 12 on p.11-7. The reserved 13–17 row's printed name range
is not authority to reinterpret those explicit reserved byte values as formats.

## 2. Join-operand producer, without mutating R1a

A private borrowed projection takes the actual R1a observation, its actual
R1b BoundSetupFields and the same explicit exact-context object. Revalidate
receiver pointer, context identity, descriptor, original word/span and fresh
fields before producing a derived observation. Keep R1a unchanged; never
construct a replacement source, mutate a raw word or supply fields from a
foreign equal-byte packet/context. No public factory/from_parts or adopted
caller success flag. The view retains all raw fields and source citations.

| Input evidence | Derived join operand | What it does not establish |
| --- | --- | --- |
| Actual header channel/type/sequence and original offset | Copy the already source-bound R1a facts | Channel is not session identity or a format/layout selector |
| R1b FRMT Present(bit), 09+ layouts in the historical inventory | Some(bit), literal ASCII/XML wire flag for equality | Not an XML parser or a completeness result |
| R1b FRMT NotDefinedByLayout, 04/05/07 | None, with the original absence tag retained | Never synthesize false, including when legacy text otherwise appears ASCII |
| R1b CH10VER/RCCVER Present(byte), 07+ layouts | Some(byte), literal eight-bit operand for equality | Not a declared TMATS edition, interpreted version or usable fallback |
| R1b version NotDefinedByLayout, 04/05 | None, retaining absence | Never synthesize zero or a baseline version |
| SRCC | Preserve separately as Present/NotDefined with its source | Not a joining predicate or restart/aggregation rule |

The literal version operand preserves every byte, including 00–06 and reserved
codes; equal bytes do not thereby name a known edition. INT-016 reporting
still says not-declared/unknown where required. INT-012's literal edition
labels, historical-table reserved findings and INT-017's labelled fallback
must not replace the operand with an equivalent/newest edition. In particular,
0D and 0E are distinct wire bytes even where a later policy names a rules basis.
This is the already reviewed INT-011 wire-equality contract, not activation of
an edition decoder. Do not filter bad/unknown version declarations to change
structural observations. The per-edition FRMT/version layouts and citations
remain exactly those in the historical inventory and R1b descriptors.

A binding comparison may establish the same physical interpretation premise
only from the retained actual context and exact descriptor. Different supported
selections disagree; missing/conflicting/unsupported context stays unavailable.
Do not derive same_candidate_phase or no_same_channel_intervener here: those
require R2c's actual phase and the existing stream's full observation history.
A shared context object is a labelled caller premise, not authentication of
recording identity or physical edition discovery. The actual host must retain
its scope. No raw version, G\106 or core EditionPolicy chooses that context.

Legacy cost is explicit: the current INT-011 operand interface cannot prove
FRMT agreement when the field is not defined. Keep such text/candidates/core
evidence; report the guard unavailable. Do not substitute an ASCII appearance
heuristic, drop a candidate or invent a legacy joining rule. Any future positive
legacy composition needs its own cited review (ADR-0033 for a missing rule).
XML flag evidence likewise remains inspectable without successful ASCII use.

## 3. Source-bound marker guard producer

The private marker view uses actual CorePacketSource and the explicit exact
profile context, not BoundSetupFields (which intentionally refuses non-setup
packets). It retains actual header type/channel/offset, source/context identity,
closed descriptor/source, CSDW/span readings and individual guard results.
Receiver validation re-reads the original source and compares every derived
reading. No constructor accepts a trusted bool, a type supplied in place of
the header, checksum success, or a caller time value.

| Guard or independent dimension | Actual producer and required reading | Negative/unavailable behaviour |
| --- | --- | --- |
| Physical profile | Same explicit-context selection rules as R1b; exact source row above | Missing/unsupported/conflicting context withholds eligibility; no newest-edition, header-version, RCCVER or G\106 selector |
| Recognised header type | Core PacketFacts.data_type, interpreted by the exact row | 11 eligible in supported 07+; 12 reserved before 17 and eligible from 17; other/reserved types never substituted; 04/05 positive support unavailable |
| Format revision support | Original PacketFacts.data_type_version compared with the selected type row's literal above | A mismatch/unsupported revision withholds this executable binding; it never selects another edition or changes the original header |
| Complete primary frame | Actual core completed PacketInfo/ranges and original DATA spans | Empty/cleared/tail/error is not a packet; association errors refuse; tmats implements no sync/header checksum scanner |
| Format-specific geometry | Checked logical CSDW/body extents using the figures below and actual core DATA | Truncated or unsupported geometry withholds positive bounds; no filler/checksum/header bytes borrowed to fill a body |
| Applicable secondary checksum | Core 0.3.0 SecondaryIntegrity::byte_valid is explicitly its selected RDG-008 reading; retain stored, byte_sum, word_sum, reserved and both booleans | False cannot establish checksum trust. Do not replace it with word_valid or byte_valid OR word_valid, recompute a sum or upgrade a failed reading |
| Secondary presence | Actual PacketFacts.has_secondary_header and matching original sideband | Absence is not failed verification. Presence without sideband is inconsistent/unavailable, not successful absence |
| Applicable DATA checksum | Original DataChecksumState: Absent means none declared; Verified carries core's successful width/value | NotChecked remains unavailable, Mismatch remains failed; unknown variants unavailable. No local verification or successful default |
| Clock/time-value availability | Original SRC/FMT (Format1) or NTF/TS (Format2) readings remain evidence | Source NONE alone never disqualifies the marker. No requirement for UTC/lock/calendar decoding; invalid/unknown time values never become fabricated usable timestamps |
| Channel use, separate conformance | INT-045: channel0 time packet under 106-17+ → located channel-use finding, citing §11.2.1.1 b p.11-5 of that exact source | Never silently call it compliant, reclassify it as setup or drop it. This is not a joining/marker-type predicate. Earlier channel-use scopes remain separately reviewed |
| Admission/recovery qualification | Retain original AdmissionEvidence and recovered_bytes alongside all guard results | Never relabel Unconfirmed size or skipped bytes as verified continuity; never turn them into an invented cut, checksum failure or source membership |
| Session/prefix trust and first-marker ordering | R2a traversal plus R2c phase/prefix producer | Not produced by this view. Missing start/prefix/first-candidate proof cannot be filled by a good marker |

Core's selected byte reading is consumed as its qualification, not chosen by
tmats. This is verified against the pinned integrity.rs API/documentation,
not deduced by comparing the sums in tmats. Keep the alternative word reading
visible, including when only it matches. Nonzero reserved fields are retained
as separate evidence; no generic reserved-bit rejection policy is invented.
Re-audit this boundary before changing the exact core pin.

This producer exposes separate readings, not a composite trust/adoption bool.
A failed or unavailable applicable checksum cannot authorise a trusted seal.
Passing packet checks alone never establishes a clean source prefix, session
start, first-fragment eligibility or governing authority. Admission/recovery
qualifiers are not erased by packet-check success. R2c's concrete consumption
review must state how actual prefix/source evidence satisfies INT-034/045/051;
if a composition is missing, raise ADR-0033 before enabling that path. Returning
all dimensions is not a waiver of a missing producer or a placeholder trusted
flag. Integrity findings never silently quarantine retained setup text.

### Logical extent support, not time-value decoding

Across the supported 07+ Format1 figures, the CSDW is four bytes; DATE bit 9
selects three 16-bit day-format words (six body bytes) or four 16-bit
month/year-format words (eight). Thus the cited fixed shapes occupy 10 or 12
DATA bytes. Read the original four-byte little-endian word across arbitrary
DATA seams, using the same per-edition byte-order citations as R1b. Preserve
DATE/FMT/SRC and any defined ITS/reserved bits without parsing a calendar.
Distinguish SRC=None from FMT=None (payload invalid); retain both readings,
never manufacture a valid clock from them. Clock findings and structural
bounds remain independent.

Format2 from 17 has a four-byte CSDW followed by two 32-bit words: NTP seconds
and fractional seconds or PTP seconds and nanoseconds. The cited fixed shapes
occupy 12 DATA bytes. NTF 0/1/2 name NTPv3/IEEE1588-2002/IEEE1588-2008; reserved
selectors do not identify a supported body. TS 0/1 is a time-validity reading,
not proof of checksum trust. No network-frame search or protocol/time decoding
is added; NTP/PTP inside Ethernet never becomes header type12.

Initial executable geometry support is restricted to these exact fixed shapes;
other lengths/unsupported selectors preserve all evidence and report unsupported
bounds, not a TMATS Invalid verdict or a standard recovery rule. This is an
API-support restriction, not permission to trim trailing DATA or relax the
framing/checksum guards. All byte access is checked against original core
DATA ranges; header size is not guessed or fixed at 24. No coalescing, temporary
DATA-reference Vec or full-body copy is necessary: fixed inline cursors and
four-byte stack scratch suffice. This does not decode BCD, UTC, leap seconds,
NTP/PTP epochs or publish a time value. Marker eligibility is not usable time.

## 4. Storage, tests and staged delivery

Use borrowed immutable private views, fixed scalar tagged results and static
exact-source descriptors. No nested heap, ledger effect, owned PacketInfo
snapshot, phase mutation or retained core credit. Event/witness retention is
R2c's separately prepaid bounded storage, never a Vec per time packet. The
library remains I/O-free and forbid(unsafe_code); no new dependency or public
hook is needed. The #241 candidate allocator gate remains met; whole-host
routing/profile/marker/phase/pool/refill/bookkeeping still needs its own actual
integration-crate alloc/realloc gate. Registry activation remains blocked on
the owner's exported review and existing freshness/executable gates.

1. Implement the reviewed join-operand projection with original binding proof,
   literal equality and separate absence/version-reporting evidence.
2. Implement marker profile/geometry/checksum **readings** from this table;
   review the concrete typed results and original-receiver validation first.
3. Only after the remaining source/prefix consumption and bounded phase-storage
   review, couple those readings to R2c. This contract grants no closure today.

Tests start with independent literals, not values generated by the decoder:
09+ FRMT 0/1 and every version byte; equal reserved values remain equality
without declaring an edition; 0D versus 0E stays different; 04/05/07 missing
fields never become false/zero; same/foreign source/context revalidation.
Use real-reader 11/12 packets over every applicable profile with explicit
reserved-type rows, matching/mismatched header type revisions, both DATE shapes, exact/short/excess DATA, secondary and
trailer boundaries, split CSDW/body, SRC=None, FMT=None, TS invalid/valid and
reserved selectors, channel0/nonzero, and unchanged original evidence.

Checksum fixtures cover absent, core-selected byte only, alternative word only,
both and neither, reserved word, plus DATA Absent/NotChecked/Verified/Mismatch;
mutants selecting the alternative or promoting unknown/failed checks must die.
Pin channel-use findings separately from type/profile/bounds readings. Keep
old R1a/R1b, traversal and public-candidate suites unfiltered and separately
invoked under mutants; report actual target counts. Add no requirement IDs,
registry rows or activation overrides. R5 still carries the signed reviewed
G\SHA-on-sealed-text-alone exception with the possible-premature-seal finding;
no local marker result approves that verification or rejoining.


## Contract PR validation

Documentation only: no source, public export, manifest/lock, app, workflow or
registry artifact changes. All 373 relative links and 14 anchors resolve;
trace freshness and git diff --check pass. No executable suite or new marker
implementation was run in this PR; test/mutant rows above are acceptance work,
not claimed coverage. Existing R2a acceptance is recorded at its reviewed head.


## Implementation hand-off

The [private guard producers](2026-12-01-record-input-guard-producers.md)
implement the borrowed projections and independent readings. Keep unsupported
revision/shape distinct from untrusted checksum evidence, as #248's review
emphasised. Relaxing either API-support restriction requires its own cited
review. R2c still owes actual source/prefix/phase consumption and prepaid storage;
no composite trust or closure authority follows from the projections.
