# R2c: source-bound phase transitions and prepaid publication

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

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

## Implemented private shape

`mapped::phase::Bank<'c>` owns the configured current candidate controls in
four prepaid buffers: owners, plan scratch, returned events and first-text
order. Initialization checks the complete control/backing peak before calling
any factory, validates empty buffers and sufficient capacity, then reconciles
actual capacities before constructing controls and committing once. No
input-sized bank is constructed on the stack. An event accepts no subset of
those targets, and packet operations never grow these buffers. Distinct candidate controls can share a channel.
This is a fixed-capacity component, not the dynamic recording/archival
inventory: R2d must derive which candidate receives text and supply the real
active-owner index, source lifecycle and archive handoff. No archive collection
exists here or is walked. A new time packet never constructs a candidate.
Borrowed immutable context/label backing remains caller-owned; the future
host must charge its in-domain configuration as well. The bank's inventory
is not a whole-domain or RSS claim.

Each state has 32 fixed first-occurrence slots, a monotone u32 mask, an actual
first-receipt link, the original first time candidate, source-end evidence and
an optional supported time boundary. Receipt links are internal coordinates
created from the actual ready source; lookup checks the retained receipt,
and never promotes a caller scalar ID to authority. Sealed controls retain
their full charge. The bank cannot adopt an arbitrary candidate.

First proof is prepared only in the E3b staging callback AFTER pair/source,
slot-shape and actual-peak validation, BEFORE the same text commit. The ready
state now also identifies its actual receiving candidate; a same-state foreign
candidate refuses before commit. Phase scratch is prepaid and restored to
None on every exit (including unwind). Source/context or last-target refusal
leaves first proof, text/maps, receipts, phase slots and source cursor unchanged.
After commit only prevalidated moves/copies publish.

Non-text calls preview ALL configured current controls, retain independent
first roles and use the shared INT-011 no-text plan/apply implementation.
A single source-bound E1 capture permit stays borrowed through validation of
the last target, ONE reserve(0)/commit(0), and infallible scalar copies into
prepaid slots. No-growth events need no capture/reservation. Every original
per-candidate event is returned from prepaid slots; summaries continue using
ADR-0041's shared implementation. There is no exporter.

Positive initial boundaries require asserted start, available clean prefix,
the actual original first supported candidate and source/binding support.
A later good marker cannot replace an earlier initial candidate. Update
eligibility uses only the first admitted receipt's qualified SRCC; repeated
one never restarts it, first zero/later one never qualifies, and earlier
findings remain. Failed setup DATA does not erase the initial Format1 header
fact. Channel-use findings and clock NONE are separate. Boundary end includes
the whole sealing packet; no time bytes enter the text. None of these outputs
is Complete, governing adoption or a usable description.

## Work and storage measurements

The counter lives in the real role/routing/validation/publication loops.
Shared R1a/R1b/R2b span/premise traversals, E3b input loops, new text copy,
pair validation, scratch cleanup and metadata copies contribute test-only input visits; release counter bodies
are empty. The work type is zero-sized outside tests. Tests count unchanged
publication visits too. The existing actual pair/receipt move-loop counters
are checked alongside phase/input work, not replaced by allocation counts.

For fixed current input, measured work stays constant as old text/receipt
inventory grows. Pre-start, post-seal, setup-typed and non-setup floods retain
buffer pointers/capacities and charge. These do NOT assert the strict framed
whole-append D1 bound: the unframed backing retains #256's checked geometric,
total-linear header-move rule. R3b paging/strict work and R2d dynamic routing
remain separate hard gates; no exact-growth fallback is introduced.

On the current 64-bit build: PacketInfo = 120 bytes, Witness = 416,
Option<Witness> = 416, State = 13,888; the complete two-owner bank charge
(inline control plus all four actual-capacity backings) is 47,568 bytes. The 32-slot array alone
is 13,312 bytes per phase state; small records can be dominated by controls.
The same compiled inventory/layout tests run on i686 CI and print its actual
values; a 32-bit number is not inferred from the native result. No compaction,
Drop refund or budget exemption is claimed.

## Deliberately unclosed acceptance

The whole-host tests/-crate alloc+realloc gate is still HARD at first public
phase/host exposure. This private, pub(crate) component cannot be reached from
an integration crate under forbid(unsafe_code); its buffer/ledger/tripwire and
work tests are explicitly NOT an allocator counter. No policy weakening,
hidden public hook or dependency was added to bypass that boundary.

