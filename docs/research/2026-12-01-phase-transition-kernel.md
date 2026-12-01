# R2c: source-bound phase transitions and prepaid publication

Implementation of the reviewed [32-role contract](2026-12-01-phase-role-inventory.md),
following #258 APPROVE at 89b13d54 (merged ca54d95b) and #259 APPROVE with
all 16 checks green at 95d73c23. This implementation branch is stacked on
#259 until that contract lands. No new interpretation, registry activation,
public API, actual I/O connector or record-completeness authority.

## Concrete construction

The private phase component owns its complete prepaid target inventory; a
marker operation accepts no caller subset. Every affected target is previewed
and checked before one reservation/commit. Source-bound E1 capture stays
borrowed until validation; only infallible scalar copies/moves publish after
commit. Fixed first-occurrence role slots keep independent readings and the
original capture order. Closed owners retain their prepaid storage and charge.

First-SRCC evidence must come from E3b's actual validated Started/ordinal-zero
ready state, before its text commit, under the same enclosing reservation.
A freely supplied candidate or later trust view cannot establish that link.
The wrapper's complete inline phase control is prepaid before first text;
text and phase publication form one transaction. Missing layout/start/source
proof is retained as unavailable rather than replaced by a guessed binding.

Initial-prefix/first-candidate evidence stays separate from update eligibility.
Boundary coordinates include the sealing packet end, preserve the original
first time candidate and blockers, and never establish governing adoption or
Complete. Later fragments do not change first-SRCC eligibility or reopen a
seal. Continuous-follower authority remains dependent on R2d/R5's actual
old/new source association; no caller boolean or test-only status constructor
may populate that role.

## Acceptance and limits

Tests use actual core packets, R2a ingress and E3b ready states. Required
oracles include first0/later1, repeated1, unavailable binding, first bad/later
good time evidence, independent guard roles, chronological multi-role capture,
last-target refusal with exact all-owner rollback, zero-headroom first
transitions, source/context substitution, ownership after packet/pool drop,
control inventories on native/i686 and actual work counters over floods.

This component remains private. Buffer/ledger/tripwire/work checks are not an
alloc/realloc counter. The committed tests/-crate whole-host counter remains
a hard gate at the first public phase/host exposure, without weakening the
library's forbid(unsafe_code), adding a dependency or exposing a hidden hook.
R2d still supplies the real connector and dynamic owner routing, R3b strict
framed whole-append D1 remains separate, and R3/R4/R5 plus registry step 3
still gate release/usable N. No complete host-Q9 or record producer is claimed.
