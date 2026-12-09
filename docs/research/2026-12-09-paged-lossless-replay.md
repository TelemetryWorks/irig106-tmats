# Private lossless replay of frozen paged text

Implementation candidate for the [accepted #290 contract](2026-12-09-paged-lossless-replay-contract.md),
merged `901d9bb1`. Only the actual R3c frozen revision gains a recording replay
port. #241, #256 and #282 public items, behavior, Host/Owner controls and admission
charges are unchanged. No dependency or SHA/flex kernel is introduced.

## Exact bytes, identity and qualification

`Revision::replay_to` borrows the actual selected owner and uses its existing
forward cursor. The shared private `replay::emit` loop also accepts the sealed
synthetic Raw source for qualification; that does not construct a Revision.
It calls no checksum recipe, framing, map, receipt or assessment projection.

The output is original admitted TEXT in pair order. Literal expected vectors
exist before packet construction/admission, and include empty contributors,
empty values, duplicates, case, numeric spellings, lone CR/CRLF, NUL/high bytes,
unknown encoding markers, malformed regions, G\SHA and the unclosed suffix.
RCC 106-24R1 Ch9 §9.4.1/9.4.2 p.9-2 supplies layout/framing; preservation is
ADR-0002/0003 policy, not semantic conformance. The existing extraction policy
excludes CSDW, headers, filler and DATA checksum (Ch11 §11.2.7.2 pp.11-50–51;
§11.2.1.4 p.11-11). No missing or non-setup packet bytes are invented.

An open owner supplies no revision. Real-source borrow controls reject mutation,
move, escape and construction, and the replay result has no governing method.
Distinct equal-length and empty owners, foreign producers, late assessment
changes and reused active slots cannot redirect a revision. The source retains
no core credit; tests destroy reader/buffer/pool before replay.

Cuts, unsupported interpretation, DATA Failed/NotChecked and pending registry
or SHA prerequisites do not filter retained bytes. Tests compare the complete
producer snapshot, all rendered assessment state and ledger after errors and
unwind. [ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) summaries,
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md) recipient/receipts
and [ADR-0044](../adr/0044-public-core-host-thread-safety-and-input-scope.md)
thread-safe one-input ownership are unchanged. Replay success means only that the sink
accepted T. Any future public replay MUST return or require that revision's
cut/partial qualification with the result, never a bare Ok(()) (L3-WRT-005).

## Sink policy

Empty contributors are skipped WITHOUT a call to Write, including a completely
empty owner. For nonempty text, each legal short acceptance advances by exactly
n. Ok(0) gives WriteZero; oversized progress gives InvalidData before indexing.
Every Err, including Interrupted/WouldBlock, returns immediately by value.
The original custom cause pointer and OS error code are preserved. No flush,
write_all, destination lookup, file operation or completion probe is performed.

A sink-acknowledged prefix is external and not rolled back. A failed or unwound
call retains no cursor/progress; a new call with a fresh/reset sink starts at
T[0]. Error boundaries range from the first byte through pair seams and the last
attempted write. An error armed only after T is accepted is never polled.
Returning writers are assumed; sink buffering and sink time are caller resources.

## Memory A and work

A separate `Workspace` reserves all fixed controls before its factory, checks
the actual peak, then commits once with `commit_replacing(charge, 0)`. It holds
only the paid capacity scalar, no source-specific cache or ledger borrow.
The source backing is already charged, never charged again. There is no Drop
refund; the caller explicitly releases controls once finished. Admission refusal,
factory unwind and corrupt workspace refusal leave the ledger/sink unchanged.

| Simultaneously inventoried control | Native / i686 |
| --- | --- |
| Workspace | 8 / 4 |
| Frozen Revision (or synthetic Raw view) | 24 / 12 |
| Flight (source borrow, real cursor, sink and remaining slice) | 64 / 32 |
| Work counters | 32 / 16 |
| io::Result<()> | 8 / 8 |
| Admission result/error control | 32 / 16 |
| BudgetReservation | 24 / 12 |
| **Separate total paid capacity** | **192 / 100** |

Native and i686 totals are cfg-pinned by an independent size sum; no Host or
Owner size changes. The extra controls are separately paid only when replay is
requested, not silently added to every Host admission. Stack controls are
prepaid in the same managed-capacity sense as the reviewed producer controls;
this is neither allocator overhead nor an RSS promise.

For selected M bytes, p pairs INCLUDING empties, fixed radix bound L and c sink
calls: source raw work is exactly M+p; radix work is at most p*L; actual calls
are exactly the sink's counter. Thus the isolated measured subtotal is at most
M+p*(L+1)+c. Loop bookkeeping has a fixed coefficient per source item/call,
giving the contract's C0+Cb*M+Cp*p*(L+1)+Cw*c. With legal progress, c<=M+1;
M=0 implies c=0. Reoffered tail lengths and sink-internal work are not charged
as library byte scans. Tests pin selected one-pair work to raw/pages/calls
(5,2,4), unchanged beside another owner's 4 vs 4,096 receipts, and cross
16/17, 256/257 and 4,096/4,097 pair boundaries with empty contributors.

Q9: delivery helpers (including Q>A floods) assert no replay queries. A literal
three-query positive control makes removing the counter fail. Replay itself
allocates zero after admission. The `paged_replay` integration binary compiles
both the real kernel/ledger and the FULL normal producer, with a private probe
appended only in a temporary copy. The normal source still forbids unsafe;
the test global allocator lives in a separate temporary crate. No actual crate
export or hidden public hook is added. Measurement encloses the actual paged
adapter and cursor AFTER reader/buffer/pool destruction, at zero headroom,
on success, all short/error boundaries, Failed and NotChecked DATA, empty text,
WriteZero and oversized progress. Independent alloc/alloc_zeroed/realloc
positive controls include a realloc-only failure. Q22 uses zero retained core
credits throughout.

