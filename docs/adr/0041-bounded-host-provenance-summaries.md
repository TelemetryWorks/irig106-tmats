---
status: accepted
date: 2026-11-30
date-basis: owner local time; time zones not otherwise confirmed
decision-makers: Joey (owner)
---

# 0041 — Bounded host provenance summaries (provenance C)

Owner decision **2026-11-30 (owner local time)**; #229 concurrence and relay
**2026-12-01 (UTC)**; **time zones not otherwise confirmed**. The independent
conditional concurrence was sent directly to the coordinator before the
owner's answer, together with #229 delta APPROVE `679a0748`. It was input,
not a decision, PR comment, repository review or commit; no repository artifact
exists for it. The calendar labels do not imply a day gap. The policy below
corresponds to those conditions under
[ADR-0033](0033-owner-signoff-and-independent-ai-interpretation-review.md).

The [approval record](../research/2026-12-01-owner-provenance-c.md) quotes
options A/C and the coordinator's recommendation as put to the owner. The
owner replied verbatim:

> I am not sure the consequences of my selection but I will say "provenance C"

The coordinator then explained the bounded summary, the caller's ability to
retain full history, re-reading packets from the recording and a possible
later opt-in lossless export. The owner did not change the answer. The stated
uncertainty is retained as part of the sign-off.

Attachment/payment and export accounting/scope/pre-initialisation come from
the independent conditional concurrence and refine option C; they were not
separately quoted to the owner and grant no extra permission.

The host satisfies INT-011 provenance with a bounded summary: the three
transition witnesses in full, plus fixed-size labelled per-class counts for
other channel, unknown channel and pre-start/post-stop repeats, with first and
last original byte offsets. These attach to each setup text receipt and are
paid for by setup processing.

The summary is labelled as a summary, never as complete per-packet provenance.
Possible-loss evidence—skipped bytes before a packet, unconfirmed size admission,
and unreadable channel or sequence fields—is counted and located separately,
never folded into ordinary counts. Every event is still returned to the caller
with its original evidence before the packet is reused.

No lossless per-event export is built now. It is only a future, separately
approved opt-in with its own accounting and scope and a pre-initialised,
caller-supplied allocation-free writer. It is not the default and grants no
Q9 or managed-budget exemption.
