---
status: accepted
date: 2026-11-30
date-basis: owner-reported date; timezone unconfirmed
decision-makers: Joey (owner)
---

# 0041 — Bounded host provenance summaries (provenance C)

Owner decision **provenance C**: owner-reported date 2026-11-30 (timezone
unconfirmed); coordinator relay recorded 2026-12-01 UTC (source timezone
unconfirmed). Under [ADR-0033](0033-owner-signoff-and-independent-ai-interpretation-review.md),
the independent check was conditional concurrence sent directly to the
coordinator for that decision on 2026-12-01 UTC, preceding or accompanying it.
It accompanied #229 delta APPROVE `679a0748`, but is not a PR comment, review
or commit; no repository artifact exists for the concurrence. Calendar labels
do not imply a day gap. See the [approval record](../research/2026-12-01-owner-provenance-c.md)
for the verbatim available relay and the missing earlier option-C prompt.
The policy below corresponds to the independent concurrence's conditions.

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
caller-supplied allocation-free writer. It is not the default.
