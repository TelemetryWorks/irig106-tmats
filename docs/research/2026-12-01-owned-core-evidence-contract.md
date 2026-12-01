# Owned core evidence coupled to mapped candidate receipts

Status: independently APPROVED as #229 at 679a0748, merged 267786e5.
The E2 allocator-gate amendment was independently APPROVED as #230 at c72c9a35,
merged 5f02a124. Original baseline: #228 APPROVE 22f4b3f7, merged fce81160.
Storage/association contract; implementation remains separately reviewed.
The host-policy question below is answered by owner **provenance C**:
owner decision 2026-11-30 (owner local time); #229 concurrence and relay
2026-12-01 (UTC); time zones not otherwise confirmed. The conditional
concurrence came before the owner's answer. See
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md).
Historical pending-answer wording records the earlier hold; it does not reopen
the accepted decision or certify a summary implementation.
The [published-core source bridge](2026-12-01-core03-source-adapter.md) binds
current PacketBuf DATA and PacketInfo. The [B1b kernel](2026-12-01-coupled-candidate-kernel.md)
commits supplied join observations, mapped text and receipts together. Neither
retains the complete original core sideband after packet reuse. That is this
contract's gap, not a reason to infer record/revision eligibility.

Authority: [ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md),
[setup copy A](2026-11-29-setup-text-copy-plan.md), the
[#224 mapped-candidate contract](2026-12-01-mapped-setup-candidate-contract.md),
and signed INT-011/031/034/039/045/046/048/051/053. No new wire interpretation.
Exact crates.io core 0.3.0 and types 0.2.0 remain the integration baseline.
The [usable-operand construction order](2026-12-01-counter-usable-operand-contract.md)
still requires actual producers, not supplied booleans or authority labels.

## 1. What can be retained without a core credit

Re-inspected the published core 0.3.0 sources in the Cargo registry:

| Owned field | Published representation |
| --- | --- |
| PacketInfo.offset | u64 original frame offset |
| PacketInfo.header | Header, owning only the original [u8; 24] |
| PacketInfo.ranges | PacketRanges: three Range<u32> values plus DataChecksumState |
| PacketInfo.secondary_integrity | Option<SecondaryIntegrity>, four u16 readings |
| PacketInfo.recovered_bytes | u64, never silently converted to a cut |
| PacketInfo.admission | AdmissionEvidence: scalar edition/limits/flags and Authorization enum |

Sources: core `src/whole.rs`, `src/header.rs`, `src/integrity.rs` and
`src/admission.rs` in the exact downloaded 0.3.0 crate. PacketInfo derives Clone;
these fields have no Vec, String, Arc, lease, pool, packet owner or borrowed
payload. Header, ranges, secondary readings and admission retain their original
representations. Preserve the full PacketInfo using its clone implementation;
do not reconstruct a smaller replacement that forgets an evidence field.
PacketFacts is obtained from the retained info's existing method, not a second
stored header-facts copy. No PacketBuf or CorePacketSource is retained.

This audit is version-specific, not a promise that any future core clone is free
of nested allocations or credits. Re-audit representation, Clone and all charge
calculations before changing the pin. A future nested allocation requires a
reviewed deep-capacity/peak design before it can enter this owner.

PacketInfo has no recording identity, input ordinal or packet ordinal. Its byte
offset does not establish a session/revision, even if two packets differ there.
Existing SetupPacketOrigin's supplied host identifiers remain supplied evidence;
no numeric ID, equal bytes, digest or PacketBuf address becomes a persistent
record key. Addresses are usable only for temporary association checks while
the source is borrowed, never as exported block labels or persistent identity.

## 2. Private capture from the actual receiving source

First implement a private fixed-size evidence value containing the complete
owned PacketInfo. Its construction takes the actual CorePacketSource; no public
from_parts, caller PacketInfo, adoption, deserialization, Default or authority
constructor. The constructor is unadmitted and usable only beneath an already
reserved enclosing operation. It does not publish a standalone snapshot first.

Keep the actual borrowed PacketInfo reference through the private build seam.
Before publication require pointer identity with receiving_source.info(), then
check every known field of the owned clone against that same source: original
header bytes, offset, full ranges/checksum state, secondary readings, recovery
count and full admission evidence. PacketInfo itself lacks PartialEq; field-wise
comparison must not degrade to Debug equality. Copying equal scalars alone cannot
prove or disprove an unreported foreign source; the temporary source-bearing
builder seam checks the association it actually carries. This is construction
consistency, not packet authentication or a core trust override.

The successful retained value has no source lifetime or block credit. It must
survive clear/reuse/drop of the actual PacketBuf and reader. Debug prints bounded
metadata, never DATA/text or host labels. Capture is not conditional on integrity:
Absent, NotChecked, Verified, Mismatch, both failed secondary readings, reserved
secondary evidence and unconfirmed/explicit admission all remain inspectable.
INT-051 checksum failure alone never invents a cut or quarantines a packet.

## 3. Inline evidence belongs in the same receipt transaction

Extend the private mapped mechanism with an inline receipt payload appropriate
to the concrete path: both supplied and core-backed paths adopt the bounded
non-appending retention policy in section 4; the core-backed path adds a full
owned core info per retained receipt. The supplied path adds no core sideband.
A private parameterized receipt/owner is a possible
factoring, not a public generic extension point. Review the concrete factoring
before exposing B1c. Do not allocate a parallel history and commit it afterward,
wrap a published host candidate in a claimed core-backed proof, or accept an
independent list of snapshots as if it described the admitted bytes.

Each core receipt must be produced by the same operation as its event and any
mapped pair. Retain original supplied scope, before/after text extents and the
optional contributing pair ordinal; preserve unknown findings after damaged-A
recovery. Validate its complete association with the actual packet and pair,
including each retained no-text transition witness. An equal foreign core
source or swapped receipt cannot pass merely because length, header or final
state agrees.

Text-receipt slot size includes the evidence inline. Candidate enclosing size
includes all fixed state, all three inactive no-text witness slots (section 4)
and Vec headers once. Compute ONE additional reservation for
new payload/map heap, replacement pair slots and replacement enlarged text-receipt
slots while old slots remain live. Reconcile actual capacities, check the peak
before retiring only replaced old slot backing, then perform only infallible
moves/pushes/state installation. Existing spare text-receipt slots are already
paid; using the last spare slot allocates nothing. No-text witnesses use only
their prepaid fixed slots, never a growing receipt buffer. No separately charged
standalone snapshot inline is retired, because no standalone snapshot was published.
Post-build pair validation remains load-bearing, per #226/#227.

Any temporary span-reference list or source-piece descriptors used by the future
concrete entrypoint must also be included in the full simultaneous peak before
they allocate. #228's explicit standalone list admission is useful independently;
calling it and then charging a candidate is not the all-or-nothing aggregate
entrypoint. Design the count/build lifetimes and temporary-capacity retirement
before composing them. No uncharged intermediate Vec, automatic coalescing or
second text copy is permitted. This contract does not choose packet-to-map block
labels: core's DATA iterator exposes borrowed spans, not stable block identities.
Keep unavailable labels unavailable; do not invent labels from ordinal/address.

On any failure restore the previous candidate, all text/map/slot pointers and
capacities, receipts, join witnesses and ledger exactly. Release temporary core
borrows before returning; no hidden retry input, stop, EOF or disposition.
The caller still owns/reacquires refused input and explicitly retries after
relief. Hold the aggregate ledger lock across the whole operation. Drop does
not refund. Release the full final owner once; core's pool remains a separate
accounting domain. Allocator overhead stays excluded uncertainty, not RSS.

Known OtherChannel keeps the #224 behavior: return the original event without
mutating the candidate or allocating a redundant per-channel receipt. All other
unretained events likewise remain available to the host with their original
scope and core evidence. The host-history obligation and its unresolved storage
policy are explicit below; this is not permission to drop provenance.

## 4. Q9: bounded transition witnesses, no non-setup allocation

[ADR-0038 Q9](../adr/0038-owner-lookup-streaming-and-cli-policies.md) and
[L3-PERF-009](../L3-REQ.md) require zero per-packet
steady-state non-setup host allocation. This includes same-channel traffic:
channel 0 carries other Computer Generated formats as well as setup (see the
[edition source inventory](2026-11-23-channel-zero-edition-sources.md)).
OtherChannel's existing early return alone is insufficient.

The merged #227 private kernel currently retains every non-OtherChannel event
and grows its receipt buffer to the exact next count. Repeated same-channel
non-setup observations therefore allocate/move history indefinitely, even after
a sticky stop. Adding PacketInfo to those receipts would amplify the defect.
This is a storage-contract correction, not a new joining interpretation. **E2
must adjust the merged private kernel before B1c or E3 exposure.** Preserve the
reviewed event kinds, predicates, state changes, scope and refusal semantics;
do not preserve the unbounded history shape merely because #227 passed review.

The corrected candidate retains:

- One text receipt per Started/Joined contribution, alongside its actual pair.
  Setup text/metadata growth remains explicitly charged to setup processing.
- At most three no-text transition witnesses: the event that first installs
  first_stop, the event that first installs first_unavailable, and the event
  that first changes the same-channel unavailable barrier from false to true.
  If one event changes two facets, retain it once, with both facets identified.
  These three monotone facets each change at most once for this candidate.
- No candidate receipt for a no-text event whose preview leaves state unchanged:
  pre-start repeats, OtherChannel, post-stop repeats and later unknowns without
  a new facet transition return to the host without candidate allocation.

Reserve/charge all three fixed inline witness slots with the full initial
candidate owner, including full core sideband storage even while inactive.
Filling the first stop/unknown/barrier slot therefore needs no heap allocation
or ledger growth, including the first such non-setup transition after warm-up.
After that, arbitrary sustained non-setup traffic cannot exhaust the candidate
budget. Do not replace this with amortized Vec growth, an overflowing ring,
per-packet formatting, or bookkeeping that allocates on refill. Routing must
not allocate a fresh candidate/channel entry for every ordinary non-setup packet.

Original event, scope (Some for append, None for observe), before/after extent
and original core info stay in each retained witness. Keep the original stop
and unknown after recovery/wrap; the hidden unavailable-barrier transition must
not be missed just because first_unavailable was already set by another event.
Fixed witness ordering plus the actual contributing-pair count at capture must
preserve retained admission order, including empty text pairs; do not infer it
from optional packet IDs, byte extents or source offsets. Any failure before
publication leaves witness slots, state and prior owner/ledger unchanged.

E2's committed private-kernel oracle uses buffer/ledger snapshots and a
panicking heap-builder tripwire. Count every observation in a sustained run of
N same-channel non-setup packets after a known stop, with zero ledger growth,
fixed receipt capacity/pointers and unchanged sticky witnesses. Cover pre-start
repeats, OtherChannel, first transitions, interleaving and wraps. The barrier
must also be tested before a stop: after a known stop, #150's false-over-unknown
precedence prevents a new same-channel unavailable barrier. Retained setup text
and original map pointers remain intact throughout. Inventory/ledger equality
and a builder tripwire are not an alloc/realloc counter.

The kernel is pub(crate), reachable only by library unit tests, where the
library's forbid(unsafe_code) prevents a GlobalAlloc implementation. Tests in
`tests/` are separate integration crates and can use a counting allocator
without changing library policy, but cannot yet reach this private kernel.
E2 therefore commits the buffer/ledger/tripwire oracle; it adds no weaker safety
policy, hidden public test hook or new dev-dependency just for instrumentation.

**HARD gate at the first publicly reachable B1c/E3 slice:** add a committed
untimed alloc/realloc counter in a `tests/` integration crate, after separately
identified initialization/warm-up, and assert zero calls across all no-text
paths including first transitions and sustained traffic. No library safety-policy
change is required or authorized. Public reachability may not be accepted without
that test. Complete standalone/mounted Q9 host acceptance additionally includes
dispatch, event handling, pool/refill and bookkeeping, not just this kernel.

The #230 independent reviewer measured zero alloc/realloc calls over 976,603
no-text calls (576,600 randomized plus 400,003 sustained/transition calls) in a
disposable in-crate probe. That is supporting E2 evidence, not a committed test
or L3-PERF-009 acceptance claim. The committed counter gate above remains open.

### Host provenance: ADR-0033 owner question, answered

Original #229 question: whether INT-011's provenance obligation requires a
lossless per-event history or can use bounded labelled summary evidence without
per-packet allocation. The decision record's time bases are: owner decision
2026-11-30 (owner local time); #229 concurrence and relay 2026-12-01 (UTC);
time zones not otherwise confirmed. The conditional concurrence was sent
directly to the coordinator before the owner's answer, together with #229
delta APPROVE `679a0748`. It was input, not itself a decision, PR comment,
repository review or commit; there is no repository artifact for it. Do not
infer a day gap from the calendar labels. Under ADR-0033 the policy corresponds
to those conditions, including the future export boundary.
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) and the
[approval record](2026-12-01-owner-provenance-c.md) preserve options A/C, the
recommendation and the owner's answer verbatim, including uncertainty, followed
by the coordinator's explanation and the unchanged answer.

