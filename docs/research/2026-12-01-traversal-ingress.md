# R2a: private actual-reader traversal ingress

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Follows [#246's R2 contract](2026-12-01-phase-closure-evidence-contract.md),
APPROVED at `df31db44`, merged `1cf8f25f`. Exact-head CI 46618330719 passed
12/12; CodeQL 46618324767 passed 3/3. R2a implements only the private diagnostic
result adapter. No source-end evidence is consumed to classify or seal records.

## Concrete storage and source boundary

One fixed inline TraversalIngress holds caller recording/input labels, a checked
next packet ordinal, last observed logical position, last accepted packet end and Open/Refused/Terminal
state. It has no heap, packet owner, stable-address identity or reader lifetime.
This is an unadmitted private component: its eventual enclosing producer must
prepay the entire inline size before construction. No standalone debit, public
constructor, EOF token or complete host producer is added.

Each observation takes the actual caller-owned WholePacketReader by shared
borrow, its actual Result and current PacketBuf. It performs no I/O. It checks
logical position, packet extent/PacketInfo association and fresh R1a projection;
non-packet outcomes require an empty completed-packet slot. It does not accept
supplied position, header, packet observations or an EOF bool. The keys are
opaque labels; this interface cannot authenticate that a caller passed the
latest result or the same reader after a seek. Only the real host connector can
demonstrate that control flow. A new input/seek requires a fresh ingress scope;
no pointer/hash/offset equality is advertised as continuity authentication.

Successful packets increment the checked ordinal only after full projection.
A diagnostic association/projection/overflow refusal leaves every scalar
unchanged and buffers nothing. The caller must preserve the current input for
an explicit retry; it must not read ahead and pretend the refused input was
processed. The next ordinal must remain representable, so u64::MAX refuses
before any publication. Pause means no observation call, with no mutation or
manufactured EOF. No cancellation helper manufactures a source end.

For core's positioned H/B/target refusals, retain the actual copied header and
bounded error summary and require an explicit permit_retry before another
observation. This permits a host whole-packet retry; it performs no reader operation and
changes no core policy. The last accepted packet end is tracked separately
from the consumed header position, so a retried packet may begin before that
header position without admitting a previously accepted packet twice. DrainEvent
projection is outside R2a; no claim that a drain was processed or that omitted
packets preserve continuity is made. All other core errors are terminal. Keep the original
Error borrowed in the returned event for immediate host handling; the stored
summary is explicitly not a lossless error archive. It retains position,
Recovery, a cause class, NoCompletePacket's optional Tail, I/O kind or recovery
limit where applicable. Unknown error kinds stay labelled unsupported, never
clean EOF. Actual Tail fields and Recovery are copied without reconstruction.

Once terminal, only an empty fused None at the same logical position is
accepted; it returns the original terminal summary. A later None never replaces
an earlier tail, error or NoCompletePacket with clean exhaustion. A packet or a
changed terminal position refuses without altering the first cause.

## Acceptance and hand-off

Tests/design land before implementation. Real readers cover packets and local
ordinals, raw-only source bytes, clean exhaustion, all three tail kinds,
NoCompletePacket with/without tail, I/O failure followed by fused None, positioned
refusal and explicit whole-packet retry, and original source/recovery/error evidence.
Corruption seams cover equal-length foreign packet extent, nonempty packet on
non-packet results, position regression and ordinal exhaustion with atomic state.
These are private buffer/scalar checks, not an allocator count or host Q9 claim.
Existing public candidate allocator tests remain unchanged. No library unsafe
policy, dependency, workflow or public test hook changes.

R2b must include the signed INT-045 channel-use finding: a time packet on channel0
in 106-17+ gets the separate conformance finding; channel never reclassifies its
format. R5 must explicitly carry the G\SHA-on-sealed-text-alone exception:
only reviewed unambiguous verification keeps an otherwise Complete sealed
candidate Complete. Neither exception grants R2a trust, closure or governance.
Registry activation still waits on the owner's export. The actual traversal
connector, sourced representation/marker guard review, bounded phase engine and
whole-host allocator acceptance remain the next gates in #246's order.


## Implementation validation

Eight new real-reader/library tests pass. MSRV 1.85 workspace/all-features:
757 tests pass, including 204 library tests and 16 doctests; old and new targets
run without test-name filters. Nine compiled mutants were killed by separate
full-library runs (204 tests each): fused cause replaced with clean EOF;
ordinal not advanced; state not committed; duplicate-packet floor removed;
packet-end association removed; positioned-refusal gate removed; tail made
clean; NoCompletePacket tail dropped; I/O kind replaced. Original source was
restored before final validation. No integration mutation coverage is claimed.

Stable formatting, warning-denied Clippy/rustdoc, trace freshness, relative
links/anchors and whitespace checks pass. No allocation count or complete-host
Q9 measurement is claimed for this private component; public candidate gates
remain unchanged. No public export, dependency, manifest/lock, workflow or
registry artifact change. The library retains forbid(unsafe_code).


## #247 review delta: possible-loss recovery and diagnostic guards

The reviewer requested a test for a real Error carrying nonempty Recovery.
Junk prefixes of 1/7/40 bytes followed by an actual truncated packet now pin
start_offset/scanned_bytes, the original error reference, tail geometry,
summary.recovery == error.recovery == Some(recovery), and unchanged recovery
through fused calls. Unsynchronized EOF with 40 junk bytes also pins nonempty
recovery. No synthetic Recovery or Error is constructed.

A second real-reader fixture pins the optional misuse guards independently:
a stale Err at the same terminal position is not fused; a foreign error's
consumed position must agree; a supplied None cannot hide a refused header;
and a genuine header-only non-setup packet from another reader cannot hide a
refused header even when both consumed positions equal 24. Each refusal preserves
all ingress scalars. The packet is accepted against its actual reader as a
positive control. This does not replace the future real-connector proof.

All five reviewer mutants T19/T4/T10/T15/T22 were compiled and killed in
separate full-library runs (206 tests, no name filter). Production source was
restored; the delta changes only tests and this note. Initial-head CI
46620087740 was cancelled on macOS before runner assignment, with 11/12 jobs
passing; this is runner capacity, not an executable test failure. Green macOS
CI remains required before merge. No finer retained error-class policy is added.


## Independent review and R2b

#247 was independently APPROVED at `4848fd2d0288c071e7e61d41ec0aca4518f170de`,
merged `7cd63fe02385a44635412c70f2e49428f18b1d66`. Exact-head CI 46623137431
passed 12/12 including macOS; CodeQL 46623124836 passed 3/3. The reviewer
re-killed T19/T4/T10/T15/T22 in separate unfiltered target invocations; T13
remains equivalent under core's positioned-refusal invariant. No open items.
The optional finer error-class suggestion remains optional, not a new policy.

Next review the [R2b representation/marker guard contract](2026-12-01-representation-marker-guard-contract.md)
before deriving join operands or marker readings. The actual source/prefix
connector and phase consumption still remain independent gates.
