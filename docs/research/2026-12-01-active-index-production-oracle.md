# R2d-b1: active-index production/oracle comparison

Implementation boundary after #263 APPROVE `c267ad5a`, merged `85b053fe`,
under the [owner/index contract](2026-12-01-producer-owner-index-contract.md).
This slice supplies a private paged active-index substrate and independent
logical oracle. It does not supply the owner payload store, source-coupled
new-owner admission, retirement permission or a public host.

## Concrete boundary

The index owns paged Live/Free slots, live head/tail/free head, live count and
monotone owner coordinates. Coordinates are physical bookkeeping, not source,
record or governing identity. Activation stages at most one logical slot
under the enclosing reservation; free slots are reused first. The configured
maximum logical slot count is a resource ceiling, distinct from the admitted
logical count A and physical page capacity. A full maximum refuses before
allocation; charged page slack never silently increases that maximum.

A batch stages optional actions in prepaid slot fields. The exclusive guard
validates the original chain, stages all selections, validates before commit,
then rebuilds survivor links in original order and pushes removed slots to the
free chain. Error/unwind clears scratch without changing the chain or free
head. Mutable/read page walks and cleanup are counted in the real path.
Storage selection has no semantic retirement authority and is private.

Raw paged plan controls must be replaced by the actual enclosing activation
ready size, without omitted or duplicated stage bytes. Actual page capacity
and staged control peak are reconciled before ONE enclosing commit of retained
backing. The helper captures no core packet, owns no incoming text payload and
makes no nested reservation. Future integration supplies the original source,
owner payload and full all-target transaction under the same reservation.

## Oracle fold-ins N1–N4

- N1: every trace append asserts that admitted logical slot count does not grow
  while the free chain is nonempty. Production and model are compared too.
- N2: append planning/refusal, including free-head and new-slot cases, preserves
  snapshots; actual production preflight/page/shape/peak refusals need tests.
- N3: enumerate every subset of small live sets, not only parity/all; test
  head/tail/middle, empty/full, reused slots and explicit maximum refusal.
- N4: the named pre-text inheritance gate below remains open.

## Pre-text inheritance integration gate

This substrate handles text-owner coordinates only. It neither implements P
nor decides how initial session/prefix controls and pending provenance pass to
new text owners. Review their finite prepaid bound, original source/binding
association and summary inheritance before producer integration. They remain
part of the complete target inventory, with no ordinary-packet allocation.
No caller flag or test model supplies that missing proof. Semantic summary/
late-continuity recipients and role 31 remain separate gates as in #263.

## Acceptance limits

Compare the REAL paged index with the independent model outside counted work.
Required production evidence includes plan/actual capacity, reuse, maximum,
foreign/stale receiver, late failure/unwind rollback, full ledger equality,
no Drop refund and explicit retry; count actual indexed walks, stage cleanup
and page/root/item moves over growing history. Native/i686 layouts are measured,
not inferred. Model mutation checks are separate from production mutations.
No first-public whole-host allocator, strict framed whole-append D1, ownership/
source handoff, classification or release acceptance follows from this slice.
#241's public items, dependencies and forbid(unsafe_code) remain unchanged.
