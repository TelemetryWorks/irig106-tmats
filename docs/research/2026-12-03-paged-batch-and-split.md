# Strict D1 implementation, slice 1: paged batches and disjoint owner loans

Status: private implementation for independent review after #271, merged
b22c749f. This is the early safe-Rust interface prototype requested by review
N1, plus the batch substrate and actual control inventory requested by N2.
**Neither substrate tests nor this record close whole-append D1.**

Authority and remaining acceptance are the
[strict framed integration contract](2026-12-03-strict-framed-append-integration-contract.md).
There is no new interpretation, source/phase decision or public surface.
Existing one-item page insertion, public flat sequence/candidate layouts,
charges, signatures and behaviour are unchanged. No dependency, unsafe code,
workflow, registry artifact or requirement ID changes.

## Safe split prototype before source integration

`PagedSlots::split` yields an actual mutable target and a `Rest` holding only
mutable slices of disjoint siblings/items. At each selected branch it uses
`split_at_mut` and `split_first_mut`, retaining before/after siblings without
visiting them. The fixed directory has at most `2*L+2` descriptors,
`L = usize::BITS/4+1`. Lookup scans that fixed directory then ONE radix path.
It cannot reach the selected ordinal and never scans unselected old subtrees.
No heap array of mutable references, self-reference, unsafe pointer dereference
or erased loan is used. Raw receiver identity is comparison/reporting only.

The actual store's len/height/heap fields are shared-borrowed while root slices
are exclusively borrowed. The root identity is observed BEFORE splitting;
no mutable Vec handle is exposed. Consequently directory replacement and store
movement remain forbidden by the actual Rust loan, including while target and
rest are used together. `association` observes those borrowed metadata fields;
it does not claim that comparing a copied root ID to itself is validation.

A test compiles byte-for-byte copies of the actual private modules using rustc
with a stub for the unused reservation token. A valid simultaneous target/rest
program must compile. Directory replacement, moving the store, aliasing two
rest lookups and returning a target from a local store must each fail with the
specific borrow-checker diagnostic. This needs neither Miri nor a public hook.
The runtime fixture checks actual item addresses, excluded target, all rest
coordinates and bounds at leaf/root boundaries through 4,097 owners.

The lease is NOT a transaction guard. Direct edits through either loan persist
on unwind; an explicit test pins that honest distinction. The future append
must stage phase/recipient changes in their existing guarded scratch and apply
only after the enclosing commit. The split holds no budget reservation.

## Batch ownership and publication

`plan_batch(n)` computes checked new length and page-count differences at each
radix level, with no old-node traversal. Logical occupancy remains 16 despite
allocator excess capacity. A frame packet can stage many new pages/root levels
under ONE EXISTING enclosing reservation; there is no per-item reserve/commit.

The private generation interface requires `T: Copy`. It is for newly generated
literal frame metadata, not adoption of a caller's payload. Non-Copy owners
still use the reviewed one-item interface, which accepts their value only in
infallible apply. In particular pair/receipt insertion can use that interface
once per text append; this batch cannot consume a refused caller-owned pair.

The concrete frontier is smaller than #271's upper bound:

- One edge slot per level holds either up to 16 new subtree headers for the
  existing rightmost branch OR one newly allocated root page missing its old
  first child. These are mutually exclusive at each level.
- One build slot per level holds an actual new retained branch Vec while its
  children build directly into it. It is empty before prepare returns.
- At most 16 copied metadata values wait inline for the OLD last leaf.
- An initially empty store has one private new root. All variable-sized buffers
  still live at commit become retained backing; no temporary Vec of frames or
  node headers is emptied/discarded after publication.

Existing preparation reads just the old right edge, never lends an old mutable
page to a factory and never copies its item prefix. After final receiver/stamp
validation and the enclosing commit, apply fills that old leaf, appends new
subtrees on the old edge, then wraps roots bottom-up. Each wrap moves the old
root once; at most 15 NEW child headers shift to put it first. No allocation,
user callback or fallible scan follows commit.

Plan equality is checked before either factory or generation. Each new leaf
and branch is required empty with capacity >=16. Actual backing charges use
actual capacities, including excess. `actual_peak` is retained backing plus the
real batch control header; the enclosing caller must check its FULL combined
peak with all other live staged backing, validate all targets, then commit
retained additions exactly once. The substrate never debits/commits itself.
Root wrap retires nothing. Drop never refunds.

Saturating node-end arithmetic only clips a conceptual radix extent to an
already checked real end. Length, page count, allocation and ledger arithmetic
remain checked and refuse overflow. Saturation never supplies a smaller growth
fallback or a fabricated length.

## Actual control inventory (review N2)

These are Rust type sizes, not RSS or allocator-overhead estimates. Both
frontiers, Option padding and the tail coexist in the batch header. Values are
pinned in the inventory test on native 64-bit and the i686 CI target. The i686
pins were first obtained from the target compiler's emitted layout constants;
the CI test executes and prints the same `size_of` assertions on that target.

