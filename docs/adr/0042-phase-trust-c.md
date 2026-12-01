---
status: accepted
date: 2026-12-01
date-basis: owner local time; coordinator relay 2026-12-01 UTC; time zones not otherwise confirmed
decision-makers: Joey (owner)
---

# 0042 — Phase framing and first-fragment trust (trust C)

Owner decision **2026-12-01 (owner local time)**; coordinator relay
**2026-12-01 (UTC)**; **time zones not otherwise confirmed**. Under
[ADR-0033](0033-owner-signoff-and-independent-ai-interpretation-review.md), the
independent check is the reviewer's #250 view (Q1 C; Q2 as below), supplied
directly to the coordinator and maintainer thread, with no repository artifact. The accompanying
docs APPROVE was at #250 head `1a8d0752ab7eabb9e295321032f92a3c4136f725`;
that hash identifies the docs head, not a published policy concurrence. It was input before
the owner's answer, not a PR comment/review/commit. The coordinator initially
favoured Q1 A, then changed to C on the evidence that ExactEof is seek-checked
stable EOF. The [approval record](../research/2026-12-01-owner-trust-c.md)
records the tables as relayed; draft/record author: maintainer agent.

The owner replied verbatim:

> If you think this is the correct approach we will go with it - this is mighty confusing. Make sure we have good documentation for this to explain to the user with real CH.10 file break out example data. (in the document, I am not suggesting we have real CH.10 files)

The uncertainty and the documentation requirement are retained. The required
[user guide](../guide/time-seal-trust.md) uses explicitly synthetic, hand-built
Chapter 10 packet breakouts, generated and checked by executable tests.

| Delivered size authorization | Phase framing dimension |
| --- | --- |
| WithinSoft | Supports |
| NextHeader | Supports; following-header location retained |
| Unconfirmed(ExactEof), last packet in file | Supports; qualification retained |
| StreamOptIn, large streaming packets allowed | Does not support sealing; bytes kept, never called damaged |
| Any future new case | Does not support until reviewed |

| Setup evidence | Result |
| --- | --- |
| Format1 prefix ordering, failed DATA checksum | Ordering fact stands, with a note; DERIVED from INT-045/051/034 |
| First-fragment SRCC 1, DATA Failed | Does not establish eligibility |
| First-fragment SRCC 1, DATA NotChecked | Does not establish eligibility; labelled not checked / Unavailable, not failed |
| First-fragment SRCC 1, no DATA checksum present | Literal bit supports this dimension |
| First-fragment SRCC 1, only secondary checksum failed | Supports this dimension; separate note; secondary coverage is 106-24R1 11.2.1.2 c |

For the derived ordering row, INT-045's initial-prefix ordering predicate
names header type 0x01. The DATA checksum excludes the primary header and
covers the CSDW/body plus filler (106-24R1 11.2.1.4, p.11-11). INT-045's
checksum trust requirement applies to marker guards; INT-051 prohibits silent
quarantine, and INT-034 says admitted available text is not made Incomplete
by DATA Mismatch/NotChecked alone. Therefore a failed or unchecked DATA checksum
does not erase the readable Format1 header ordering fact. This does not waive
separate framing, prefix inventory, source/binding or session-start proof.

Secondary checksum coverage excludes the setup CSDW: 106-24R1 11.2.1.2 c
covers secondary-header bytes excluding its checksum word. Consume core's
selected RDG-008 reading; do not select or OR the alternative word reading.

Under every row nothing is deleted or relabelled, every finding is reported,
and integrity never makes text Incomplete. These mappings fill the trust
scope gaps; all other signed phase/marker guards, cut/ambiguity precedence,
source/profile binding and later record/governing rules stay in force. They
supply no Complete, usable operand, registry activation or public caller flag.

## Derived first-SRCC framing condition

The first fragment's own framing dimension must support the positive SRCC
proof, in addition to a literal SRCC=1 and satisfactory applicable DATA
integrity. This is a **derived composition**, not an extra row separately
quoted to the owner. It is a **coordinator ruling layered on the owner's
generic Q1 wording**, reported to the owner without objection and **not
explicitly approved by the owner**.

The tables above summarize the accepted options/outcomes. The actual Q1
prompt and final Part 1 heading were generic; neither mentioned setup packets
specifically. Their wording is distinct from the later scope ruling.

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

The [approval record](../research/2026-12-01-owner-trust-c.md#exact-q1-wording-and-subsequent-coordinator-ruling)
preserves this chronology alongside the original tables and owner answer.
INT-045 says an unreadable or untrusted first-fragment SRCC does not establish
eligibility; together with the coordinator's scope ruling this supplies the
framing requirement for the packet carrying that bit. Therefore StreamOptIn
on that setup packet withholds the proof even when DATA is Verified. A later
trusted time packet cannot repair the missing first-fragment proof. The
no-DATA-check row permits that integrity dimension only; it does not waive
framing or any other guard.

[Synthetic example 10](../guide/time-seal-trust.md#synthetic-example-10-the-first-setup-packet-also-needs-framing-support)
exercises this composition with a real oversoft StreamOptIn setup packet,
SRCC Present(true), Verified DATA and a separately supported time packet.
All bytes/readings remain visible; withholding this proof is neither damage,
quarantine nor text Incomplete.