The accepted summary retains the three transition witnesses in full and
fixed-size labelled per-class counts (other channel, unknown channel,
pre-start/post-stop repeats), with first/last original byte offsets. These
attach to each setup text receipt and are paid for by setup processing. Label
it a summary, never complete per-packet provenance. Count and locate possible
loss separately: skipped bytes before a packet, unconfirmed size admission,
and unreadable channel or sequence fields never disappear into ordinary counts.
Every event still returns with original evidence before packet reuse.

The owner's option A, carried into C, says “For everything else it keeps
labelled counts and file-offset ranges.” Accordingly, ordinary accounting is
exhaustive for unretained returned events: after other-channel, unknown-channel,
pre-start and unchanged post-stop classes, a fixed labelled `OtherUnchanged`
counter covers any remaining state-unchanged no-text event. This is a direct
reading of “everything else”, not a new TMATS interpretation or joining verdict.
For example, repeated same-channel sequence 11 packets after an unknown-phase
barrier following admitted sequence 10 must be counted even before a stop.
Each unretained returned event increments exactly one ordinary counter, with
first/last original origins and the same checked-overflow/unavailable-count
behavior. Possible-loss counts remain a separate dimension; the three full
transition witnesses remain retained. All counters are fixed inline storage
paid for by setup processing, with no per-event allocation or ledger growth.

