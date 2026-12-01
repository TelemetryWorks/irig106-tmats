# First public core-backed candidate and allocator gate

Follows [#240's concrete surface contract](2026-12-01-public-core-setup-candidate-contract.md),
APPROVED at `1b88221f`, merged `32ee1baa`. Draft #241 was opened after the
`c145c804` tests/design commit, before implementation follow-ups.
This is the first public B1c/E3 **candidate** exposure, not a record producer,
phase/EOF classifier, parser migration or release-readiness claim.

## Surface and transaction

`CoreSetupCandidate` is an opaque single-field wrapper around the existing
private host-summary mode. Its constructor and try_ mutators delegate to the
reviewed admission, E3b and no-text transactions; there is no second algorithm,
public generic/payload/builder, two-stage standalone span admission, adoption,
mutable source access, external success receipt or record qualification.
A const assertion proves wrapper/inner inline size equality on every target;
a library unit test pins concrete header-only admission and error metadata on
native/i686. The existing engine still charges actual concrete slot capacities,
checks simultaneous temporary/retained peak, validates the original receiver
and all pair/source geometry, releases temporaries, then commits once.

Concrete read-only views borrow the candidate. Receipt views expose original
event/scope, assembled boundaries and optional pair ordinal; PacketInfo comes
from the owned original clone, never a current-packet borrow. Text-summary
views borrow the fixed counters and original full witness slots. Named facet
accessors expose exact edge changes. Pending summaries are inspectable before
text and move only at the first successful commit. Views allocate nothing,
iterators are fused and compile-fail doctests pin owner lifetime and mutation
exclusion. No body/source text enters metadata Debug.

All four coordinator API decisions are recorded in the contract:
non-exhaustive new summary/loss/error enums; explicit public PacketInfo/core-pin
coupling; try_ fallible mutators; source construction and observation building
inside the allocator region. Existing operational causes gain Display/Error to
preserve chained causes without a formatted String allocation. No error is a
malformed/EOF/cut verdict. No runtime dependency or library unsafe policy change.

## Committed allocator oracle

`tests/public_setup_candidate.rs` owns the counting GlobalAlloc implementation,
forwarding all allocator operations unchanged to System. A scoped thread-local
counter measures alloc/alloc_zeroed and realloc, disables before assertions or
reporting, and resets on unwind. A positive sensitivity test forces allocation
and reallocation; a concurrent worker verifies that unrelated thread allocation
does not contaminate synchronous public-call measurement. The library retains
forbid(unsafe_code); no public testing hook is introduced.

The sustained real-reader fixture measures 5,128 no-text calls, including
1,024 mixed pre-start source-less events, real pre-start same/other-channel
packets, first unknown, hidden barrier, first stop, duplicate sequence 11s
between admitted 10 and stop at 12, 4,096 post-stop mixed packets and wrap.
Every counted packet-backed call constructs CorePacketSource, reads facts and
builds the complete supplied observation inside the allocator region. A second
fixture measures a first double-facet transition. All no-text calls use zero
headroom, preserve retained buffers and charge, and return original events.
The main fixture pins all five exported ordinary counters, separate loss counts,
original first/last fallback offsets, source-less sideband flag, three exact
facet witnesses, physical order, offsets and original packet evidence.

Initialization, reader/refill and setup-copy costs are counted **separately**.
The local MSRV run reports initialization 4 alloc/0 realloc, reader/refill
1/0, setup text 7/0, and sustained no-text 0/0. Exact positive counts are local
observations, not portable allocation-count requirements. No-text zero is the
acceptance requirement. This is candidate/source/scalar-projection acceptance,
not whole-host dispatch/pool/refill/bookkeeping Q9 or timed traversal acceptance.
The test-host projection explicitly supplies known fixture format/version and
scope; it is not the missing real semantic/record producer.

## Ownership, refusal and remaining gates

Public real-reader tests retain five large candidates beyond the small core
pool budget. Body/map pointers survive pair/entry slot growth; text and owned
evidence survive packet clear and reader/pool drop. Original packet-relative
maps cross both DATA spans; core credits/general/coalesced backing are released.
The ledger equals the sum of actual retained owner inventories. Drop does not
refund; explicit last-owner release/retry is pinned. Wrong association and
insufficient budget preserve the prior owner; relief retry commits once.
The first pool sizing attempt was too small for reader overhead; the fixture
uses the already-reviewed four-block reader budget, without production changes.

Private source/geometry/corruption and actual-capacity tests remain in place;
the public layer does not weaken them. All old targets must run without a
positional name filter, alongside the new public integration target. Registry
rows and the owner's review/checkpoint artifact remain unchanged and inactive.
Real packet/profile/scope projection, immutable revision/closure/governance,
rule activation and basis, effective N, time views, CLI, verified writes and
remaining full 0.1 scope are independent reviewed work. No exporter is added.


## Local validation

MSRV 1.85 workspace/all-features: **733 tests passed**, including **183 library
tests**, **five new public integration tests** and **16 doctests**. All old
integration targets ran without a name filter. Stable all-target/all-feature
Clippy and rustdoc with warnings denied pass, along with formatting, trace
freshness, diff checking and relative-link validation. No local i686 run,
whole-host allocation acceptance or timed traversal measurement is claimed.

Five compiled mutants were each killed by the entire public integration target
in a separate unfiltered invocation: injected no-text allocation, fallback
counter mislabelled PostStop, stop accessor wired to the wrong facet, dropped
owned PacketInfo, and interval closure always false. Sources were restored
before the full workspace/Clippy/doc run. No old-suite mutant coverage is
claimed for those five runs. The first-public allocator oracle is committed;
its local 0/0 result is narrower than future whole-host/release acceptance.

No manifest, lockfile, dependency, workflow, CLI app, registry artifact or
requirement-marker change. Library unsafe policy is unchanged. Existing cause
Display/Error implementations only expose metadata and preserve typed chains.


## #241 review delta: allocator self-test and public mapping oracles

The production surface at `345c8515` was correct. CI 46601585406 failed only
the macOS allocator-isolation self-test: first Barrier/Mutex/Condvar use allocated
on the measuring thread, not through the candidate or the worker. The main
5,128-call allocator gate passed there. The self-test now uses an AtomicU8
release/acquire handshake and spin_loop in the measured region. Arc allocation
and thread creation are outside measurement; the worker's Vec is still inside
the measurement window and must not contaminate the current-thread count.
Library unsafe policy and production source remain unchanged.

The public loss oracle now separates recovery-only (100 skipped bytes and
WithinSoft) from unconfirmed-size-only (ExactEof, zero recovery), using actual
seek-checked packets. It checks counts (1,0)/(0,1), recovered bytes and located
first/last origins through both public text and pre-start pending views.
The old (0,0) public fixture could not distinguish swapped loss classes.
The public interval oracle places one original unknown witness in pair 1 and
one original stop witness in pair 2 across a Joined fragment. Each summary must
yield only its own witness, with the first interval closed and second live.
Static Send + Sync bounds pin the candidate and all borrowed public view types.
The change intentionally leaves the production implementation untouched.

Delta validation: MSRV 1.85 workspace/all-features passes **736 tests** (183
library, eight public integration tests, 16 doctests). Stable Clippy across all
targets/features, formatting, trace freshness, diff checks and 404 relative
Markdown links/six anchors pass. P4 (swapped loss classes), P6 (prior-interval
witness leakage) and sibling P6b (later-interval leakage) each compile and are
killed by a separate full public-integration-target invocation without a name
filter. Sources were restored before the full suite. No other mutant-suite
coverage or local macOS run is claimed; exact-head macOS CI remains required.
Production source, exports, manifests/lock, workflows and registry artifacts
are byte-unchanged from `345c8515`.


## Independent acceptance and next producer

#241 was independently APPROVED at `b8c2ad6e` and merged `4f909473`.
CI 46602871188 passed 12/12, including macOS, Windows, Ubuntu, i686 and MSRV;
CodeQL 46602863436 passed 3/3 at that same head. The reviewer re-killed P4/P6
and seven allocation-injection mutants through separate unfiltered targets;
production was unchanged in the test-only delta. The first-public candidate
allocator gate is met, with whole-host Q9 explicitly separate. The new
[record-producer contract](2026-12-01-record-producer-construction-contract.md)
begins the source/profile/closure/revision path; public storage acceptance is
not permission to wrap caller facts as eligible records or activate registry rows.
