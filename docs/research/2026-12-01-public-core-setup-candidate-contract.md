# First public core-backed setup candidate: API and allocator acceptance

Status: concrete surface independently APPROVED as #240 at `1b88221f`,
merged `32ee1baa`, after #239 merged `04b5de65`. The contract PR was
documentation only. Its [implementation](2026-12-01-public-core-setup-candidate-implementation.md)
is the **first public B1c/E3 candidate exposure** and cannot be accepted
without its committed integration-crate allocation counter. No new
interpretation, active registry row or record-eligibility authority is proposed.

Authority and dependencies:

- [Mapped candidate contract](2026-12-01-mapped-setup-candidate-contract.md),
  [atomic core-input preparation](2026-12-01-atomic-core-input-preparation-contract.md)
  and its [E3b implementation](2026-12-01-atomic-core-input-implementation.md):
  one original-source-bound, peak-admitted copy/map/receipt transaction.
- [ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md): setup copy A,
  separate core-pool/tmats budgets and zero retained core credits.
- [ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) and the
  [private summary implementation](2026-12-01-host-provenance-summary.md):
  bounded labelled accounting, complete transition witnesses, separate loss.
- [Counter usable-operand contract](2026-12-01-counter-usable-operand-contract.md):
  record/revision, rule, basis and effective-resolution producers remain separate.
- [Full 0.1 scope](../RELEASE-0.1.md): a candidate is one prerequisite, not the
  release, semantic parser or irigtime time-view acceptance.

## 1. One concrete owner, not a public generic engine

Propose `CoreSetupCandidate`, a public opaque owner around the existing private
host-summary mode. Keep Mode, MappedCandidate, pending captures, builders,
validated staging and supplied/core-only payload instantiations private. No
public from_parts, adoption, wrapping, Clone, Default, mutable sequence access
or external successful-receipt constructor. Existing standalone APIs remain.
The name identifies core-backed storage, not an authenticated assembled record.

Proposed operations, with final signatures checked against the implementation:

| Operation | Inputs and result |
| --- | --- |
| `admit` | Explicit channel and `&mut ManagedBudget`; fallible owner admission before publication. |
| `try_append_packet` | Actual `CorePacketSource`, original `SetupPacketObservation`, explicit `SetupJoinScope`, ledger; returns the original `SetupStreamEvent` or typed operational refusal. Internally uses E3b, not a standalone span-list admission. |
| `try_observe_packet` | Actual source, original observation and ledger; shared no-text path, original event returned. |
| `try_observe_without_packet_info` | Explicit source-less observation and ledger; no-text only, never an automatic fallback after packet, allocation or source-association failure. |
| `sequence` | Shared borrow of the existing `OwnedSetupSequence`; framing/range maps use the owned fragments without another full text copy. |
| `receipts` / `text_summaries` | Borrowed fused views over retained receipts/full witnesses and receipt-associated summaries; no result Vec. |
| `pending_summary` | Borrowed fixed summary before first successful text admission, so pre-start counts are inspectable without inventing a text receipt. |
| `managed_bytes` | Checked retained capacity charge including the concrete enclosing owner once; no refund on Drop, release and retry remain caller-explicit. |

Strict Some(header channel/type/sequence) and Some(info.offset) association
precedes preview even for OtherChannel or unretained events. CSDW/piece/text
checks remain exactly the reviewed E3b rules. Source-less observation explicitly
lacks PacketInfo and preserves that unavailability. Nothing fills missing
metadata or upgrades supplied FRMT/RCCVER/binding/phase evidence.

All current-packet evidence remains accessible to the caller through its actual
source before reuse. Returning an event does not retain every PacketInfo or
create a lossless per-packet archive. No export or callback/writer policy is
added. No method seals phases, signals EOF, selects a governing record, proves
Complete or yields an effective value/usable N.

## 2. Borrowed evidence views and bounded summary meaning

