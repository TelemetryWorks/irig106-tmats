# Owner provenance C: ADR-0033 approval record

Record author: maintainer agent, 2026-12-01.

## Sign-off, independent check and time bases

Owner sign-off: **provenance C**. Owner-reported date: **2026-11-30**;
owner timezone is **unconfirmed**. Coordinator relay recorded **2026-12-01
UTC**; the coordinator's source timezone is not confirmed. The independent
reviewer states that the conditional concurrence was provided to the
coordinator **for that owner decision on 2026-12-01 UTC**, preceding or
accompanying the decision. These different calendar/time bases do not establish
a day gap or that the independent check followed the owner decision.

The check was **conditional concurrence**, “concur with the bounded option,
under these conditions …”, sent directly to the coordinator together with the
#229 delta APPROVE at `679a0748d45f0cd699f06759b4310b3752f0dbd2`.
It was input to the owner decision, not itself a decision. It is **not a PR
comment, repository review or commit**; there is **no repository artifact to
link for that concurrence**. The hash identifies the accompanying code/delta
approval, not a committed policy approval. The reviewer's #238 clarification
is the source for these distinctions and the independent-check UTC date.
ADR-0041's policy corresponds to the concurrence conditions, including the
future export's own accounting/scope, pre-initialisation and non-default status.

The original [host-provenance question](2026-12-01-owned-core-evidence-contract.md#host-provenance-adr-0033-owner-question-answered)
asked whether bounded summary evidence or lossless per-event history was needed.
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) records the decision
under [ADR-0033](../adr/0033-owner-signoff-and-independent-ai-interpretation-review.md).

## Relayed owner direction, verbatim

The following is the complete available coordinator relay, including its
definition of provenance C. The export accounting/scope and pre-initialisation
conditions above come from the independent check; they are not inserted into
this quote of the coordinator's words.

> Coordinator: OWNER DECISION under ADR-0033, 'provenance C' (2026-11-30). The independent check is the reviewer's concurrence from the #229 review.
>
> The decision:
>
> - The host satisfies INT-011 provenance with a bounded summary: the three transition witnesses in full, plus fixed-size labelled per-class counts (other channel, unknown channel, pre-start/post-stop repeats) with first and last original byte offsets. These attach to each setup text receipt and are paid for by setup processing.
> - The summary is labelled as a summary, never as complete per-packet provenance.
> - Possible-loss evidence (skipped bytes before a packet, unconfirmed size admission, unreadable channel or sequence fields) is counted and located separately, never folded into ordinary counts.
> - Every event is still returned to the caller with its original evidence before the packet is reused.
> - A lossless per-event export is NOT built now. It's only a future, separately approved opt-in with a caller-supplied, allocation-free writer.

**Source text still needed:** the separate option-C prompt/definition as
originally put to the owner has not been supplied in this thread or repository.
The relay above is not claimed to reproduce that earlier prompt. Add its exact
text, or the coordinator's confirmation that the quoted definition is the same
wording shown to the owner, before closing that part of the record check. Do
not reconstruct the owner's original options from the reviewer's conditions.

No count-width, overflow, receipt-interval layout or missing-offset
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


Review correction at #238: the reviewer requested precise concurrence/time-base
attribution and the export's own accounting/scope, pre-initialisation and
non-default conditions. Those are restored. The available coordinator relay is
quoted without inserting reviewer conditions into the owner's words. The
separate original option-C prompt remains explicitly unavailable, pending the
coordinator's source text or confirmation of identical wording.
