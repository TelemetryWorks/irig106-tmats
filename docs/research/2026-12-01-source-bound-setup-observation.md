# R1a: private source-bound header and raw setup observation

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Follows [#242's construction contract](2026-12-01-record-producer-construction-contract.md),
APPROVED at `332af275`, merged `6d152731`. R1 is split before interpretation:
this slice constructs actual header/raw-prefix observations; R1b separately
reviews supported historical layout binding before FRMT/SRCC/version decoding.
No public API, phase/EOF producer, eligible record or active registry is added.

## Authority and deliberately unavailable fields

CorePacketSource is the only packet boundary. Use its actual PacketFacts,
PacketInfo and original DATA spans, not supplied header facts or a DATA factory.
106-24R1 Ch11 §11.2.7.2 / Figure 11-34 p.11-50 supplies the four-byte prefix;
the [per-edition source inventory](2026-11-27-historical-csdw-layout-sources.md)
records the corresponding older words. This operation copies those four raw
bytes without choosing any layout, field meaning or rules basis.

The pinned core 0.3.0 EditionPolicy is explicitly an admission-size policy,
not an authenticated CSDW-layout selector. Header data-type-version, raw RCCVER
and G\106 must not circularly select a layout. In this R1a product FRMT and
RCCVER stay None because no layout binding has been established; SRCC is not
decoded at all. Raw nonzero/zero/reserved bits stay original, never defaulted.
The raw packet remains readable independently of future layout support.

## Concrete private product

Add a crate-private borrowed CoreSetupObservation, constructed only by project
from the actual CorePacketSource plus SourceLabels (recording/input/packet
ordinal only). Labels stay optional caller provenance; there is no supplied
packet offset to silently repair and no ordinal inferred from sequence.
Header channel/type/sequence and Some(actual byte offset) come only from core.
The product retains the actual source borrow; observation() returns its owned
scalar SetupPacketObservation and source() the exact originating source view.
No Clone/Default/from_parts or caller-supplied observation constructor.

For actual type 0x01, make one allocation-free traversal of original DATA:
checked total length, at most four prefix bytes into [u8;4], compare sum with
core's DATA length/range, and derive the exact packet-relative CSDW-stripped
text Span with checked arithmetic. Empty text has an exact empty span; fewer
than four bytes is typed ShortData, never a fabricated prefix/text span.
All other actual types yield header-only observations with no raw prefix or
text span and do not inspect/decode their DATA. No dispatch/join decision.

validate_receiver requires ptr-equal PacketInfo to the retained source and a
fresh reconstruction of the scalar header/raw observation from that receiver.
Equal bytes in another source refuse. Labels remain host provenance, not a
claim of authenticated recording/session identity. A live borrow excludes
packet clear/reuse; neither a core block nor an owned PacketInfo clone escapes.
Debug is bounded metadata only. Errors are operational and allocate nothing;
None source, EOF, cut, malformed TMATS or format policy is never inferred.

## Accounting and test boundary

The temporary product is fixed borrowed inline control: no heap, DATA-reference
Vec, text copy, map, ledger debit or persistent core credit. Its future retained
control/backing must be included in the enclosing producer's budget. It is
not a separately published or admitted owner. R1a cannot construct a candidate,
phase, Complete enum, snapshot or record eligibility capability.

Tests/design precede implementation. Real reader fixtures independently pin
header offsets/labels, arbitrary prefix values, empty/short DATA, non-setup
routing, two-span DATA, full integrity evidence and equal-content foreign
receiver refusal. A pure four-byte reader seam tests every prefix/text partition
with adjacent buffers and optional empties, without claiming those caller slices
authenticate a source. Overflow and length/range adversaries remain typed.
Private corruption checks pin fresh observation consistency; original packet,
pool and ledger remain unchanged. No private GlobalAlloc hook or safety-policy
change is introduced. #241's public gate remains, and the future actual host
must measure this projection as part of its whole-path Q9 gate.

R1b needs its own concrete supported-layout/provenance review. R2 also still
needs the real traversal/EOF connector, marker trust/profile evidence and bounded
phase storage. CorePacketSource::new(None), core's admission policy or this raw
projection cannot replace those dependencies. Registry activation still waits
on the owner's export. Signed-rule completeness clarifications are folded into
#242's contract; no new interpretation is selected by this slice.


## Implementation and validation

Tests/design first at `9b519a6f`; draft #243 opened before implementation.
The production kernel has no allocation, Vec/list, body copy, ledger call or
profile switch. A source borrow and private scalar observation are the only
product. validate_receiver freshly projects the actual receiver after checking
PacketInfo pointer identity. Optional source labels are not authenticated keys.
The private core source's existing public signatures/exports stay unchanged.

Seven source-observation library tests pass, including genuine zero/distinct
header fields and labels, all 512 prefix partition/empty-buffer layouts, eight
independent observation corruptions and a real declared data-checksum mismatch
read with verification enabled/disabled. Source integrity stays Mismatch or
NotChecked exactly as supplied; no quarantine or text/filler expansion occurs.
The unchanged core-pool snapshot check uses metadata Debug because PoolStats
does not implement PartialEq. That is not an allocation measurement.

MSRV 1.85 workspace/all-features: **743 tests passed**, including **190 library
tests** and **16 doctests**; old/new targets run without positional name filters.
Stable all-target/all-feature Clippy, warning-denied rustdoc, formatting, trace
freshness, diff checks and 429 relative Markdown links/20 anchors pass. No local
i686 or whole-host allocation/performance claim is made; ordinary CI compiles
and runs the new library seams on i686.

Eleven compiled mutants were killed in separate full-library runs: removed
receiver identity/fresh comparison, offset or ordinal from sequence, wrong data
type route, reversed raw prefix, text including prefix, invented format/version,
ignored span total, and checksum-Mismatch filtering. The first ten runs used
the 189-test library baseline; the checksum-filter run used the 190-test baseline.
Sources were restored before the full workspace/Clippy/doc checks. No integration
mutant coverage is claimed for those commands. Library unsafe policy, public
exports, manifests/lock, runtime dependencies, workflows and registry artifacts
are unchanged. R1b's layout-binding contract and whole-host Q9 remain separate.


## Independent review and R1b boundary

#243 was independently APPROVED at `d8837a2e`, merged `5ddd8424`.
Exact-head CI 46607291931 passed 12/12 and CodeQL 46607284326 passed 3/3.
The reviewer's separate real-reader probe supports source equivalence and zero
projection allocations, but is not a committed whole-host allocator gate.
Sixteen reviewer mutants were killed; range-length and repeated span-bound
checks were redundant defences under the current core/R1a construction path.
The optional lib.rs comment move is folded into the next
[R1b concrete binding contract](2026-12-01-setup-layout-binding-contract.md).
That review precedes decoding; no layout selector was implicitly approved by
R1a or by core's admission-size policy. Raw access and public candidate semantics
remain unchanged.
