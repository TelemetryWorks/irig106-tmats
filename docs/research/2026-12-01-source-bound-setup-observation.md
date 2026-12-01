# R1a: private source-bound header and raw setup observation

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
