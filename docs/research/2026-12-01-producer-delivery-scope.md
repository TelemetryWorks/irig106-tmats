# R2d-a: private borrowed delivery scope

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Implementation boundary under the reviewed
[R2d contract](2026-12-01-record-producer-coupling-contract.md), #261 APPROVE
at `2554d38f`, merged `ec15b956`. This slice is private. It does not replace
CoreSetupCandidate or add a host API, dynamic routing, archive handoff,
continuous-follower proof, record classification or a public EOF token.

## Concrete borrowing and control protocol

A private DeliveryScope exclusively borrows the caller's actual core reader,
PacketBuf and configured R2c bank for one input scope. It owns ingress labels,
its diagnostic cursor and a finite control gate. The library never performs
I/O: read_access lends those exact reader/buffer objects to the actual host,
which makes its core call outside the library. Project consumes that access
stage once and keeps the original Result and packet borrowed in Pending.
Private constructors/labels do not authenticate arbitrary caller-supplied I/O;
real host control-flow/API review remains mandatory.

Pending borrows disjoint scope fields, including the exclusive reader/bank and
the current buffer. It retains the single projected Observation, never a cloned
PacketInfo, allocated history or core owner. Packet admission retry invokes the
same bank on that original observation; ingress is not called again. Successful
reduction consumes the delivery exactly once. Until the guard's borrow ends,
its packet/result and returned event remain available and reuse is excluded.
Dropping an unaccepted guard leaves that scope blocked; it does not drain,
advance, synthesize EOF or permit a fresh read in that scope. Constructing a
fresh scope is not proof of continuity with an abandoned one; the actual
source-lifecycle connector in R2d-b/c must enforce that boundary.

Core positioned retry is separate: only an actual Refused observation can
explicitly reopen ingress. A subsequent read access is labelled as that explicit
core retry, not a repeated tmats admission. Terminals/fused causes go through
the shared R2c operation; a packet or core refusal cannot masquerade as one.
Projection failure stays a borrowed failed delivery, preserving the actual
Result/buffer and preventing automatic progression.

Initialization charges the scope control plus fixed read-access/pending control
capacity before construction, once. These are prepaid operation controls, not
an input-sized stack bank or a hidden per-event debit. The already charged bank
is borrowed, not moved or recharged. No reservation or exclusive ledger borrow
survives a call back to the host; relief and explicit retry remain possible
while the input guard lives. Drop refunds nothing. Future enclosing integration
must fold these controls into its ONE admission rather than debit them twice.

## Required executable evidence

Use real WholePacketReader outcomes and the actual R2c bank: one projected
ordinal across repeated admission failures; explicit relief then one successful
append; next packet ordinal exactly one; no second acceptance; no read access
while a delivery is unresolved; original source/error identity; failed
projection; foreign/stale result diagnostics; core positioned refusal and
explicit retry; actual terminal/fused causes; budget relief while Pending is
alive; fixed-control preflight/no Drop refund; work bounded independently of
old text and repeated no-text traffic. These are private buffer/ledger/work
checks, not a counting allocator or a complete real-host acceptance claim.

The first public host remains gated on the whole integration-binary allocator
in tests/, with scoped alloc/realloc/deallocation evidence, real read →
projection → dispatch/reduction → return, pool/refill and closure bookkeeping.
Keep forbid(unsafe_code), dependencies and #241's public items unchanged.
Dynamic source membership/index admission, unresolved membership retention,
role 31 and archive/immutable handoff remain R2d-b/c and R3 gates. Strict framed
whole-append D1 remains open; no unframed counter claims to discharge it.

## Implemented interface and limits

ReadAccess lends the same reader/buffer and labels Next versus ExplicitCoreRetry.
It performs no clear/read/drain itself. Pending stores the original borrowed
Result and a single successful or failed ingress projection. Its reduction
methods call the existing bank directly and release every operation reservation
before returning. Successful packet methods expose only that packet's returned
event slots; pending/error/terminal guards never relabel the previous packet's
slots as a new result. Original terminal/error evidence remains borrowed.

