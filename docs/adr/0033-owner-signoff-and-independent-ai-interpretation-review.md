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


[Owner provenance C](../research/2026-12-01-owner-provenance-c.md) records:
owner decision 2026-11-30 (owner local time); #229 concurrence and relay
2026-12-01 (UTC); time zones not otherwise confirmed. The conditional
concurrence was supplied directly to the coordinator before the owner's answer,
together with #229 delta APPROVE `679a0748`; it was input, not a decision or
repository artifact. The record quotes options A/C, the recommendation and the
owner's exact answer including uncertainty, then records the explanation and
unchanged answer. [ADR-0041](0041-bounded-host-provenance-summaries.md) is the
policy; recording it does not implement the summary or satisfy allocation
acceptance. A future export needs its own accounting/scope, pre-initialisation
and separate opt-in approval, and is not the default.

[Owner trust C](../research/2026-12-01-owner-trust-c.md) records the owner's exact reply, relayed tables and independent #250 view (direct input, no repository artifact). Owner 2026-12-01 local time; relay 2026-12-01 UTC; time zones not otherwise confirmed. [ADR-0042](0042-phase-trust-c.md) is accepted policy; executable synthetic guide and concrete phase/storage gates still require implementation/review.

[Owner recipient 2](0043-recording-receipt-summary-recipient.md) records the quoted answer and coordinator wording,
owner decision 2026-12-02 local time; recorded 2026-12-03 UTC; owner UTC
offset not confirmed. The independent #265 view was direct coordinator input
with no repository artifact. The routing-context definition is the coordinator
mapping; late-evidence lifetime is separately labelled a derivation, not owner
approval. The concrete recipient/P/role-31 contract still requires review.

[Public core host choices](0044-public-core-host-thread-safety-and-input-scope.md)
record the coordinator-relayed owner answers dated 2026-12-04: "THREAD-SAFE"
and "ONE INPUT PER HOST" for 0.1. The supplied date's time zone is not separately
specified; the external coordination record is named as plain text in ADR-0044.
These choices do not approve the wider #280 contract or its implementation.
