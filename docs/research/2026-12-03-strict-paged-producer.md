# Strict D1 slice: paged source, receipt, frame and recipient integration

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Status: private production implementation submitted for independent review,
from main 558e1c17 (#273). This completes the whole-path composition in the
[reviewed #271 contract](2026-12-03-strict-framed-append-integration-contract.md)
for a producer WITHOUT retirement. Acceptance still requires review/merge of
this implementation and its concrete counters. Retirement and the first public
host/whole-binary allocator gate remain separate, non-substitutable gates.

## One source/copy/join policy, two private storage adapters

`mapped::strict::Candidate` stores pairs and text receipts in `PagedSlots`, and
uses #273's `Frames` for terminated frames plus the cached open suffix. Each
pair owns exactly its original text copy and immutable original-source map;
there is no contiguous mirror, flat pair/receipt directory, aggregate map
rebuild, adoption path or second text assembler. Empty TEXT still contributes
one pair and one text receipt; a no-text reduction contributes neither.

The original `inputs::build_incoming` copy/map/capture builder is shared with
flat E3b. `mapped::kernel` factors the existing finite no-text witness and text
entry construction literally. Closed producer read/ready ports let the SAME
phase and ADR-0043 recipient engines consume either layout. Their only ready
implementations are the existing validated flat receipt and the actual borrowed
strict ready. No caller scalar, owner ID, Boolean or extensible mode establishes
membership, first SRCC, source identity or phase trust. The dynamic producer's
source-derived new-run seed and joining scope are also shared.

The established #256 flat public paths retain their structs, fields, checked
geometric growth, capacities, signatures, accounting and behaviour. `lib.rs`
and `mapped/public.rs` are byte-identical to main; #241 items are unchanged.
The strict adapter adds no public surface, dependency or unsafe code.

The 96 real-reader storage differentials compare event/state, each receipt,
owned PacketInfo payload, raw CSDW/text and every original map/fragment against
the flat adapter after EVERY append, including empty text and block seams.
The unchanged contiguous `FramedRegions` is the assembled-byte framing oracle.
Literal framing remains [INT-035](../INTERPRETATIONS.md#int-035), IRIG 106-24R1
Chapter 9 §9.4.2 p.9-2; marker handling remains
[INT-037](../INTERPRETATIONS.md#int-037). No semantic keyword/range is added.

## Actual source-bound producer and publication

`phase::paged::Producer` owns append-only paged owners, the reviewed
`ActiveIndex`, ONE prefix/P and ONE ADR-0043 recipient context. Logical owner
IDs and receipt ordinals are not reusable slots. Retirement is disabled:
`owners.len == index.next_owner == active_count <= A` is checked on every
attempt. All admitted owners are active, so iterating owners for returned
events has an admitted-A bound, not an archive term. No marker/unknown/ordinary
traffic creates routing controls or pages.

Routing uses the newest live owner on the ACTUAL header channel. An actual
joinable, unsealed continuation appends to that owner. Otherwise the shared
seed must establish FirstObserved, KnownStop or TimeSeal before activation.
Unknown membership or unavailable seed publishes nothing and leaves the same
pending delivery blocked. Explicit scope abandonment is the only non-resource
next action; resource refusal instead permits explicit relief/retry. There is
no automatic drain, guessed new record, caller-selected subset or fresh-prefix
reset after abandonment.

Append takes #272's safe split loan of the selected owner. The old owner store
is frozen while the current payload's actual fields are lent to the ready;
the fixed Rest directory resolves the other affected owners and an older
recipient in at most 2L+2 descriptors and one radix path. Read-only Rest lookup
is tested alongside mutable lookup at the actual split boundaries. No pointer
is dereferenced, no detached receiver snapshot is accepted and no ready points
into an owner it owns by value.

The incoming packet's original DATA spans are counted with checked subtraction
of FOUR logical CSDW bytes, then copied once by the shared builder. Pair,
receipt and frame pages are staged under the enclosing reservation. The ready
retains only the new owned pair, pending source proof, actual field loans,
pre-reserved pages and scalars. Both full validation and the reducer proof
check the actual receiver, old extent/counts, prospective extent and pending
core association before publication.

All affected old owners use prepaid plan slots. The shared phase reducer keeps
trust C/first-candidate/first-SRCC/first-follower rules unchanged. Role 31 requires
an actual new text receipt and a same-reviewed-binding Joined counterfactual;
negative/unavailable first resolution is retained. ADR-0043's ONE destination
hands off at EVERY committed text receipt, including Joined and empty text.
P transfers whole only to the first receipt. The incoming packet/loss belongs
to the NEW receipt; seals and refusals never close a summary. Unknown-channel
and OtherChannel classification use that single designated receipt, never a
broadcast to every owner. The shared #266 offline interval/origin/class/loss
oracle is driven through the real strict reader/ingress/producer on every trace
of length <=3 over the nine reviewed actions, including terminal, unknown,
pause and refused/retried text. Those traces force new owners via sequence +2;
Joined/empty same-owner receipts are separately pinned by directed tests.

## Full peak, retained ledger and failure atomicity

Initial admission prepays the COMPLETE named operation controls, including the
embedded incoming owner, strict ready, frame forest frontiers, split lease,
read/write recipient views, phase/input/capture plans and cleanup guards.
P=1, P witness slots=32, Q<=A (one inline recent relation per owner), page fanout=16.
These bounds do not survive hypothetical retirement automatically.

| Layout term (bytes) | Native 64-bit | i686 |
| --- | ---: | ---: |
| Producer (including incoming/P) | 46,200 | 32,776 |
| Owner | 28,992 | 20,748 |
| Strict payload | 8,304 | 6,156 |
| Strict ready | 12,400 | 4,212 |
| Strict plan | 1,312 | 888 |
| Aggregate activation ready | 29,592 | 16,308 |
| Split loan | 1,816 | 524 |
| Complete prepaid controls | 100,752 | 66,372 |

The native pins are executed locally. i686 sizes were obtained by compiling
the actual layouts for that target; CI executes the same numeric assertions
and prints them. They are not guessed from pointer width.

ONE full reservation precedes incoming-owner, input/copy and every page
factory. Planned peak includes pair/map/text heap, all new page backing and
live input temporaries; raw page headers are replaced ONCE by their prepaid
enclosing layouts. Actual peak is reconciled while all pages and inputs coexist.
Only after fresh source/frame validation do the input buffers die. EVERY
owner/phase/no-text plan, recipient destination/change, prefix, page receiver
and capture is validated before ONE `commit_replacing(retained, 0)`. This slice
retires no backing. Thereafter only infallible pre-reserved moves/indexed writes
publish payload, receipt, frames, phase, summary, owner/index and cursor.

Success ledger is exactly B + retained, never B + transient peak. Independent
physical inventories check every store's actual capacity/slack and original
pair heap; `managed_bytes` is reporting-only and never traversed by dispatch.
Root wrapping neither retires nor recharges old pages. Drop does not refund;
explicit release remains required after the last owner is gone.

Independent literal peak arithmetic at counts 0/1/15/16/255/256 refuses at
B+planned-1 with PANICKING factories, then succeeds at B+planned. Extra actual
input capacity is tested at the enclosing actual-peak check. Last-target
refusal and unwind leave both activation and append byte/pointer/control
snapshots unchanged, including scratch, P, summaries, relations and cursor,
then the SAME raw reader projection succeeds once. The real delivery-fence
test additionally checks no re-read/reprojection/double acceptance and no
reservation held between attempts. Retained text/maps/PacketInfo remain valid
after the reader and small core pool are dropped: zero retained core credits.

## Derived whole-path counters (not a 128x envelope)

All counters are in actual loops. Byte/source/map visits and radix visits have
separate test-only thread-local subtotals; the existing combined counter remains
their sum. Phase target/role/validation/capture/publication counters are separate.
No allocator count, timing threshold or amortized argument substitutes for them.

Let m be incoming TEXT bytes, D actual incoming DATA spans, d actual text/map
pieces, t new terminated frames, B explicit layout premises, A pre-event active
owners, L=ceil(usize::BITS/4)+1, T=1 for text append, N=1 for new-owner activation.
Each successful dispatch must independently satisfy:

- Byte/source/map visits <= `(8+N)m + 40D + 12d + 40(B+1) + 4A + 64`.
- Radix/frontier/header visits <= `(32L+48)(A+1) + T(112L+104+t(2L+8)) + N(60L+64)`.
- Phase operations <= `20(A+2)`.

The byte coefficient comes from incoming frame preflight (one pass), text copy
(one), generated frame scan (at most one), fresh descriptor/cache scan (one),
and original-vs-owned source equality (two byte visits, twice). New-owner pure
preflight adds one pass. DATA/piece coefficients cover the shared count/build/
shape/source validators, core prefix and mode association checks. Premise and
fixed terms cover repeated bounded conditional layout/profile reads and scalar
captures; inherited prefix roles are bounded by 32. No retained TEXT byte is
reachable by the frame scan and no old map is visited by admission.

For pages, two single-item pair/receipt stores cost at most 28L+24; the frame
forest and fresh staged lookup cost 84L+80+t(2L+8). Routing, split, inventory,
recipient lookup, target validation/publication and scratch cleanup contribute
at most 32L+48 per admitted owner/root. New-owner owner/index staging and empty
preflight contribute at most another 60L+64. These are sums of named loop/path
bounds, not one multiplier fitted to the largest observed total. They allow
constant defensive checks; they exclude every old-inventory term. The large
fully terminated packet also pins the byte-pass coefficient discriminately.

Five floods EACH perform 65,536 SUCCESSFUL appends: empty TEXT, `x`, `:`, `;`,
and `A:b;`. Every append checks all three inequalities. Old pair/text/map
addresses stay fixed, and actual pair/receipt counts include every empty text.
The one-packet case adds 16,385 terminated frames over an existing prefix,
crossing multiple radix root levels. The 65,536-event marker/ordinary/unknown
flood at zero headroom grows NO owner/pair/receipt/frame directory. Setup-typed
OtherChannel no-text preview is exercised explicitly alongside it (it is NOT
misreported as automatic dynamic routing: a new admissible setup channel would
activate a text owner). Actual original map/owner/index growth crosses 16->17
and 256->257. Equal incoming work after old open suffixes of 4 and 400,000 bytes
is asserted exactly equal. Oracle/report/inventory work stays outside counters.

### #273 defense and remaining gates

The redundant original/copy parallel scan and generated-cursor drain from
#273 (F7/F13) are REMOVED. Shared `validate_source` still proves original/copied
bytes and map association, the fresh scan checks full staged descriptors and
cache/count, and finish revalidates source/receiver before the enclosing commit.
The repeated fresh source validations are deliberate defense in depth within
the derived eight-pass bound; they do not replay a retained suffix.

Retirement is NOT enabled. Its actual free-first slot reuse, new logical owner
ID, stale-coordinate rejection, summary/late-evidence destinations and
archive-size-independent routing remain binding review/implementation gates.
After retirement Q may exceed A and this slice's equality must be replaced by
the separately reviewed recipient bound. The first public host API remains
additive unless separately reviewed before 0.1; #241 is untouched. That SAME
first public PR must include the tests/-crate whole-binary allocator gate
(alloc, alloc_zeroed AND realloc), real read/refill/projection/routing/closure
dispatch/return, zero-headroom transitions, mixed floods and paired setup/
teardown accounting. This private production counter evidence does not claim
that allocator acceptance or authorize public exposure.

## Mutation evidence

Each mutation was applied separately to real production code, compiled and run
with an individual `cargo test --lib <target>` invocation (one nonzero test per
run). All sources were restored afterwards. The five flood patterns share the
`strict_tiny_appends_have_a_per_append_bound_independent_of_all_old_inventories`
target; the extra-byte pass uses
`one_packet_installs_many_frame_roots_with_a_derived_byte_pass_bound`.

| Mutation | Result |
| --- | --- |
| Visit every retained original pair's text before apply | COUNTER killed |
| Replay old open-suffix bytes from retained pairs | COUNTER killed |
| Copy all old frame descriptors into a temporary prefix Vec | COUNTER killed |
| Exact-one pair-header rebuild: move old headers to len+1 Vec and restore pages | COUNTER killed |
| Exact-one receipt-header rebuild, same actual move loop | COUNTER killed |
| Revisit every old immutable source-map piece | COUNTER killed |
| Add one extra pass over the incoming copied text | COUNTER killed |

The exact-growth probes perform actual drain/push header moves; they do not
merely inject an invented work number. Restored page contents/pointers would
otherwise agree with the oracles. Each run failed a `raw=… bound=…` or
`pages=… bound=…` assertion, so this evidence is specifically about the claimed
whole-path work gate. It is not an unfiltered mutation-coverage percentage,
allocator proof, or acceptance of a public host.

## #274 focused review follow-up: other histories, routing and final ready

The delta adds tests and cfg(test)-only fault injection, without changing any
non-test instruction, field, layout, public item or accounting term.

- `two_owner_alternating_appends_stay_bounded_as_other_histories_grow` performs
  3,000 appends per owner, alternating channels 7/8. EVERY dispatch checks the
  same derived raw/page/phase bounds while the OTHER owner's receipt history
  grows. Both owners retain 3,000 pairs, receipts and frames; the final physical
  inventory equals the ledger.
- `activation_after_two_owners_long_histories_stays_bounded` grows 4,000
  receipts EACH on channels 7 and 8 before activating channel 9. The activation
  is measured under the unchanged A-dependent bound with BOTH long histories
  present. The final receipt counts are 4,000/4,000/1 and both old intervals are
  closed. Thus append and activation target loops are each tested against
  other-owner history walks, not only A=1 floods.
- `continuation_routes_to_the_newest_owner_on_the_same_channel` uses real
  sequence 0,2,3,4 on channel 7. Owner counts MUST be 1,2,2,2, receipt counts
  MUST be 1,3, and the newest owner's text must be `C:d;E:f;G:h;`. Exactly-once
  interval tiling alone would not detect the wrong owner assignment.
- `strict_final_ready_validation_refuses_extent_and_pending_tampering_before_commit`
  corrupts the privately staged prospective extent or removes its pending
  PacketInfo capture, on BOTH append and activation. Injection occurs AFTER
  phase/recipient ready-proof consumers and immediately BEFORE final aggregate
  validation. Earlier checks therefore cannot mask deletion of that final call
  or of its pending check. Each fault is refused twice with InconsistentBuild,
  identical full receiver/page/payload/summary/P/relation/scratch/cursor snapshot
  and ledger. This is now driven through the real `DeliveryScope::Pending`:
  the SAME live guard retains its original Result, PacketInfo pointer and
  projected ordinal through every refusal, permits budget-limit relief between
  attempts (no retained reservation/ledger borrow), succeeds once and rejects
  double acceptance with AlreadyAccepted. No read/reprojection occurs on retry.
  No published receiver or actual core source is modified by the seam; it is
  unavailable in non-test builds.

The strict adapter's always-empty `pending` field is retained in this test-only
follow-up to preserve the reviewed layout/charge; actual P inheritance comes
ONLY from the producer's ADR-0043 context. The strict Proof identity comparison
is a redundant defence under the actual typed ready/view loan, not separately
claimed load-bearing. Final aggregate extent/pages/pending validation is now
independently exercised by the staged-corruption seam. No retirement/reuse,
public host, trust decision or whole-binary allocator acceptance is introduced.

Initial focused mutation reruns at 4c3de03c (before the coordinator-relay
refinement above): SIX separate, unfiltered `cargo test --lib` invocations,
389 tests each. Each run had 388 passes and one failure in its new test:

| Reviewer mutant | New-test result |
| --- | --- |
| P1: other-owner receipt history walk in append target loop | COUNTER killed, pages 3,827 > 3,826 |
| P5: other-owner receipt history walk in activation target loop | COUNTER killed, pages 16,575 > 4,318 |
| A11: oldest rather than newest same-channel owner | Owner/receipt assignment killed |
| A5: omit final append ready validation | Extent-tamper refusal assertion killed |
| A5b: omit final activation ready validation | Extent-tamper refusal assertion killed |
| A6b: omit final ready pending-capture check | Pending-tamper refusal assertion killed |

All mutated sources were restored. This focused delta does not claim a rerun
of every earlier mutant or public-route mutation coverage.

### Coordinator relay refinement and separate test targets

The stronger two-long-owner activation and actual Pending-guard tests follow
the coordinator's delayed relay. This follow-up changes only the private test
file and documentation; the existing cfg(test)-only R3 hook is unchanged.
Every requested mutant is recompiled independently and run with THREE separate
Cargo invocations: unfiltered --lib; explicit integration targets
public_setup_candidate/setup_stream/setup_sequence/admitted_setup_frames/
owned_setup/sequence_framing; and --doc. The integration targets and doctests
exercise existing public routes, so their passing with a strict-only mutant
is expected and does not establish strict-route mutation coverage. All sources
are restored before repeating BASE targets separately.

The reviewer subsequently APPROVED #274 at 4c3de03c. The coordinator-relay
refinement is saved separately so that approved head is not moved. On the
refined tests, six independent runs each kill their mutant in the unfiltered
389-test library suite (388 pass, one fails); EACH mutant separately passes the
41 explicit integration tests and 16 doctests. P1 fails at pages 3,827/3,826;
P5 with BOTH 4,000-receipt histories fails at 32,607/4,910. After restoration,
separate BASE runs pass 389 library tests, 41 integration tests and 16 doctests.
