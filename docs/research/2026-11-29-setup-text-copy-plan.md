# Setup copy A: reviewed implementation slices

Authority: owner setup copy A (2026-11-29), recorded verbatim in the
[ADR-0036 amendment](../adr/0036-core-reader-and-borrowed-data-spans.md).
This changes SETUP TEXT ownership only, not IRIG joining/completeness,
G\SHA, numeric/character rules, core trust/checksums or other payloads.

## Current-packet boundary

Borrow core DATA only while processing the current packet. #130 Format1Data
reads one four-byte CSDW over non-contiguous spans; its text_spans iterator
is the byte-exact copy source. #131 PairedDataSpans can pair that temporary
source with unchanged facts/evidence/identity. Neither borrowed wrapper may
be stored in a retained run. After a successful copy, retained setup bytes
and provenance are TMATS-owned and no reference/owner keeps core blocks alive.
Evidence values and original packet/block offsets remain unchanged; copying
an opaque metadata owner is not safe unless it is proven to retain no blocks.

The [ADR density caveat](../adr/0036-core-reader-and-borrowed-data-spans.md#managed-budget-density-caveat)
remains after setup copying: on 64-bit, a 128 MiB text plus 24 B per retained
region reaches 512 MiB at an 8-byte mean, before any other charge; the nominal
7-byte case is 594,392,792 B and refuses. Core-credit amplification is removed,
but short-item parser metadata can still exhaust the ledger. Actual admission
uses capacities/counts, not a mean-size heuristic.

The configurable 512 MiB memory-A ledger covers actual owned text capacity,
metadata, run/provenance/snapshot/error retention across all channels. Actual
allocation capacity, not just logical text length, is reconciled; allocator
private overhead remains excluded uncertainty, not RSS. Existing atomic
refusal, explicit relief/retry and no automatic buffering/termination apply.
A refused source is not hidden in an error/run. Retry requires the caller to
still have or reacquire it; dropping a packet cannot promise later access.
Drop/refund follows the existing explicit-release convention and actual
last-owner relief. Core's own current-packet budget is separate, not added
twice to TMATS owned-retention charges.

## Sequence

1. **Atomic single-fragment copy primitive.** Admit one Format1Data text into
   a fallibly allocated owned buffer, with raw CSDW scalar bytes separate.
   Reserve text plus inline metadata before allocation; copy only [4,D),
   reconcile actual capacity, and roll back on error. Result has no source
   lifetime or core owners. It does not join runs, qualify a record, decode
   CSDW fields, invent PacketInfo or select a time/edition/profile. Tests:
   literal raw-byte oracles, all partitions of a small DATA fixture, empty
   text, controls/high bytes/BOM unchanged, input mutation/drop afterward,
   budget exact fit/refusal/prior-state preservation/explicit retry, allocation
   failure and actual-capacity overshoot, integer-only overflow on native/i686.
   No full ROB/CLI/Q22 integration marker from this primitive alone.
2. **Run admission and owned provenance.** Retain per-channel owned fragments
   under one aggregate transaction with all-or-nothing add. Avoid double-counting
   embedded fragment headers or shared text. Keep original source mappings,
   immutable facts/sideband and start/join/stop reasons without retained core
   owners. Apply only approved INT-011/045/048 boundaries. Refusal does not
   terminate a run or create EOF/Complete. Charge retained snapshots/errors.
3. **Core adapter/progress verification.** Verify actual published core/types
   APIs before integration; no new reader or checksum. Use the temporary
   paired span/facts source, copy text, release all current-packet borrows and
   prove the reader progresses while many setup fragments remain retained.
   Q22 needs no core retained-credit reserve feature: TMATS retains zero credits.
   Test normal/refused copies, source disposition, unchanged RDG-008/integrity
   evidence and no per-packet non-setup allocation. Existing publication/API
   prerequisites remain; this decision does not add dependencies or publish.
4. **Parser handoff and measurement.** Review owned-fragment to document/view
   ownership explicitly. Do not hide a second full setup copy or double-charge
   transferred buffers. Any needed additional setup materialization is budgeted
   and measured. Include required setup-text copies in timed recording traversal;
   report their bytes/allocations separately from other zero-copy data payloads.
   No new numeric throughput/allocation threshold or benchmark dependency.

Each is a small reviewable PR with planned L3 tests and independent oracles;
mechanism tests alone do not claim the entire assembler/reader implemented.
Existing zero-copy slicing tests remain valid at the *input-view* boundary.
The former retained-core-credit-cap fixtures are recast to assert zero credits
past the packet, owned text charging and release/continued reader progress.
Historical research is preserved as history with the live amendment governing.

## Independent work while human comparison is pending

Owner compare A (2026-11-29) schedules the 40-row source comparison; it is not
its acceptance. Registry rows remain inactive until the exported human review
and sheet/manifest hashes are recorded. Source-only/generation-readiness design
and the setup-copy work can proceed independently without activating rows or
claiming READ-029 reader-wide discovery. No interpretation gate is waived.
