# R2d recipient integration: context-local handoff, P and recent-seal links

Status: concrete contract for review after #265, merged c009c8e7. Policy is
accepted [ADR-0043](../adr/0043-recording-receipt-summary-recipient.md), with the
owner quote, coordinator mapping and separately derived late-evidence rule.
This document supplies no public API, producer implementation, semantic
classification or acceptance of a caller-created source/record handle.

## 1. One context, one summary destination

A context is the admitted observation domain of ONE producer: one ordered
R2a ingress stream and producer accepted cursor coupled by the actual R2d
pending-delivery fence, with retained explicit input/session/layout premises.
This is the coordinator's precise mapping of the owner's "per recording".
A channel is NOT a context; initial and update owners in this domain do not
get independent summary subscriptions. Opaque recording/input/ordinal labels,
file names, byte equality and channel numbers do not authenticate contexts or
merge independently supplied sources. Context initialization/binding must be
reviewed with the actual host; no new inferred session start, layout default,
file concatenation or historical source-partition rule is introduced.

Keep ONE producer-owned accumulator destination, either Pending(P) before any
text receipt, or a checked owner/receipt link to the most recently COMMITTED
text receipt anywhere in this context. A Joined fragment is a new receipt;
so is an admitted empty-text fragment. A seal, stop witness, ordinary packet,
phase change, pause, core refusal or refused text admission is not a handoff.
No broadcast summaries to all active/archived candidates. Independent contexts
retain independent destinations even with identical provenance labels.

Each accepted ordinary accounting event is dispatched once, to that destination.
Retained text/transition evidence stays distinct from ordinary counter classes;
this does not invent a packet-total counter or count full witnesses again as
unretained events. Existing five classes and exact checked-overflow behaviour
remain: OtherChannel is relative to the designated receipt's actual channel;
UnknownChannel is routed to the SAME destination, not dropped, sent to every
channel or used to create a new context. Before text, use the reviewed P
pre-start classification, not a guessed future channel. Possible-loss evidence
is independent and counted/located separately; original event return remains
mandatory. Multiple phase targets or a role-31 write do not multiply summary
accounting. Classifier and context selection require independent oracles.

## 2. Commit boundary and interval partition

For accepted delivery order, if text receipts commit at a and b, a < b, the
receipt at a is the destination until just before b. The incoming text packet
at b and its own loss evidence belong to the NEW receipt. Its preceding
summary becomes closed only when b successfully commits, including when the
owners or channels differ. Text/phase previews against the old owner may still
retain required evidence, but must not independently record that packet's loss
or ordinary counters into the old summary. A failed attempt at b leaves the
old summary open and unchanged; explicit retry of the SAME delivery publishes
exactly once. No borrowed caller acknowledgement qualifies this handoff.

The intervals partition the accepted observation stream within the context;
"tile the file" does not assert that skipped/unread bytes are ordinary packets.
Recovery retains its original located possible-loss evidence. A short/tail or
other terminal cause is reported as such, never converted into ordinary data
or a clean EOF. Fused None does not add a second terminal. Termination closes
the continuity link; it does not fabricate a later receipt or claim that
interval_closed (whose meaning is a successor receipt) became true. The final
summary remains the last summary with the actual traversal outcome attached.
A caller simply ceasing calls is neither terminal evidence nor EOF.

## 3. Named pre-text inheritance gate (P)

P is initialized/prepaid for the admitted context before ordinary traffic.
It contains the context's pending summary and separate located loss evidence,
plus the separately reviewed initial-prefix/session phase controls. Its finite
bound must be stated in enclosing admission; no per-channel P is allocated on
unknown/other-channel traffic. If multiple contexts are admitted, total P and
active-owner bounds are explicit; labels do not cause hidden auto-admission.

