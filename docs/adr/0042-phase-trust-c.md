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
quoted to the owner. The coordinator ruled on 2026-12-01 (UTC relay) that trust C Q1's framing
dimension applies to **any packet used in the phase proof**, including the
first setup packet. This records the coordinator's scope ruling layered on
the owner's answer; it does not assert that the owner separately saw that
exact scope sentence. The retained owner-question tables remain the record
of the questions as relayed. INT-045 says an unreadable or untrusted
first-fragment SRCC does not establish eligibility; together these supply
the framing requirement for the packet carrying that bit. Therefore StreamOptIn on that
setup packet withholds the proof even when DATA is Verified. A later trusted
time packet cannot repair the missing first-fragment proof. The no-DATA-check
row permits that integrity dimension only; it does not waive framing or any
other guard.

[Synthetic example 10](../guide/time-seal-trust.md#synthetic-example-10-the-first-setup-packet-also-needs-framing-support)
exercises this composition with a real oversoft StreamOptIn setup packet,
SRCC Present(true), Verified DATA and a separately supported time packet.
All bytes/readings remain visible; withholding this proof is neither damage,
quarantine nor text Incomplete.
