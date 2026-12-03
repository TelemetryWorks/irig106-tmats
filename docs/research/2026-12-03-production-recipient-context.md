# Private production recipient/P and first-follower coupling

Scope: the source-bound, admitted configured producer bank and its R2d delivery
path, after #266 was approved and merged 1edcad59. Authority is
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md),
[the reviewed contract](2026-12-03-recipient-integration-contract.md),
[INT-011](../INTERPRETATIONS.md#int-011),
[INT-045](../INTERPRETATIONS.md#int-045) and
[INT-046](../INTERPRETATIONS.md#int-046). No new interpretation or public API.

## Context and receipt publication

A new CLOSED ProducerPayload mode delegates source/header/DATA/capture checks
to the existing core mode, but has no automatic record_summary hook. The shared
E3b copy/map engine is unchanged. The configured bank now owns one context
recipient and ONE prepaid change-scratch slot. Thus phase fanout cannot record
ordinary/loss counters into every candidate. Ordinary public/supplied/core modes
keep their existing behaviour; #241's public implementation is byte-unchanged.

A context has one destination receipt, pending P summary, inherited origin
range and checked monotone generation. It is attached to the actual admitted
producer, not selected by labels or channel. Text stage receives the ACTUAL
E3b ready receiver and original packet; the new destination derives from that
ready receipt, including Joined/empty fragments. Validate the old destination
before borrowing the text receiver; safe exclusive loans freeze the old
entries through commit. Ready source/receipt validation is load-bearing.

The pending/new summary, former interval's closed_by link and generation stay
private until the SAME text transaction commits. Then only scalar moves and
indexed writes to validated slots publish. The old closing receipt may be in
another owner/channel. No summary closure on seal or terminal; terminal cause
is retained independently. A refused attempt clears all recipient and phase
scratch, preserving every old receipt and the accepted cursor. Explicit retry
of the same source commits once. Interleaved or foreign change receivers fail.

No-text classification uses the designated receipt's OWN before/after join
preview. A ch7 packet can be OtherChannel for a current ch8 receipt even while
it changes a ch7 phase target. Full transition witnesses and phase evidence
remain separate from ordinary counts. The incoming text packet's loss belongs
only to its new summary. Existing Summary arithmetic, exact overflow flags,
first/last origins and independent possible-loss dimension are reused.

## Concrete P and unavailable-channel evidence

Before any text, one context-level P summary classifies readable packets as
pre-start without guessing a future channel, and unreadable channel as
UnknownChannel. Source-less evidence retains unavailable-sideband and located
origins (including missing offsets), not fabricated PacketInfo. The explicit
unavailable method accepts ONLY entirely unavailable wire fields and no
packet offset/ordinal/body; it does not advance the real packet cursor. It is
not an alternate reader or proof of a completed core packet. The future host
must bind its actual unavailable-evidence path; arbitrary caller observations
cannot establish source authentication.

The first successful ready inherits P exactly once with an explicit pretext
origin range. Each later receipt starts fresh. A terminal before any text
reports the pending summary and original terminal, with no fabricated receipt
or update role. Initial-prefix/session controls are already prepaid and
source-updated in the configured initial targets; update targets receive no
pre-first-text roles. This bank's finite target inventory is specified at
initialization and cannot grow on ordinary traffic. Dynamic construction of
NEW initial targets from shared pre-text controls remains the named P/source
inheritance gate before replacing this bank with the paged owner store.

## Separate recent-seal relation and role 31

Each admitted phase includes fixed recent-seal/resolution and closed-source
slots. An actual seal freezes the last receipt, its checked binding premise,
context identity and post-marker JoinState. A same-channel sealing marker's
known interruption therefore stays sticky; later wrap or +1 never erases it.
Unknown-channel evidence updates uncertainty without resolving. Other channels
do not resolve. No age limit, archive lookup or rearming a resolved seal.

The FIRST actual readable same-channel packet resolves through the existing
INT-011 join kernel using fresh R1a/R1b operands and the original retained
join state. The source-qualified operand projection is shared once per packet,
not re-read from DATA per pending owner; final packet validation re-projects it
before publication. The phase comparison is a private counterfactual continuation
comparison under INT-045, never an append into sealed text. Negative and
unavailable results are retained with the exact event and original source.
A joinable comparison without an admitted new text receipt is retained with
text=None; it is not a positive role-31 proof or a reason to wait for a later
packet. Actual terminal evidence closes an unresolved relation with its exact
cause. Pause, positioned refusal and failed reduction do not resolve it.

Only an actual new E3b receipt plus a Joined comparison installs role 31. The
new ready is source-validated in the same all-target stage, not supplied by a
caller continuous flag. A receipt link keeps both contributing locations and
the old seal association; it can name the old owner after global summary
handoff. A rejected first packet cannot be replaced by a later favourable one.
R5 still consumes the retained evidence under cut/ambiguity/identity/G\\SHA
rules; this change produces no Complete, governing or usable-record result.

## Memory, work and remaining integration

The complete Context, optional change scratch, new phase relation/source slots
and per-receipt metadata are inline, automatically included in the full bank/
Entry<ProducerPayload> capacity arithmetic. Independent native/i686 field and
capacity inventories enumerate the new controls; actual slot slack is charged.
All new slots are paid at initialization/text work. No nested reservation or
Drop refund. Text retains E3b's ONE peak/reservation/commit_replacing and success
ledger B - R + retained additions. Marker/resolution uses the existing ONE
zero-byte commit; newly retained negative resolution source is captured only
under that token, and positive text sources use the checked new receipt link.
The bound core PacketInfo remains all-scalar; zero core credits are retained.

Recipient operations and relation checks contribute to actual private work
counters. The flat append's geometric slot moves remain total-linear; no-text
work stays fixed in old text length and buffers stay put. These are component
checks, NOT strict framed whole-append D1 or whole-host allocator acceptance.

This is the configured-bank integration slice, not dynamic paged owner/index
activation or retirement. The bank still visits its admitted N targets and
cannot certify archive exclusion for a dynamically growing host. The next
slice must apply these recipient/recent-seal obligations to source-bound paged
owner admission and active-target removal, with full P and relation inventories
and last-target rollback. It must not simply scan the archive or adopt a public
candidate. Strict framed D1 and first-public tests/-crate WHOLE-HOST alloc/
realloc, actual reader/refill/dispatch/return and Q22 gates remain hard.
No lib export, dependency, workflow, registry artifact or unsafe-policy change.

## Local validation evidence

All 876 MSRV workspace/all-features tests pass, including 322 library tests
and 16 doctests. Final strict Clippy/rustdoc, formatting, trace and relative
links pass. Ten new producer tests include a preflight generation-exhaustion
fixture; native inventory reports PacketInfo 120 B, Witness/Option<Witness>
416 B, State 15,248 B and the complete two-target bank charge 64,592 B on this
64-bit build. Actual i686 sizes are computed by the same inventory test in CI,
not inferred from these numbers. The inline resolution alternative has a
specific large-enum lint allowance: boxing would allocate at no-text resolution.

Eleven compiled production mutations are KILLED in separate unfiltered
322-test library runs: restore automatic broadcast hooks, fail to close old
interval, drop P, use another owner's relative channel, forget unknown prelude,
lose context generation, let another channel resolve, set role 31 without a
Joined comparison, keep terminal links, erase the sticky barrier and accept
fabricated readable fields on the explicit unavailable path. Three relation
mutants were repeated after sharing the once-per-packet operand projection;
all were still killed. Source is restored after every run. No integration
mutation, whole-host allocator, dynamic archive-exclusion or strict framed
D1 acceptance is claimed.

## #267 review follow-up: real-reader differential oracle and binding guards

Tests-only delta. The #266 offline range function is factored into a shared
cfg(test) oracle used by BOTH the original logical tests and the new actual
reader/bank comparison. Every nine-action encoding through length four (7,381
encodings, truncated at the first terminal) covers ordinary ch7/ch8, unknown,
text ch7/ch8, a real supported time marker, actual terminal, a zero-headroom
refused-then-retried text and pause. Text occurrences use fresh admitted owners;
the prior directed tests continue to cover Joined/empty same-owner receipts.
Some input streams include a seven-byte recovery prefix. Assertions run after
every step, including initialization, outside production work counting.

A cfg(test)-only thread-local audit records the actual committed destination
and the harness's original packet origin. Its Vec is reserved before calls,
it records nothing on refusal, and a guard clears it on unwind. No production
field/layout or public hook is added. The observer call is compiled out of the
non-test library and integration-crate library build; it supplies no allocator
acceptance. Expected intervals are derived from the accepted input log, NOT
from current producer destinations. The comparison pins per-receipt origin
multisets/order, exact closed_by receiver/receipt origin, P range inheritance,
all ordinary/loss counter counts/endpoints, recovered bytes and missing sideband.
The audit is test instrumentation, not retained production packet history.

R2 uses real old/sealing/follower packets and an identical-but-distinct explicit
layout context. A cfg(test) private bank-context receiver substitution makes the
unproved-binding case reachable; there is no context-replacement API. The wire
operands and +1 would join if forced to same binding. The actual reducer stores
Unavailable with the actual incoming receipt/source and never sets role 31.

N1 asserts that an actual unknown-channel observation after seal is stored in
the recent JoinState without resolving it or creating a known same-channel
barrier. Exact +1 then installs role 31. Complete core headers always contain
a sequence, so the unavailable-sequence half is explicitly a private scalar-
loss reducer preview on a real reader packet: it yields Unavailable/no role 31,
and final packet revalidation rejects the altered cache before publication.
It is neither a fabricated E3b receipt nor a new partial-header input interface.

Follow-up validation: 879 MSRV workspace/all-features tests pass, including
325 library tests and 16 doctests. Strict Clippy/rustdoc, formatting, trace and
links pass. In separate unfiltered 325-test library runs, Y10 (force the
counterfactual binding guard to Some(true)) is KILLED by the real-reader
binding-receiver fixture; Y14 (omit unknown evidence from the recent JoinState)
is KILLED by the explicit retained-uncertainty assertion. Production source was
restored after each mutation. Executable non-test production code is unchanged.

The [next activation contract](2026-12-03-dynamic-owner-activation-contract.md) makes the dynamic storage transaction
concrete. It preserves this configured bank as the behaviour reference, without
claiming that its fixed N-target iteration certifies a growing host or that a
caller-provided phase seed can replace source/P-derived routing.
