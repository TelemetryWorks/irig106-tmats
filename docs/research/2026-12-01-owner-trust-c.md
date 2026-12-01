# Owner trust C — ADR-0033 approval record

Owner decision 2026-12-01 (owner local time); coordinator relay 2026-12-01
(UTC); time zones not otherwise confirmed. Record author: maintainer agent.
The independent reviewer's #250 view preceded the owner's answer and was
sent directly to the coordinator, with no repository artifact. It recommended
Q1 C and the Q2 mapping below. This is independent input, not a decision, PR
comment/review or commit. The coordinator changed the initial Q1 A preference
to C because ExactEof is checked against stable source EOF.

As relayed by the coordinator, the owner was shown these tables:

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