The scope borrows rather than owns the configured bank, reader and buffer;
those owners remain separately accounted. Its own admission charges fixed
scope, ReadAccess and Pending control capacity once, including the prepaid
operation controls even when idle. It does not recharge the bank, core pool,
caller Result or context backing. Complete real-host domain accounting remains
part of enclosing integration, not a claim made by this component. Source
lifecycle still must prohibit an abandoned delivery from being presented as
uninterrupted continuation by constructing a new scope. Matching scalar labels
or reader positions are not authentication; the private loan fence alone is
not that actual connector proof. No public API or host acceptance is inferred.

## Local evidence

The initial implementation passed 842 MSRV workspace/all-features tests,
including 288 library tests
(10 new delivery tests) and 16 doctests. Formatting, strict Clippy/rustdoc,
trace freshness and relative links pass. The configured bank/public candidate
suites remain unchanged; no public item, dependency, workflow, registry or
unsafe policy changes. Native control layout is scope 168 + ReadAccess 24 +
Pending 184 = 376 bytes on this 64-bit build. Tests independently sum the actual
control types and print native/i686 sizes; a 32-bit size is not guessed.

Twenty-six compiled mutation variants are killed in separate unfiltered
288-test library invocations: omit pending/access payment; wrong read-kind;
bypass stage/reuse/reprojection gates; skip successful acceptance; accept
twice; re-observe ingress during tmats retry; mix packet/terminal/core refusal;
skip explicit core permission; return stale event slots; erase projection
failure or labels; disable real work visits; saturate size arithmetic; and
automatically release an unaccepted/failed delivery. The final injected
old-text walk is also caught by the growing-inventory work bound. Source was
restored after every run. No integration-under-mutants or allocator acceptance
is claimed. The pool fixture was then strengthened without production changes:
three large fragments retain six blocks of text using a four-block core pool,
then text/evidence survive scope, reader and pool drop, with explicit refunds
only after release. The final full-suite result above includes that fixture.

This is R2d-a only. It provides a private borrowing/protocol boundary and
configured-bank fixtures, not dynamic setup routing, a public record host or
authentication of arbitrary caller I/O. Actual lifecycle/index/new-owner
admission and role-31/archive handoff remain R2d-b/c; whole-host alloc/realloc
and strict framed whole-append D1 gates remain hard.

## #262 T1: refused no-text reduction

`budget::replacement_tests::observe_refusal_preserves_pending_delivery_and_retries_the_same_ordinal`
uses the actual core reader and R2c marker path to exercise a refused
try_observe. ManagedBudget's public try_set_limit rejects a limit below charge,
so a valid ledger cannot make reserve(0) fail. The defensive test injects that
overdraw only from budget's unit-test child, through a crate-private test
fixture; no production setter, constructor or integration/public hook is added.
It first checks that the public API rejects the invalid edit.

An actual setup is admitted, then a real supported time packet installs new
phase roles. Two zero-byte preflight refusals preserve the complete checked
bank/ledger snapshot, Pending gate, ingress, packet identity and ordinal.
One fixture drops that refused guard and proves read_access/project remain
blocked; another keeps it alive, restores the limit through public explicit
relief, and accepts try_observe once at zero headroom with the same ordinal.
There is one witness, no text change, no extra read/projection and no second
acceptance. Everything compiled outside cfg(test) remains byte-identical.

T1 validation: 843 MSRV workspace/all-features tests pass, including 289
library tests and 16 doctests. D11 (observe error reopens Ready) is KILLED by
this new test in a separate unfiltered 289-test library invocation; all other
tests passed in that mutant run. Production source was restored afterwards.
Format, strict Clippy, trace/link and whitespace checks pass. No allocator
acceptance, public API or legal overdrawn-ledger workflow is claimed.

## Review completion and next boundary

#262 was independently APPROVED at `599e127751992f97ef67bc14caa11c116eef4ce4`
and merged as `ab3a48d60d032e77195296c81ff463ec7ab63e91`. All 16 checks passed;
macOS passed on attempt 3 of CI 46706845695 after two no-runner cancellations.
The reviewer independently killed D11 with T1 and confirmed that its ledger
fault injection is test-only. This closes R2d-a's private protocol review, not
whole-host or dynamic ownership acceptance. The next
[owner/index transaction design](2026-12-01-producer-owner-index-contract.md)
requires concrete storage/source review before replacing the configured bank.
