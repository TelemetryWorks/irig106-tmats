# Private host provenance C summary implementation

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

After #238 APPROVE `a17f741a`, merged `a9f7f8a9`, implement
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md). Tests/design first.
This is private fixed-storage bookkeeping; no public API, export, qualified
projection/record producer or first-public allocator acceptance is introduced.

Add one closed host payload mode alongside the unchanged supplied/core modes.
Only the host mode has a nonempty summary type. Its pending pre-start counters,
text-entry summaries and fixed witnesses are all included in actual inline/slot
charges. No parallel summary Vec, standalone underlying-candidate debit,
post-commit allocation or lossless history. Both existing modes retain their
layout/behavior and use zero-sized no-op summary state.

Receipt interval: the first successfully admitted text receipt takes pre-start
counts. Each text receipt then accumulates observations until another text
receipt successfully commits; a refused text request neither closes the interval
nor moves/resets counts. The final interval stays live for post-stop traffic.
This is an explicitly labelled receipt-associated summary, not an admission-time historical
snapshot or complete per-packet history. Physical pair ordinals associate the
three full transition witnesses with their receipt interval, including empty
pairs; the witnesses are borrowed from their original fixed slots, not cloned.

Routing counters are other channel, unknown channel, pre-start, post-stop
repeats and other unchanged returned no-text events. Separate possible-loss
counters retain skipped-before-packet,
unconfirmed size, unreadable channel and unreadable sequence observations.
Routing and loss are independent dimensions, not an additive packet total:
an unknown-channel observation must still carry its separate unreadable-field
loss evidence. Recovery byte amount is also tallied separately. Core facts
come from the actual current PacketInfo; source-less inputs stay explicitly
unavailable. Endpoint origins preserve first/last observation order, source keys
and optional original byte offsets; None is never fabricated as zero or
replaced by the first known location.

Fixed u64 metadata counters use checked arithmetic. Overflow makes the exact
count unavailable, with an explicit flag; it never wraps or reports a saturated
value as exact, and original events still return. This is diagnostic aggregate
representation, not TMATS numeric identity or a cut/record classification.

Summary updates are infallible scalar operations after successful commit, or
on already validated returned no-text events. Refusals leave pending and stored
summaries intact. All current source binding, full-peak reservation, temporary
release, post-build pair validation and actual retained commit remain shared.
Setup admission pays the actual host inline/entry capacity; no non-setup call
allocates, reserves positive bytes or grows the ledger, including first facets.

The HARD first-public B1c/E3 committed tests/-crate allocation counter remains
required, without changing forbid(unsafe_code) or adding a hidden hook/dependency.
Private pointer/ledger/tripwire tests are not that counter. Whole-host Q9 still
includes dispatch, event handling, pool/refill and bookkeeping. The summary
records observed evidence only, never proves absence of unobservable loss,
record completeness, governance, usable N or active registry metadata.


## Concrete storage and validation

The supplied and original core modes use Summary=() and unchanged concrete
layouts. The new closed host mode wraps the same core evidence, adds fixed
pending state and fixed summary metadata to the existing entry type, and uses
the same core-input/validation/commit implementation. The inline owner pays all
three witness slots (including their unused empty summary areas); actual text
entry capacity pays each active receipt's summary. There is no separate summary
allocation, candidate double-debit or post-commit header adjustment. Independent
old-core entry/witness/owner and existing supplied shadows pin the two legacy
layouts. The host-inline-minus-one and missing-host-entry-summary budget cases
refuse before publication/builders. These seams run in the ordinary i686 lib CI.

Routing classes have explicit priority: other channel, unknown channel,
pre-start, then unchanged post-stop, then `OtherUnchanged` for every remaining
state-unchanged no-text event. The last class is an accounting fallback, not a
new joining or validity verdict. Every unretained returned no-text event and
every OtherChannel event increments exactly one ordinary counter. Retained
state-changing witnesses remain full observations, not fallback counts. Loss
dimensions independently retain the owner's
listed evidence, including both unreadable fields when applicable. Unconfirmed
size records the actual core Authorization::Unconfirmed tag; checksums do not
clear or create it. Recovery amount is the original core recovered_bytes,
located at the original packet origin. The original full metadata remains in
text/witness payloads and with the caller before reuse; bounded endpoints are
not a reconstruction of every intervening source interval. Missing source-side
admission/recovery evidence is explicitly flagged unavailable.

Tests/design first at `35741e2f`; draft #239 opened before implementation
follow-ups. The original four owner/options/recommendation quotations and the
uncertainty are unchanged. ADR-0041 now includes #238's requested attribution
sentence: attachment/payment and export accounting/scope/pre-initialisation
are refinements from the independent conditional concurrence, not separately
quoted permissions from the owner.

