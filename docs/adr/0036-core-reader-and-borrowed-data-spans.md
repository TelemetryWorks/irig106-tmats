---
status: accepted architecture; coordinator-decided integration; setup-text ownership amended by owner 2026-11-29
date: 2026-11-26
decision-makers: Joey (2026-11-22 architecture); coordinator (integration decisions)
---

# One core reader; borrowed DATA input and owned setup text

The owner's 2026-11-22 architecture puts the ONE Chapter 10 reader in
`irig106-core`. The coordinator confirms core 0.1.0 is published and the
core 0.2 whole reader is merged. ADR-0019's replacement condition has been
met: the tmats CLI depends on core for packet finding, trust and primary/
secondary-header checksum evidence. It must not grow a second reader.
This supersedes the temporary-reader responsibility in ADR-0019 and the
packet-reading/checksum ownership in ADR-0025, not its TMATS assembly rules.

Coordinator decisions, 2026-11-26 (owner may override):

- tmats does NOT verify packet data checksums. It consumes core's integrity
  evidence as-is, including NotChecked until core provides verification.
  Data-checksum verification is a core feature request; the owner decides
  when core implements it. There is no tmats fallback implementation.
- TMATS accepts non-contiguous DATA spans directly. The original zero-extra-
  copy setup-retention policy is superseded by the owner amendment below. The adapter consumes core PacketFacts and
  borrowed DATA spans; tmats keeps only logical CSDW/fragment slicing.
  Core's evidence, including RDG-008 byte/word secondary-checksum readings,
  passes through unchanged; tmats chooses neither algorithm nor verdict.

PacketFacts is the HEADER-FACTS type from irig106-types; it has no trust or
integrity fields. Core's PacketInfo sideband carries secondary_integrity
(RDG-008), data-checksum state, admission evidence and ranges ALONGSIDE
PacketFacts. Preserve that sideband unchanged; do not add fields to
PacketFacts. tmats 0.1 release requires types 0.2 and core 0.2 published
first; the already-published core 0.1.0 is not that prerequisite.

## Owner amendment — setup copy A, 2026-11-29

Relayed owner direction, verbatim:

> 'setup copy A': tmats copies setup text (CSDW-stripped fragments) into its own 512 MiB managed budget as fragments arrive, charged at actual size. It never holds core blocks beyond the current packet. Amend ADR-0036 for SETUP TEXT ONLY (record the owner's words); data payloads remain zero-copy elsewhere. Q22's reader-progress is satisfied because tmats holds no core credits.

This amendment applies to SETUP TEXT ONLY. Borrow non-contiguous core DATA
for the current packet, read its four-byte CSDW and copy only the remaining
text into TMATS-owned managed storage as each fragment arrives. A CSDW or text
may cross block boundaries; no whole-packet DATA coalescing is required.
Per-channel runs retain owned text and owned provenance/facts, not core block
owners or references keeping those blocks alive beyond the current packet.
Original source-range mappings and core integrity/trust readings stay unchanged.
Other data payload paths remain zero-copy; no second reader or local packet
checksum implementation is authorized.

The aggregate default stays configurable 512 MiB under memory A, including
actual retained text capacity and metadata. Existing all-or-nothing refusal,
explicit retry after relief and no automatic buffering/run termination remain.
A refused packet is not secretly retained for retry; the caller must still have
or reacquire its source. Allocator overhead remains excluded uncertainty, not
an RSS bound. Releasing current core borrows is separate from releasing the
TMATS-owned bytes. Retained TMATS core credits are zero: Q22 no longer depends
on a nonzero-credit cap/progress-reserve feature in core. Concrete adapter,
copy/accounting, source-lifetime and reader-progress tests still precede an
implementation-complete claim. Core admission refusals/drain reports remain
separate unchanged evidence. No new packet/span cap follows from the 256-span
fixture, and no TMATS completeness/governance rule changes.

Keep Chapter 11 facts as reference, not a second implementation. These are
architecture/integration decisions, not new TMATS interpretation approvals.
No report/rendered-output format is chosen. Concrete dependency version/API
and lifetime signatures must be verified before implementation; no core
source/API inspection or cross-repository issue filing is implied here.
