# Private enclosing-owner admission for the counter union

Authority: independently APPROVED [#207 construction contract](2026-11-30-counter-scope-admission-contract.md)
at 63d0b101, merged. This is its first code slice: private transaction plumbing
before the fresh scoped owner, source consistency and lifetime APIs. The latter
are deliberately not implemented or claimed here. Existing #203/205/206 public
union methods, query-lifetime freedom, observation semantics and charges stand.

## Design and tests before code

Make the private transaction's output type determine the complete inline size.
The existing unscoped path uses AdmittedCounterPropertyUnion as that output,
so its size and behavior stay identical. A later private scoped construction
can choose an actual enclosing type containing the union and new controls.
No public output factory, caller-supplied inline byte count or wrapping/adoption
API is exposed. The final private constructor performs infallible header/buffer
moves; it is reached only AFTER successful actual-capacity commit.

Use ONE shared checked charge expression for physical, assessment and index
capacities plus size_of(Output), both at preflight and reconciliation. Do not
add the embedded union's own inline subtotal again or reserve an extra header
only after the standalone buffers have been allocated. Counts, Cartesian check,
private buffer guards, association/source/index validation and in-place sorting
remain the existing path. Drop/refusal/retry behavior is unchanged.

Five new unit tests were written first. MSRV compilation fails because the
new private typed finish/charge functions do not yet exist. A cfg(test)-only
Enclosing type embeds the original union and four usize controls. It supplies
NO document/query retention or scoped API; its purpose is to exercise a real
larger layout without exporting the future owner before its tests/design land.

1. Every capacity/control component and an empty enclosing header one byte short
   refuse at Preflight before a panicking builder; a budget fitting only the
   old standalone inline is insufficient. The private finish is never called.
2. Integer-only inline overflow isolates the larger control add: the standalone
   charge is representable, while the enclosing charge is not. No allocation is
   attempted. This test runs in the existing native/i686 library job unchanged.
3. Each of three real CapacityOverflow allocation sites, and physical/association/
   index inconsistencies, restore exactly 7 and never reach the private finish.
4. Spare physical, assessment, index or all three capacities refuse at
   ActualCapacity, preserving the prior public owner's three pointers and all
   witnesses. Finish is still uncalled; after relief it runs exactly once and
   the entire enclosing charge is committed once. Explicit release is required.
5. Empty and nonempty success move all three original buffers and descriptor
   pointers intact, preserve control values and charge the independent actual
   enclosing inventory. No embedded-header double charge or early refund.

The complete existing union unit/integration and count/domain/gap tests remain
required regressions for the shared transaction. No new interpretation, public
API, source/record identity, usable effective N or report/coverage/pass result.
No registry activation, owner comparison/checkpoint change or L3 marker. Budget
proof remains managed capacities, not allocator/RSS. All INT-066 A rewriting
conditions and the other #204/#207 provenance/operand/record gates remain.


## Implementation and mutation evidence

charge_for<Output> uses the same checked three-buffer expression plus the
concrete output's inline size. The existing inventory wrapper still chooses
AdmittedCounterPropertyUnion. The private transaction's preflight and actual
charge both select Output; the public unscoped caller chooses the identity
constructor and retains its exact original type/layout. No lib.rs/export change.
The finish closure has no error return and is private; production currently
performs only the identity move. It runs after validation/sort and successful
actual-capacity commit. No public callback or caller-supplied charge is added.

All 18 compiled mutations were killed on Rust 1.85, then restored:

| Scope | Mutations killed |
| --- | --- |
| Transaction ordering (2) | builder before full reservation; finish before actual-capacity commit |
| Enclosing/header charge (5) | standalone preflight, standalone actual, standalone inline in shared helper, double inline, omitted inline |
| Reconciliation/commit (5) | actual physical/assessment/index len instead of capacity, commit planned, remove commit |
| Arithmetic/validation (3) | overflow fallback to zero, omit consistency validation, omit Cartesian guard |
| Buffer components (3) | physical, assessment or index charge omitted |

Runs used --no-fail-fast over lib tests (all old/new transaction tests), public
union retention and union count/domain/gap integration targets, so an early new
unit failure did not skip legacy targets. No survivor or compile failure is
counted as a kill. Native targeted tests print standalone inline 104 and enclosing
inline 136; the new tests are included automatically by the existing required
32-bit library job, without changing its name or workflow. No local 32-bit run
is claimed. Integer-only near-limit counts do not describe a real huge input.

Final validation: all 547 workspace tests pass on Rust 1.85.0. Clippy
(all targets/features) and rustdoc (all features, no dependencies) pass with
warnings denied. Fmt, diff and trace-freshness checks pass; 294 relative Markdown
links resolve. Public exports, registry/source/comparison/checkpoint artifacts,
Cargo files and workflows are unchanged. No interpretation/test marker was added;
the trace is byte-identical (28/487), rows inactive, scoped public binding next.

Follow-up: the [fresh scoped owner](2026-11-30-scoped-counter-union.md) now uses
this typed transaction with receiving-document validation and borrowed query
retention. It remains construction provenance, not a final report or record gate.
