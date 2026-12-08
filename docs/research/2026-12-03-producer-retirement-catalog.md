# Producer-backed retirement catalog: first integration boundary

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Status: private implementation submitted for review after #277, based on main
`7219c42d1fc173699c01e3e0b9044af8aa7b7806`. This is the first of two
producer-integration reviews under the accepted
[retirement contract](2026-12-03-strict-paged-retirement-contract.md).
**Membership removal is disabled.** All owners remain phase-active, and the
existing event and join-facet reporting scope is unchanged. This PR does not
close the retirement gate or expose a public host.

## Boundary and source authority

The actual strict producer now owns the reviewed radix-u16 locator and queues.
Each retained Owner embeds its Links; there is no duplicate owner/evidence
store. Setup routing reads the newest logical owner from the locator, checks
its actual header channel, and uses the existing source-derived run preview.
A caller supplies no owner ID, seal, arm list, force-new flag or binding Boolean.

Every accepted readable packet resolves the catalog's pre-existing pending
links on that header channel. An unknown observation marks only fresh links;
a real terminal closes all pending links. Newly sealed owners are armed from
the actual staged phase plans, with freshness derived from the post-marker
JoinState. The changed run is selected BEFORE arming: a marker cannot resolve
its own new links. Negative and unavailable resolutions still use the shared
phase reducer; catalog bookkeeping supplies no new trust or role-31 policy.

The original non-retiring phase loops still visit all admitted active owners.
Their source-bound phase/recipient publication is deliberately preserved for
this review. Using selected Q alone for archived owners, removing active
memberships and applying the reviewed reporting cutoff come in the next slice.
No claim of archive-size-independent producer dispatch is made at this boundary.

## One composed publication and safe split

Append uses the existing safe PagedSlots split: current Owner Links plus Rest
implement the same closed store interface. The selected run is bound to the
ORIGINAL owner-store identity, not the address of the temporary split adapter.
All selected IDs are accessed through those disjoint loans. The adapter holds
no payload copy, self-reference, raw dereference or borrowed core credit.

Activation reserves owner/index/text/input AND missing locator backing before
any factory. Locator Prepared lives in the prepaid enclosing ready; its actual
capacity joins the text peak while the text inputs and all page buffers are
live. After all phase/source/recipient checks, the composed transaction seals
its changed run and optional newest-owner install. The one enclosing
`commit_replacing(retained, 0)` precedes only infallible publication.

No-text processing stages source-derived arms in the SAME composed transaction
as the pre-existing changed run. Final validation precedes the enclosing
zero-byte commit. Its guard clears unpublished arm scratch on refusal and
unwind. No reservation or exclusive budget borrow survives the failed attempt.

The producer reaches only Catalog's readonly lookup/planning and composed
transaction. Both raw mutable Locator access and Prepared's unchecked apply
require a Publication capability whose production constructor is private to
the queues implementation. The actual-source non-test compile harness pins
E0061 for calls without that capability and E0603 for constructing it; its
composed positive controls still compile. The old single-step helpers remain
cfg(test)-only. No public API or hidden host hook is added.

## Memory A and interim layouts

Retirement frees nothing here: R = 0, and success is B + retained additions.
Every control, page capacity and slack byte stays charged. Independent inventory
recursively counts locator backing, actual owner/index pages, and every retained
pair/map/receipt/frame backing. It is compared with the ledger after success
and refusal; dropping owners or the reader is not a refund.

| Named control | Native 64-bit bytes | i686 bytes |
| --- | ---: | ---: |
| Producer (including incoming Owner slot) | 46,944 | 33,148 |
| Retained Owner, including Links | 29,120 | 20,812 |
| Strict payload | 8,304 | 6,156 |
| Strict text Ready | 12,400 | 4,212 |
| Strict text Plan | 1,312 | 888 |
| Enclosing Activation | 29,968 | 16,496 |
| Paged Owner split | 1,816 | 524 |
| SplitLinks adapter | 32 | 16 |
| Complete prepaid controls | 102,472 | 67,232 |

