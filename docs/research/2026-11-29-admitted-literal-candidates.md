# Atomic retention of diagnostic any-name literal scans

Authority: owner Q5, ADR-0038; INT-036/037 and 106-24R1 Ch9 §9.4.2 p. 9-2
supply the already implemented name projection/case comparison. L2-ROB-003's
owner-signed memory A / 512 MiB / atomic-refusal / explicit-retry model governs
retained capacities. No new interpretation or owner choice.

The reviewed L3-CH10-012 scanner handoff requires established completeness;
a caller-grouped OwnedSetupSequence is not sufficient proof. That handoff is
not implemented here. This slice reuses the existing in-memory document's Q5
raw diagnostic lookup, without introducing record eligibility or registry use.

`admit_literal_name_candidates` first constructs the existing guarded literal
scan and counts every yielded entry without allocation: matches AND located
name-projection errors, including foreign visible groups. It reserves checked
entry-count * size_of(LiteralNameCandidate) + enclosing collection inline before
private construction. Empty/error-only scans remain explicit collections; no
query/source encoding refusal becomes a successful empty result. Invalid query/
document guards precede charging even when no budget headroom remains.

Private construction reserves the measured count exactly and checks before
each push; it never grows past that reservation. Missing/excess entries are
InconsistentBuild. Final reconciliation uses actual vector CAPACITY, not length
or the provisional charge, and commits before + actual. Allocation, construction
or ActualCapacity refusal drops all private storage and restores the exact
prior charge, preserving source and prior collections. Retry/release are caller
explicit; Drop never refunds. One external aggregate-ledger lock spans the call.
Allocator-private overhead remains excluded uncertainty, with no RSS bound.

Every candidate has only owned scalar/span metadata and borrowed document/raw
slices: no nested capture heap, text copy, query buffer or second source owner.
The query can be changed/dropped after admission; retained candidates borrow the
immutable document. Charge that document/backing separately in the same domain;
retained errors/history/snapshots remain independent accounting obligations.
Duplicates/order/errors, literal '*' and exact digit spellings are unchanged.
No registry wildcard, scalar resolution, positive absence, field/record state,
normalization, decoding or semantic/governing authorization is inferred.
Debug prints only the type and entry count. Legacy streaming lookup is unchanged.

Oracles: a literal physical-ordinal/span/value/error table with raw pointer
checks, query lifetime independence, aggregate refusal preserving a live prior
collection, explicit release/retry and error-only/empty collection accounting.
Private tests independently require slots and inline before a panicking builder,
inject checked overflow without large memory, hit the real fallible reserve
with CapacityOverflow, pin a first-excess-entry tripwire and missing-count
refusal, and reconcile spare actual capacity after refusal/retry. Native/i686
library tests exercise the private arithmetic/allocation seams. No actual OOM,
whole-parser bound or new L3 acceptance marker is claimed; trace stays 26/487.

#157's storage answer, source comparison and row activation remain held. No
core/types dependency, schema/CLI request or WRT-007/008 retry policy is selected.