On the FIRST successful text-receipt commit only, transfer the pending summary
into that receipt without losing or double-counting pre-text events; then add
the receipt packet's own evidence once. This is the existing ADR-0041 pre-start
inheritance extended to the actual producer, not a statement that the first
interval's earlier events happened after the first text. Its view identifies
the inherited pre-text portion. Initial-prefix/session evidence is inherited
only by source-associated initial targets under the same context, never copied
as positive initial evidence into every update owner. It cannot be recovered
by a fresh scan of history. A failed FIRST admission leaves all P controls,
summary, destination, phases, ledger and pending source unchanged. A terminal
before any text preserves/reports P with no fabricated receipt/record, and
never installs update roles before first text. P has no automatic Drop refund.

GATE P: concrete finite inventory/layout/native+i686 charge, actual source
inheritance and output view for a no-text context need their implementation
review. A model moving a scalar or a supplied context ID does not meet it.

## 4. Named role-31 recent-seal gate

This is a derivation from #259/#261 and INT-011/045/046, NOT a new owner choice.
Keep a separately prepaid, bounded recent-seal relation per relevant channel
in this context, referring to the actual archived owner, seal, last contributed
fragment and binding/join state. It is independent of the current summary
recipient. Markers cannot allocate its controls. Known barriers remain sticky;
no archived-owner search, age expiry or scalar sequence shortcut.

| Next actual delivery | Recent-seal relation | Summary recipient |
| --- | --- | --- |
| Readable other channel | Preserve; not the resolving packet | Current context destination only |
| Channel unreadable | Retain uncertainty and original evidence; do not resolve | Same destination, UnknownChannel plus independent loss evidence |
| First readable same-channel packet | Resolve using its actual type/sequence/FRMT/RCCVER, source and binding evidence | Same destination, or new receipt if THIS delivery commits text |
| Actual terminal cause | Close relation with exact cause; no fabricated follower | Keep/report final summary/P and cause |
| Positioned refusal, pause, projection/admission refusal | No committed resolution; explicit retry protocol | No premature handoff or duplicate accounting |

Resolve means consume the opportunity to examine that FIRST packet. It may be
negative or unavailable (including unreadable sequence/fields); that is retained
as such, not a reason to wait for a more favourable readable sequence. Only a
producer-proved related +1 setup follower with the requisite same binding and
no known barrier installs role 31. Unavailable evidence cannot be upgraded.
Unknown-channel observations do not alone become a known stop: preserve the
signed damaged-A INT-011 recovery rule and its current-guard precedence.

The old/new association must be established from actual R2d/E3b source-bearing
ready states, retaining both locations and the seal link. Never compare only
bytes, IDs or +1, and never append the follower into sealed text. A packet can
resolve an old relation, become a new owner's first receipt and hand off the
summary in ONE publication. On refusal all three remain unchanged. Resolution
continues to name the archived old owner even when the summary changed on
another channel. R5 later consumes role 31 under INT-045/046/048; these links
supply no Complete, identity exception, G\\SHA verification or governance.

GATE 31: review actual relation inventory/source binding, unavailable/negative
resolution retention, multiple seals in source order, checked reuse/staleness,
and the combined last-target rollback BEFORE production retirement. A test
flag named "continuous" or caller-selected owner cannot supply this proof.

## 5. One enclosing transaction and removal condition

Keep paged owner storage stable. Summary and recent-seal links identify checked
owner/receipt coordinates in that store; they are not references into a moved
operation-local candidate. Generation/source checks reject stale/reused links.
Phase fanout remains separate from ONE summary dispatch. The #241 candidate
and its views stay unchanged; this is a distinct private producer composition,
not a behavioural change to the existing supplied/core/public mapped modes.

For text, extend E3b's ONE full-peak reservation to include owner/index pages,
recipient/P/continuity controls, return slots, actual pair/map/receipt backing
and staging temporaries. Validate all source, new receipt and OLD destinations,
phase targets, inherited P, recent-seal resolutions and storage shapes before
ONE commit_replacing(retained additions, retired). Actual simultaneous peak
is checked while temporaries live; drop them before committing retained bytes.
Then only infallible moves and publication: text, phases, summary handoff,
relation/active-index updates and accepted cursor together. Success ledger
is B - R + retained additions; no dropped-temporary residue or nested debit.

