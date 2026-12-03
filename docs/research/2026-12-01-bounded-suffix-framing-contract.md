# R3b D1: bounded whole framed-append transaction

Status: proposed replacement for the whole-table append baseline in
[the R3b contract](2026-12-01-prospective-frame-append-contract.md).
#254 was APPROVED at a79c256bb1edfb4717c314bd8a109910761bba2d and merged as
1cfbf7326b752038bf37da4252d4412932478bc6. Its reviewer identified D1; the
coordinator made it a HARD gate before R3b public reachability. This PR reviews
the replacement algorithm and a test-only executable framing model. It does
not implement the source-bound append transaction or discharge that gate.
D1 covers the WHOLE framed append transaction, including pair/receipt/map
storage; a framing-only counter cannot close it.

No owner Q1/Q2 selection, phase transition, final witness inventory, public
API, registry activation or new interpretation is supplied. Literal framing
comes only from [INT-035](../INTERPRETATIONS.md#int-035) / 106-24R1 Ch9
section 9.4.2 p.9-2. Charging follows memory A and
[ADR-0036 setup copy A](../adr/0036-core-reader-and-borrowed-data-spans.md).

## 1. Why restart alone is insufficient

A terminated region ends at an actual semicolon. Appending bytes cannot change
its coordinates or syntax. Only the final unterminated suffix can change.
Restart at that suffix start, or the old text end if no suffix exists: the
unchanged terminated prefix followed by that restarted scan equals a fresh
whole-source scan. Span stores start/len only, not an extent; zero-byte append
therefore leaves every old descriptor identical. Any future extent-bearing
Span change requires reviewing that proof.

Nevertheless, replaying the suffix on each append is still quadratic for a
semicolon-free recording with one-byte fragments. Copying the entire prefix
frame Vec on growth is also unbounded per append, even with geometric growth
(amortized is not worst-case). Neither implementation satisfies D1.

Adopt the equivalent *cached restart state*: suffix start, current end and the
FIRST colon offset, including a colon encountered before an interim EOF.
The retained raw-only suffix descriptor still exposes no name/value/colon.
Keep the colon privately for a future semicolon. Start the next scan at the
old end with those scalars; never replay old suffix bytes. At a semicolon emit
one terminated descriptor, clear the colon and start the next suffix. At the
current extent end expose at most one raw-only suffix descriptor. Empty input
changes nothing. `BROKEN` + `:v;` and `A:b` + `:c;` are mandatory seam oracles.

The proof invariant is: completed descriptors equal the contiguous oracle's
terminated prefix, and the three scalars equal a scan of the remaining suffix.
Induction on one new byte proves exact whole-source equivalence. The private
cache belongs to the actual owner/validated append chain; it is never a caller
constructor or a certificate of EOF, seal, completeness or eligibility. The
framed mode starts empty with an empty cache; it cannot lazily reconstruct the
cache from old text on its first append. Any later nonempty-owner import needs
a separate explicit, charged one-time initialization review, not a per-append
scan or arbitrary public candidate adoption.

## 2. Source and traversal bound

Preflight reads only actual incoming text. In core mode its length is checked
sum(original DATA span lengths) minus FOUR logical CSDW bytes; DATA shorter
than four refuses before byte traversal. Skip those four bytes once across spans.
Use a cursor starting directly in incoming original spans: walking the old
pair Vec to find the suffix/end is forbidden. Owned-input build/validation
likewise starts directly at the privately built new pair, with the old cache
borrowed immutably. Preserve old/new receiver association and all existing
pair/map/core geometry and pointer checks. New input must match the original
packet before its cached framing can be retained.

Count, build and fresh validation each use the SAME incoming bytes plus the
old validated cache. They must agree on new terminated descriptors and final
cache. Whole-source validation is the TEST oracle, never a production append
fallback. Later read-only explicit whole scans remain available to callers.
Factor the per-byte framing mechanics with A2; do not create another production
scanner. For each pass byte visits equal incoming text length, independent of
old text length, old suffix length, old pair count and completed frame count.
INT-037 leading-marker inspection is separate, bounded by four original bytes.
The cached prefix (at most four bytes plus its length) is part of the SAME
validated per-owner cache, paid as fixed enclosing control. Only original
incoming bytes may extend it while text_len < 4. Once text_len >= 4 it is
frozen; no old fragment-chain traversal or prefix substitution is permitted.
A marker split across first fragments remains recognised; framing remains raw.

## 3. Proposed bounded storage: no complete prefix replacement

Replace the proposed single flat frame Vec with a PRIVATE radix directory of
fixed-capacity pages. This changes the proposed future framed mode only; the
existing public unframed candidates and borrowed AdmittedSetupFrames retain
their current layouts/charges/APIs. No new public type or adoption route.

Proposed page fanout is 16: leaves contain up to 16 terminated FramedRegions;
internal nodes contain up to 16 children. Nodes own exact-reserved Vec storage,
never infallible Box allocation. Keep the current raw-only suffix inline,
separate from completed leaves. Child counts/height/root are checked private
controls. Height is bounded by ceil(usize::BITS / 4), with refusal before any
unrepresentable count/index; no per-frame sort index or text copy.

Insertion follows only the rightmost path. Preflight computes the number of
new leaves/internal nodes from counts and fixed fanout, without traversing old
pages. Build new branches under the aggregate reservation. Existing pages
with spare capacity remain byte-for-byte unchanged until commit. New root
wrapping moves the old root infallibly into pre-reserved child storage after
commit; it does not recursively clone it. Old terminated frame slots never
move individually or get rescanned. Empty-text and no-text events allocate no
frame storage. A full last leaf needs a new leaf, not an enlarged old leaf.

Concrete Rust ownership/staging interfaces need their own implementation
review: no mutable old node is lent to a fallible builder, no callback can
substitute it, and all selected old insertion locations must be validated
before commit. Apply only moves and pushes into proven spare capacity after
commit. Root growth must not allocate; all new backing is already private.
An ordered borrowed reader traverses leaves with a fixed-height inline path;
no flat materialization or allocating iterator is required. Root/node drop
depth is bounded by the same height. No truncate/rollback of a modified
published prefix is used. Refusal preserves
old root/page pointers, capacities, contents and cache exactly.

For m incoming bytes, t new terminators (t <= m), and L =
ceil(usize::BITS/4)+1, append framing work must be bounded by constant multiples
of m + (t+1)*L, including planning, every scan, directory visits, node installs
and descriptor moves. There is no old-text/old-frame-count term. Specify and
pin concrete coefficients with the implementation; allocator/internal OS cost
is outside a deterministic work-unit count and is not a time guarantee.
### Whole-transaction requirement: pair/receipt/map storage

The existing mapped assembler and OwnedSetupSequence grow pair and receipt
Vecs exactly to the next count. Their O(n) old-header moves at each growth
make many tiny appends quadratic even if all framing work is bounded. This
pre-existing behaviour is NOT permitted in the future framed append route.
Reporting it separately cannot satisfy or bypass D1. Existing public unframed
APIs are not retroactively certified by this design or silently changed here.
Their exact-growth defect MUST also be fixed before tmats 0.1, with reviewed
code and executable release acceptance; it is not deferred past release.
This remains one D1 work gate, not a separate D2.

For the framed route, use the same bounded-height, fixed-capacity page
principle for the ordered fragment/pair owners and ALL receipt entries (text, empty-text and
receipt-only).
Include pending summaries, full witnesses and every enclosing control in
charging. Each new pair still owns its single text copy and immutable map;
old text/map owners are moved only as bounded node/root controls, never
recopied or enumerated to rebuild a flat collection. Any aggregate map index,
slot directory or bookkeeping collection must obey the same bound. Building
and validating a NEW pair's pieces is allowed, sized by actual incoming
spans/pieces; rewalking all OLD maps/pairs/receipts is not.

The concrete sealed owner/source abstraction needs review before integration:
the current flat OwnedSetupSequence cannot serve as a growing parallel
mirror of the pages. Do not retain both paged and exact-growth flat copies,
flatten pages for append validation, or fork the join/text-copy algorithm.
If sharing the existing transaction requires a storage abstraction, review
its source identity, layout, read access, charging and infallible publication
proof first. No public signature/semver change or arbitrary adoption follows
from this proposal. Until that review and implementation, framed producer
integration/public reachability stays blocked.

Let d count actual incoming span/piece/entry descriptors visited or built.
The WHOLE transaction must have a tested per-append bound by fixed multiples
of m + d + (t+1)*L, independent of old fragment, receipt, map, frame and byte
counts. The +1 covers a text pair/receipt even for an empty text fragment.
Count all source passes, slot planning, allocations' requested slot counts,
old/new header and descriptor moves/copies, directory traversal, source/map
validation, summary work and publication, including setup of temporary lists.
Concrete coefficients and units must be pinned by the implementation. This
extends the framing-only bound above; it is not an amortized assertion.

No geometric or exact-growth fallback is authorised for these framed-route
stores, including near the managed limit. At a page/root boundary reserve
the full planned simultaneous peak under memory A before allocation; planned
peak refusal preserves the complete owner/ledger and allocates nothing.
Reconcile actual capacities while private temporaries live, refusing any
excess actual peak before commit or old state mutation, with exact rollback. Caller relief and retry
are explicit. Do not use remaining headroom to grow a flat Vec by one, rebuild
all old slots into smaller buffers, repeatedly compact the prefix, or silently
drop input to make progress. A different growth strategy, including a tested
amortized alternative, requires its own reviewed bound and near-limit policy
before it can replace this strict per-append design.

### Existing public flat stores: pre-0.1 growth repair

Keep the strict paged, per-append design for the new framed route. For existing
public OwnedSetupSequence::try_adopt and supplied/core/public mapped paths,
propose checked geometric growth to preserve their current contiguous-store
interfaces, with a stated TOTAL-linear slot-move bound. Their repair may land
in a separate reviewed PR, but all those paths must pass before 0.1. This is
an explicitly amortized exception for the existing flat stores, not permission
to weaken the framed route's per-append bound or introduce a second D2 gate.

When growth is needed, request max(required_count, 2 * actual_old_capacity),
using checked arithmetic; bootstrap zero capacity with at least one slot.
Overflow is a typed operational refusal before allocation, never a saturating
or exact-growth fallback. When sufficient spare capacity exists, allocate no
replacement slots. Count and charge ALL requested/actual growth slack as
managed capacity; reserve old/new overlap before allocation, reconcile actual
capacities against the pre-reservation peak, and retire only replaced actual
backing at the single commit. No hidden slack or managed-budget exemption.

For N successful single-item appends to an initially empty store, each growth
moves old_len headers once. With capacity at least doubling, the sum is less
than 2*N per store (zero at N=0); test pair and receipt stores separately and
together. For a prepaid initial capacity C, pin a bound by a fixed multiple
of C+N and test initial empty/spare/full states. Actual allocator overcapacity
must enter the charge and next growth calculation. No test may assume
capacity equals the requested target. Counters must measure actual old/new
header moves, not infer them from the intended growth formula.

Near the budget limit, a doubled old/new peak may refuse even when len+1
slots would fit. Refuse atomically and require caller relief/retry; do not
fall back to exact-by-one growth, compact repeatedly, or automatically retry
smaller allocations. Actual-capacity peak refusal has the same rollback
contract. Include limit cases for every store individually and combined,
including actual spare capacity, empty fragments and no-text prepaid witnesses.

Extend [release acceptance](../RELEASE-0.1.md#delivery-and-release-gates) with
real work-counter adversaries on try_adopt and all mapped entry routes:
many tiny and empty text appends, growth boundaries, many receipts/maps,
near-limit refusal and relief/retry, no-text stability, and exact inventories.
Whole-path counters must expose any additional old-inventory traversal rather
than count only allocation calls. Any remaining quadratic append work needs
its own bounded repair before D1/release acceptance; the geometric slot proof
alone does not certify an entire append path. Preserve public source/view,
borrow, evidence, transaction and semver contracts; no storage/API change is
implemented by this docs delta.

## 4. Aggregate atomicity and accounting

One full enclosing reservation includes fixed cache/directory controls,
new page capacities, new pair/map/text/receipt backing and live DATA/piece/
page-staging temporaries. All overflow/count errors precede allocation. Build
under that token, validate source/cache/new descriptors and page shape, check
ACTUAL simultaneous capacity while temporaries live, drop temporaries, and
commit only retained additions once. Success ledger equals B - R + retained,
never including dropped temporary capacity. Existing page capacities stay
charged; root wrapping does not retire or re-charge their backing. Only truly
replaced backing may be retired. No nested reserve, second setup-text copy,
Drop refund, core credit, automatic retry or fallible post-commit step.

All of this must be exercised through the actual aggregate transaction before
public reachability: injected page/capacity/geometry/receiver failures, exact
snapshot rollback, retained-fit/peak-refused cases, explicit release/retry,
actual inventory and zero residue. The existing F1 borrowed-source shortcut
does not prove this future staged mutable-owner transaction safe.

## 5. Executable design oracle and remaining HARD gate

The accompanying cfg(test) model uses new bytes and cached restart scalars,
compares every append of small exhaustive inputs to the unchanged contiguous
scanner, and uses literal seam expectations. An adversarial 65,536 one-byte
append fixture covers both an unterminated suffix and many terminated regions.
An actual byte-visit counter asserts exactly one visit per incoming byte and
no old-byte term. The final whole-source scan runs OUTSIDE the measured model
work. This is a design algorithm oracle, not production append acceptance,
not a counting allocator, not an L3 performance claim and not storage coverage:
its ordinary Vec of results is deliberately only a test report.

Before D1 closes, the real private source-bound implementation must run the
same adversaries with counters IN the WHOLE aggregate append path: scanning,
pair/receipt/map storage growth, planning, validation and publication, not only
frame-page manipulation. Include every frame/pair/receipt directory's leaf
and root growth, long suffix, many tiny terminated fragments, a receipt-only/no-text flood, many empty text
fragments, many old pairs/maps/receipts, large old prefixes and no-text routes.
Count all passes, page/node visits, old/new header/descriptor copies/moves and
old-byte reads; assert the WHOLE-transaction bound in section 3 per append,
not just framing work or aggregate/amortized work. At a fixed new input size,
increasing the old inventory must not increase work beyond that bound. Inject
full rescan, frame-prefix-copy, exact-by-one pair growth and exact-by-one receipt
growth mutants and require counter failures, not just eventual budget refusal.

Also test page/root boundaries under near-limit budgets for ALL stores: exact
snapshot on refusal, no exact-growth fallback, no allocation before preflight
refusal, then explicit relief/retry with exact retained ledger. Include enough
successful appends to cross multiple pair/receipt/frame page and root levels;
short runs that stop at the first budget refusal cannot certify bounded work. Test exact equivalence to the independent
whole-source oracle and original pointers/maps, including high bytes and every
CSDW/delimiter split. The test-only model cannot stand in for this obligation.

Public R3b reachability is prohibited until the WHOLE-transaction design AND
production adversarial work-counter tests (including pair/receipt/map storage)
are independently reviewed and merged. Frame-only/model acceptance cannot
close D1 while the same transaction retains quadratic slot growth. Host
Q9 still needs its tests/-crate alloc/realloc gate; non-setup routes must not
reach this setup framing work. Q1/Q2, R2c/R2d and R3c remain separate gates.
EOF/phase/QM/governing/rule eligibility do not follow from a bounded scanner.

## Validation at 51b3cc47 (before the docs-only R1/N4 delta)

MSRV 1.85 workspace/all-features: 779 tests pass, including 225 library tests,
five admitted-frame integration tests and 16 doctests. Stable formatting,
warning-denied Clippy/rustdoc, trace freshness, 457 relative links / nine
anchors and diff whitespace checks pass. No local i686 or timing measurement
is claimed; no runtime code or public export changes.

Four compiled mutations were killed in separate unfiltered library runs
(225 tests each): removing prepare's receiving-source identity check (N3),
and three DESIGN-model mutations (charge old-text replay work on append,
discard the cached colon at every boundary, choose the last colon). These
model kills are not production scan/storage mutation coverage. The source
was restored before the full workspace check. No integration-under-mutants
coverage or production D1 acceptance is claimed.


## Review delta: whole-transaction D1 and fixed marker cache

The independent review at 51b3cc4704070bb2fd5a02485f752835c86ebef2 requested
changes on R1: scanner/page counters alone missed the existing quadratic
pair/receipt Vec growth. This delta extends the SAME HARD D1 gate to the
whole framed transaction, proposes bounded pages for those stores, prohibits
near-limit exact-growth fallback, and requires actual pair/receipt/map move
counters and adversarial/near-limit fixtures before public reachability.
It does not claim that the existing public unframed APIs have changed or
that this gate has passed. N4 fixes the ownership, payment and freeze rule
of the at-most-four-byte marker-prefix cache. Only Markdown changes in this
delta; Rust, tests, exports, manifests, lock, workflows and registry are
unchanged. Relative links/anchors and diff whitespace are rechecked; no new
Rust test run or production work-bound result is claimed.


Coordinator follow-up: D1 remains one whole-append gate. The pre-existing public
try_adopt and mapped exact-growth paths must also be repaired before 0.1;
this section selects checked geometric growth for those existing flat stores,
with charged slack, total-linear move tests and no near-limit exact fallback.
The stricter paged framed-route proposal is unchanged. This is a release
acceptance obligation, not a claim that either repair is implemented.

N5 headroom cost and N6 receipt-only coverage are carried into the
[public growth implementation note](2026-12-01-public-setup-growth-repair.md).

## Concrete integration follow-up after #270

The [strict framed integration contract](2026-12-03-strict-framed-append-integration-contract.md)
addresses this design's still-open sealed storage/source abstraction, safe
multi-owner borrow and multi-frame batch ownership. It keeps this cached-scan
algorithm, strict per-append bound and whole-path HARD gate. Its separate strict
enclosure/shared ports refine the earlier mechanical generic-parameter sketch;
no production implementation or public API change is supplied by those docs.
