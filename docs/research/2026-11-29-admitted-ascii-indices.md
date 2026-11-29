# Managed aligned ASCII evidence and parent guard (alignment slice 3)

Authority: reviewed #172 slices, #173 shape and #174 aligned slots; owner-signed
INT-035–042 and accepted #84/#86/#90 analyses. NamePattern is caller-reviewed
metadata, never registry activation. The signed D-x\WP-y-n-m-e example is
106-24R1 Chapter 9 Table 9-7 p.9-117; R-x\TK1-n is Table 9-4 p.9-48.

Retain ONE explicitly selected physical item at a time. The document looks up
its actual physical ordinal (all raw regions count), freshly proves shape and
counts observed slots without allocation. Unaligned evidence returns unchanged
without a charge. Invalid ordinals are typed request errors. No whole-reader
coverage, absence or counter-pass claim follows.

Before allocating, reserve inline owner plus actual slot count times slot size
in the shared managed ledger. Slots embed IndexToken/ByteProjection without
nested heap; source bytes remain borrowed and charged separately to the SAME
ledger. Build privately with fallible exact reserve, check count before every
push and after completion, reconcile actual capacity, then publish. Failure
restores the prior charge and publishes nothing; prior evidence/source stay
unchanged. Drop does not refund; explicit release and retry after relief are
required. Hold any external shared-ledger lock for the entire operation.

The retained owner preserves RawItem, original physical ordinal and every slot
in source order, including empty/unusable positions and raw spans. It borrows
only the document, not temporary pattern metadata. Debug prints metadata only.

Parent comparison takes the caller's reviewed parent-position list and query
identity tokens. Validate arity and ALL selected positions before comparing,
then use #171's canonical contradiction guard for each selected slot. An unusable
slot is unknown; a missing selected position is a typed request error, never
unknown or a zero/default. The returned contradiction position is in the declared
parent list. No suffix shift, inferred roles, hypothetical parents or keys.
Query tokens from another document provide identity only, not record evidence.
The API verifies source positions exist, not that the supplied semantic parent
mapping is correct. Scope/record association stays the caller's obligation.

Selection/comparison allocates nothing and does not mutate the ledger. Its simple
lookup is O(parent count × observed slots), without a throughput claim. Wrong
arity/high-byte/EOF source exposes no aligned collection; readable-prefix proofs
and unassigned/scoped composition remain slices 4/5. All registry/human-review
and #157 gates remain held. No L3 acceptance or intensive-completion claim.

Verification: literal source ordinals/spans/pointers; signed bad-m versus
e; canonical zero/control/>u64 facts; both request-shape errors; exact inline/slot
charge, preflight before builder, overflow, real reserve CapacityOverflow,
short/excess counts with a tripwire, spare capacity reconciliation, rollback with
prior evidence intact, explicit relief/retry and bounded Debug.

Local checks: four integration and three private admission tests; all 346 workspace
tests pass. Fmt, Clippy/rustdoc with warnings denied, trace and diff checks pass.
Sixteen compiled mutants are killed: builder before reserve, omitted slot/inline
charge, commit planned, actual/inventory from length, removed pre-push/post-count
checks, reserve zero, overflow mapped to zero, shifted physical ordinal, missing
position treated as unknown, removed arity check, ignored declared parent order,
unknown treated as contradiction and payload Debug. The existing required i686
job runs the new integer-only overflow/admission cases; MSRV/cross-width results
are recorded on the PR, not inferred from the native checks.
