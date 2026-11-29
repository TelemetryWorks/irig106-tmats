# Memory A owner record and remaining budget brief — 2026-11-29

Decision owner: Joey. Decision date: 2026-11-28. Recorded: 2026-11-29.
Scope: the accounting basis only. No enforcement code changes in this record.

## Relayed owner direction, verbatim

> OWNER 2026-11-28: 'memory A': managed-capacity accounting (the same as core 0.2's model; allocator overhead is outside the budget and reported as uncertainty, with no RSS claim).

The governing decision is recorded under L2-ROB-003; L3-ROB-004 and ROADMAP
point to it. This supersedes the pending A/B choice in the dated
[compaction/model proposal](2026-11-29-compact-regions-and-budget-model.md),
which stays unchanged as history. It does not adopt that draft's unselected
"no numeric default" suggestion or settle atomicity/resume. The independent
review of #125 at `4f41609508fd83b9cb64230e59e3aaab2f91be49` recommended A and
reported consistency with core 0.2; that review is not the owner's signature.

## Remaining owner brief — recommendations, NOT decisions

- **Numeric default:** 256 MiB aggregate managed capacity (configurable), a different finite default, or require an explicit limit; **recommend 256 MiB**, aligning numerically with core's B while charging metadata and all in-scope retained state across channels.
- **Failure atomicity:** reject the entire incoming operation or accept a reported prefix; **recommend all-or-nothing per admission operation**, leaving prior accepted state unchanged and the rejected input/provenance with the caller.
- **Resume:** explicit caller retry after freeing capacity/raising the limit, or make failure terminal for the affected run; **recommend explicit retry**, with no hidden retry/buffer and no requirement to rewind the reader.

## Boundaries needed to understand the choices

These three recommendations remain unsigned; enforcement must wait for the
answers. All-or-nothing refers to one admission operation, not rolling back
a whole file, the core reader or an external stream. A rejected fragment may
not silently leave a prefix in a run. Source disposition and ownership must
be explicit and bounded on failure; keeping rejected input with the caller
is a recommendation here, not an implemented API promise.

The proposed 256 MiB is a resource-policy default, not a standard maximum or
permission to allocate that much metadata before checking. Under any chosen
limit, a semicolon-only input must have metadata charged before acceptance;
a larger permitted source can still be refused because its metadata will not
fit. Tests should use small limits/literal charges to exercise this, not a
128 MiB stress allocation. No numeric limit is approved by listing it here.

Matching core's numeric B does not create a shared ledger or global RSS cap.
The aggregate TMATS domain must account for in-scope retained backing owners,
metadata, provenance, snapshots and error state without accidental duplicate
charges; verify its overlap with core using actual owner/capacity evidence.
Owner Q22's core-credit reserve/reader progress rule stays required. Explicit
retry means caller-directed recovery when the same input/provenance is still
available; it neither invents lost data nor authorizes automatic eviction,
closure, replay or a successful checksum result. The reader's ability to
continue must not depend on repeatedly retrying a budget-blocked operation.

L2-ROB-003/L3-ROB-004 remain unimplemented. Allocator-private overhead remains
outside the chosen managed-capacity budget and must be reported as uncertainty;
no implementation or documentation may turn the choice into an RSS claim.
