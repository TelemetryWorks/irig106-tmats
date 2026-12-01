# Owner provenance C: ADR-0033 approval record

Record author: Codex, tmats maintainer agent, 2026-12-01.
Owner sign-off: **provenance C**, decision dated **2026-11-30**, relayed by the
coordinator **2026-12-01**. Independent check: **the reviewer's concurrence from
#229**, explicitly identified by the coordinator as the ADR-0033 second check.
This attribution records that relay; it does not invent a review commit or
replace independent review of this transcription or subsequent code.

The original [host-provenance question](2026-12-01-owned-core-evidence-contract.md#host-provenance-adr-0033-owner-question-answered)
asked whether bounded summary evidence or lossless per-event history was needed.
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) records the decision
under [ADR-0033](../adr/0033-owner-signoff-and-independent-ai-interpretation-review.md).
The ADR preserves the decision's classes, attachment/payment rule, separate
possible-loss evidence, original-event return and deferred export boundary.
No count-width, overflow, receipt-interval storage layout or missing-offset
representation is selected by this transcription.

## Implementation and verification boundary

This is a decision-record PR, with no executable change. The coordinator
explicitly requires finishing E3b (#237) review before implementing the host
summary slice. The subsequent independent review APPROVED #237 at
`9ef3a91f18a9367ce0bcf919cfb88a12ee6a2aa3`: CI 46583968482 passed 12/12
and CodeQL 46583963274 passed 3/3. It confirmed E3b's source/temporary/retained
transaction and independently killed the in-validation geometry mutant.
That review is separate from provenance C. #237 is now merged as
`ef030dcd088a65bf8eefb5175f8c81586050a0d0`; this decision-record branch is
based on that merged main. No summary code is added by this PR.

After that review, implement the summary under Q9 with fixed storage and zero
per-packet allocation, with setup processing paying retained summary storage.
First public B1c/E3 exposure still requires the committed untimed alloc/realloc
counter in a separate tests/ crate; initialization/setup allocations remain
identified separately, and all first no-text transitions and sustained mixed
traffic must be counted. No library unsafe-policy change, hidden public hook or
new dependency is authorized. Whole-host dispatch, event handling, pool/refill
and bookkeeping remain part of Q9 acceptance.

The owner answer resolves the policy question. It does not certify an existing
summary implementation, complete per-packet provenance, a lossless exporter,
record/revision eligibility or usable N. Any underivable implementation rule
goes through ADR-0033 rather than being attributed to this relay. Registry rows
and comparison/hash gates remain unchanged.

## Validation

Docs-only against main `ef030dcd`, after the approved #237 merge.
Relative Markdown files/anchors, trace freshness and whitespace checks pass.
No build, test, mutant, summary implementation or allocation-measurement claim.
Crate/CLI source, manifests/lock, workflows, requirements/markers and registry
comparison artifacts/hashes are unchanged. The decision is accepted; this
transcription and the future code still receive their own reviews.