No lossless per-event exporter is built now. A future pre-initialised,
caller-supplied allocation-free writer requires separately approved opt-in with
its own accounting and scope; it is not the default. No unbounded Vec, deferred
formatting queue or archive exemption is selected. The fixed
storage/zero-per-packet-allocation implementation follows E3b review; its own
accounting, source/receipt association and Q9 tests remain required. First
public exposure still carries the HARD tests/-crate allocation counter and
whole-host Q9 includes dispatch, event handling, pool/refill and bookkeeping.
Returning events alone is not the implemented bounded summary.

## 5. Stages and independent oracles

| Stage | Required deliverable / test |
| --- | --- |
| E1 private capture | Full PacketInfo clone from actual CorePacketSource; all known fields compared independently. Both invalid secondary readings and every data-checksum disposition retained; no integrity filtering. Equal-bytes foreign source and a changed field refuse through the source-bearing seam. Output survives reader/packet drop, Send+Sync, bounded Debug, no core owners. No public unbudgeted retained snapshot. |
| E2 enclosing receipt storage | Adjust #227 to section 4 for both supplied/core paths; preserve event/state semantics, not unbounded history. Three prepaid no-text slots, text-only dynamic receipts, original scopes and retained order. Committed private-kernel buffer/ledger/tripwire oracle over N post-stop/pre-start events and first transitions; zero ledger growth. Untimed alloc/realloc counter is a HARD gate at first publicly reachable B1c/E3 in tests/ without changing lib forbid(unsafe_code), per section 4. One full enclosing charge; payload/map/each slot component independently needed before any builder. Last spare slot unchanged; mixed growth; actual spare capacities; old/new overlap; field/source/association corruption; allocation failure; native/i686 integer-only overflow; exact rollback and explicit retry. |
| E3 actual adapter entrypoint | Review source-piece geometry, original packet offsets, temporary-list peak and original observation projections before implementation. All fields must come from their real producers; no from_parts/projection mismatch or caller success receipt. Many retained core-backed candidates outlive a small core pool with zero retained credits. Complete standalone/mounted Q9 allocation tests include host history and bookkeeping; host summary policy is provenance C in section 4; implementation/Q9 acceptance remains separate. |

