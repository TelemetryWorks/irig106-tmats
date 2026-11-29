# Standalone name-capture admission

Memory A and the owner's 2026-11-28 default/atomicity/retry decisions apply:
use the shared configurable 512 MiB ledger; refuse atomically, keep prior state
unchanged and allow explicit retry after relief. This non-core slice admits
one standalone NameMatch, not a group, reader reserve or whole-parser budget.

`RawItem::admit_name_match` first runs the existing group/encoding guard and
then a complete allocation-free structural pass. The same matching walk serves
probe, legacy growable capture and admitted exact-capacity capture modes;
there is no second grammar or partial-key success. Probe mode has no index
Vec and materializes no segment storage. Nonmatches/unprojectable input do not
debit the ledger. Huge unsupported pattern arities fail against actual input
before a capacity request, not by allocating from an unverified count.

Only after complete source validation may the immutable metadata describe
measured segment/index counts. Planned charge is inline NameMatch plus exact
segment/index slots, with checked arithmetic. Reserve it BEFORE constructing
capture Vec storage, then privately build with exact reservations and reconcile
actual capacities using the #138 inventory. Any matching/allocation/refusal or
inconsistent-build error drops private captures and restores prior charge.
Allocator capacity overshoot is checked before publication; this is managed
retention accounting, not an allocator-transient or RSS bound.

Source and pattern remain immutably borrowed throughout. The legacy
`match_name` path stays unbudgeted with its existing growable reservations.
The new operation returns the same raw spans, canonical identity and notices,
not valid field/record states or governing authority. Same source bytes and
all independent diagnostics remain accessible on refusal. No prefix, retry
buffer, automatic retry or run termination is introduced.

A successful standalone capture stays charged until actual release and an
explicit ledger release of its inventory total. Drop does not refund. Borrowed
document backing must be accounted separately, not inferred free/released.
Moving into an already-charged container requires separately reviewed transfer
accounting to avoid charging inline storage twice; group collection is not
implemented here. Hold one external ledger lock throughout admission.
Existing query adapters still create unbudgeted captures and are not silently
redirected. No new whole-parser or L3-ROB-004 completion marker is claimed.

Verification compares admitted capture identity/raw spans with literal source
expectations and the existing matcher, tests exact fit/refusal/retry/release,
nonmatch/encoding neutrality, hostile metadata and source preservation. Private
seams pin builder-not-invoked preflight refusal, allocation/actual-capacity
rollback and integer-only overflow (including i686), without large allocations
or treating synthetic counts as parser coverage. Whole-group INT-038 findings,
qualified-record/scalar access, registry whole-name-part '*' and core/Q22 remain
separate. No dependencies, wire codes or report grammar are added.
