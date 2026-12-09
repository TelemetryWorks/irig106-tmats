# Lossless replay of frozen paged revisions

Status: ACCEPTED in #290, merged `901d9bb1` (APPROVE at `96d78131`).
The [private implementation record](2026-12-09-paged-lossless-replay.md)
tracks implementation evidence separately from this reviewed contract. This adapts
[the output requirements](2026-11-26-lossless-output-requirements.md) to the
actual [R3c handoff](2026-12-08-paged-immutable-revision-handoff-contract.md)
and [R4/R5 assessments](2026-12-08-paged-structural-assessments.md).
Those requirements establish identity and caller-owned I/O, but do not specify
the paged port, workspace, sink progress/error policy or concrete work proof.

## 1. Scope, authority and exact bytes

Implement only a **private replay port on an actual frozen R3c revision**.
#241, #256 and #282 public types/signatures/behavior stay unchanged. No public
writer API, standalone-document repair, CLI/file destination, packet writer,
semantic transformation, normalization, counter rewriting or stamping is added.
The legacy public `TmatsDocument::write_to` is not this port; its documented
unbounded `Interrupted` retry remains an open L3-WRT-007 release obligation.
This slice must not be reported as closing the entire 0.1 writing gate.

Authority is [ADR-0002](../adr/0002-lossless-ordered-attribute-store.md),
[ADR-0003](../adr/0003-owned-buffer-with-spans.md),
[ADR-0010](../adr/0010-library-performs-no-io.md), L1-WRT-001/002,
L2-WRT-001/003/004 and L3-WRT-001/004–011. Byte-faithful replay, including
malformed bytes, is an **owner/ADR guarantee**, not a claim of conformance.
RCC **106-24R1 Ch9 §9.4.1/9.4.2, p.9-2** supplies physical layout and
code/value framing ([PDF 8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=8)).
Ch9 Table 9-2, MESSAGE DIGEST/CHECKSUM, p.9-13, explains why byte changes affect
G\SHA; replay still **includes** that item and never invokes a hash exclusion.

For one selected logical owner, let **T** be its original admitted text buffers
concatenated in their original pair order, empty contributors included. Success
means the caller's sink accepted exactly T, once, in order. Preserve every byte:
case, CR/LF/lone CR, layout, NUL/high bytes, markers, duplicates, unknown items,
malformed regions and the raw unterminated suffix. Do not rebuild from frames,
keys, maps, interpreted fields, findings or rendered text.

T is the retained **setup text**, not the Chapter 10 input file. No CSDW,
primary/secondary header, filler, packet checksum, recovered junk, time packet,
summary, terminal label or invented missing bytes is emitted. This extraction
boundary is existing tmats policy derived from Ch11 §11.2.7.2 pp.11-50–51 and
§11.2.1.4 p.11-11 ([PDF 19](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19));
packet/recording reconstruction remains outside this slice.

## 2. Frozen source and private interface

A conceptual private `Revision::replay_to(&self, sink: &mut dyn Write,
workspace: &mut ReplayWorkspace) -> io::Result<()>` consumes the existing
forward cursor. Names/layout are implementation details, not new public items.
Only the producer's checked R3c accessor supplies the revision. An open owner,
raw byte slice, caller owner number, active slot, assessment or equal bytes
cannot construct it. Never create/freeze a revision as a replay side effect.

Bind by actual producer/owner plus the never-reused logical ID and a live
borrow. Producer mutation, move and destruction are excluded while borrowed;
slot reuse, root wrapping and retired membership cannot redirect the source.
Empty frozen owners remain distinct and emit zero bytes with zero sink calls.
No owner exists after a pretext terminal merely to supply an empty replay.

A seal or clean/non-clean real terminal supplies the existing freeze boundary;
none confers Complete/governing/validity. Cuts, ambiguity, unknown definitions,
unsupported interpretation, unavailable SHA/registry prerequisites and DATA
Failed/NotChecked cannot filter already retained bytes. A missing frozen source
cannot be replaced by guessed input. R4/R5 snapshots and their current ordinal,
S/Q/terminal reporting and every trust-C reading remain unchanged. Later
summary/link evidence may change after a borrow ends, but T stays identical.

