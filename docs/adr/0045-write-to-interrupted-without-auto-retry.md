---
status: accepted
date: 2026-12-09
decision-makers: Joey (owner)
---

# 0045 — Return Interrupted without automatic retry

Under [ADR-0033](0033-owner-signoff-and-independent-ai-interpretation-review.md),
the coordinator relayed this owner choice dated **2026-12-09** for WRT-007/008:

> C: No auto-retry (Recommended)

The public `TmatsDocument::write_to` continues handling legal short writes,
but returns the original `Interrupted` error immediately, without retrying.
Callers own retry. Under WRT-008, the original error kind and cause remain
observable, the source stays unchanged, and bytes already accepted by the sink
are not rolled back.

The decision record is `coordination-work/owner-decisions-2026-11-28.md`
(outside this repository). The date is supplied by the coordinator; its time
zone is not separately specified. This choice approves only this retry policy,
not the wider writing implementation, release readiness or other decisions.
