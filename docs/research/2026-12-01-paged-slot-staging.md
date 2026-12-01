# R3b: concrete paged-slot staging substrate

Status: private implementation/review step under
[the whole-append D1 contract](2026-12-01-bounded-suffix-framing-contract.md),
#255 APPROVE 4ab360fb, merged 06394651. This PR is based directly on main,
not on the separate public flat-store growth repair (#256).

The reviewed contract says: "The concrete sealed owner/source abstraction
needs review before integration". This step supplies the concrete storage
interfaces, actual paged append implementation and counters for that review.
It does not duplicate joining or the E3b copy/map transaction. Integration
into the shared source-bound framed operation follows that interface review;
this substrate does not close D1 or enable public framed reachability.

## Concrete ownership and transaction boundary

PagedSlots<T> owns one root enum with Leaf(Vec<T>) / Branch(Vec<Node<T>>).
Every leaf/branch backing has 16 logical slots; surplus allocator capacity is
charged but never used to change the radix geometry. Root wrapping moves the
old root once into a privately preallocated child buffer. Old items and page
buffers remain in place, including all allocation pointers. Height is bounded
by usize index width. No Box, Rc, unsafe pin, parallel flat mirror or text copy.

Plan uses checked counts to derive new leaf/branch buffers without walking
old nodes. Preparation receives an existing enclosing BudgetReservation and
builds exact fallible empty page buffers for ONE incoming value. The staging
frontier is a fixed inline array bounded by pointer width, plus an optional
leaf buffer; the caller keeps ownership of the incoming value until apply; no heap list/pool survives commit.
It does not reserve or debit independently. Shape/count/capacity guards
precede publication. The operation-local receiver address, root allocation identity/shape, old
count/height and heap subtotal reject foreign substitution, including a swap
at the same receiver address with an equal-content store. These checks do
not replace the enclosing exclusive operation or actual source validation. No raw
pointer becomes published provenance or revision identity.

The enclosing operation checks retained-plus-live-temporary ACTUAL peak,
validates the receiving store immediately before its single commit, has no
heap staging containers to drop, and moves the value/new
branches only into proven capacity. The shared exclusive operation must
prevent mutation/movement between validation and apply; the concrete source/
pair/receipt/cache wrapper remains an integration review obligation. Raw
PagedSlots is private storage, not an authenticated source/record factory.

The substring continuation/marker cache remains per-owner, prepaid and
source-validated per #255. Existing A2 scanner factoring, original DATA/new
pair association, one text copy, full payload/evidence/summary atomicity and
whole-append work counters are still required at integration. Store-only
counters cannot stand in for them.

## Acceptance

Actual plan, new-page build, rightmost traversal and item/root move counters
must have a per-append bound independent of old inventory. Adversaries cross
multiple radix levels with 65,537 single-item insertions. This first substrate
supports ONE staged insertion; it is not a multi-frame batch transaction.
Atomic batch construction and the receipt-only/no-text flood remain required
at shared framed integration; no per-item nested reservations/commits may be
used to emulate a multi-frame text append. Validate ordered views against a separately
maintained flat oracle OUTSIDE counted work. Count every insertion into
retained nodes; no test-only reconstruction implements the append path.

Test wrong/swapped receivers, short/nonempty page factories, arithmetic overflow, exact
rollback under planned and actual spare-capacity peak refusals, explicit
relief/retry, no Drop refund, and capacity inventory. Near-limit refusal is
ordinary operational BudgetExhausted, never malformed setup or an exact-growth
fallback. Fixed page slack and stage controls are fully charged (memory A).
No Q1/Q2 policy, phase transition, witness inventory, public API, dependency,
workflow or registry activation changes. Library unsafe policy stays intact.


The incoming T's nested payload/map/evidence heaps are NOT charged by the raw
slot helper. Its caller must include them and the complete enclosing controls
in the ONE aggregate reservation and retained inventory. The token establishes
order only, not sufficient credit. Standalone test drivers use usize, so their
inventory contains no nested heap. No source qualification/record claim is
made by a successful raw storage insertion. Integration review still needs
batch staging, shared scanner/copy/validation, actual source associations and
combined pair/receipt/frame/cache/state publication. Store-only tests cannot
close the whole-append gate.

## Validation of this interface/substrate step

783 MSRV-1.85 workspace/all-features tests pass, including 229 library tests
and 16 doctests. Formatting, warning-denied Clippy/rustdoc, trace freshness,
relative links/anchors and diff whitespace pass. No public export, dependency,
workflow, registry or unsafe-policy change. No local i686/timing/whole-host
allocator acceptance is claimed.

Six compiled mutations were killed in separate unfiltered library runs
(229 tests each): walk all old items, omit receiving-object identity, omit
root-allocation identity, omit retained heap bookkeeping, insert at the wrong
leaf position, and omit fixed frontier controls from actual peak. This is
production STORAGE mutation coverage, not framed whole-transaction coverage.
The first old-walk harness put the injected walk ahead of the integer overflow
seam and stalled on synthetic usize::MAX; that run was terminated/discarded.
The completed rerun places the walk after checked count overflow, and all
results above are from that rerun. Source was restored before final checks.

One extra actual leaf slot is enough to prove retained-fit/peak-refused:
retained actual alone fits the reservation, but retained plus fixed frontier
controls does not. The driver preserves the old allocation and charge, then
relief/retry leaves exactly the independent retained inventory, with no heap
staging-list residue or Drop refund.


## R1/R2 review delta

The branch factory is now injectable alongside the leaf factory. Every append
in the 65,537 run compares planned peak with independent radix-boundary
arithmetic (not counts()/plan_append), including every new branch page and
Prepared controls; exact-capacity outputs match that plan. At 256→257,
both factories panic if reached below full preflight credit; exact credit
succeeds, while one extra actual slot per branch triggers peak refusal with
old pages/ledger unchanged, then explicit retry succeeds.

prepare no longer takes or owns T. Only infallible apply receives it after
commit. A non-Copy, heap-owning item stays in the caller's Option at the SAME
allocation pointer through leaf allocation failure, branch allocation failure,
shape refusal, actual-peak refusal, foreign-receiver refusal and preflight
refusal. Success takes it once and preserves its original allocation pointer;
its nested heap remains separately charged. A stale-stage interleaved append
with unchanged root shape/height/heap pins the old count check. Planning runs
twice (explicit plan and preparation recheck); both passes enter the work bound.
No phase/candidate/public API integration or D1 closure is claimed.

R1/R2 delta validation: 786 workspace/all-features tests pass on MSRV 1.85
(232 library tests, 16 doctests). Formatting, warning-denied Clippy/rustdoc,
trace freshness, 392 relative links / five anchors and diff checks pass.
K10 (branch bytes omitted from planned peak), K12 (branch charge by requested
rather than actual capacity), and K11 (stale count guard omitted) are all
KILLED in separate unfiltered 232-test library runs. Source was restored
before final validation. No integration-under-mutants coverage is claimed.

Main integration after #256: merge b0aa872186110c12594968e8bdfe77a1df8a0db8
once, without rebasing #257. The four append-at-end documentation conflicts
retain both growth and paging records. paged_slots.rs and its tests are
byte-identical to fc9203a5. The combined tree passes 792 workspace tests,
formatting, warning-denied Clippy/rustdoc, trace freshness, relative links and
whitespace checks. The source/interface R1/R2 fixes and stale-stage test remain
intact; no framed integration/D1 closure is inferred.
