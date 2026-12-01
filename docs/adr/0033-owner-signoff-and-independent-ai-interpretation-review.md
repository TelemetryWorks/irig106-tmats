---
status: accepted
date: 2026-11-21
decision-makers: Joey
---

# Owner sign-off and an independent AI check approve interpretations

Owner decision, 2026-11-21: replace ADR-0022's two-human review rule with
one human sign-off by the owner plus an independent AI reviewer as a second,
non-human check. Agents draft each interpretation with citations; the owner
signs it. Record the draft author, owner sign-off and independent AI review.

This supersedes the two-human rule wherever earlier ADRs refer to it,
including ADR-0024, ADR-0025, ADR-0027 and ADR-0031. Source citations,
source-hash freshness, written analysis and testing obligations remain.
A source change still requires re-review under the revised rule.

INT-011's [owner-signed damaged A clarification, 2026-11-29](../research/2026-11-29-int011-damaged-a.md) records the verbatim relay; the clarification independently CONCURS at #156 `0ad21bbcef99168edc8d41555e0502ea486172d3`. The test-only PR delta APPROVE at #156 `c4f55fec54626ed165bf4759a0ea0ebd1704bacd` is merged.


[Owner provenance C](../research/2026-12-01-owner-provenance-c.md) records the
owner-reported decision date 2026-11-30 (timezone unconfirmed) and relay recorded
2026-12-01 UTC (source timezone unconfirmed). The independent conditional
concurrence was supplied directly to the coordinator for that decision on
2026-12-01 UTC, preceding or accompanying it, together with #229 delta APPROVE
`679a0748`; it was input, not a decision or repository artifact. Calendar labels
do not establish a day gap. The record quotes the available relay and marks
the earlier option-C prompt as still needed. The policy is in
[ADR-0041](0041-bounded-host-provenance-summaries.md); recording it does not
implement the summary, satisfy allocation acceptance or approve a per-event
export. A future export needs its own accounting/scope, pre-initialisation and
separate opt-in approval, and is not the default.
