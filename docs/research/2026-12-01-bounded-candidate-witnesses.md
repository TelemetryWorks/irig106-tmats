# E2: bounded candidate transition witnesses

Coordinator explicitly authorizes this independent code slice after #228,
from main, not stacked on an unmerged PR. The initial branch used fce81160;
main advanced to #229 merge 267786e5 during the first push, and was integrated
before implementation without rewriting the published branch. The Q9 contract in #229
was independently APPROVED at 679a0748 (CI 46564179106 12/12, CodeQL
46564172358 3/3). Its merge is now observed; the owner history-policy answer
remains pending.
Authority: [ADR-0038 Q9](../adr/0038-owner-lookup-streaming-and-cli-policies.md),
INT-011, setup copy A, the approved private join state, and the
[merged storage contract](2026-12-01-owned-core-evidence-contract.md#4-q9-bounded-transition-witnesses-no-non-setup-allocation). This changes private candidate retention, not event/state semantics.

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
4,096 pre-start tripwire calls, 4,096 mixed-channel pre-start appends and
4,096 post-stop observations crossing sequence wraps,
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

## Validation

Tests/design were committed first at `24e00116`; draft #230 was opened before
follow-up pushes. After integrating merged #229, MSRV 1.85 full workspace/all
features passed **685 tests**, including **142 library tests**. Stable Clippy
(all targets/features) and rustdoc with warnings denied, formatting, trace
freshness, whitespace and 352 relative Markdown file links pass. No local i686
run is claimed; unchanged CI covers the bounded seams on that width.

All **14 compiled mutants were killed**. Each run executed the full library
plus setup_stream, setup_join and core_source integration targets without a
positional name filter. Mutants lost or repeated fixed witnesses, first-stop/
hidden-barrier/combined-facet information, prepaid inline charge, scope, pair
count and merge order, state installation or the original returned check/event.
Removing the enclosing post-build pair validation was rechecked and remains
killed by the existing malformed-pair tests. Mutated source was restored.

The source changes only private mapped retention/iteration and a read-only
JoinState barrier accessor. Existing SetupStream behavior, public exports,
dependencies, workflows and registry/checkpoint artifacts are unchanged. The
crate's unsafe-code prohibition remains intact. Buffer/tripwire tests do not
measure allocator calls; this PR does not claim whole-host Q9 acceptance.
