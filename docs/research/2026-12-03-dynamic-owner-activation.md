# R2d-c2: source-bound dynamic paged-owner activation

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Implementation for review under [#268's activation contract](2026-12-03-dynamic-owner-activation-contract.md),
merged 7a1b3371, and [#269's shared E3b preparation](2026-12-03-activation-text-preparation.md),
merged 6d97badc. This is private NEW-run activation, not a public host, complete
record producer or strict framed whole-append acceptance. No public export,
manifest, dependency, unsafe policy, registry or requirement ID changes.

## Authority and source factory

The signed [INT-011](../INTERPRETATIONS.md#int-011) kernel still determines
per-channel joining; [INT-045](../INTERPRETATIONS.md#int-045) determines initial
and guarded update time boundaries. [ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md),
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md),
[ADR-0042](../adr/0042-phase-trust-c.md) and
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md) remain unchanged.
There is no new trust, completeness, governing, source-partition or field rule.

`phase::dynamic::Producer` owns one recipient/P context, an append-only paged
owner store, the reviewed ActiveIndex and accepted cursor. `Seed::derive` is
private and consumes the actual R2a projection plus fresh R1b/R2b readings and
the PRE-current prefix snapshot. It scans ONLY the admitted live index to find
the latest contribution on the actual header channel. It distinguishes:

- first observed contribution, with no existing channel owner;
- a known stop from the actual join preview, retaining the old logical owner
  and its first-stop event;
- an actual retained time seal, retaining its owner and whole-packet boundary.

SRCC=1, equality, labels and supplied owner IDs do not create an owner. A
joinable existing run returns `ExistingAppendUnavailable`: its growing-append
integration is deliberately still gated. Unresolved joining with no known
stop returns `UnavailableMembership`, without publication. Legacy undefined
FRMT/version operands remain unavailable, never false/zero.

Before the prefix's first recognised time candidate, a new initial target
inherits that prefix's actual findings/source coordinates. After a supported
first candidate it is an update target; it inherits no positive initial
eligibility. An untrusted first candidate cannot be skipped to select Update.
An existing, unsealed initial run past its first candidate has no new-phase
proof here and returns `UnavailableSeed`. Missing-start and prefix findings
remain inspectable through `prefix_state`/`prefix_packet_info`; retaining an
update does not erase those findings or approve an initial description.
First SRCC is produced ONLY by the new E3b Started/ordinal-0/before-0 receipt.

These are source construction boundaries, not repair or quarantine decisions.
No candidate is Complete, governing or usable merely because it was admitted.

## N1: concrete finite inventory and cost

| Quantity | Actual implementation |
| --- | --- |
| A | `maximum`, admitted logical owner/membership ceiling; page slack never increases it |
| P | **1** context prefix State, with **32** fixed first-occurrence source slots |
| Q | At most **A**, **1** recent-seal obligation per live owner, inline in its State |
| Routing | Live-index walk and direct logical-owner lookup; both radix stores have fanout **16** and L = `usize::BITS / 4 + 1` |
| Recipient | **1** context destination/pending summary and checked generation |
| Incoming slot | **1**, embedded and prepaid, containing an optional empty candidate and a separate optional phase preview |
| Operation slots | **1** activation ready, text plan/final-ready capacity, source seed, staging/incoming guards, source-input enum, observe-ready and storage plans, all prepaid explicitly |

There is no separate channel-map allocation or per-packet routing buffer. This
slice enables NO semantic retirement: every admitted owner remains on the
live obligation index, so active_count == owner_count <= A. Inventory validation
refuses an incomplete index; it cannot silently forget a removed owner's
summary or continuity obligation. A full index refuses operationally before
factories. It does not evict evidence, compact or fall back to exact slot growth.
Reusing membership after semantic removal remains a later integration gate;
#264/#269's storage-only reuse proofs do not authorise such removal here.

Owner slots include the full candidate, 32-role phase, pending relation, one
plan scratch, returned event and source-derived cause. Sealed owners keep their
full slot/charge. P-source coordinates point into the immutable first-occurrence
prefix inventory, not into a local ready or another owner's eligibility.

`numeric_inventory_is_fixed_and_prepaid` pins P=1, 32 prefix slots, Q/A=1 and
fanout=16, checks the complete named operation-control inventory independently,
and prints the REAL root/incoming/ready/owner byte sizes on native and i686 CI.
No i686 cost is inferred from native layout. Per-owner/page spare capacity is
included at its actual capacity, not its length or requested minimum.
Borrowed layout-premise/session-label backing stays caller-owned as before;
a complete host must account its own configuration backing too.

The immutable context has B layout premises. Its counted selection work is a
fixed admission-time contribution: use the conservative coefficient
64*(B+1) in the bound m + d + (A + P + Q + 1)*L. Checked admission arithmetic
refuses an unrepresentable bound before construction. B never grows because
of a packet/channel. Counters run in the actual input, radix, routing, install,
publication and cleanup loops; reporting/oracle inventory scans are outside
the counted operation. Core's I/O/checksum internals are not certified by these
producer counters. Strict framed D1 and the whole-host gate remain separate.

## Stable slots and one transaction

The incoming slot belongs to the producer and stays exclusively borrowed until
publication. Its empty candidate is constructed only AFTER the full reservation;
its separate phase preview inherits P without publishing phase/text into the
candidate. The preview's temporary receiver-bound plan is consumed before that
State moves into the completed owner. E3b's ready exclusively borrows the actual
incoming mapped receiver. No returned by-value owner contains pointers into
itself, and no stabilising Box is allocated.

For each activation:

1. Validate the actual source/cursor, complete live inventory, recipient and
   source-derived seed; require owner_store.len == active_index.next_owner.
2. Count owner/index page backing and first text/map/pair/receipt/input backing;
   reserve the complete simultaneous peak ONCE, before any factory/capture/copy.
3. Prepare both paged stores and shared E3b text under that token. Stage P,
   recipient and EVERY old phase/join/recent-seal target in prepaid scratch.
4. Validate source, prefix/seed, pending capture, incoming phase, every old target,
   recipient, roots/counts/links and future coordinates. A final-target failure
   or unwind clears all scratch and the private incoming slot.
5. Check the COMBINED actual peak while input/page buffers coexist, including
   each independent spare capacity. ActivationReady already prepays the embedded
   TemporaryInputs header: the aggregate path counts its BUFFER capacities only.
   The standalone E3b wrapper keeps its original full temporary-header charge.
6. `finish()` revalidates receiver/pending and drops temporary input buffers.
   Commit retained additions once with `commit_replacing(retained, 0)`.
7. Apply text to the stable candidate and phase to the stable preview, consume
   all their receiver-bound plans, move the completed owner into its page,
   publish recipient/P/old evidence, link membership and advance acceptance.
   Only prevalidated indexed writes, scalar copies and moves remain.

Raw page/index ready headers are replaced once by their actual enclosing ready
layout. Incoming/P controls are embedded in the root, not debited twice. Root
wraps retire no old pages. Success is EXACTLY B_old + actual retained additions,
including page slack, without dropped temporary residue. Drop refunds nothing.

Z8 was pinned in the first commit BEFORE activation used finish: tampering its
receiver or pending capture must refuse on the aggregate path without a later
standalone commit wrapper. The cfg(test) seams are absent from normal builds.

## Recipient, P and role 31

The configured and paged producers share the SAME recipient/counter engine via
a private checked owner resolver. Every successful new text receipt inherits P
only if it is the first context destination; its own packet/loss goes to that
NEW receipt. The previous destination closes only on this successful commit.
Other/unknown-channel observations use that ONE destination, not phase fan-out.
A seal, pause, refusal or terminal never hands off/closes a receipt summary.

All affected recent seals receive the actual incoming ready link. Role 31 still
requires the FIRST readable same-channel follower, the same reviewed binding
and a Joined counterfactual comparison. A negative/unavailable first resolution
is retained and never searched past. Unknown-channel evidence preserves
uncertainty; a terminal closes the relation with its actual cause. Prefix and
terminal/unavailable reducers are shared with the configured bank, not a second
policy engine. No backward text join or age-based expiry is introduced.

## Delivery coupling and N2

The existing private delivery fence now has TWO sealed endpoint implementations:
the configured Bank and this producer. Existing Bank calls keep their old
behaviour. `Pending::try_dispatch` supplies the SAME original ingress projection;
it does not accept an owner ID, phase Kind, caller target set or trust flag.
Only a successful reduction reopens reading. An attempted indexed append to the
dynamic endpoint is refused, never interpreted as authority to create an owner.

Resource refusal keeps the same guard/ordinal for explicit relief/retry, holding
no reservation between attempts. Missing membership/seed/inventory and the
unimplemented existing-run append boundary publish nothing. For those private
construction boundaries the only supported onward action is explicit scope
abandonment: no acknowledge, skip, drain, EOF inference or fresh read. Full
unavailable-membership retention still needs review under ADR-0033.

A dynamic producer binds to one delivery scope, AFTER that scope's control
admission commits. It cannot be attached to a fresh ingress after abandonment,
which would otherwise reset the ingress cursor and hide the skipped prefix.
The producer may move for reporting after its scope ends; its logical source
links survive. A new context/session assertion requires a new producer, not
label equality or resetting this root. This is a private protocol fence, not
an authenticated discovery of session/source identity.

## Evidence and open gates

- Real-source activation through 257 owners crosses 16→17 and 256→257, including
  empty text, sequence wrap, recovery and multi-span text. Ordered membership is
  compared with #263/#264's independent model; independent page-boundary/source
  arithmetic pins the full planned peak before PANICKING factories.
- Independent owner/index leaf/branch/input/pair/receipt slack refuses with exact
  root, index, source, P, summary, phase, incoming, scratch and ledger rollback.
  Last-target refusal/unwind then retries the SAME projection once.
- Real read→project→dispatch→events/return exercises the delivery fence, zero-
  headroom transitions and both text/no-text refusal (overdraw confined to
  budget's cfg(test) module). Abandonment blocks reads and fresh attachment.
- All traces of length <=3 over the nine #267 actions use real reader frames,
  the explicit source-less seam and actual terminal results. Accepted prefixes
  are compared with the SAME offline interval/origin/class/loss oracle as #267;
  unavailable construction stops the trace explicitly, without a later read.
- Directed checks cover P inheritance, StreamOptIn-prefix veto, legacy operands,
  genuine/unknown-binding followers, root moves, source survival after pool drop,
  full logical capacity, terminal-before-text and no Drop refund.
- Per-append radix/input work is bounded; comparing old text lengths 4 and 400,000
  gives identical current-append work. Sustained no-text traffic grows no backing
  or ledger at zero headroom. These are producer component gates, not a whole-
  host allocator or strict framed D1 claim.

Existing-owner append with paged pair/receipt/frame storage and cached scanning,
source-derived retirement/archive exclusion/reused-membership integration,
complete unavailable-membership retention, public host API review and the SAME
first-public-PR tests/-crate whole-binary alloc/realloc gate remain hard. R3c/R4/R5,
registry-owner export and the rest of 0.1 acceptance remain separate. #241's
public candidate/error/views, PacketInfo pin coupling and semver commitments
are unchanged.

## Validation record

Local 64-bit layout measurement (not a 32-bit inference): root 55,832 B,
embedded incoming slot 38,624 B, ActivationReady 18,320 B, ObserveReady
10,640 B, owner slot 28,816 B, total prepaid controls 87,896 B. The incoming
slot is already inside the root. The control total additionally includes the
named operation capacities above, not a second incoming/root debit. Each
native/i686 run recomputes and independently checks its real type sizes and
prints them in `numeric_inventory_is_fixed_and_prepaid`.

Local MSRV workspace/all-features run: **896 passing**, including **342 library
and 16 doctests**. Strict all-target workspace clippy, rustdoc, formatting,
trace-matrix and relative-link checks pass. The original #241 public candidate
allocator tests are included; their gate is still candidate-only.

Thirteen compiled production mutants were run separately against nonzero
baselines (the aggregate Z8 test: 1; dynamic tests including the budget-local
no-text fixture: 13). All were killed:

1. Skip finish's receiver/pending validation (Z8).
2. Omit owner page backing from the planned aggregate peak.
3. Omit index page backing from that peak.
4. Ignore other staged backing in the combined actual check.
5. Ignore temporary input capacity in that check.
6. Commit a dropped temporary control as retained.
7. Omit the prepaid ActivationReady control.
8. Lose the recipient handoff.
9. Advance acceptance before reservation/publication.
10. Leave scratch installed on refusal/unwind.
11. Point inherited sources at the wrong prefix slot.
12. Lose the inherited prefix role mask.
13. Reopen reading after refused dynamic dispatch.

These are targeted production-mutation results. No full integration mutation
coverage, public-host allocator acceptance or strict framed D1 acceptance is
claimed. The source files were restored before the clean full-suite run.

## #270 review delta: first-candidate and newest-owner routing

Tests only; executable production code and #241's public surface are unchanged.

`routing_untrusted_first_candidate_blocks_new_channel_activation` supplies a
recognised, revision/geometry-supported first time marker whose DATA checksum
fails, optionally followed by a genuinely supported marker. With NO owners on
any channel, a subsequent setup on channel 7 must return UnavailableSeed with
an exact producer/ledger snapshot and no Update owner. Thus the existing-owner
unsealed-initial guard cannot mask the first-candidate guard (R1/W4).

`routing_newest_owner_controls_continuations_and_known_stop_evidence` first
seals owner 0, then admits unsealed owner 1 on the same channel. Separate real
streams test a +1 continuation (ExistingAppendUnavailable, no publication) and
a +2 stop (new owner 2, KnownStop naming owner 1). The latter pins owner 1's
NotJoinable stop event, qualified scope, original source and returned event,
while owner 0's retained phase/text/witness/summary evidence stays unchanged.
Its current-event return slot is intentionally excluded from that retained-
evidence comparison. This covers R2/W12 and N3/W13; no refused packet is skipped
to obtain the other scenario.

Delta validation: the new tests kill W4 (untrusted prefix skipped to Update),
W12 (oldest rather than newest channel owner) and W13 (routed owner treated as
an intervener). Each compiled mutant was run separately against its focused
new test with a nonzero baseline; production files were restored afterwards.
The clean full MSRV workspace suite passes 898 tests (344 library, 16 doctests),
with strict clippy, rustdoc, format, trace and relative-link checks passing.
No production mutation or public-surface change is part of this delta.

## Remaining integration after merge

#270 merged 6a722370 after APPROVE at e74b269b. The next
[concrete strict framed contract](2026-12-03-strict-framed-append-integration-contract.md)
reviews shared storage/source ports, batch staging and a disjoint current-owner
lease before enabling existing Joined append. Retirement/archive exclusion and
its ACTUAL slot-reuse re-pin remain separate source-routing review; public host
API exposure must include the whole-host counting allocator in the same PR.
