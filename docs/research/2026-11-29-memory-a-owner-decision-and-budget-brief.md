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

- **Numeric default:** 256 MiB (core's number, but short-attribute maximum-size setups may be refused), a larger finite default such as 384 or 512 MiB (fewer refusals, more memory; retained-state headroom still needed), or explicit-only (no surprise default, more caller work); **recommend configurable 256 MiB**, with that refusal tradeoff visible.
- **Failure atomicity:** all-or-nothing admission (prior state unchanged, caller must retain/retry rejected input) or reported prefix (keeps some progress but leaves a partial run under INT-034/045 cut rules); **recommend all-or-nothing per operation**.
- **Resume:** explicit retry after capacity relief (recoverable, but caller retains input/provenance and coordinates recovery) or terminal failure for the affected run (simpler lifecycle, but a transient squeeze loses that channel's run); **recommend explicit caller retry**.

## Numeric tradeoff: matching core's number is not matching its charge

Review input from #126's independent check: core 0.2 defaults P = H = 128 MiB
and B = 256 MiB. Core's B charges packet blocks; the TMATS domain additionally
charges region metadata over retained text/backing owners. For a simplified
128 MiB setup-text example with mean physical attribute length L (including
its semicolon), nominal managed charge is approximately
`128 MiB * (1 + 24 / L)` on the measured 64-bit region layout.

| Mean bytes per attribute L | Nominal text + region metadata |
| --- | --- |
| 48 | 192 MiB |
| 32 | 224 MiB |
| 24 | 256 MiB |
| 20 | 281.6 MiB (about 282) |
| 16 | 320 MiB |
| 12 | 384 MiB |

These illustrative charges exclude other open channels, provenance,
snapshots, inline state, spare capacity and additional retained owners/copies.
Thus a 256 MiB TMATS default can refuse a legal, core-accepted maximum-size
setup with attributes averaging under roughly 24 bytes; at 24 bytes the
nominal model already leaves no headroom. This is an operational resource
refusal, not a claim that the TMATS or recording is malformed.

A larger finite default sized from H, for example at least `3 * H` (about
384 MiB), accommodates the nominal 12-byte case for one channel, but needs
additional headroom for other retained state. A 512 MiB option provides another
128 MiB of headroom beyond that nominal case, at a higher permitted-memory cost. It reduces refusals at the
cost of more permitted memory, and does not guarantee admission for every
legal maximum-size setup or all concurrent channels. Explicit-only limits
avoid a surprising built-in refusal threshold but add configuration work for
callers. The 256 MiB recommendation stays unsigned, with these costs exposed.

## Boundaries needed to understand the choices

These three recommendations remain unsigned; enforcement must wait for the
answers. All-or-nothing refers to one admission operation, not rolling back
a whole file, the core reader or an external stream. A rejected fragment may
not silently leave a prefix in a run. Source disposition and ownership must
be explicit and bounded on failure; keeping rejected input with the caller
is a recommendation here, not an implemented API promise.
Prefix acceptance would leave a partial run requiring the existing INT-034/045
cut/completeness safeguards; it cannot silently become usable or be rejoined
across a closure boundary. A terminal-run policy would give up assembly
continuity after a possibly transient budget squeeze, not authorize silent
byte/provenance loss, eviction or invented EOF/finality.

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