Role 31 is reserved but has no production constructor here: its actual
old/new ready-source association belongs to R2d/R5, not a caller flag. The
32-slot capacity test uses an explicitly labelled storage-only seam and does
not certify follower semantics. Future authorization/checksum variants and
core-inconsistent secondary sideband cannot be manufactured as real current
core outcomes; no fictitious coverage is claimed. Source-order guards do not
replace R2d's proof that observations came from its actual latest reader call.
R2a projection failures/refusals require that connector's explicit handling,
never automatic omission or EOF. Dynamic owner discovery, archive/routing,
immutable revision handoff, structural completeness and governing assessment
are not implemented by this bank. Registry activation still awaits the export.

Update-phase observations start at the actual first text admission: earlier
markers do not populate its roles or first-time anchor. They remain returned
and counted by the shared pending summary. Initial-session prefix tracking
still begins at the labelled session assertion. Guard/eligibility masks keep
update-only first-SRCC reasons separate from initial header ordering: a failed
setup DATA checksum does not become an initial-prefix veto. A zero mask alone
supplies no phase authority.

## Local verification

The initial implementation baseline had 275 passing library tests, including 32
phase-bank tests and the shared foreign-ready receiver refusal. Thirty-five
compiled mutation variants each ran that unfiltered library target separately
and were killed. They cover dropped first-SRCC/integrity/framing guards, lost
source/eligibility findings, first-time replacement, omitted final-target
validation, source/context/ready substitution, wrong boundary end, overwritten
witnesses, level-triggered role masks, a no-text debit, old-text replay,
pre-start update contamination, all four omitted planned control backings,
unreconciled owner slack and nonempty factory output. This includes counter
and validation-seam sensitivity checks; it is not a claim that every role or
production branch has mutation coverage. No integration mutation coverage is
claimed. Source was restored after each invocation and after the run.

The initial implementation MSRV workspace/all-features run passed 829 tests (including 16
doctests). Format, strict Clippy, rustdoc, trace/retransmission checks and
493 relative links (17 anchors) also pass. Native layout evidence is local;
macOS/windows/i686 and exact-head CI acceptance require the PR to target main
after its parent lands. The private scope does not bypass either public gate.

## #260 review follow-up: prefix guards

Tests-only T1/T2 additions pin StreamOptIn framing on both a setup prefix
(guide example 10's deliberate non-conforming placement) and a non-setup
prefix, followed by an actually supported first marker. Role 17 survives,
and no initial boundary is selected. The setup case independently tests
framing without an ordering violation; the non-setup case keeps both findings.

A real unavailable-binding first-text admission supplies the state for a
local trusted-marker reducer preview. Missing context cannot become supported
inside this fixed-context bank; the test therefore uses an actual supported
marker reading at the reducer boundary without publishing it or changing the
bank's context. It pins the independent retained role-3 veto without claiming
a new context-change operation. Future authorization variants remain
unconstructible through pinned core and are not fabricated as reader outcomes.

A pre-first-text update terminal test also pins an empty role mask for actual
terminal outcomes, preserving the cause and zero-headroom charge. Redundant
ordinal-zero and plan-mask guards remain defence in depth. INT-045's test
reference now distinguishes implemented private tests from planned record/host
acceptance; no policy or production code is changed.

Review mutants Q1 (initial framing veto), Q13 (initial binding veto), Q16
(prefix framing omitted) and Q22 (pre-first-update terminal roles) were each
killed in separate unfiltered 278-test library runs. Q13 specifically removes
the binding veto from initial boundary selection, not the separate diagnostic
`blocking_roles()` mask. Source was restored after every invocation. The
follow-up changes only tests and documentation.

Follow-up verification: all 832 workspace/all-features tests pass on MSRV,
including 16 doctests; format, strict Clippy, trace and relative-link checks
pass. These are local checks, not a claim about queued macOS CI.

## Review completion and next boundary

#260 was independently APPROVED at `0f0673e85f44a03a0dd5f6e67e11270bc5058513`
and merged as `97268a4c9d6f1c56e44f4ac8000dc11d54cc13d5`. CI 46692088087
and CodeQL 46692067269 passed at that exact head, including macOS and i686.
The reviewer independently killed Q1/Q13/Q16/Q22 with the new tests; the
production implementation was unchanged by the delta. This closes the private
kernel review, not dynamic producer or public host acceptance. The next
[R2d construction contract](2026-12-01-record-producer-coupling-contract.md)
keeps delivery retry, dynamic ownership and follower association explicit.