| Actual control | 64-bit bytes | i686 bytes |
| --- | ---: | ---: |
| Batch<usize> | 9,512 | 2,612 |
| Edge frontier (included above) | 8,704 | 2,304 |
| Build frontier (included above) | 408 | 108 |
| Inline usize tail (included above) | 256 | 128 |
| Batch<FramedRegion> | 9,768 | 2,740 |
| Inline FramedRegion tail (included above) | 512 | 256 |
| Split<usize> target/rest control | 1,816 | 524 |

The eventual producer's prepaid operation must include its ACTUAL instantiated
controls, not these generic rows as invented P/Q/root costs. When replacing a
standalone batch header with a paid enclosing ready, remove it exactly once;
do not charge both, or omit its coexistence with the split/other ready controls.
This slice does not alter #270's current producer inventory or advertise a
complete new producer layout.

## Evidence and limits

The batch test driver uses one reserve/check_actual/commit_replacing per batch
and an independent whole-tree capacity inventory OUTSIDE counted work. An
independent ceil-divided page oracle checks the FULL planned peak before every
batch, not just retained bytes. Exact factories make actual peak equal planned;
leaf/branch excess is checked separately under the tight real limit.

Tests cover every old length 0..273 with n=0/1/many, a one-shot 65,537-value
batch, 65,537 successful one-value batches and the retained pointer of every
old item across the small-boundary suite. A fixed counter ceiling
`96*(n+L)` covers explicit page requests, initialization, generated items,
radix visits and install/root/header moves. This is a STORAGE bound; generation
callback work belongs to the future shared scanner's own counters. It excludes
arbitrary caller Drop/allocator/compiler-stack implementation work and does not
claim a source, whole-host or whole-transaction bound.

At page/root boundaries, independent `B+planned-1` credit refuses before
PANICKING leaf/branch/generation factories. Short/nonempty/allocation-error
factories, actual-capacity excess, generated metadata error/unwind, altered
plan, foreign receiver and a stale stage with unchanged root shape leave the
old root/bytes/pointers/ledger exact. Explicit retry succeeds with ledger equal
to actual retained inventory, with no temporary residue or Drop refund.

Next integrate the factored incoming-only continuation and private paged
payload through the shared E3b ports, then actual producer Joined append and
WHOLE-path counter/oracle evidence. Retirement with actual slot reuse remains
separate. The first public host API implementation and tests/-crate whole-host
allocator gate remain inseparable. No integration or public acceptance is
claimed by these substrate results.

### Local mutation discrimination

Separate library-target invocations (`--lib paged_slots`, no individual-test
filter) start from a nonzero 17-test passing baseline. Ten compiled production
mutants are killed: omitted planned branch backing; branch/leaf actual capacity
replaced by requested 16; omitted boundary-tail publication; old root attached
last; missing receiver identity; missing old-length check; counted old-item
replay in planning; wrong sibling logical start; and inaccessible before-target
siblings. The old-item replay fails the work ceiling, not a timing threshold.
These are substrate mutations, not whole-append/source/allocator coverage.
All mutations were restored before full verification.

Local final verification: `cargo test --workspace --all-features` passes 908
tests (354 library, 16 library doctests); focused substrate baseline is 17.
Clippy with `-D warnings`, formatting, the Rust 1.85 workspace check, trace-matrix
check, relative links/anchors and `git diff --check` pass. Cross-platform/i686
runtime validation is delegated to the unchanged CI matrix at the PR head.

### #272 review delta: store accounting, old-page guards and incoming-only generation

The review at 3629eb31 found test gaps, not production defects. Production
batch/split code remains byte-identical. Every successful batch driver call
now compares the store's own heap subtotal plus inline header with the ledger
in constant time, preserving the tiny-batch work test's runtime. A directed
mixed-boundary sequence additionally compares that subtotal directly with the
independent whole-tree inventory after each batch; existing residue/tiny tests
retain their separate inventory checkpoints.

Two cfg(test) corruption fixtures shrink an already-built three-item leaf or
the root branch of a twenty-item tree below logical fanout. Both must refuse
with Inconsistent BEFORE any metadata generation, preserving the post-corruption
identity, limit, charge, physical inventory, values and item pointers. The
intentional test corruption does not repair/refund the ledger or describe a
shape reachable through checked construction. These assertions pin the guards
that prevent old-page reallocation after commit.

The generator audit checks exactly `old..old+n`, ascending and once each,
including n=0 and leaf/root residues through 4,096 old items. The audit Vec is
test-only and supplies no work/allocator acceptance. It makes even bounded
old-suffix replay observable before future source integration relies on it.

Separate unfiltered `--lib` invocations start from a 358-test passing baseline.
The review's four compiled production mutants are now killed: M3 (missing store
heap increment), M12 (missing old-leaf capacity guard), M17 (missing old-branch
capacity guard), and M13 (old-last-leaf generator replay). M12/M17 each fail its
specific new short-page test; M13 fails the new exact generator-range audit.
All production mutations were restored byte-for-byte before final verification.

Final delta checks pass: 912 workspace tests (358 library and 16 library
doctests), clippy with `-D warnings`, formatting, trace matrix, relative
links/anchors and `git diff --check`. Only batch tests and this evidence record/
TEST-DATA change; no production statement or layout changes.
