# Owner provenance C: ADR-0033 approval record

Record author: maintainer agent, 2026-12-01.

## Sign-off, independent check and time bases

Owner decision **2026-11-30 (owner local time)**; #229 concurrence and relay
**2026-12-01 (UTC)**; **time zones not otherwise confirmed**. The conditional
concurrence came **before the owner's answer**, as the coordinator confirms.
The local/UTC calendar labels do not imply that the check followed the answer.

The check was **conditional concurrence**, “concur with the bounded option,
under these conditions …”, sent directly to the coordinator together with the
#229 delta APPROVE at `679a0748d45f0cd699f06759b4310b3752f0dbd2`.
It was **input, not a decision**. It is **not a PR comment, repository review or
commit**; there is **no repository artifact for that concurrence**. The hash
identifies the accompanying delta approval, not a committed policy approval.
ADR-0041's policy corresponds to the conditions, including the future export's
own accounting/scope, pre-initialisation and non-default status.

The original [host-provenance question](2026-12-01-owned-core-evidence-contract.md#host-provenance-adr-0033-owner-question-answered)
and the coordinator's subsequent source relay establish the context for
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) under
[ADR-0033](../adr/0033-owner-signoff-and-independent-ai-interpretation-review.md).

## Options and recommendation as put to the owner, verbatim

Source: coordinator's clarification of the owner-local 2026-11-30 exchange.
The following quoted text is supplied verbatim by the coordinator; it is not
reconstructed from the independent reviewer's conditions.

Option A:

> summary only. tmats keeps the three packets that actually changed the setup's state, in full. For everything else it keeps labelled counts and file-offset ranges. Memory use is fixed and small. Per-packet detail isn't stored, but every packet is still in the file and can be re-read.

Option C:

> A, plus each packet's details go to your program as they happen. tmats keeps only the small summary from A. Every packet, with its full original details, is still handed to whatever program is using tmats, at the moment it's read, so that program can keep a full history in its own memory if it wants one.

After relaying the reviewer's view, the coordinator wrote:

> So my recommendation is now provenance C with those two conditions: tmats keeps the bounded, labelled summary, and every packet's details still go to the calling program as they happen.

The coordinator identifies the two conditions as: (1) the counts and offset
ranges must be labelled as a summary, never as complete per-packet history;
(2) skipped bytes, sizes that could not be confirmed and unreadable fields are
never folded into ordinary counts; they stay separately counted and located.

## Owner's answer, verbatim, and subsequent explanation

> I am not sure the consequences of my selection but I will say "provenance C"

The stated uncertainty is part of the sign-off and is retained as given.
The coordinator then explained the consequences: the summary is bounded;
the caller can keep a full history; packets remain re-readable in the recording;
and a lossless export can be added later as an opt-in. The coordinator reports
that the owner **did not change the answer**. This account of the explanation
is a relay, not a claimed verbatim quotation of wording not supplied.

The separately specified export conditions remain: no exporter now; any future
lossless export needs its own accounting and scope, a pre-initialised
caller-supplied allocation-free writer and separate opt-in approval. It is not
the default or a Q9/managed-budget exemption. The original option-C wording
about what the calling program may retain is not permission to add an unbounded
TMATS-owned history or to bypass those conditions.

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


Review correction at #238: the coordinator has now supplied the original
options/recommendation, the owner's exact answer including uncertainty, the
subsequent explanation and unchanged answer, and confirmed local/UTC time
bases and ordering. These replace the earlier explicitly missing-source note.
The decision stands; implementation and allocator gates remain separate.