## Qualification and remaining gates

Library byte/progress tests, real-reader paged tests, actual-source compile
controls and two actual-source allocator tests are complementary. The legacy
public standalone `tests/replay.rs` is retained byte-for-byte. Mutation commands
are deliberately separate and **filtered** for library replay tests and the
paged_replay integration binary; doctests run in their own invocation. A run
has a 180-second process-group timeout and restores its source in finally.
The report records each killing scope; passing unrelated doctests are not
represented as a kill. No invalid compile is counted as a behavioral kill.

The [mutation runner](../../scripts/replay/mutation_probes.py) and its
[scope report](../../scripts/replay/evidence/report.json) record concrete
under/over replay, normalization/counter/checksum rewriting, wrong owner,
over-withholding, short progress, swallowed/rebuilt errors, retry/zero loops,
flush/post-completion calls, source/directory scans, allocations and ledger
faults. Compiler controls independently pin absence of source fabrication,
open revisions, mutable aliasing and successful-result authority.

Full workspace, Clippy, rustdoc surface comparison and CI evidence are required
at the submitted head. No claim is made that this private port closes all
writing: public qualification handoff, the legacy standalone writer's unbounded
Interrupted handling, normalization, counter rewriting, stamping and packet
writing remain separate gates. Remove the non-test dead-code allowance only
at the first reviewed production consumer.

### Original submission mutation evidence

All **48/48** valid mutants are killed. The separate nonzero baselines are
9 filtered library tests, 2 actual-source integration tests and 29 doctests.
Every mutant runs all three commands, even after its first kill; no timeout,
compile error or empty scope is counted. All doctests pass under these private
mutants, as expected for an unchanged public surface. Copy/alloc-only,
alloc_zeroed-only, realloc-only and original-cause defects die in the actual
allocator harness; open revisions, foreign/wrong owners and archive/frame/map/
receipt walks die in the actual paged library tests. Source restoration is
unconditional. Intermediate invalid-mutant/test-sink debugging runs are not
part of this accepted report; bounded test sinks now refuse runaway retries
promptly as well as the runner enforcing its per-command timeout.

### Original submission local checks

On rustc 1.100.1, the final full workspace run passed **1,084 tests**:
497 library, 553 library integration, 29 library doc and 5 CLI tests.
`cargo clippy --workspace --all-targets --all-features -- -D warnings`,
format, regenerated trace matrix and 604 relative links/anchors are clean.
The same-toolchain rustdoc-JSON graph is IDENTICAL to main `b33a8ec7`:
7,158 entries and 657 named paths, including signatures and synthetic trait
implementations. The normal library sources have no dependency/public changes;
Host/Owner fields and admission charges are untouched. i686's separate workspace
control pin is checked by the existing full-library CI job.

## Focused review

The #291 review at `edd31675` identified two missing negative controls; no
production defect was found. This delta changes only test fixtures and docs.

- `replay_oversized_progress_after_short_accept_refuses_without_indexing`
  offers literal ABCD, accepts A, then reports four bytes for remaining BCD.
  It requires InvalidData, exactly two calls, prefix A and one accepted byte,
  without indexing/panicking. Both normal-source allocator harnesses repeat
  this delayed-oversize case (including the real paged cursor).
- `paged_replay_structurally_ambiguous_owner_keeps_exact_bytes_and_assessment`
  uses a real same-channel sequence gap at a substantive semicolon
  (INT-034/048), asserts structural_split and the rendered Ambiguous status,
  and successfully replays the original bytes. It checks the complete snapshot,
  independent inventory, assessment and short accepts. Refusal fails at the
  result unwrap BEFORE any work-bound assertion.
- The library error test now derives exact call counts from the literal pair
  lengths 2/10/4 and each acknowledged prefix, catching even one automatic
  Interrupted retry without relying on the integration sink.

The [focused runner](../../scripts/replay/review_mutants.py) records separate
nonzero library/integration/doc runs and isolated single-test kills in the
[review report](../../scripts/replay/evidence/review-report.json). C05 uses a
temporary O(1) read of the actual History current slot: no formatting,
allocation, directory lookup or history scan can hide the missing behavioural
probe. Both that temporary accessor and the defect are restored byte-for-byte.
The original 48-mutant report remains historical submission evidence; production
is identical and none of its existing behavioural assertions is weakened.

Trace completion markers for L3-WRT-005 and L3-WRT-007 are deliberately withheld.
Their private-port probes remain, but public qualification handoff and the
legacy public writer's unbounded Interrupted handling are still open. Scope
notes in L3-REQ describe the retained markers without changing any normative
obligation. The regenerated L2-WRT-003 and L1-WRT-001 rows stay **Partially
Implemented**, consistent with RELEASE-0.1 and the accepted #290 boundary.

Focused verification: 11 filtered library replay tests, 2 actual-source
integration tests and 29 doc tests pass separately. M03 and M13 are killed in
library and integration; constant-time C05 is killed behaviourally by the new
Ambiguous test alone (10 passed / 1 failed). Each also has an isolated 0 passed /
1 failed library run naming its decisive probe. The final full workspace passes
**1,086 tests** (499 library, 553 integration, 29 doc, 5 CLI); all-target/all-feature
Clippy with warnings denied, format, links and regenerated trace checks pass.
No non-test Rust instruction, field, layout, admission charge or public item
changes from `edd31675`; its surface and public-output comparisons still apply.
