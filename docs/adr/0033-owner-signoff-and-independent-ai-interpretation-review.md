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
