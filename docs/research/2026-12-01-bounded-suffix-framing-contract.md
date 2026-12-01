# R3b D1: suffix continuation and bounded frame-store work

Status: proposed replacement for the whole-table append baseline in
[the R3b contract](2026-12-01-prospective-frame-append-contract.md).
#254 was APPROVED at a79c256bb1edfb4717c314bd8a109910761bba2d and merged as
1cfbf7326b752038bf37da4252d4412932478bc6. Its reviewer identified D1; the
coordinator made it a HARD gate before R3b public reachability. This PR reviews
the replacement algorithm and a test-only executable framing model. It does
not implement the source-bound append transaction or discharge that gate.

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
INT-037 leading-marker inspection is separate, bounded by four original bytes;
cache its prefix as needed without revisiting an old fragment chain. A marker
split across first fragments remains recognised; framing remains raw.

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
The existing pair/receipt/map assembler is not certified worst-case bounded
by this framing design; report its growth work separately rather than hide it.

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
same adversaries with counters IN its scanning and page manipulation paths,
including root/leaf growth, long suffix, empty fragments, many old pairs, large
old prefixes and zero-byte/no-text routes. Count all passes, page/node visits,
metadata copies/moves and old-byte reads; assert the bound in section 3 per
append, not just aggregate/amortized work. Inject full rescan/prefix-copy
mutants and require failures. Test exact equivalence to the independent
whole-source oracle and original pointers/maps, including high bytes and every
CSDW/delimiter split. The test-only model cannot stand in for this obligation.

Public R3b reachability is prohibited until the design AND the production
adversarial work-counter tests are independently reviewed and merged. Host
Q9 still needs its tests/-crate alloc/realloc gate; non-setup routes must not
reach this setup framing work. Q1/Q2, R2c/R2d and R3c remain separate gates.
EOF/phase/QM/governing/rule eligibility do not follow from a bounded scanner.

## Validation of this design PR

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
