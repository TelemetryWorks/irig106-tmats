# Budget defaults, atomicity and retry — owner record, 2026-11-29

Owner: Joey. Decision date: 2026-11-28. Recorded 2026-11-29.

## Relayed owner decisions, verbatim

> (1) default = 512 MiB aggregate managed-capacity budget, configurable;
> (2) atomicity = all-or-nothing per operation: a refused add leaves the prior state exactly unchanged, with a typed 'budget exhausted' result;
> (3) resume = explicit caller retry after capacity relief; no automatic buffering or retry, and the run is not terminated by a refusal.

## Composition and scope

These combine with signed memory A: managed-capacity accounting, allocator
private overhead outside the budget reported as uncertainty, no RSS claim.
They also combine with owner Q22: cap retained core pool credits so the
reader always progresses; report typed failure and the reader continues.
Core admission evidence/refusals remain core-owned and unchanged.

This supersedes the unsigned default/atomicity/resume recommendations in the
[previous brief](2026-11-29-memory-a-owner-decision-and-budget-brief.md), which
stays unchanged as history. The owner selected 512 MiB, not the maintainer's
earlier 256 MiB recommendation. No prefix acceptance or terminal-run policy
is selected. Concrete source disposition/ownership, aggregate charging and
verified progress integration still require reviewed implementation evidence.

## First enforcement slice and remaining integration

The first slice implements a checked aggregate numerical ledger: configurable
512 MiB default, typed refused add with all ledger state unchanged, checked
release/limit updates, and successful explicit retry after capacity relief.
Tests use literal small-number oracles and usize boundary cases; no large
buffer is allocated to test the limit. Ledger refusal cannot buffer input,
retry an operation or terminate a run; it owns no such state.

This is a charging mechanism, NOT the inventory or full assembler bound.
Charges must come from verified component capacities/owners; release is only
valid after corresponding in-domain retention is actually released. Unknown
quantities cannot be passed as zero, shared owners require reviewed identity,
and ledger/control state must not be omitted from the eventual domain.

Next reviewed slices must connect document preflight/construction rollback
and actual capacities, then open-channel run/provenance/snapshot/error owners
and Q22 core-credit reserve evidence. Generic ledger tests do not prove these
production charges or run/source atomicity. `copy_source()` remains explicitly
unbudgeted until the document-admission integration lands. L2-ROB-003 and
L3-ROB-004/005/006 remain incomplete; no full requirement marker is added for
this mechanism alone. Rust error types here choose no rendered wire codes.
