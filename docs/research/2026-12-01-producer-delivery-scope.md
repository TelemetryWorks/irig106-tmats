# R2d-a: private borrowed delivery scope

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
