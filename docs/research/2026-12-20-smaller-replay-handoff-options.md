# Owner options: a smaller qualified replay handoff

Date: 2026-12-20. **OWNER decision paper, not a replacement contract.**
Prepared under the coordinator's sequential plan after #306. There is no owner
answer to the options below. This paper changes no accepted contract, public
API, requirement, release scope, test marker or behavior and authorizes no code.

## Plain-English summary

An analyst extracting setup text needs two things together: the original
bytes, and an honest account of what those bytes mean and how much reached
the output. “Written successfully” must not mean “complete configuration”.
A failed write must keep its original error and the amount already accepted.

The reviewed #294 design supplies this through nine new public types. A
smaller alternative keeps the same safety facts in **one report**, with six
new types. It folds qualification/progress wrappers (separate objects for
quality facts and byte counts) into that report, and reuses seal/terminal views
(existing evidence of how the text was closed). Callers keep the whole report,
including its original error, until reporting finishes, with less flexibility.

B needs a replacement contract and renewed lifetime/allocation review before
any code; the proof load is unchanged, so the saving is modest. Neither option
alone supplies the pre-write eligibility check for `extract --strict`. Neither
exposes a list of pending field definitions; that list must report unavailable.

**Recommendation: choose B as the direction for a replacement contract, not
as implementation approval.** Keep A if a concrete caller needs its detached
qualification/error/progress parts. Do not reduce safety facts to save types.

## 1. Why revisit the surface

