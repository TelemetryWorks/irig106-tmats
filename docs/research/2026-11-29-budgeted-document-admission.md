# Document admission transaction — 2026-11-29

Authority: the signed 512 MiB/atomic-refusal/explicit-retry decisions under
L2-ROB-003/L3-ROB-004, memory A, and Q22. This is the next document component
slice, not full assembler/Q22 enforcement.

## Declared charge and transaction

Charge one document's source vector CAPACITY, compact region vector CAPACITY
multiplied by size_of::<FramedRegion>(), and its inline TmatsDocument size.
Keep actual capacities separate from lengths. All arithmetic is checked.
The shared ledger/control, backing core owners, other documents/runs,
provenance, captures/snapshots and retained errors remain the aggregate
owner's responsibility, not excluded from the eventual assembler domain.
Allocator-private overhead is outside memory A and reported as uncertainty;
this is not an RSS or allocator-transient peak bound.

1. Count physical regions in caller-borrowed input without allocating. Check
   source length + region count times compact size + document inline size.
   A failed preflight returns typed budget exhaustion before copying/building;
   unrepresentable charge is explicit, never zero or wrapped.
2. Reserve that planned charge in the shared ledger. Hold its exclusive mutable
   borrow throughout construction, keeping prior state for rollback. No other
   transaction can spend this ledger's credits concurrently.
3. Build source and metadata privately with fallible allocation. Reconcile
   actual reported capacities before acceptance. An allocator may report more
   capacity than requested; reject/drop a document that cannot fit, rather
   than accepting it on the length estimate. Temporary allocator uncertainty
   is not an advertised physical-memory bound.
4. Commit the actual charge and publish the complete document, or drop all
   privately built state and restore exactly the prior ledger charge. No
   prefix, automatic retry/buffering or source mutation is permitted.

The returned document remains charged until its owner has actually released
it, then explicitly releases the exact admission charge reported by its
immutable storage inventory. Dropping a document does not automatically retry
anything or silently edit the ledger. Dropping just one Arc reference or
moving a document between channels is not proof of relief. Ownership tracking
and verified shared-reference release belong to aggregate controller work.
The existing copy_source constructor stays explicitly unbudgeted; the new
admit_source path is the checked admission API.

## Thread sharing and scope

ManagedBudget has no interior synchronization. When threads share a ledger,
the host must provide external synchronization (e.g. Mutex) and hold the same
guard for the WHOLE reservation/build/reconciliation/commit operation. Do not
split a check and commit across separately locked calls. Poison/recovery policy
is the host's; the library does not silently recover a poisoned lock.

Tests use literal small source/metadata charges, two real documents on one
ledger, refusal without any build invocation, explicit drop/release then
retry, and private deterministic builder injection for allocation failure
and capacity overshoot. Injection tests verify transaction behavior, not real
allocator-OOM behavior. A small two-thread shared-ledger test verifies the
supported externally synchronized pattern. No large input/limit-sized buffer
is allocated to exercise refusal.

Actual channel/run provenance/source disposition, shared core backing owners,
retained snapshots/errors and Q22's verified retained-pool-credit/progress cap
remain separate reviewed integration. No full L3-ROB-004/005/006 acceptance
marker follows from this document component alone.
