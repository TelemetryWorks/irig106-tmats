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
builds exact fallible empty page buffers plus a temporary incoming-value list.
It does not reserve or debit independently. Shape/count/capacity guards
precede publication. The operation-local receiver address and old count
prevent foreign-owner substitution, including equal-content stores. No raw
pointer becomes published provenance or revision identity.

The enclosing operation checks retained-plus-live-temporary ACTUAL peak,
validates the receiving store immediately before its single commit, drops
staging containers at the infallible apply boundary, and moves values/new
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
multiple radix levels with single items and batches, including zero-value
receipt-only/no-text floods. Validate ordered views against a separately
maintained flat oracle OUTSIDE counted work. Count every insertion into
retained nodes; no test-only reconstruction implements the append path.

Test wrong receivers, short/excess factories, arithmetic overflow, exact
rollback under planned and actual spare-capacity peak refusals, explicit
relief/retry, no Drop refund, and capacity inventory. Near-limit refusal is
ordinary operational BudgetExhausted, never malformed setup or an exact-growth
fallback. Fixed page slack and stage controls are fully charged (memory A).
No Q1/Q2 policy, phase transition, witness inventory, public API, dependency,
workflow or registry activation changes. Library unsafe policy stays intact.
