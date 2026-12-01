# Published core 0.3 current-packet source adapter

Coordinator 2026-12-01: core 0.3.0 and types 0.2.0 are published; start the
adapter after #227 (merged dca87c48). Depend on these exact crates.io versions,
not sibling paths or Git. This is the first small adapter slice under
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md) and
[setup copy A step 3](2026-11-29-setup-text-copy-plan.md#sequence).
#227 was independently APPROVED at 45c5ca29: CI 46560250149 12/12,
CodeQL 46560244356 3/3. Its M19 private-corruption fixture stays optional.

## Verified published API and construction

Inspected the actual registry packages downloaded with Cargo, including
core 0.3.0 `src/whole.rs`, `src/integrity.rs`, `src/admission.rs` and
`src/pool.rs`, and types 0.2.0 `src/packet_facts.rs`.
[core API](https://docs.rs/irig106-core/0.3.0/irig106_core/):
`PacketBuf::info()` is None before completion; `data_spans()` borrows DATA
without secondary/filler/checksum bytes. `PacketInfo::packet_facts()` returns
types' scalar PacketFacts. PacketInfo owns no payload blocks, but this slice
borrows it unchanged rather than retaining a clone.

`CorePacketSource::new(&PacketBuf)` returns None without complete info; private
fields bind that exact packet and its exact info. No caller-supplied evidence,
from_parts, DATA factory, coalescing or reconstructed PacketInfo is accepted.
The fixed inline source borrows only. `packet_facts()` delegates to core, never
infers edition/trust/continuity. `info()` exposes the original reference, including
RDG-008's two readings, admission, ranges and data-checksum state unchanged.
Core 0.3 now verifies data checksums by default; disabled verification remains
NotChecked. TMATS neither computes nor upgrades a checksum.

`admit_data_spans` uses the existing charged PairedDataSpans admission with
that packet's repeatable data_spans, original PacketInfo reference and actual
PacketBuf identity. Only the temporary reference-list capacity and its inline
are charged, once, before allocation; existing rollback/capacity rules apply.
External locking covers each admission. Borrowed core backing is charged to
core's separate pool. Drop never refunds TMATS metadata; release explicitly
after dropping the list. A retained source view/list excludes clear/reuse through
Rust borrows; neither clones blocks. Debug reports only DATA length/span count.

## Oracles and limits

Tests/design precede implementation. Real WholePacketReader produces PacketBuf
fixtures; no fabricated PacketInfo or secondary reader. Independently packed
headers and primary checksum in test fixtures are test input only.
- Empty buffer gives None without charge; later completion is visible.
- Small and two-block DATA: exact source pointers, bytes, facts, ranges and
  original evidence/identity; no whole-frame or DATA copy.
- Secondary byte/word/reserved readings and all core checksum dispositions
  (Absent, NotChecked, Verified, Mismatch) remain visible.
- Refused list/copy keeps current packet and prior charge; relief permits an
  explicit retry. Refusal never becomes a core tail or inferred EOF.
- Retain many owned setup copies exceeding a small core pool's payload capacity,
  clear each packet, and keep reading. Packet credits reach zero after clear;
  text bytes survive reuse. This proves this boundary releases credits, not
  that a complete mapped-record/Q22 implementation exists.
- Compile-fail tests pin both source/list lifetime and packet mutation exclusion;
  Debug is bounded with a large payload.

This adapter does not route data types, decode CSDW fields, create join facts or
source-piece geometry, retain the complete sideband in a mapped candidate,
finalize phases, qualify records or expose B1c. Non-setup source inspection is
also borrowed and allocation-free by construction; span-list allocation is an
explicit host operation, never automatic for every packet. No allocation counter
or timed traversal is claimed. The registry remains inactive; no new L3 marker.
The next reviewed slice must design owned sideband/source association under the
single mapped-candidate transaction before claiming full adapter/progress or
record completeness. INT-031/034/045/048/051/053 and INT-066 remain unchanged.

## Validation

Tests/design and crates.io dependency pins were committed first at `f611aff9`;
PR #228 was opened before the implementation push. MSRV 1.85 full workspace,
all features: **680 passed**. After strengthening the nonzero packet-offset
assertion and linting the test assertions, the five adapter tests and all
14 library doctests were rerun separately and passed. Stable Clippy (all
workspace targets/features) and rustdoc with warnings denied pass. Formatting,
trace freshness and whitespace checks pass. No local i686 run is claimed;
unchanged CI covers that architecture and package/publication checks.

Six compiled mutants were killed by the complete adapter integration target,
without a positional name filter: suppress completed info; use frame spans
instead of DATA; skip the first DATA span; reset PacketFacts source offset;
bypass the caller's ledger; and hard-code Debug's span count. A first attempt
at the offset mutant called core's private header helper and did not compile;
it was discarded and replaced by a compiling PacketFacts reconstruction.
Both new compile-fail doctests pass for the intended borrow/lifetime errors.

The initial large-input test run exposed core's Uncorroborated refusal under
its default stream size policy. Test-host explicit stream opt-in supplies the
required authorization; production adapter code never changes reader policy.
No allocation-count/throughput claim is inferred from capacity or pool checks.
Registry/comparison artifacts, requirement markers and workflows are unchanged.


## Independent review and next contract

#228 independently APPROVED at 22f4b3f7 and merged fce81160. CI 46562283426
passed 12/12, CodeQL 46562279548 passed 3/3. The test-only delta pins a stored
secondary checksum matching neither reading and different frame/DATA span
counts. Reviewer C2/C8 and the rechecked data-checksum Mismatch filter mutant
are killed; production/dependency pins are unchanged. The reviewer's separate
400-packet allocation/pool probe is supporting evidence, not a committed
allocation-counter test or full Q22 marker.

Next: review the [owned-core evidence contract](2026-12-01-owned-core-evidence-contract.md)
before retaining the complete sideband in the coupled candidate. Publication,
borrowing and byte copying alone do not supply that association or record scope.