Expose concrete read-only view types, not the private Entry or payload enum.
Views borrow the candidate; live views exclude mutation through `&mut self`
and cannot outlive it. Moving an owned candidate has no persistent packet or
self-address identity requirement. Iteration allocates nothing and is fused.

A retained-receipt view exposes the original event, optional original scope,
before/after assembled text offsets and optional physical pair ordinal. Its
`packet_info` borrows the owned original PacketInfo clone when present; None
means an explicitly source-less event, not rejected checksum/trust evidence.
All current pinned PacketInfo fields remain available unchanged. No public
OwnedCoreEvidence constructor or independent unbudgeted snapshot is introduced.

A text-summary view exposes that receipt, its fixed counters, interval status
and original full transition witnesses. A witness exposes the original receipt,
owned packet evidence when available, pair count at capture and named booleans
for the three exact changed facets (first stop, first unavailable, same-channel
unavailable barrier). It does not fabricate separate occurrences for two facets
installed by one event. Keep merged source order, including empty text pairs.
An interval is closed only by the next successful text commit, not record/phase
closure; failed appends do not reset counts or close an interval.

Expose ordinary classes OtherChannel, UnknownChannel, PreStart, PostStop and
OtherUnchanged. The last is the direct accounting reading of the owner's
“everything else”, not a new joining or validity class. Each unretained
returned event increments exactly one ordinary counter. State-changing events
remain full witnesses; setup text remains a full text receipt. Possible-loss
classes stay independent: skipped-before-packet, unconfirmed size, unreadable
channel and unreadable sequence. Keep recovered byte amount and unavailable
sideband inspectable separately. Never add routing and loss as a packet total.

A counter view exposes checked `count() -> Option<u64>` and first/last original
origins. None count means overflow, never zero or saturated-as-exact. No
observations gives Some(0) with absent endpoints; a present origin with unknown
offset remains distinct from no origin and from Some(0) offset. Recovered-byte
overflow follows the same contract. Preserve the exact label
`receipt summary; not complete per-packet provenance`, including Debug.

The pending pre-start summary moves only at the first successful text commit.
Later summaries accumulate on the last text receipt. Fixed summary and witness
storage is prepaid in the concrete owner/entry sizes; setup processing pays.
No no-text operation allocates, grows a buffer or incurs a positive debit,
including first transitions at zero headroom. Every event still returns.

## 3. Accounting and operational errors remain one transaction

The concrete public wrapper's inline size must be included exactly once. If
implementation uses a one-field wrapper, prove its size equals the admitted
inner owner on native and i686; do not silently assume Rust layout equality.
If the wrapper adds controls, adjust enclosing admission/managed_bytes before
publication rather than publishing an undercharged inner owner first.

Text uses the existing single full-peak reservation before temporary input,
text/map and replacement-slot allocations. Check actual temporary capacity while
live; drop temporary owners before the single retained commit; retire only
replaced slot backing. Post-build pair, source, geometry and receiver checks
remain load-bearing. Refusal preserves all state, pending/attached summaries,
owned payloads, pointers/capacities and ledger. No buffered or automatic retry.
Core pool accounting remains a separate domain; no copied text is charged twice.

Propose `SetupCandidateAdmissionError`, preserving existing Data, Pair,
Allocation, BudgetExhausted (phase, limit, charged, requested, overflowed),
RetirementExceedsCharge and InconsistentBuild distinctions. Provide metadata-only
Display and Error chaining for wrapped causes. These are operational refusals,
not malformed text, EOF, cuts or semantic validity. Error conversion must not
allocate or filter a packet; no formatted owned String is needed.

## 4. HARD first-public allocator test in tests/

The implementation PR must commit an integration test using the public surface
and a counting GlobalAlloc wrapper in that **test crate**, never the library.
Keep library forbid(unsafe_code), runtime dependencies and public hooks
unchanged. Count alloc/realloc calls, not merely ledger or capacity changes.
Use scoped thread-local measurement for synchronous public calls so unrelated
parallel test threads cannot contaminate the count; initialize the counter
before enabling it and disable it before assertion/report formatting.

