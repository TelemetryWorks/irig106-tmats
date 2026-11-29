# Compact physical regions and budget-model proposal — 2026-11-29

Status: storage compaction and capacity inventory for independent review.
**The aggregate production budget model below is proposed, not approved or
implemented. L2-ROB-003 / L3-ROB-004 remain incomplete.** No memory limit,
allocator tariff, channel eviction/resume rule or TMATS maximum is invented.

## Immediate amplification reduction

At #124 `fa4188e`, each retained `FramedRegion` held a raw Span plus four
Option<Span> fields. The reviewer measured 112 bytes on a 64-bit target.
The new form stores raw start/length plus one usize tag: 0 for an EOF suffix,
1 for a terminated colon-less region, or the first colon's relative offset
plus 2. A colon in a terminated body guarantees offset + 2 <= raw length;
checked arithmetic preserves this without imposing a u32 source-size limit.
All component spans are reconstructed in constant time from those facts.
Existing independent literal framing/item/span oracles remain acceptance.

CI's `measure_region_storage_layout` prints pointer width, the same-field
old-layout baseline, current layout and actual document capacities on each
stable platform. The compact target is three usize words (24 bytes on a
64-bit target), versus the old 112 bytes: about 79% less region metadata.
The test uses only 4,096 semicolons. It does not allocate a 128 MiB stimulus.

Observed on Ubuntu in [CI 46211496969](https://github.com/TelemetryWorks/irig106-tmats/actions/runs/46211496969)
at `100bbcf5f9d0e3aba9c7eef2fbe3000cbc82ad4f`: pointer size 8, old-field
layout 112, compact region 24, source capacity 4,096, region count/capacity
4,096, metadata capacity 98,304 bytes, vector capacities 102,400 bytes,
inline document 48 bytes. These are layout/capacity measurements, not RSS.


Construction pre-counts physical regions, then performs one fallible exact
metadata reservation. This avoids the old/new metadata-buffer overlap of
incremental Vec growth. This trades a second linear framing scan for one
metadata reservation; no throughput improvement is claimed. Actual reported
capacities, rather than assuming
capacity equals length, are exposed by `storage_inventory()`. Byte totals
use checked multiplication/addition. A synthetic inventory unit test checks
spare capacity and overflow, not actual allocation accuracy.

This remains **unbudgeted construction**. Even 24 bytes per semicolon would
mean 3 GiB of metadata for the coordinator's 128 MiB example; compaction alone
is not sufficient. No bound follows from TryReserveError or this inventory.
The inventory excludes allocator overhead/rounding, caller input, core block
owners, run/provenance state, snapshots and failure-path retention. Those
exclusions are limitations of this component inventory, not permission to
exclude them from the assembler's eventual reviewed budget domain.

## Proposed next budget slice: decision/review needed

L2-ROB-003 explicitly says the accounting model, numeric defaults if any and
post-error resume API require review before implementation. The existing
[retention contract](2026-11-27-retention-limit-evidence.md) separates an
inventory from charging policy; a whole-assembler claim cannot be made by
capping only one text document. Owner Q22's core-credit progress reserve
still applies, with core evidence/refusals passed through unchanged.

A — recommended: an explicit caller-supplied finite **managed-retention
capacity budget**, with no numeric default and no heap/RSS claim. Charge
metadata capacity, owned text capacity, all in-domain backing owners/core
credits, provenance/run tables, retained captures/snapshots and error state
across ALL open channels. Shared owners require verified identity and a
reviewed once-per-owner charging rule; unknown required quantities never
count as zero. Use checked pre-admission charge/reservation accounting,
include any old/new live allocations during growth, reconcile actual
capacities before acceptance and return typed refusal on overflow/exhaustion.
Report allocator overhead/temporary capacity uncertainty explicitly; review
its reservation treatment before advertising a production retention bound.
The new region count/layout facts make metadata preflight possible; this PR
does not implement that preflight or choose failure atomicity/ownership.

B — allocator-inclusive physical-memory bound first. Also account for actual
allocator rounding/headers and construction peaks before accepting the same
budget claim. This is stronger, but needs verified allocator/API evidence
beyond Vec's reported capacities; the current inventory cannot certify it.
No allocator dependency, instrumentation tool or process-limit policy is
approved by listing this option.

The owner/reviewer should select and qualify the accounting domain/model
before budget enforcement code. Recommend A, with honest managed-capacity
labelling and explicit unresolved quantities, rather than claiming RSS.
Both options must charge metadata, cover all open channels and satisfy Q22;
neither may silently drop data, manufacture finality or evade the budget by
moving retention into an unlimited error/snapshot buffer.

## Planned budget acceptance (not implemented here)

- A semicolon-only source fails pre-admission at its finite configured budget,
  before its amplified metadata is accepted; no 128 MiB allocation is needed
  to test the arithmetic or denial path.
- Spare capacities, all-zero/empty fragments, several channels, shared owners,
  retained snapshots and error ownership are included, not logical text only.
- Checked overflow gives a typed operational limit refusal, distinct from
  malformed TMATS and complete/incomplete/ambiguous/provisional observations.
- Construction and growth reservations, actual-capacity reconciliation,
  release/handoff and reader progress have explicit reviewed evidence.
