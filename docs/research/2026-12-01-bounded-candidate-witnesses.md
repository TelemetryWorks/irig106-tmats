# E2: bounded candidate transition witnesses

Coordinator explicitly authorizes this independent code slice after #228,
from current main fce81160, not stacked on #229. The Q9 contract in #229
was independently APPROVED at 679a0748 (CI 46564179106 12/12, CodeQL
46564172358 3/3); no merge or owner history-policy answer is presumed.
Authority: ADR-0038 Q9, INT-011, setup copy A and the approved private join
state. This changes private candidate retention, not event/state semantics.

Tests/design first. Keep text receipts in the charged Vec only for Started/
Joined; embed three fully prepaid Option<TransitionWitness> slots in the
candidate. Each changed no-text event takes one slot (possibly multiple facet
bits): first_stop, first_unavailable, or false-to-true unavailable_join.
Every observation is still returned to the host. Unchanged-state events use
no slot, no budget operation and no heap builder. First transitions also need
no allocation/growth because the slots were paid at candidate admission.

Store original event/scope/extents and the contributing-pair count at capture.
Merge text receipts and fixed witnesses by that count and fixed-slot order,
not optional source ordinals or text extents (empty pairs are distinct).
Preserve every text/map pointer, atomic text admission, actual-capacity and
peak-before-retirement checks, and the load-bearing post-build pair validation.

The in-crate oracle uses the coordinator-authorized pointer/capacity method:
4,096 pre-start and 4,096 post-stop observations crossing sequence wraps,
full-budget first transitions, exact snapshots and no ledger growth; panicking
builder proves no-text paths never enter private heap construction. All managed
buffers and inactive witness slots are inventoried. This is not an allocation
counter or whole-host L3-PERF-009 acceptance claim. The crate's forbid(unsafe_code)
is preserved; no test allocator weakens it or exposes the private kernel.

Pin all three monotone facets, including the hidden barrier after an earlier
unknown-channel observation, combined facets in one witness, original scope,
retained order through empty text and source/rollback preservation. Adapt old
receipt tests to the bounded contract rather than deleting their guarantees.

No PacketInfo retention/capture, core-backed entrypoint, B1c public exposure,
record classification or host summary/discard/archive policy is added. The
ADR-0033 host-policy owner question remains pending; returning all events does
not itself fulfill host recording. Candidate boundedness can proceed independently.
No requirement marker, dependency, registry artifact or workflow changes.