The committed private checks use fixed-size/layout inventory, real readers,
original event/metadata equality, pointer/ledger snapshots, builder tripwires,
refusal/retry and arithmetic edge seams. They are **not a counting allocator**
or whole-host Q9 acceptance. No first public exposure, new dependency, unsafe
policy change, hidden hook, source mutation, export, requirement marker,
registry artifact/activation, phase closure or eligible-record claim is made.

## Validation

Initial implementation at `d2fac84b`, before the review correction below:
MSRV 1.85 workspace/all-features: **723 tests passed**, including **180
library tests** and **14 doctests**. After an exploratory unreachable first-
fragment premise was removed, the restored full library passes 180/180 again;
no join predicate/preview change or fixture for that premise is retained.
Stable Clippy across all targets/features, rustdoc with warnings denied,
formatting, trace freshness, diff check and 392 relative Markdown links (six
anchors) pass. No local i686 run or allocation measurement is claimed. The
four supplied decision quotations and the ADR's exact owner answer are unchanged.

Twenty-seven valid compiled mutants were killed in separate full-library runs,
without positional name filters. They cover omitted updates on other-channel,
unchanged and first-facet returns; lost/copied pre-start state; counts leaking
across receipt intervals; wrong routing/loss classes; lost recovery amount;
overwritten first/missing last endpoint; missing offset coerced to zero; wrapped
or overflowed-as-exact arithmetic; byte-based/off-by-one witness association;
missing summary label/capability flag; wrong host inline/planned/actual entry
charges; swapped readability fields; dropped source key; and missing text loss
updates. Sources were restored. Two exploratory mutant runs based on the
unreachable first-fragment premise are discarded and not included in 27.
Integration suites ran in the full workspace, not those mutant invocations.

The real stable-reader fixture counts 100 recovered bytes and unconfirmed size
at original packet offset 100 on both text and unretained other-channel paths.
All first unknown/barrier/stop transitions, sustained post-stop and other-channel
observations operate at zero headroom with stable storage. Refusal snapshots
include pending/attached counters, original core payloads, state and all owned
body/map/buffer pointers/capacities. Explicit retry moves counts once; independent
retained inventory and explicit last-owner release agree with the ledger.

This implements the private host summary mechanism; the actual host dispatcher,
projection/record producers and future public API remain separate. The HARD
first-public integration-crate allocation counter and whole-host Q9 acceptance
are not waived or claimed by these private tests. No lossless export, extra
permission, requirement marker, dependency/lock/workflow change, unsafe-policy
change, hidden public hook or registry artifact/activation is introduced.

## #239 review correction: exhaustive ordinary accounting

The review found a reachable omission in the initial implementation: after
Started at sequence 10, unknown phase on sequence 11 installs the unavailable
barrier; repeated 11s before a stop are Unavailable without changing state.
They previously incremented no ordinary class. That violated ADR-0041's
owner-approved “For everything else it keeps labelled counts and file-offset
ranges.” The fixed fifth `OtherUnchanged` counter closes this accounting gap.
It retains first/last original origins with the same checked arithmetic and
loss separation. Its inline size is included automatically in the concrete
host owner/entry charges; there is no additional heap or per-event debit.

Two independent regression oracles failed with the old classifier. The real
reader sequence 10,11,11,11,11,12 now counts the three repeated 11s exactly once,
retains their original first/last offsets, and preserves the two full transition
witnesses and ledger at zero headroom. A state/observation/scope cross-product
checks both preview routes: every unchanged no-text or OtherChannel event has
exactly one ordinary counter increment, with the original endpoint origin.
The loss dimension remains independent. The first-public counting-allocator
gate remains required; these private tests are not that gate.

Delta validation: MSRV 1.85 workspace/all-features passes **725 tests**, including
**182 library tests** and **14 doctests**. Two compiled mutants (omit fallback;
mislabel fallback as PostStop) are killed in separate full-library invocations
without test-name filters; sources restored. Stable Clippy across all targets
and features, rustdoc with warnings denied, formatting, trace freshness, diff
check and 392 relative Markdown links (six anchors) pass. No new local i686 or
allocation measurement is claimed. Public exports, dependencies, workflows,
registry artifacts and the library unsafe policy are unchanged.


## Independent review and next boundary

#239 was independently APPROVED at `d1be399e`, merged as `04b5de65`.
Exact-head CI 46598258250 passed 12/12 and CodeQL 46598251973 passed 3/3.
The reviewer killed O1 (omitted fallback), O2 (PostStop label), O3 (fallback
counts state-changing witnesses) and O4 (UnknownChannel label). O5, removing
the Started/Joined guard, was equivalent because successful text changes state.
The reviewer's real-reader exhaustiveness/allocation probe is supporting
evidence, not a committed public allocator test or whole-host acceptance.
Next review the [concrete public candidate contract](2026-12-01-public-core-setup-candidate-contract.md);
its implementation must include the HARD integration-crate allocation counter.
