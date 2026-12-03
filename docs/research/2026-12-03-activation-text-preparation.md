# R2d-c1: shared text preparation for aggregate activation

Implementation slice under the reviewed [dynamic activation contract](2026-12-03-dynamic-owner-activation-contract.md),
#268 APPROVE at 3c16e443, merged 7a1b3371. This factors the mandatory shared E3b
kernel and storage-composition interfaces. It does **not** activate dynamic
phase owners or replace the configured bank. No public surface changes.

## One kernel, an exclusively borrowed incoming slot

`MappedCandidate::plan_core_text` performs strict physical preflight, the real
join preview and checked original-DATA input counting before any factory. It
returns a private `CoreTextPlan` which exclusively borrows the actual incoming
candidate. That loan continues through `PreparedCoreText` and `ReadyCoreText`;
none contains an owned candidate with a pointer into its own movable fields.
The original packet stays borrowed independently. An ordinary/non-appending
packet is refused by this text-only entry; existing no-text wrappers still
return the original events through their unchanged prepaid path.

`prepare` takes the enclosing reservation; it neither reserves nor commits.
Both existing atomic-core wrappers and the future activation use the SAME
pair builder, original piece/source checks, pending core capture, slot-shape
validation and validated text output. There is one text copy and no added
PairedDataSpans admission/coalescing. The existing supplied-input path keeps
its existing build path and shares final receiver validation.

`PreparedCoreText` owns both temporary input buffers AFTER DATA-view validation.
`check_peak(reservation, other_actual)` checks their actual capacities plus
retained text/map/pair/receipt capacities AND all other coexisting staged
backings supplied by the enclosing transaction. It is not sufficient to check
text and pages separately. `finish` validates the receiver/pending source and
drops the input buffers before returning `ReadyCoreText`. Only after all-target
validation and the single enclosing `commit_replacing` may `apply` move text
into the still-stable borrowed receiver. It makes no second debit or fallible
source read. The enclosing code must prepay or reserve its COMPLETE ready/slot
controls; these leaf primitives do not pretend to be that enclosing admission.

The standalone wrapper retains its original reservation/error phases, late
staging callback, final receiver/source validation and single retained commit.
The new borrowed preparation is private; it cannot construct a public candidate,
change a trust decision, advance a delivery or authorise a new record.

## Page/header composition

`PagedSlots::planned_backing` revalidates the plan against the actual receiver
and removes its raw `Prepared<T>` header exactly once. `ActiveIndex::Plan`
provides its prospective coordinate, pre-activation owner count and backing
term. Its backing subtraction removes ONLY `active_index::Prepared`: the nested
paged header was already replaced inside the index. Existing prepare/final
validation still checks receiver identity, roots, counts and live/free links.
`next_owner` allows the future producer to cross-check append-only owner length.
Agreement of numbers remains storage evidence, not source/phase authority.

## Executable composition evidence and limits

The new `core_tests/aggregate.rs` driver uses real WholePacketReader frames,
shared text preparation, `PagedSlots<CoreMappedCandidate>` and `ActiveIndex`.
It deliberately has NO P/source seed reducer. Its storage membership is not a
production activation decision and its use of literal scope does not certify
the dynamic owner factory required by #268.

The driver pays its own incoming slot, operation/header controls and index
controls before processing, then performs 257 aggregate text/page publications,
including empty text and the 16→17 / 256→257 root boundaries. It checks:

- owner/index pre-count agreement and prospective coordinates;
- header replacement terms, with no double subtraction;
- preflight refusal at full planned peak minus one, before any preparation;
- simultaneous input/page excess at actual capacity, exact rollback and retry;
- unwind after construction without early text publication;
- one commit of retained additions and an independent full capacity inventory
  after every success, with no dropped-temporary residue;
- bounded actual radix/input visits per append, independent of prior owners;
- stable earlier body pointers across wraps, moving the completed outer store,
  owned source survival after reader/pool drop, and no Drop refund.

These are component composition tests, not a full dynamic routing/recipient
oracle, whole-host allocator acceptance or strict framed D1 certification.
Existing core-source geometry/factory-injection tests and public candidate
allocator tests continue to exercise the shared production kernel.

## N1/N2 and the remaining activation implementation

**N1 remains a binding implementation gate.** This slice creates no P or Q
inventory or routing page layout. It must not invent numeric P/Q values from
the configured bank or relabel the test driver's controls as ActivationReady.
Before source-bound activation is enabled, its producer must state P, Q and
routing fanout numerically and pin complete native/i686 costs against the REAL
aggregate ready, incoming slot, P sources, routing pages and prepaid scratch.
The test prints its own concrete kernel-control layouts on both CI targets;
those values are not a claim about the future producer's total charge.

**N2: the private unavailable boundary is explicit.** When the source reducer
cannot prove membership, a phase seed or complete targets, the original pending
delivery remains unaccepted and blocks further reads in that scope. The private
caller can abandon the scope explicitly. It cannot silently acknowledge, drain,
skip, infer EOF or keep reading; it cannot retry into an invented new-owner
choice. The eventual complete-host retention policy requires review under
ADR-0033. Ordinary resource refusal remains the distinct same-delivery explicit
relief/retry path.

Next implement the source/P/routing reducer, actual aggregate ActivationReady,
old-target/recipient/late-source scratch publication and delivery coupling;
compare against the reviewed index and recipient oracles. These are still open,
as are archive exclusion, strict paged whole-append D1 and the SAME-PR first
public host tests/-crate whole-binary alloc/realloc gate. #241 public candidate
items, manifests, dependencies, unsafe policy, registry and signed semantics
are unchanged.

## Validation record

Local MSRV workspace/all-features suite: 882 passing tests, including 328 library
and 16 doctests. Strict workspace/all-target clippy, formatting and relative-link
checks pass. The unchanged public candidate allocator integration tests pass as
part of that run; they remain candidate-only acceptance.

Four compiled production mutants were each run against the three new aggregate
tests (nonzero baseline): omit other staged backing from the combined peak;
omit input temporary capacity; retain a dropped temporary control in the ledger;
and subtract the index-ready header twice. All four were killed. These are
component mutation results, not full dynamic activation or integration mutation
coverage. The final clean targeted run also exercises stale backing-plan refusal
and the free-slot/prospective-owner distinction after storage-only removal.

### #269 review: finish is load-bearing without the standalone wrapper

Before dynamic activation uses the aggregate path,
`aggregate_finish_rejects_tampered_receiver_and_pending_without_a_wrapper_commit`
uses cfg(test)-only tampering to corrupt the validated receiver and pending
capture separately. Each `finish()` must refuse with exact slot/ledger rollback;
there is no later `commit_text` wrapper to catch it. A clean same-packet retry
then succeeds. No production mutation/capture hook is added.
