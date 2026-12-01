---
status: accepted
date: 2026-11-30
decision-makers: Joey (owner)
---

# 0041 — Bounded host provenance summaries (provenance C)

Owner decision **provenance C**, 2026-11-30, relayed by the coordinator
2026-12-01 under [ADR-0033](0033-owner-signoff-and-independent-ai-interpretation-review.md).
The independent check is the reviewer's concurrence from #229, as identified
in the coordinator relay. See the [approval record](../research/2026-12-01-owner-provenance-c.md).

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
approved opt-in with a caller-supplied, allocation-free writer.