[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) provenance
summaries, [ADR-0043](../adr/0043-recording-receipt-summary-recipient.md)
receipts/recipient accounting and [ADR-0044](../adr/0044-public-core-host-thread-safety-and-input-scope.md)
thread-safe one-input ownership remain unchanged: replay emits none
of those reports and mutates none of them. A future public replay API MUST
return or require the same revision's cut/partial qualification alongside the
result (L3-WRT-005), rather than exposing a bare Ok(()). The private mechanical
port does not promote bytes to usable operands.

Replay is explicit whole-source work. It never runs on dispatch, seal, terminal,
assessment borrow or a diagnostics/view operation. No byte flattening, second
text copy, map walk, framing rescan or another owner's history is needed.

## 3. Sink progress, errors and retries

Use the caller's `std::io::Write::write` contract
([MSRV 1.85 documentation](https://doc.rust-lang.org/1.85.0/std/io/trait.Write.html#tymethod.write)):
legal Ok(n) acknowledges that prefix, while Err acknowledges no bytes from that
call. The private adapter uses the following **engineering policy**, constrained
by L3-WRT-007/008; it is not an IRIG rule or a change to the legacy public writer.

| Sink result for a nonempty remaining slice | Replay action |
| --- | --- |
| Empty retained pair (not a sink result) | Skip it without any write call; an honest writer may return Ok(0) for an empty offer |
| Ok(n), 0 < n <= remaining length | Advance exactly n; offer only the remainder before moving to the next pair |
| Ok(0) | Return WriteZero; never spin or report success |
| Err(e), including Interrupted/WouldBlock | Return the same error immediately, retaining kind, OS code and custom cause; no automatic error retry |
| Ok(n) larger than the offered slice | Return InvalidData without indexing/panicking; do not claim a trustworthy prefix for that contract-violating call |
| All source chunks drained and acknowledged | Return Ok(()); do not call flush |

Do not use `write_all` as the progress loop: its Interrupted retry can be
unbounded. A writer that itself never returns, its own buffering/allocation and
wall-clock latency are outside the library's guarantee. No destination lookup,
standard stream, environment/network access, close, flush, durability or atomic
file-replacement promise is added.

On error or unwind, source, revision identity, assessments, workspace retention
and ledger are unchanged. Previously acknowledged sink bytes remain external
side effects and are **not rolled back**. An explicit later call starts at T[0];
it needs a fresh/reset destination if the caller wants one complete copy, not
an implicit append/resume of the failed prefix. No persistent output cursor or
source-specific cache survives a call. Caller-supplied error payloads are moved
back unchanged, not cloned/formatted or retained by the producer.

## 4. Memory A, D1, Q9 and Q22

Admit a separate finite private replay workspace against the aggregate budget
before its factories or any sink call. Include source/view, forward cursor,
sink/slice/progress, result/error and simultaneous admission controls; inventory
and pin the actual native/i686 layout in implementation. Borrowed text backing
is already charged: never debit it again or silently enlarge Host/Owner K.
One reservation, actual-peak reconciliation, one commit_replacing(retained, 0);
no fallback, nested debit, Drop refund or reservation between attempts. Admission
refusal/unwind leaves source/ledger and sink untouched. Emission has no ledger
borrow or allocation/growth and must not retain new error/backing allocations.
Arbitrary sink-owned buffers/error payloads remain caller resources, not a
certified whole-I/O memory bound. Built-in adapter errors use nonallocating
ErrorKind forms; propagate caller errors by value.

Let M be selected text bytes, p its pairs **including empty pairs**, L the fixed
radix bound and c the actual sink calls. Explicit replay's derived concrete
bound is C0 + Cb*M + Cp*p*(L+1) + Cw*c. For a legal returning sink, c <= M+1:
each successful nonempty call advances by at least one byte; any error stops.
With M=0, c=0. Count source byte/pair visits, radix work and sink calls separately;
visit the selected pair directory once. No receipt/frame/map/snapshot, other
owner, archive or total-Q term is allowed. This explicit M/p pass does not
relax incoming-only producer D1. Partial writes re-offer unaccepted tails;
the sum of offered lengths and arbitrary sink-internal work are not library
byte visits or bounded by M. Only acknowledged bytes may advance progress.

Q9: zero replay work on host deliveries, including first transitions and Q>A
floods. After workspace admission, measure the actual private adapter's whole
call with preallocated nonallocating sinks: zero alloc, alloc_zeroed and realloc,
success and error paths. Keep the existing public-host allocator gate unchanged.
Q22: no core block/credit, packet capture or coalesced copy. Replay retained text
after reader/buffer/pool drop, subject only to its live producer borrow.

## 5. Independent acceptance and must-fail probes

The exactness oracle is a **literal expected byte vector built from original
fixture text bodies before producer admission**, not replay output, a second
serializer/cursor, typed fields, a hash, length alone or an item multiset.
An independent sink records each acknowledged prefix and the call sequence.
Vary all short-source partitions/empty contributors and selected radix/page
boundaries; use real reader -> producer -> freeze -> revision -> replay.
Interleave owners, retire/reuse slots, change late evidence/assessment versions,
then compare each selected owner's own T. Include zero-byte owners, cuts,
malformed/non-ASCII/unsupported retained bytes and unchanged checksum spellings.

| Must-fail class | Independent decisive probe |
| --- | --- |
| Under-replay | Drop first/last byte/pair, suffix, empty-valued item, layout, NUL/high byte, duplicate, or G\SHA; literal vector and positions fail |
| Over-replay / transformation | Insert newline/separator/header/CSDW/filler, duplicate bytes, normalize case/newlines/numbers, rewrite counters/checksum, or serialize projected frames; full vector fails |
| Over-withholding / false authority | Refuse retained frozen cut/ambiguous/unsupported text because of assessment/trust/registry state, or mark successful replay Complete/verified/governing; bytes and unchanged evidence fail |
| Wrong source | Use another owner, reused slot or producer, stale cached cursor, or create an open revision; identity/borrow controls and distinct equal-length/empty owner cases fail |
| Short-write progress | Skip/duplicate a remainder, advance by offered rather than acknowledged length, or return early; all finite short-accept schedules give exactly T or its independently known failed prefix |
| Error suppression / loss | Swallow Err/WriteZero, rebuild/lose original error cause, retry Interrupted/WouldBlock, or loop on zero; bounded call counts, errors at every attempted boundary and exact cause checks fail |
| Over-writing / sink policy | Flush, select/open a destination, retry/resume after failure, or claim rollback; spy sink, explicit fresh-sink retry and immutable source/ledger checks fail |
| Work and memory | Restart/replay an old prefix, walk unrelated directories/history, flatten/copy/allocate after admission, double debit/refund, run on delivery, or retain core credits; isolated counters, allocator sensitivity and inventory fail |

Pin both sides: empty-source success has no write/flush call; a sink accepting
all bytes succeeds; one-byte/irregular short accepts succeed; zero/error before
any byte, within a chunk, between pairs and on the final attempted write fail
without truncated success. An error armed only AFTER full acceptance is never
polled: return success with no extra write/flush. Oversized return refuses
safely. A panic unwinds
without source/ledger mutation. Read-only queries before/after do not change T.
Measure fixed replay work beside long unrelated owner/receipt/frame/assessment
histories; use derived tight coefficients and a positive counter control.
Each valid mutant runs separately with nonzero test counts, bounded timeout,
source restoration and the actual killing scope reported. No copied/mocked
replay kernel or hidden public hook substitutes for the actual-source allocator
harness; test the real paged port in library tests too.

## 6. Owner questions (ADR-0033) and stop point

**None needed for this slice.** Exact replay and caller-owned I/O are already
owner/ADR decisions. The bounded private sink policy preserves errors and
requires caller retry rather than adding a repair, age limit, checksum trust or
semantic rule. It is proposed engineering behavior for review, not new owner
wording or wider approval. Any public exposure or change to the legacy public
writer requires its own compatibility review. Normalization, counter rewriting,
registry-dependent output, stamping and packet writing remain separate gates.

The contract stop point was satisfied by #290 approval and merge. Public
exposure and the legacy public writer remain separate review/release gates.
