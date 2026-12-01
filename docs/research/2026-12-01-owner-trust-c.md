# Owner trust C — ADR-0033 approval record

Owner decision 2026-12-01 (owner local time); coordinator relay 2026-12-01
(UTC); time zones not otherwise confirmed. Record author: maintainer agent.
The independent reviewer's #250 view preceded the owner's answer and was
sent directly to the coordinator and maintainer thread, with no repository artifact. Its associated
#250 docs APPROVE head was `1a8d0752ab7eabb9e295321032f92a3c4136f725`;
that head is not an artifact of the separately relayed policy view. It recommended
Q1 C and the Q2 mapping below. This is independent input, not a decision, PR
comment/review or commit. The coordinator changed the initial Q1 A preference
to C because ExactEof is checked against stable source EOF.

The following tables record the options/outcomes that the coordinator relayed
as put to the owner. They are not the verbatim Q1 prompt. The actual prompt
was generic ("a packet"), with no setup-packet-specific scope; its exact
wording and the final Part 1 heading are quoted in the
[chronology below](#exact-q1-wording-and-subsequent-coordinator-ruling).

| Part 1 | As put to the owner |
| --- | --- |
| Last packet in the file (Unconfirmed(ExactEof)) | counts, label kept |
| Streaming with large packets allowed (StreamOptIn) | doesn't count for sealing; bytes kept, never called damaged |
| Any future new case | doesn't count until reviewed |
| WithinSoft and NextHeader | count, as before |

| Part 2 | As put to the owner |
| --- | --- |
| Format1 prefix ordering with a failed DATA checksum | the order fact stands, with a note. This is DERIVED from INT-045/051/034, so record the derivation |
| First-fragment SRCC 1 with DATA Failed | doesn't count |
| NotChecked | doesn't count, labelled "not checked" (Unavailable), not "failed" |
| No DATA checksum present | the bit counts |
| Only the secondary header checksum failed | counts, with a separate note (106-24R1 11.2.1.2 c coverage) |

Under every row: nothing is deleted or relabelled, every finding is reported,
and integrity never makes text Incomplete.

Owner's reply, supplied verbatim by the coordinator:

> If you think this is the correct approach we will go with it - this is mighty confusing. Make sure we have good documentation for this to explain to the user with real CH.10 file break out example data. (in the document, I am not suggesting we have real CH.10 files)

[ADR-0042](../adr/0042-phase-trust-c.md) records the accepted mapping and the
derivation. [The user guide](../guide/time-seal-trust.md) is synthetic and
hand-built, not a claim of real recording coverage. Every current-core row
must be byte-generated and assert actual tmats readings; a future unknown
Authorization cannot be fabricated as a current 0.3.0 reader outcome and must
be labelled hypothetical with the production default-branch test identified.
The concrete final phase role inventory, storage/source composition, atomic
multi-owner publication, allocation and whole-path work gates remain separate
implementation obligations. No placeholder trusted flag or Complete authority.


## Executable local scope and remaining transition gate

The private phase_trust module now composes the accepted local dimensions
from the actual BoundSetupFields/BoundMarkerGuards and original PacketInfo.
It allocates/stores no packet body, mutates no phase or ledger and supplies no
public trusted flag. Its original source/context checks are revalidated.
The first-SRCC proof excludes failed/not-checked DATA but does not consult the
setup secondary checksum. Prefix ordering reads the actual primary type.
Marker support consumes all previously reviewed structural and applicable
checksum dimensions plus trust C's admission mapping; clock/channel findings
remain separate. Raw sideband is kept on the actual source, not filtered.

The whole guide is regenerated from ten synthetic cases and fails snapshot
comparison on drift. Supported current-core authorizations use actual
WholePacketReader outcomes, including seek-checked stable EOF. A hypothetical
future variant cannot be emitted by core 0.3.0; that row explicitly separates
the actual ordinary packet outcome from a test of the production unknown-case
fallback. Wildcard dispatch to a nonexistent core variant is not claimed as
runtime coverage or forged with a PacketInfo constructor.

The named finite role inventory and concrete atomic phase storage/transaction
still require their #250 construction review before trust-consuming transition
implementation. Local supports_seal/supports_srcc results are not phase
adoption, Complete, governing, registry activation or usable-N authority.

## Initial validation before the main merge

783 workspace/all-features tests pass on MSRV 1.85, including 229 library
tests and 16 doctests. Focused tests/snapshot comparison pass again after
lint-style and explanatory guide edits. Formatting, warning-denied Clippy
and rustdoc, trace freshness, relative link/anchor and whitespace checks pass.
No dependency/workflow/public-export/unsafe-policy/registry changes.

Twelve compiled local-trust mutations were killed in separate unfiltered
library runs (229 tests each): withhold ExactEof; accept StreamOptIn; label
NotChecked Failed; accept failed DATA; erase ordering on failed DATA; let a
setup-secondary failure veto SRCC; accept failed marker secondary; accept
unchecked marker DATA; skip marker receiver/context validation; skip setup
binding validation; use SRCC zero; and make the future fallback support trust.
Source was restored before final checks. No integration-under-mutants or
runtime dispatch of a nonexistent future Authorization variant is claimed.
No phase-transition, allocation/work gate or usable-record acceptance follows
from these local-view/guide tests.

## Review revision: guide and explicit composition

The first-fragment framing requirement is recorded explicitly as a derived
composition in [ADR-0042](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition),
not as wording separately shown to the owner. Example 10 asserts that a
StreamOptIn first setup packet retains SRCC=1 and Verified DATA but cannot
establish positive first-bit proof. The full guide now includes an overview,
case table, glossary, per-example introductions, complete field/trailer
annotations and adjacent hash-verified standard citations, separately labelled
from project policy. The [source audit](2026-12-01-trust-guide-source-audit.md)
records the checked PDF passages. Large time fixtures are labelled as deliberate
size-limit stress cases, not conforming recordings. The secondary-only fixture
has zero reserved bytes so its only illustrated defect is its checksum.

### Revision validation after main merge

796 workspace/all-features tests pass on MSRV 1.85 (242 library tests and
16 doctests). The R5/P1 framing-conjunct mutant is killed by example 10.
P10/P14 cached-projection mutants are killed by corruption-seam assertions
while the real bound source remains valid. Each mutation was run separately
against the unfiltered 242-test library target; source was restored afterwards.
Formatting, warning-denied Clippy, trace freshness, relative links/anchors
and whitespace checks pass. This is local evidence; full CI at the revised
head is required separately, including macOS and i686.

### Exact Q1 wording and subsequent coordinator ruling

What the owner was shown on **2026-12-01 (owner local time)**, in the
coordinator's words, supplied verbatim by the coordinator:

> Q1 — size not fully confirmed. Sometimes core reads a packet fine, but couldn't double-check its size: it was the last packet in the file, or the input was a stream where you allowed large packets. Should that alone stop tmats from using the packet to place a seal?

The final summary's Part 1 heading, verbatim:

> Part 1 — packets whose size core couldn't fully double-check.

That wording was generic ("a packet"); it did not mention setup packets
specifically. After the first #258 review, the coordinator told the owner,
verbatim as relayed:

> I ruled to keep it: your "trust C" Part 1 applies to any packet used to place a seal, setup packets included. It'll be documented as following from your decision, with its own worked example in the guide and a test.

The owner **did not object and did not explicitly approve**. This is a
coordinator ruling layered on the owner's generic Q1 wording, reported to
the owner without objection, not an explicit owner approval of setup-packet
scope. Owner-question time is local; the clarification is relayed on
2026-12-01 UTC; time zones are not otherwise confirmed.

Guide example 10 and its P1-killing assertion exercise this derived
composition. Phase role 25 cites the same ADR-0042 derivation.

### Guide R7/R8 precision delta

The generator explicitly labels example 10's channel-7 setup as a deliberately
non-conforming reader-admission stress case, cites §11.2.1.1 b(2), p.11-5 beside
its bytes, and distinguishes the ordinary conforming channel-0 setup allowance.
The guide separates the owner-approved tables from the recorded derivations;
example 10 states that its composition was not separately shown to the owner.
The coordinator's 2026-12-01 UTC relay ruling is identified in ADR-0042.
Filler singular/plural and the flag-bit-6 IPTS wording are corrected too.
