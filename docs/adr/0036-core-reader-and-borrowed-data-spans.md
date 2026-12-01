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

## Managed-budget density caveat

Under setup copy A, “never refuse a valid setup” is conditional on the
512 MiB TMATS managed budget; it is not an unconditional admission guarantee.
A 128 MiB setup needs attributes averaging at least approximately 8 bytes even
before other charges. Realistic tens-of-bytes attributes fit the nominal
single-record example below; pathological very-short-attribute files are
refused with a typed budget-exhausted error (about 594 MB for 7-byte items).

Setup copy A removes retained-core-fragment amplification, not parser metadata
amplification. On the current 64-bit layout each retained region costs 24 B.
For a 128 MiB setup-text accounting example (S = 134,217,728 bytes), the
one-text-backing-plus-region subtotal is S + 24*N. That subtotal fits the
512 MiB ledger only when mean region/item size is at least 8 bytes.

| Item density | Region count N | Source + region subtotal | Against 512 MiB |
|---|---:|---:|---|
| About 7 bytes | 19,173,961 | 594,392,792 B | Refused |
| Exactly 8 bytes | 16,777,216 | 536,870,912 B | Exact subtotal, no room for any other charges |
| Exactly 32 bytes | 4,194,304 | 234,881,024 B | Nominal single-record subtotal fits with headroom |

The 7-byte estimate uses floor(S/7), with one item absorbing the remaining
byte; a separate final short region would add another 24 B. At 8 bytes the
subtotal already consumes the entire ledger: inline document/fragment/run
metadata, provenance, snapshots, errors and other channels still need room,
so equality is not a promise that full admission succeeds. Tens-of-bytes items
leave headroom in this nominal example, not a guarantee for every live state.
Any additional retained text backing also costs budget. Admission measures
actual capacities/counts, never estimates them from an average. A pathological
short-item setup can therefore still receive typed budget exhaustion; that is
an operational refusal, not a new TMATS minimum length or malformed verdict.

Keep Chapter 11 facts as reference, not a second implementation. These are
architecture/integration decisions, not new TMATS interpretation approvals.
No report/rendered-output format is chosen. Concrete dependency version/API
and lifetime signatures must be verified before implementation; no core
source/API inspection or cross-repository issue filing is implied here.


## Published integration baseline — coordinator 2026-12-01

The coordinator reports core **0.3.0** published and verified (release run
46429697794), with types **0.2.0** already published. The concrete TMATS adapter
now selects those exact crates.io versions. The former core-0.2 publication hold
above is historical; it is not a continuing blocker. Inspection of the published
0.3 API confirms data-checksum verification is now enabled by default for whole
packets, while an explicit disabled policy yields NotChecked. TMATS preserves
every disposition without computing or upgrading it. See the
[source-adapter contract](../research/2026-12-01-core03-source-adapter.md) for the
first borrowed boundary and real-reader progress probes; no record-completeness
or full adapter claim follows from publication or those probes alone.
