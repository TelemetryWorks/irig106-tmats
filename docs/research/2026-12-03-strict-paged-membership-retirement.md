# Strict paged membership retirement (slice 2b)

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Status: private implementation submitted for review on main `92818bcb` after
#278. Implements the remaining producer boundary of the accepted
[#275 retirement contract](2026-12-03-strict-paged-retirement-contract.md).
The [#278 catalog wiring](2026-12-03-producer-retirement-catalog.md) is the
non-retiring prerequisite; its interim layout and open-gate statements describe
that earlier head. This slice introduces no public host, allocator acceptance,
new trust composition, or change to #241/#256.

## Eligibility and the one publication

Only an actual newly committed supported time seal, with Q and the logical S
recipient established in the same transaction, or an actual terminal reduction
removes active membership. Establishing the recipient on a seal does **not**
close its summary interval: S continues naming the old logical owner/receipt
until the next text receipt commits. A stop without a seal stays active.
There is no pause, age, abandonment or positioned-refusal retirement action.

No-text staging constructs the ActiveIndex batch alongside the #277 combined
catalog transaction. All source/capture, phase, join, summary, target, index and
catalog checks finish before the one zero-byte `commit_replacing(0, 0)`.
Apply resolves the selected old Q run, arms newly sealed owners, publishes the
validated phase/evidence and removes the selected memberships. A marker cannot
resolve a link it is only now arming. Text appends and new-owner activations use
the same composed catalog publication under their existing single full-peak
reservation. The raw locator and Store mutation capabilities remain restricted
to #277's transaction through #278's permit.

The enclosing target guard clears staged plans and target links on refusal or
unwind. The existing final-fault fixture now exercises a proposed retirement,
not merely a catalog update. It retries the same actual Pending/projection and
accepts once, with no reservation or ledger borrow held between attempts.

## Ordered targets and bounded returned observations

A safe fixed-control merge enumerates the ordered union of:

- A: current active coordinates;
- the actual source-selected changed Q run;
- S: the single designated logical receipt owner, if any.

Each retained owner has prepaid target/output cells. The merge deduplicates
owners in increasing logical ID order and stages an intrusive target chain.
It visits no other owner or receipt. The split append cursor traverses that
same chain using the existing disjoint owner/rest loans. Cleanup follows only
this chain. No Vec, sort, archived subtree walk or second assembler is added.

Output has a checked generation plus head/tail/count. Returned event and
late-evidence enumeration visits only that delivery's target chain; replacing
or clearing its root is O(1). An archived last event is not replayed as current.
Late-change views borrow the exact producer and resolve source evidence there;
the terminal view is explicitly labelled as context-level, not per-owner EOF.

The reporting reduction is exactly contract §2 / ADR-0043's coordinator
**derivation, not owner approval**. Its three exclusions are:

1. Retired non-S owners stop emitting generic per-delivery events. Changed Q
   evidence still has a qualified retained-owner view.
2. Once Q resolves **and** S has handed off, later no-text join facets and their
   transition witnesses stop changing on that owner. Unknown/negative evidence
   before that cut remains mandatory; no search past a first resolution occurs.
3. One actual context terminal is reported. Per-owner terminal effects apply to
   actual A/Q/S targets, rather than replaying EOF individually into archives.

No other exclusions are permitted. All payloads, source maps, frames, receipts,
loss/summary intervals, P, phase findings, first resolution and its source
remain retained. Recipient links use logical owner/receipt, never reusable slots.

## Reuse and memory A

`owners.len == index.next_owner == N`;
`a <= initialized_slots <= A_cap`. Slot reuse is free-head first, linked at the
live tail, with a fresh checked monotone owner ID. The existing checked
ActiveIndex next-owner increment refuses overflow before factories; no wrap or
renumbering is introduced. A saved coordinate includes its logical key, actual
retained owner-leaf identity and layout context. Counts, channel and byte
equality do not authorize it. Moving the producer preserves leaf identity;
a foreign producer or retired/reused coordinate refuses.

This slice frees **nothing**. R is always zero, including membership removal,
terminal and free-slot reuse. Success ledger = original charge + retained
additions. Actual page capacity and slack, all archived payloads and initialized
free slots stay paid. There is no Drop refund, compaction or nested debit.
Independent inventory recursively counts owner/index/locator pages, each
retained payload backing and all named operation controls. Every inventory
check also proves `q <= sealed_retained_owners <= N <= floor(inventory / K)`.
Q is not bounded by a, and delivery work never uses total Q as an allowance.

| Named layout | Native 64-bit bytes | i686 bytes |
| --- | ---: | ---: |
| Producer, including incoming Owner slot | 47,072 | 33,220 |
| Final retained Owner K | 29,200 | 20,856 |
| Strict payload | 8,304 | 6,156 |
| Strict Ready | 12,400 | 4,212 |
| Strict Plan | 1,312 | 888 |
| Activation | 29,968 | 16,496 |
| Paged Owner split | 1,816 | 524 |
| Complete prepaid producer/operation controls | 103,008 | 67,512 |

The merge cursor, its active/Q lookahead, split cursor, output iterator and
qualified late view (including its iterator's captured producer borrow) are
named controls. Incoming and new-page Owner controls
are charged while both coexist. Sizes are target-gated test assertions; the
local i686 cross-compiled LLVM values must also execute in CI's i686 job.

Q9: ordinary, unknown, marker, terminal and output routes use only prepaid
controls and zero-byte publication. No allocator acceptance is inferred from
these private counters. Q22: retained sources are owned scalar PacketInfo;
reader/pool destruction changes neither payload evidence nor managed charge.

## Concrete work and real-source evidence

Catalog attribution remains #278's separate subtotal:

`32 + 16*new + r*(29*(3L+4)+16) + k*(28*(L+2)+14)`.

Here r is the independently predicted changed run and k the independently
predicted newly armed links; there is **no a or q term**. Locator/queue steps
and actual Store lookups, including split radix work, are attributed inside
that subtotal. The A scan belongs to phase/index work, not catalog work.

The whole page envelope is the reviewed strict `page_bound`, evaluated for
`a+r+1` possible A/Q/S targets, plus `(12L+20)*a` and catalog work. The added A
coefficient covers membership validation, ordered merge/index iteration and
batch prevalidation/staging/revalidation/rebuild/cleanup with radix lookups.
Raw input uses the existing literal strict bound with `a+r+1`; phase controls
are bounded by `20*(a+r+3)`. There is no N, archive-size, old receipt, old text,
or total-Q term. Output enumeration is inside the measured source window;
oracle inspection/inventory is outside it.

Executed directed gates:

- **4,096 silent links, A=0:** admit and seal one source channel at a time with
  one paid index slot. Then 65,536 real-reader ordinary deliveries **and**
  65,536 unknown reductions through the explicit unavailable seam. The first
  unknown changes 4,096 links once; repeats change zero. All real packets go
  through read → ingress → Pending → dispatch → returned enumeration.
  The seam makes no completed-packet/ordinal/offset claim.
- The same flood arms a small fresh batch, resolves only a readable channel's
  links, closes all remaining links once at real EOF, and immediately follows
  each heavy change with zero-change/fused traffic. No deferred output cleanup
  may walk the old run. Reader/pool destruction preserves owned evidence.
- **Two 2,048-receipt histories, 4,096 retire/reuse cycles:** actual source
  append/activate/unknown/marker interleavings retain 4,098 logical owners in
  two initialized index slots, including radix/root boundaries and retired S.
- **Exact reuse:** a survivor remains at the live head; free slot zero is
  reused at the tail with a different owner ID. Saved coordinates and plans
  refuse despite equal restored counts, channels and text; foreign producer
  coordinates refuse as well. A retired newest owner still controls routing
  when an older same-channel owner remains active; new text reuses the free
  slot at the tail and then continues on the new logical owner.
- **Combined delivery:** a real marker on channel 9 resolves the old channel-9
  link while sealing, arming and retiring two other owners in one publication.
- **No implicit terminal:** a genuine positioned core refusal preserves the
  exact snapshot; a dropped unaccepted real marker Pending leaves membership,
  summary and source state unchanged. An actual EOF retires unsealed owners
  at zero headroom, retaining their bytes and charge. The same test uses an
  actual non-clean trailing-garbage terminal and checks its source finding.

## Exact non-retiring differential

The frozen #274 producer is kept as the reference, with only test inspection
helpers. Every length-four trace over eight delivery actions and a fixed
1,500-case corpus of up to nine actions drive the same real reader projections
through both implementations. Text channel 8 first refuses at zero headroom
and retries the same original observation. Pauses perform no action. Each
ledger is checked against its own physical inventory.

The cut oracle is computed from **the reference's own** membership/seal,
first resolution and S handoff state. It never asks live retirement which
fields to ignore. It freezes only the reference's three no-text join facets
and transition-witness slots at the exact resolution-and-handoff cut, and
compares actual current events on A/S and actual per-owner terminal effects
on the pre-terminal A/Q/S targets. Live state is not normalized. All other
canonical fields remain byte/evidence identical, including raw text/CSDW,
original maps, frame cache, receipts, classes/loss/closure, P, logical causes,
phase masks/witnesses and first late-resolution PacketInfo.

The directed cut test covers unknown before versus after the cut, a contrary
ordinary first packet versus an actual text follower, supported versus legacy
binding, older known-stop negatives, and a later packet that cannot replace
the first resolution. It proves the specific later-unknown divergence only
on the reference side while the live S receives that unknown exactly once.

## Acceptance boundary

The compiled mutation results and separate test counts appear below.
Review/merge acceptance of this slice is still required.
The next gate is the separately reviewed public host API and its **same-PR**
whole-binary `tests/` allocator counter over alloc, alloc_zeroed and realloc.
This private implementation does not substitute for that gate.

## Compiled mutation results

All **22 distinct production mutants are killed**. Each was compiled in its
own unfiltered `cargo test -p irig106-tmats --lib` invocation; no compiler error
counts as a kill. Sources were restored between invocations. The campaign used
431/432-test bases while adding the last routing case; the archive/Q counter
cases were repeated on the final 432-test source corpus and control layout.

| Mutants | Injected defect | Discriminating evidence |
| --- | --- | --- |
| Q1–Q3 | Walk all pending Q on every no-text, activation or append delivery | Catalog-only bound, with no A/Q allowance |
| H1 | Walk the retained owner archive in inventory/routing | Whole page bound on fixed-A deliveries |
| H2 | Walk the previous output chain before replacing it | Zero-change delivery immediately after the large changed run |
| H3 | Global Q merge/walk on every time packet | Catalog-only seal/arm bound as silent Q grows |
| H4 | Walk the archive on fused EOF output cleanup | Constant post-terminal work ceiling |
| I1 | Reuse physical slot as logical owner ID | Source/owner/reuse oracle and exact live ordering |
| I2 | Accept saved coordinate by initialized slot alone | Retired/reused and foreign coordinates refuse |
| E1 | Remove memberships on positioned core refusal | Exact snapshot and retained active membership |
| E2 | Add automatic synthetic EOF to dropped unaccepted Pending | Abandonment leaves the real source and membership unchanged |
| E3 | Retire only on clean EOF, excluding real non-clean terminals | Actual trailing-garbage terminal retires unsealed owners and retains its finding |
| U1 | Discard first unknown relation uncertainty | Directed before-cut assertion and reference Q oracle |
| U2 | Search past an existing first resolution | First-negative/legacy source and exact cut differential |
| Q4 | Reinstate Q ≤ active count | Producer flood and interleaved retirement cases |
| Q5 | Resolve only one link per channel | Multi-link source oracle and queue set oracle |
| Q6 | Resolve links just armed by the same marker | Source marker/Q assertions |
| S1 | Close the summary without a committed successor receipt | Shared interval oracle and exact differential |
| M1 | Charge the retained owner backing twice | Independent retained inventory |
| M2 | Refund retained owner bytes on membership removal | Zero-headroom retirement/ledger oracle |
| R1–R2 | Remove final strict Ready validation on append or activation | Same-Pending extent/pending tamper refusal before commit |

E2 deliberately adds an erroneous destructor: BASE has no pause/abandonment
publisher, no timer and no reservation held by Pending. The injected destructor
fabricates EOF rather than silently treating absence of work as a real cause.
The dropped-marker fixture catches it without relying on allocator accounting.

The final BASEs run separately: 432 library tests, 533 integration tests across
93 targets, and 16 doctests. Non-test workspace build, all-target/all-feature
Clippy with warnings denied, formatting, trace regeneration and relative links
are checked separately. Public-host allocator acceptance remains open.

## #279 R1: append to A while S is a different retired owner

The first review at `9170fab4` found a test gap: removing S from append's
`Stage::new` survived the existing corpus. That corpus used only SRCC=1 and
global-step sequences, so its successful appends did not exercise a distinct
retired S. Production code was correct and remains unchanged in this follow-up.

`retirement_append_reports_the_distinct_retired_summary_recipient_before_handoff`
uses real reader/ingress packets with channel-local sequences. After the first
trusted marker, channel 7 starts with SRCC=0 and stays active; channel 8 starts
with SRCC=1, becomes S, then seals and retires at the next marker. Channel 7's
exact +1 packet appends to its existing owner. The test checks:

- the old channel-8 recipient's generic OtherChannel event for that actual
  packet, alongside the active channel-7 owner's Joined event, in logical order;
- unchanged owner assignment and receipt counts (two on owner 0, one on owner 1),
  S handoff/closure, and the still-unresolved channel-8 Q link;
- exact canonical/reference agreement and each ledger's independent inventory;
- both an ordinary prefix and an unknown observation before the append, with
  the latter still permitting exact +1 continuity under INT-011;
- no replay of the retired owner's generic event on the following delivery,
  after S has handed off.

The expected other-channel event uses the raw source observation, preserving
unavailable foreign-channel layout fields rather than binding them as that
recipient's setup text. The frozen reference and existing CutOracle compare
all other retained state with the same narrow exclusions.

X4 (append passes `None` instead of the logical S owner to `Stage::new`) is
compiled and killed by this test in a separate unfiltered library run. Sources
are restored afterwards. The follow-up BASEs run separately: 433 library tests,
533 integration tests and 16 doctests; no production instruction, type, layout,
accounting term or public surface changes.