These are compiled size assertions, not estimates. The i686 tuple was also
read from the actual crate's emitted LLVM layout and must execute in CI's
Admission overflow job. Catalog's previously reviewed node/list sizes remain
unchanged. Incoming and retained Owner inline controls coexist and are both
counted by the enclosing control plus actual page capacity.

At this boundary q <= sealed retained owners <= N <= floor(charged/K), using
the present K = sizeof(Owner). This is an **interim** size. The final Owner K,
including any target/output/retirement controls, must be re-pinned when
membership removal lands; it cannot inherit this number without review.

Q9: ordinary/unknown/marker/terminal handling allocates no catalog page, even
on an unseen channel; first-needed locator pages are setup admission only.
Q22: Links contain logical IDs/scalars; all retained source evidence stays the
existing all-scalar owned PacketInfo. The original one-copy, small-pool/drop
survival tests remain required and unchanged.

## Evidence and work counters

The original strict bounds and tiny-append/multi-owner counter floods still
run on this integrated path. The catalog now has its OWN test-only subtotal:
locator/queues `step()` visits, plus one visit for every catalog Store access
and the actual counted radix/split lookup made by that access. The lookup
bracket exists only inside the Store implementations; phase reads through
`Transaction::source()` are not catalog work. Both subtotals are cumulative,
thread-local and observed over each real delivery, including apply/cleanup.
The existing pages subtotal still includes all those physical visits.

The catalog ceiling is independently asserted for EVERY counted dispatch:

`32 + 16*new_owner + r*(29*(3L+4)+16) + k*(28*(L+2)+14)`.

There is NO A or total-Q term. The fixed term covers locator selection,
planning, final validation and install. The r/k coefficients come from #277's
composed-loop lookup counts; the extra one per Store access is explicit.
A split lookup costs at most 3L+3, while an unsplit lookup costs at most L+1.
r is derived from pre-event PHASE relations, and k from newly published seals,
outside the measured window; a catalog traversal cannot set its own allowance.

The existing phase/index ceiling receives the separate `(L+1)*A` source-plan
pass. The total pages ceiling is its original bound plus that A pass and the
catalog ceiling. The raw-byte and phase subtotals remain separate. An O(Q)
walk can no longer hide inside the phase/index allowance when q <= a.

The practical real-producer flood uses q=256 and q=512 silent channels, each
sealed by one actual marker, followed by 3,000 other-channel packets and 3,000
unknown reductions at zero headroom. First unknown touches q links ONCE;
repeated unknown touches none. Activation and append on a new channel run
while the old Q remains large. A small new arm batch, its first/repeated
unknown, a one-channel resolution, real terminal and actual fused EOF are
also checked. Heavy changes are immediately followed by zero-change calls,
which cannot pay deferred catalog work. The observed zero-change tuples at
BOTH Q sizes are `(5, 3, 9, 9, 0)` (absent channel, repeated unknown,
post-install path, resolved channel, fused EOF). Each charge still matches
independent inventory, with no no-text backing growth.

This component attribution is NOT the final whole-producer proof with
q > a: retirement is disabled here. The next slice still MUST run the real
4,096-link / 65,536-delivery gate with a small or empty active set, and the
archive-walk mutants must fail its WHOLE-path counters.

New tests:

- `catalog_attributed_work_is_q_independent_across_real_producer_paths`:
  the static-Q flood and all three producer paths above. Every delivery has
  an independent r/k ceiling, with no total-Q/active-count allowance in the
  attributed counter; zero-change counts must match exactly at both Q sizes.
- `catalog_source_traces_preserve_the_frozen_nonretiring_producer_exactly`:
  all 8^4 action encodings, truncated at a real terminal or an unavailable
  source/membership boundary. Actions include actual readable/other-channel
  packets, the explicit unavailable-unknown seam, empty/nonempty text on two
  channels, supported markers, pause and actual reader EOF. Nonempty ch8 text
  first refuses at zero headroom, then retries the SAME projection after relief.