Each stage needs tests/design first, independent review and the full relevant
legacy suites as separate Cargo target invocations without positional name
filters. A private parameterized kernel must instantiate both supplied and core
paths in tests and actual code before claiming integration; unused generic
scaffolding is not an implemented adapter. Explicitly distinguish private-seam
mutants from production-reachable behavior.

## 6. Producer and release gates remain separate

No FRMT/RCCVER layout decoder, edition/profile selection or interpretation
binding is created here. Header channel/type/sequence and original CSDW bytes
are retained observations; the actual producer must establish their reviewed
projection and applicability before using them for joining. Do not fill the
missing producer with a caller "reviewed" string, a same_record flag or guessed
None/true values and claim the resulting path is qualified. Raise any missing
semantic composition under ADR-0033; source retention alone decides none.

This contract never seals a phase, chooses a governing copy or creates record/
revision identity. INT-034 completeness, INT-045 closure, INT-039/048 ambiguity,
INT-046/053 copy/QM distinctions and the labelled INT-031 exception remain
separate real-producer work. A cut, unknown origin, unconfirmed boundary or field
multiplicity cannot be cured by checksum, equal N, semicolon or retained core
metadata. It does not change the already reviewed INT-011/damaged-A join rules.

Counter rewriting remains out of scope under owner-approved INT-066 A: any
future recompute requires the uniquely identified, well-framed reviewed target,
established applicability/scope/complete members, contiguous distinct 1..k,
no compatible unassigned evidence and k accepted by the counter's cited range.
Never distinct count despite gaps, highest index, renumbering, insertion or
guessed opaque X/private counts. Unknown evidence, duplicate target, gaps or
out-of-range result refuse while preserving the original. Replacement of a
malformed old value is separate from validating the old counter.

All registry rows remain inactive pending the owner's exported 733-card
(731-row) comparison at HTML SHA-256
`f9cd00854b27a7e85352cf6c91de382b63786dca759f56a1946389bafc2cda2c`,
and the freshness, interpretation and executable-verification gates. No review
artifact/hash changes, new dependency, requirement marker, CI rename, release
or merge. Timed recording traversal and metadata/text allocation measurement
remain setup-copy-plan step 4; no threshold or allocation-count claim here.


## Validation boundary

Documentation only. Library/CLI source, manifests/lock, workflows and registry
artifacts are byte-unchanged from main fce81160. No build or mutation run is
claimed for this contract; no executable surface changed. Trace freshness and
whitespace checks pass; relative Markdown file links in changed files resolve.
The representation audit above is based on the published pinned crate,
not memory or a sibling checkout. Future implementation must run its own
behavior, accounting, lifetime and mutation oracles before acceptance.


The #229 review at 3ef69b67 requested this Q9 correction despite green CI
46563061549 (12/12) and CodeQL 46563056635 (3/3). The delta is docs only;
no bounded-witness or whole-host allocation implementation is claimed yet.
