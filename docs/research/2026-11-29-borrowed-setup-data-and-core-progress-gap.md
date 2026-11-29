# Borrowed setup DATA and the core progress evidence gap

This implementation slice prepares ADR-0036 assembly; it does not implement
joining, closure, retained-owner admission or Q22. Owner memory A and the
512 MiB/all-or-nothing/explicit-retry decisions remain unchanged.

## Source and API evidence

IRIG 106-24R1 Chapter 11 §11.2.7.2 / Figure 11-34, printed p. 11-50,
places the four-byte Format-1 CSDW before setup text. L3-CLI-006/008 require
logical slicing over non-contiguous, already identified DATA spans. Reading
four scalar CSDW bytes is not coalescing the text or decoding a CSDW layout.

The published [core 0.2.0 crate](https://static.crates.io/crates/irig106-core/irig106-core-0.2.0.crate)
was inspected on 2026-11-29. SHA-256, verified against the crates.io sparse
index: `5397c28f0a8f86306a82a357509d52675845cb275f89f5b4863cf18f45a99904`.
In `src/whole.rs`, `PacketBuf::data_spans()` borrows DATA slices; `info()`
returns separate `PacketInfo`. The buffers cannot be cleared/reused while
those slices are borrowed. No coalescing is needed. Core's package depends
on `irig106-types ^0.1`; this slice adds neither dependency and does not
claim unpublished types 0.2 compatibility.

`Format1Data` accepts a borrowed slice of borrowed DATA spans. The host must
supply already routed Format-1 DATA and keep its core facts/evidence alongside
it. This primitive has no packet/header reader, type dispatcher, checksum,
trust interpretation, file I/O, owner transfer or payload allocation. It checks
the total length before access, returns a typed short-DATA/overflow refusal,
reads exactly four prefix bytes and borrows nonempty text pieces after that
prefix. Empty spans are harmless. The prefix is removed once per packet,
not once per span. Empty text proves no completeness. Metadata and span-list
ownership remain with the caller; this is not an admitted assembler run.

## Q22 integration limitation / core feature request

Core 0.2.0 exposes pool-wide `PoolStats` (budget, used/coalesced bytes,
allocated/idle blocks and waiters), but not a per-`PacketBuf` charged-owner
inventory or a reader-progress credit reservation. `PacketBuf` owns private
blocks, pool and workspace; DATA slice lengths are not their retained costs.
Pool-wide snapshots do not prove which owners a run retains, how sharing is
charged or that another reader's admission credits remain reserved.

Before retaining packets in the assembler, the core integration needs verified
per-owner retained-capacity/credit evidence and a progress-reserve contract
covering the reader's next admission plus live reader/worker workspaces.
This is a core API/contract feature request, not permission to invent public
fields, infer credits from addresses/logical lengths, guess a one-block reserve
or implement another reader. An explicit caller descriptor is possible under
L3-ROB-014 only with independently verified ownership/reserve evidence.
Q22 enforcement remains incomplete; unavailable quantities are not zero.
Core admission/drain evidence must pass through unchanged, separate from the
tmats assembly limit. No overlapping core/tmats charge totals may be added.

## Independent test oracles and limits

Literal DATA has prefix `07 01 00 00` and text `X:a;` followed by raw NUL/FF.
Every partition of those ten bytes (512 partitions) has the same literal
prefix/text and borrowed text pointers. This includes a synthetic CSDW split
across blocks: with core 0.2's default 512 KiB blocks, a real CSDW is in the
first block. Empty spans, 0–3-byte DATA, exactly four bytes, text seams,
repeated iteration and arbitrary byte values are tested independently.
A 256-span / 128 MiB logical fixture reuses one 512 KiB backing array: it is
synthetic aliasing, not 256 distinct core owners or a memory/progress proof.
Integer-only lengths test overflow without large allocations.

No L3 acceptance marker is claimed: this is the library slicing prerequisite
for L3-CLI-006/008, not an integrated core-backed CLI or assembler. Existing
coverage stays unchanged. Joining, provenance, integrity sideband integration,
owner charging, atomic retained-fragment add/retry and Q22 reserve tests follow
only with the required ownership/progress contract.