- `catalog_real_seals_resolve_only_preexisting_links_and_unknown_marks_once`:
  two same-channel sealed owners, first/repeated unknown, other-channel no-op,
  resolve plus newest install, positive/negative follower results, and a
  same-channel marker whose newly armed link survives until the NEXT packet.
- `catalog_aggregate_final_refusal_and_unwind_keep_the_same_delivery_retryable`:
  actual DeliveryScope Pending across append, activation and multi-arm marker
  paths. A cfg(test)-only invalid selected-run identity or final-stage unwind
  leaves full topology/payload/source/frontier/scratch/ledger snapshots exact;
  budget edits between attempts succeed, then the same projection commits
  once and refuses duplicate acceptance.
- `catalog_locator_slack_is_in_the_live_text_peak_then_explicit_retry_succeeds`:
  an over-capacity locator leaf refuses at ActualCapacity with text inputs
  alive; no topology/ledger/payload publication, followed by one explicit retry.
- The independent literal full-peak oracle now includes the actual channel's
  missing locator path before panicking-factory tripwires at 16/17 and 256/257.

The frozen cfg(test) reference is the #274/#276 non-retiring producer from
main 7219c42d; it shares the actual assembler/phase/recipient kernels. The
comparison excludes only allocation addresses and the new catalog's internal
metadata. It compares literal text/CSDW/provenance/source maps, full frame
cache/descriptors, receipts and summaries, P, terminal, boundaries, roles,
positive/negative/unavailable late evidence, events, causes and source cursors.
Each side's charge is compared with its OWN independent inventory; extra
catalog capacities intentionally change private accounting and refusal sizes.
No reporting exclusions are permitted in this first differential.

## Mutation evidence at this boundary

At original head `07483bb6`, each compiled mutant ran in a SEPARATE
unfiltered `--lib` invocation against
422 library tests; each source file was restored after the run. This is
integration evidence, not a claim that the remaining #275 gate has closed.

| Mutation | Outcome (library failures) |
| --- | --- |
| C1: omit locator backing from aggregate preflight | Killed (1; panicking-factory tripwire) |
| C2: omit locator actual backing from live text peak | Killed (1; locator-slack fixture) |
| C3: omit locator retained addition from commit | Killed (21; independent inventories) |
| C4: do not arm source-derived seals | Killed (2; reference/Q oracle and directed seals) |
| C5: activation does not resolve pre-existing channel links | Killed (3) |
| C6: newest install always names owner 0 | Killed (8; routing and reference) |
| C7: composed final run validation removed | Killed (2; component and actual Pending final-tamper tests) |
| C8: unknown selects terminal/all instead of fresh | Killed (2; reference and unknown-once fixture) |

The BASE workspace suite, non-test library build and Clippy pass. Integration
and doc targets are also run separately on the restored sources. This private
route remains unreachable from those external targets; the new unit-level
real-reader oracle is the source of the integration mutant kills. Earlier
#277 storage mutants/counters remain separately labelled in its review record.

## Still open: second integration slice and public exposure

The next review must implement all of these together:

1. Merge active A, changed Q, designated S and the current text owner in logical
   order without archive scans, duplicate reduction or result-list cleanup.
2. Remove phase-active membership only on the exact sealed-handoff/real-terminal
   predicate. S and late evidence resolve by logical owner/receipt ID, never a
   reused physical slot. Preserve P at a = 0 and the qualified context terminal.
3. Re-pin actual free-first reuse at the live tail, fresh checked logical IDs,
   stale-coordinate rejection, overflow-before-factories and N beyond Acap.
4. Assert final native/i686 Owner K and the full memory-derived Q bound, with
   R = 0 and no refund/compaction/expiry. Independent inventory remains exact.