No-text publication uses prepaid controls and ONE zero-byte reserve/commit
when required, never a commit per target. No new capture/reservation for events
with no retained transition where the shared path already returns early.
One summary update cannot make all other phase owners capture the packet.
No Drop refund or automatic retry; the pending delivery holds no reservation
between attempts. Root/page slack and all old/new overlap stay charged.

Removal from phase-active traversal is permitted only after the new complete
target inventory proves no remaining phase work and the summary plus late
continuity obligations have named bounded destinations. A time seal alone
is insufficient. The summary link may target an archive entry without making
that archive part of phase traversal. Required phase, P and recent-seal targets
are enumerated from admitted inventories, never a caller subset. No text or
witness removal, implicit compaction/refund or terminal-as-EOF conversion.

## 6. Independent acceptance and next implementation slices

1. Contract/oracle: logical partition across channels/owners and contexts,
   pending pre-text transfer, ordinary/loss independence, refused handoff,
   terminal versus pause and late old-owner relation after summary handoff.
   An allocating cfg(test) model is design evidence only, not host acceptance.
2. P/source construction: concrete complete enclosing inventory and real-reader
   first-ready inheritance; missing/foreign context and last-target rollback;
   report P without a text record. No update roles before first text.
3. Summary transaction integration: every committed receipt (Joined and empty
   too), cross-channel successor, source-less UnknownChannel, seal/flood mixes,
   no duplicate summary hooks on other owners, failure/retry exactly once and
   independent inventory == retained ledger. Preserve #241's API/behaviour.
4. Role-31/retirement: real first same-channel positive/negative/unavailable
   resolutions, unknowns, sequence wrap, sticky barriers, terminal causes,
   source substitution, seal/receipt linkage and simultaneous follower/new-text
   publication. R5 classification remains separate.

D1 counts WHOLE append work, including current packet DATA/map/text and all
owner/index/recipient/phase/P/relation moves/lookups. No old-text or archived
inventory term; target bounds include P and live recent-seal controls, not a
hidden channel-count multiplier. Paged strict-route storage is mandatory;
flat geometric subtotals do not certify whole-append D1. No cap/age policy
replaces lifetime rules; operational admission refusal retains the current
source and exact producer state for explicit retry.

The first public host still ships the tests/-crate WHOLE-HOST alloc/realloc
counter over actual reader/refill/projection/routing/closure dispatch/return
and bookkeeping, with setup allocations and teardown pairs separated. #241's
candidate gate and private model/work counters are not that gate. Q22 retains
zero core credits; no dependencies, public hooks, library unsafe changes,
registry activation or release/governing/usable-operand claim.


## Executable logical oracle (contract review only)

`recipient_design_tests.rs` is compiled ONLY under cfg(test). Six tests cover
all seven-action traces through length five with an offline interval oracle,
last-stage refusal before every retry and directed P/late-link cases. Repeated
text events for the same model owner represent distinct receipts, irrespective
of empty/Joined content; no text parser, actual source or allocation is involved.
It records packet IDs (including text) to prove destination partition only,
not production ordinary-class/witness counting. Its Vec/BTreeMap snapshots,
abstract seal inputs and numeric owner tags are not the proposed host storage,
proof of a trusted seal, context authentication or role-31 construction.

Independent real-reader summary classification, P/source construction, finite
relation inventory, controls/peak reconciliation and actual whole-append/host
allocator gates in section 6 remain REQUIRED before production reachability.


Local evidence: 866 MSRV workspace/all-features tests pass (312 library tests,
including the six new logical-oracle tests, and 16 doctests). Formatting, strict
Clippy, trace and relative-link checks pass. Eight compiled MODEL mutations
are killed in separate unfiltered 312-test library invocations: wrong recipient,
lost prelude, skipped unknown channel, unknown resolving the link, terminal
keeping links, refused publication, missing closure boundary and rearming a
consumed seal. All model source is restored. These distinguish the oracle;
they are not production mutation, P/source, role-31 or allocator acceptance.

The [first production coupling slice](2026-12-03-production-recipient-context.md) implements recipient/P and
recent-seal transitions in the admitted configured bank. Dynamic paged owner
construction/removal and shared pre-text inheritance for newly created targets
remain separately reviewed before a real growing host uses these transitions.
