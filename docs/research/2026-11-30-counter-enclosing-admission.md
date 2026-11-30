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