5. Run the reviewed real-reader 4,096-static-link / 65,536-delivery q-free
   flood, interleaved retirement/activation/append across long histories,
   the final q_changed envelope and ALL #275 must-fail counter/accounting/
   identity/reporting mutants. The #277 storage flood alone is insufficient.
6. Extend this frozen-reference differential with ONLY #275's enumerated
   post-retirement reporting exclusions. There are no implicit exclusions.

The reduced reporting scope remains the coordinator derivation recorded in
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md#retirement-observation-scope-coordinator-derivation),
not owner approval. This implementation introduces no further policy choice.
The later first public host PR must include its whole-binary alloc,
alloc_zeroed and realloc gate in a tests/ crate. #241's public items and #256's
flat routes stay unchanged throughout this private split.

## #278 R1 follow-up

The initial head's aggregate pages allowance could hide a Q walk inside its
per-active-owner phase work. The separately attributed counter and practical
producer flood above close this gap before membership retirement. Instrumentation
is cfg(test)-only: no production instruction, layout, ledger, source reducer,
public item or validation ordering changes. The retained Owner K stays interim.

The reviewed 4,096/65,536 WHOLE-producer gate remains mandatory in the next
slice, where Q can exceed A; this smaller flood does not replace it.

R1 validation: the full workspace BASE passes (423 library tests). Three
separate compiled, unfiltered `--lib` runs each fail ONLY the new static-Q
producer test (422 pass / 1 fail):

| Mutation | Failing catalog subtotal / ceiling |
| --- | ---: |
| P1: no-text walks Terminal/all-Q before selecting its own run | 1,287 / 32 |
| P2: every activation walks all-Q | 1,294 / 48 |
| P3: every append walks all-Q | 1,550 / 32 |

All three are COUNTER failures with r=k=0, not output differences or compile
errors. Sources are restored after each. Separate integration/doc BASEs and
Clippy are checked on the restored sources; native/i686 layout pins and the
Memory A/Q9/Q22 tests remain unchanged. Original-store identity and refusal
on a foreign identity are preserved.

## Coordinator follow-up: closed Store writes and identities

The counter correction remains test-only. This additional small private
interface hardening folds in both coordinator nits:

- `Store::write` requires Publication, whose production constructor is private
  to queues.rs. The producer can implement the method but cannot call it
  without the capability. Queue mutation and cleanup supply the zero-sized
  capability; no new fallible step, allocation, state field or ledger term is
  introduced. This restricts the trait write entry point, not arbitrary bugs
  that assign fields inside the crate's implementation.
- Identity is no longer an overridable Store method. Store requires the sealed
  Identity supertrait, with closed registrations for the whole owner store
  and SplitLinks at the retirement-module boundary. The original-owner-store
  pointer is preserved exactly. A new producer adapter requires an explicit
  reviewed identity registration; it cannot define a Store override or
  implement the private seal from producer code. Test-only counting/panic
  wrappers register their original own-object identities inside queues.rs.

The actual-source compile harness retains its composed positive controls and
adds E0061 for a direct write without Publication, E0407 for a Store identity
override, E0277 for an unregistered Store adapter, and E0603 for an identity
implementation outside the private registration boundary. The existing E0603
constructor control still proves the capability cannot be forged. Root and
split source/tamper, unwind, foreign/stale binding, inventory and counter tests
remain load-bearing; the native/i686 layouts and #241/#256 are unchanged.

After this hardening, the workspace BASE still passes with 423 library tests.
P1, P2 and P3 were each recompiled and rerun separately with unfiltered
`--lib`: each fails only the static-Q producer flood (422 pass / 1 fail),
with unchanged 1,287/32, 1,294/48 and 1,550/32 counter results. All sources
were restored. The new external-identity privacy control is also run directly
with the positive/negative actual-source harness, in addition to the mutant
runs. Integration/doc BASEs, Clippy and the non-test build are checked again.