Identify initialization, reader construction/refill and setup-copy allocation
separately. Prepare real reader packets outside each measured candidate call; construct
CorePacketSource and build observations inside the measured region. Count all no-text calls, including first state transitions,
not only warmed-up post-stop repeats. The sustained run must cover:

- pre-start same/other/unknown-channel traffic;
- first unknown, hidden same-channel barrier, first stop and double-facet events,
  in feasible state order (a known stop prevents a later barrier transition);
- mixed post-stop and OtherChannel traffic, repeats and sequence wrap;
- repeated sequence 11 after a barrier from admitted 10, before stop at 12;
- packet-backed and explicit source-less observations, with original events,
  original evidence and all ordinary/possible-loss counts still inspectable.

Assert **zero alloc/realloc calls**, stable text-entry buffers, no ledger growth
and original returned event for all measured no-text calls, including at zero
headroom. Setup text allocations are expected, separately measured/reported;
never count a refusal as EOF or drop a returned event to satisfy the assertion.
Do not count only inspection or only events that produce no witness.

This is the public candidate gate. It does not certify whole-host Q9: dispatch,
pool/refill, event handling and bookkeeping require their own sustained
standalone/mounted host test once that host exists. Timed setup-copy measurement
also remains required by copy-plan step 4, with bytes and allocations reported
separately and no invented performance threshold.

## 5. Additional decisive acceptance cases and slice order

| Case | Required result |
| --- | --- |
| Real core source and release | Text, maps, all owned evidence and summaries survive packet clear and reader/pool drop; no retained core credits, including several candidates exceeding a small core pool. |
| Refusal and retry | Each full-peak component refuses before builders at insufficient headroom; actual-spare-capacity refusal preserves exact prior owner; explicit relief retry commits once. |
| Identity and geometry | Foreign equal-byte DATA/source, wrong per-piece split/count and wrong strict header/offset association refuse before publication. Keep private corruption-seam tests as well as public real-reader tests. |
| Lifetime and mutation | Compile-fail examples pin view lifetime and exclusive mutation; no public receipt/summary construction, mutable backing or adopted candidate bypass. |
| Summary exhaustiveness | Retain #239's independent cross-product and real-reader regression; public fixture checks exactly one ordinary increment per unretained returned event, original endpoints and separate loss. |
| Compatibility | Run old supplied/core/summary suites and new integration suites as separate unfiltered targets; pin both legacy layouts and concrete public inline accounting on both pointer widths. |

Review this concrete surface first. Then one implementation PR exposes the
owner/views/errors and includes the HARD allocator test; do not split exposure
from that test. Split private factoring first if necessary, keeping it private.
Actual projection producers, immutable record/revision/closure, parser migration,
registry activation/applied basis and effective counter resolution follow their
own reviewed contracts. The owner review export still gates row activation.
No first-public pass is a claim that tmats 0.1 is release-ready.


## Implementation-start API decisions (#240 review)

Coordinator decisions after #240 merged `32ee1baa`:

- Summary class enums, loss-evidence enums and SetupCandidateAdmissionError use
  `#[non_exhaustive]`; callers must retain a wildcard arm for future variants.
- `packet_info` exposes core's PacketInfo, so changing the exact core pin is a
  tmats public-API change, requiring compatibility review as well as re-auditing
  storage and source evidence. No dependency-pin change is made here.
- Fallible mutators are `try_append_packet`, `try_observe_packet` and
  `try_observe_without_packet_info`, consistent with existing try_ operations.
- The committed allocator region includes CorePacketSource::new, packet_facts
  and complete supplied observation construction. Actual reader/refill and
  setup-copy costs are measured separately, not hidden or certified as whole-host.

The implementation keeps this surface and allocator test in the same PR.