The [#300 practicality audit](2026-12-13-cli-practicality-audit.md#open-owner-scope-items--recommendations-only)
identified the nine-type design as over-specified for the intended CLI task,
not as a defect in byte replay. No implemented public replay API or adopter
requires compatibility with that proposed surface yet. The existing
[#294 contract](2026-12-10-public-replay-qualification-contract.md) remains the
reviewed reference unless the owner chooses to replace it through review.
Its merged SHA accessor is `(ReadingStatus, Option<Reason>)`; the old enum
draft is not an alternative accepted contract.

The immediate scenarios are:

- `show --raw`: deliver the selected frozen setup text and its qualifications.
- `extract`: deliver those same bytes to the chosen destination and report
  cut/ambiguity/unavailability and output progress. On multi-record input,
  owner Q-A requires `--record N` for these byte modes.
- On a short write followed by an error, tell the analyst exactly what was
  acknowledged, preserve the cause, and leave the source unchanged.

File identity/overwrite handling, report destination and exit precedence stay
with the [CLI contract](2026-12-12-cli-command-schema-contract.md). In particular,
owner Q-F routes the report to stderr when stdout carries bytes; this paper
neither adds that exception nor changes it. There is no normalization, stamp,
new checksum calculation or new semantic assessment in either option.
The standard's byte domains are traced in #294 and the
[private replay contract](2026-12-09-paged-lossless-replay-contract.md); IRIG
106 does not prescribe Rust report types. This is a product/API choice, not
an interpretation of a new standard rule.

## 2. Options side by side

**A — retain #294:** implement its nine-type contract only after the owner's
explicit go-ahead. Preserve its separate affine qualification and copyable
progress value, plus its consuming three-part handoff.

**B — one indivisible report:** reopen the contract for the six-type surface
below. Keep all qualification facts; move their accessors and the progress
accessors onto Report. Do not implement this sketch from the paper.

| Decision area | A: reviewed #294, nine types | B: smaller proposal, six types |
| --- | --- | --- |
| New structs | Workspace, Report, Qualification, Progress | Workspace, Report |
| New enums | Delivery, Structure, Aggregate, Closure, Reason | Delivery, Structure, Aggregate, Reason |
| Existing types reused | Record, Terminal, ReadingStatus, Span, ManagedBudget, Error | The same, plus the existing core_host::Seal view instead of a new Closure enum |
| New Record entry point | One replay_to method, with caller's writer and admitted workspace | Same single-call shape; name/signatures require the replacement contract |
| Where qualifications live | Report borrows/exposes Qualification; Qualification can escape via into_parts | Report itself holds the source/snapshot binding and exposes the qualification facts |
| Where progress lives | Copy Progress, detachable by into_parts | acknowledged_bytes, write_calls and prefix_is_exact accessors on Report; callers may copy the numbers |
| I/O outcomes | Typed Delivery::Accepted / Refused(Reason) / Failed(original io::Error) | Keep that same typed distinction; do not replace it with booleans, nested Options or strings |
| Errors after returning | Original io::Error owned in Delivery; into_parts can move it out with qualification and progress | Original io::Error owned in Report's Delivery, inspected by reference; return/retain the whole Report to retain ownership |
| Taking the result apart | into_parts returns all three pieces together; Qualification alone retains the loan | No into_parts, take_error, conversion to io::Result<()> or outcome-only consuming accessor in the initial surface |
| Closure information | New Closure enum plus actual closure_terminal | Optional time-seal and actual closure-terminal views, using existing Seal/Terminal types; not inferred from the Host's latest terminal |
| Cut/ambiguity/unavailable detail | Typed Structure and Aggregate, located cut, uncertainty flags, all eleven Reasons | Same facts and typed enums/reasons, directly on Report; no summary-only loss of evidence |
| Borrow duration | Qualification pins the record/workspace; detached Delivery/Progress are loan-free | Whole Report pins them, including while holding an error; child views borrow Report |
| Intended convenience | General library callers retaining/rearranging report parts | CLI examines a report, renders it, selects an exit class, then drops it |
| Proof obligations | #294's source binding, allocator extension, I/O, lifetime and qualification gates | Same obligations, with revised lifetime/surface pins; fewer facade types are not permission to delete a gate |
| Measured runtime saving | Not implemented; none measured | Not implemented; none claimed. The private engine/version bank is unchanged |

B removes **Qualification, Progress and Closure** from the proposed *new public
surface*, not from the information carried. It does not make an existing type
private, remove an implemented API or simplify the frozen internal architecture.
Moving getters rather than creating more wrappers is a modest surface reduction;
it is not evidence of lower managed charge or a speedup.

### What B would still expose

This is a concept inventory, **not a rustdoc/signature contract**:

- Workspace: explicit admission and its exact managed charge.
- Report: the same owner's Record view, current snapshot ordinal, Structure,
  Aggregate, located cut, structural-split and premature-seal uncertainty,
  actual closure evidence, registry-basis display label, unavailable Reasons,
  and separate SHA status/reason. Like A, the initial proposal has no Complete
  variant; any future addition requires the real prerequisites and review.
- Report: borrowed typed Delivery plus the three progress quantities. Report
  and Workspace have private construction/state; Report is must-use. Returned
  errors are the original std::io::Error, with no wrapping, cloning or loss of
  kind, OS code, cause or identity.
- The four enums: the #294 meanings and its eleven exact Reason display strings.
  Growth-prone enums remain non-exhaustive. No enum Debug text is a wire schema.
  Stateful/loaned objects retain bounded Debug, without Clone/Copy or dumping
  source/error payloads; only explicit scalar accessors yield copyable values.

For a valid frozen source, exactly one actual closure applies: the time-seal
view or closure-terminal view. For an open/source refusal, both are absent
and the actual refusal reason stays explicit. A terminal observed later must
not replace an older time seal's closure. The later contract must bind the
time-seal view to the snapshot's actual closure: Record::seal() exposes a phase
seal and cannot be substituted without proving it is that same closure for
this revision. Reusing existing views does not permit guessing closure from
whichever Host event is easiest to query.

No string-parsing qualification API, unqualified source handle, public internal
snapshot/page-store type or forgeable owner-number factory is proposed.
All new types and returned iterators remain Send + Sync per ADR-0044, without
requiring the writer to be Send. A private implementation must prove lifetimes
in safe Rust; this document is not such a proof.

## 3. Safety and information that neither option may trade away

Both must keep L3-WRT-005's qualification **with every returned outcome**,
not just success. An I/O error alone is insufficient. The facts come from the
same live-borrowed R3c revision and current R4/R5 snapshot, captured before the
first sink call. Open owners refuse with BytesNotFrozen and zero calls;
missing/misbound source refuses with RequiredSourceUnavailable, never guessed
bytes. Equal text, channel, active slot or a saved scalar is not source identity.

Frozen cut, ambiguous, XML, unsupported, registry-pending and failed-DATA
owners still replay their retained bytes under the existing byte-access policy.
Cut remains fully blocking for semantic use, including beside Ambiguous;
termination or successful delivery never claims Complete/governing/verified.
The existing eleven reasons retain distinct meanings. For registry readiness,
both A and B expose only the coarse PendingReviewedRegistry reason: Reason is a fieldless enum,
not a per-definition or capability payload. #294 keeps those detailed private
prerequisites private; neither option exposes their enumeration.
[Schema 1.0](../schema/tmats-report-1.0.md)'s Qualification.registry_pending must
therefore render as an **unavailable** collection, with its actual existing
reason, until a separate additive public facet is contracted and implemented.
An empty items
array is not a complete-empty or ready result. The registry remains static
per library version; no global ready flag or rewritten structural snapshot is
introduced.

SHA stays separate from the original receipt DATA state (trust C). NotChecked
is unavailable, never Failed. Absent DATA satisfies ADR-0042's DATA condition
without inventing Passed. Neither replay, a digest spelling nor a flex result
clears SHA/registry prerequisites or upgrades DATA; failed DATA does not itself
become a SHA mismatch or a cut. B removes none of these distinctions.

I/O behavior remains #291 plus L3-WRT-007/008 and ADR-0045: handle legal short
writes; return the original Interrupted/WouldBlock immediately, without retry;
Ok(0) on nonempty data gives WriteZero; an oversized count gives InvalidData
before indexing. Empty pairs are never offered; empty text makes zero calls.
There is no flush, rollback or implicit resume. A new attempt starts at T[0].
After a dishonest oversized count, the prior honestly acknowledged count is
retained but prefix_is_exact is false. A panic unwinds without a fabricated
return report or rollback promise for external effects. Built-in errors remain
nonallocating ErrorKind forms; ErrorKind alone cannot identify error origin.

Memory A, producer D1, Q9 and Q22 stay in force. Workspace/control/report/view
inventory must be accounted once, including peak overlap and returned controls;
B does not inherit a smaller charge merely because it has fewer public names.
The same implementation PR must extend the whole-host alloc/alloc_zeroed/realloc
gate for the first public call, report queries and every outcome, at zero
headroom, with positive controls. It must prove unchanged source/snapshot/
ledger/reporting cutoff and operation after reader teardown, without retained
core credits. No new version slots, history scans, counter taxonomy or storage
routing generality is authorized by either public facade.

## 4. What B deliberately makes less convenient

An application cannot move just B's original io::Error into an unrelated
io::Result after releasing the Host/workspace loan. It can inspect that SAME
error and its cause by reference, or pass the entire Report to its caller.
The CLI can render the error/progress while the report is alive and then drop
it; a library that needs detached ownership has a real reason to prefer A.
A lifetime-bound report may also delay Host mutation/workspace reuse longer
than necessary. This is a trade-off, not a claim that all of #294 is waste.
If those needs appear, reconsider the contract rather than silently returning
a bare error or adding an outcome-only escape hatch.

Neither option alone supplies a complete `extract --strict` command. Its
six-class eligibility must be checked **before output is written**; attaching
a qualification after writing does not retroactively make refusal safe.
The existing CLI contract still requires that preflight. The follow-up design
must identify the actual reviewed pre-write assessment/query path and keep it
bound to the same source through replay; unavailable prerequisites cannot be
passed off as a successful strict check. This selects no new strict-refusal
class: unavailability is not itself a seventh listed bad-data class.
This paper adds no preflight API or
new assessment and does not claim the currently exposed views complete it.
Choosing B must not waive this remaining integration gate or change the CLI
schema's required qualification fields. Schema rendering still needs all of
the retained facts, including closure, reasons and per-receipt DATA evidence.
The other common limit is per-definition/capability registry_pending: neither
option supplies that public facet. Rendering it as unavailable is allowed by
the schema, not a B-specific loss or an excuse to invent a pending-field list.
A separate additive facet contract and the registry's readiness gates remain
necessary before such detail can be exposed.

## 5. Owner choice and next step

**Question:** Which public replay direction should we contract for the raw/
extract consumer before investing in implementation?

| Choice | Benefit | Cost / consequence |
| --- | --- | --- |
| A — retain #294 | Already reviewed exact signature and lifetime inventory; detached parts available | Nine new types and broader ownership surface for an unimplemented consumer; no runtime benefit proved |
| B — reopen for the six-type, indivisible report | Fewer public concepts; qualification/error/progress cannot be casually separated; fits immediate reporting flow | Longer loan and no detached owned-error path; requires a replacement contract and renewed surface/lifetime/allocator review |
| C — defer any public replay decision until a concrete caller demonstrates the need | Avoids committing an unneeded public surface now | Leaves the public replay handoff and dependent CLI byte-output integration open; does not make bare success acceptable |

**Recommend B.** Retain A's safety/data requirements and its private replay
engine, but review the smaller ownership facade before code. If the owner
requires detached error/qualification/progress values now, choose A instead
of disguising that requirement with callbacks or awkward standard-type tuples.

An owner answer selects a direction under ADR-0033, not an implementation
approval. For B, the next step is a separate replacement contract showing
exact signatures/rustdoc, closure mapping, lifetimes, memory inventory,
pre-write strict integration and two-sided acceptance controls. It must name
which #294 clauses it replaces and undergo independent review and the owner's
plain-English showing/explicit implementation go-ahead before code.
Until then, #294 and the CLI/schema contracts are unchanged, L3-WRT-005 stays
open, and no public replay implementation is authorized. No ADR is amended and
no answer is recorded by this paper. Flex, mmap, samples and other owner items
are outside this choice.


## Owner decision — 2026-12-20

Owner decision, relayed by the coordinator on 2026-12-20: **option A — KEEP
the reviewed #294 nine-type contract. Option B will not be pursued.**
The [#294 contract](2026-12-10-public-replay-qualification-contract.md) is
retained without text changes. The earlier comparison, recommendation for B
and statements that no answer was recorded remain the historical proposal;
this appended decision supersedes that recommendation and settles the replay
handoff choice under ADR-0033.

This is not implementation authorization. Code still requires a **separate,
explicit owner go-ahead**, and the existing lifetime, original-error,
qualification/progress and allocator acceptance gates remain. No smaller
replacement contract or option-B implementation is commissioned. No owner
rationale beyond the relayed choice is asserted here.

The separate strict-preflight question about unassessed classes (its policy
options A/B/C) remains OPEN; selecting replay option A does not answer it.
Other pending questions and the dated flex deferral are unchanged.
