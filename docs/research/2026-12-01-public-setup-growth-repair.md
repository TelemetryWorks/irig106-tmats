# D1: geometric public setup-slot growth repair

Status: implementation slice after #255 APPROVE 4ab360fb, merged 06394651.
Authority: the [bounded whole-append contract](2026-12-01-bounded-suffix-framing-contract.md),
memory A and ADR-0036 setup copy A. No semantic or trust policy changes.

Existing flat OwnedSetupSequence::try_adopt and every mapped payload mode use
the same checked target: no replacement with spare capacity; otherwise
max(required_count, 2 * ACTUAL old capacity), bootstrap one. Overflow refuses
before allocation. The reserve covers complete replacement capacity, old slots
remain charged until commit, actual capacity including slack is reconciled,
and only replaced backing is retired. No exact-growth fallback, implicit
smaller retry, payload/map copy or Drop refund.

The actual old-header transfer loop carries thread-local cfg(test) counters,
separated for adoption, mapped pairs and mapped receipts. Many tiny appends
must move fewer than 2*N old headers per initially empty store. The unmodified
exact-growth adoption fails at append five: 10 old moves. The same counter
path is used in every payload mode; tests must preserve budget/pointer/evidence
and state semantics and exercise near-limit refusal then explicit relief.
These counters are not an allocation oracle or whole-host Q9 certification.
Explicit read-only managed_bytes/report traversals are outside append work;
no new append-time traversal of old maps/text/receipts is allowed.

The paged framed route remains a separate implementation under the SAME D1;
this geometric repair does not satisfy its strict per-append bound or create
public framed reachability. Public slice/sequence/view contracts are unchanged.

## N5/N6 hand-off

A flat growth at full old capacity C requests at least 2*C slots while old C
stays charged: about 2*C slots of ADDITIONAL free headroom are required, and
about 3*C slots coexist before retirement. Actual allocator spare capacity
can increase this; it must be charged and checked. For the proposed framed
paged route each newly needed page can require at most L new rightmost-path
nodes per store (L = ceil(usize::BITS/4)+1), times that store's page capacity
in bytes, plus the actual new leaf/entry payload and live temporary peak.
These are ordinary operational BudgetExhausted refusals with explicit retry,
never malformed input. ADR-0036's conditional valid-setup progress is not a
managed-memory exemption or permission to fall back to one-slot growth.

The framed proposal covers ALL receipt entries (text, empty-text and
receipt-only), not a separate unbounded history. Preserve the current kernel's
three prepaid no-text transition witnesses and unchanged-event summaries:
receipt-only floods must not allocate or grow pair/receipt/frame storage.
All returned events retain their original evidence. No host-history policy,
trust transition or new receipt class is selected.

## Validation

785 workspace/all-features tests pass on MSRV 1.85, including 231 unfiltered
library tests and 16 doctests. Formatting, warning-denied Clippy/rustdoc, trace
freshness, 397 relative links / seven anchors and diff checks pass. The actual
move loops are shared by supplied, core and host modes; real-reader core/host
adversaries each append 1,024 alternating empty/nonempty fragments and release
the current packet each time. Pair and receipt counters each stay below 2*N.
Adoption and supplied mapped adversaries each use 4,096 fragments; the mapped
receipt-only/no-text flood uses 65,536 original returned events without slot
moves or capacity/ledger growth. Independent inventories agree with the ledger.

Five compiled mutations were killed in separate unfiltered library runs
(231 tests each): exact-growth shared target, exact mapped pair target, exact
mapped receipt target, saturating target overflow and omission of adoption
old-slot retirement. Original source was restored before the full workspace
check. No integration-under-mutants, local i686, timing or whole-host Q9 claim.
Existing public allocator gates pass unchanged in the workspace run. The
strictly bounded paged route and production whole-append framing counters
remain unimplemented; D1 does not close here.

#256 APPROVED at 806e805d10e5a855198e7ad9a7adbc1aaf69a77f and merged as
b0aa872186110c12594968e8bdfe77a1df8a0db8. Follow-up nits are deferred to a
later PR as directed: J9's injected count <= capacity < geometric target must
refuse; extend the no-text flood with setup-typed unknown/other-channel and
source-less variants; consider keeping Vec::append in release code while
retaining actual move counters in tests. These are not implemented by the
#257 main merge and do not reopen #256's approval.
