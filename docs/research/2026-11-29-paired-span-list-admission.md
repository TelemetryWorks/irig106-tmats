# Paired span-list admission

This slice implements the next ADR-0036/L3-CLI-006 prerequisite: retaining
span-reference metadata with explicitly paired host evidence and source identity.
It does not implement a core adapter, owner retention, assembly or Q22.

The host supplies a repeatable DATA iterator factory (for example,
`|| packet.data_spans()`), an immutable evidence reference (the actual
core facts/PacketInfo bundle) and a source-identity reference. The generic
container borrows those objects unchanged; it invents no core fields or trust
interpretation, and does not clone or format their contents. The host is
responsible for pairing the correct evidence/identity with those spans.
A synthetic fixture proves pointer-preserving association, not actual core
integration. No new Cargo dependency is introduced.

Admission first counts span references without collecting, reserves
`count * size_of::<&[u8]>() + size_of::<PairedDataSpans<...>>()`, then privately
allocates the list with `try_reserve_exact`. It reconciles actual vector
capacity through the existing reservation transaction before publication.
A count discrepancy refuses without a prefix. There is no growing temporary
list or assumed 256-span cap. The factory must repeat the same slices in the
same order; count checking does not authenticate content/source identity.

The ledger charges ONLY newly owned list metadata and inline control, not
logical DATA bytes or borrowed host-owned evidence/identity/backing storage.
Those excluded resources remain real retention in the wider assembler domain;
they need the separate verified owner accounting and core progress design.
Allocator-private overhead remains outside memory A, with no RSS claim.
A returned list stays charged until it is actually released and the caller
explicitly releases its reported metadata charge, as with document admission.
Drop does not silently refund. Hold one external ledger lock for the full call.

Budget refusal, allocation failure, capacity overflow or iterator-count mismatch
drops the private list and restores the prior ledger state exactly. It does
not mutate host objects, terminate a run, buffer a failed request or retry it.
The caller may explicitly retry after relief. Actual-capacity overshoot is
checked after private allocation; this is managed-capacity accounting, not
an allocator transient/RSS bound.

`Format1Data` and the paired list use manual bounded Debug: scalar lengths,
counts and the four CSDW bytes only, never payload, evidence or source-ID Debug.
This changes diagnostic formatting, not raw extraction, wire output or the
owner's report schema. Zero-length spans still consume metadata and are charged.

Tests independently calculate charges from type size/vector capacity, check
exact-fit/refusal/prior-state preservation and explicit retry, pin borrowed
pointer association, count mismatch, bounded Debug with sensitive sentinels,
and unit-test private allocation/oversized-capacity rollback seams. No L3
acceptance marker is added: actual core pairing, retained backing owners,
joining, provenance and Q22 remain unimplemented; trace stays 25/487.
