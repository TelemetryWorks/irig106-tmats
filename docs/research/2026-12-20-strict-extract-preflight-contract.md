# Strict extraction: source-bound pre-write inspection

Date: 2026-12-20. **Draft contract for review, docs only.** No implementation,
new requirement/interpretation, test marker, public API or readiness claim.
Owner decision, 2026-12-20: **replay handoff option A** retains #294 unchanged;
replay option B will not be pursued. This does NOT answer §2's separate strict-policy A/B/C
question, which remains open. Public preflight signatures are still proposals;
implementation requires final review and separate explicit owner go-ahead.

## 1. Policy and scope

[ADR-0037](../adr/0037-extract-destination-and-findings-policy.md), owner Q18 in
[ADR-0038](../adr/0038-owner-lookup-streaming-and-cli-policies.md), and
L3-CLI-060/061 specify a filter on **listed bad-data findings**. This is not
INT-056's caller-choice level, a severity threshold, semantic validation,
checksum verification, or a requirement for Complete/governing data.
No new member of Q18's bad-data class is selected by this contract.

The [CLI contract](2026-12-12-cli-command-schema-contract.md) requires strict
refusal before payload delivery; [#307's owner option paper](2026-12-20-smaller-replay-handoff-options.md)
identifies the missing pre-write query. This contract supplies that query's
behavior, not a new raw writer or a replay-choice decision. Default extract
still delivers retained bytes despite these findings. Raw show is unchanged.

Source rules remain those already reviewed:

| Authority | What is consumed, not reimplemented |
| --- | --- |
| IRIG 106-24R1 Ch11 §11.2.1.4 p.11-11 | Core's DATA checksum reading, separate from G\SHA |
| Ch11 §11.2.1.2(c) p.11-10 | Core's selected secondary-header checksum reading |
| Ch11 §11.2.7.2 pp.11-50–51, with signed INT-034/045/048 | Frozen setup bytes and cached structural cut/ambiguity; the standard alone does not define this product's completeness algorithm |
| Ch9 §9.4.1/9.4.2 p.9-2, with INT-037 | Cached supported-leading-marker evidence, not Unicode guessing |
| Ch9 Table 9-4 NUMBER OF SOURCE BITS p.9-33 and TRACK NUMBER/CHANNEL ID p.9-48, with INT-055 | Reviewed decimal-field dispatch and actual Invalid evidence; the standard does not prescribe this CLI filter |
| ADR-0042 trust C and INT-041 | Unavailability/NotChecked is not demonstrated failure or Invalid |

The cited printed pages were checked against the pinned 106-24R1 PDFs:
[Chapter11.pdf](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter11.pdf),
SHA-256 `0f63792dcac39f6010df371ee0afc46a396017918f4155cba9ebab6c2d6d263e`,
and [Chapter9.pdf](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf),
SHA-256 `dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`.
The decision to refuse extraction is owner policy, not a checksum-domain or
framing rule inferred from the standard.

## 2. Inspection and the six-class mapping

Inspect one selected logical owner under its original immutable Record borrow.
Bind its frozen R3c revision and current R4/R5 snapshot before reading gate
facts. Never accept caller booleans, severities, rendered labels, a copied
qualification, another Host's owner ID, or equal bytes as that source binding.
Open owners give BytesNotFrozen; unavailable/misbound source gives
RequiredSourceUnavailable. Neither becomes a bad-data finding or a guessed
empty source. A retained cut prefix is available source, not this failure.

Scope is the selected owner's retained source receipts (empty contributors
included), its attached first-fact phase evidence and its bound assessments.
Include an attached closing/eligibility witness if it has an actual reading
attributable to this owner. Do not scan the Host prefix/other owners or classify
unrelated traffic merely because it appeared in the same input. Keep ADR-0043's
reporting cutoff: no resumed archive-wide history or evidence reconstruction.

The query evaluates ALL six rows, without stopping at the first hit. One or
more positive witnesses make that row Finding. If no hit is established,
NoFinding means no listed finding observed in the evaluated retained scope;
Unavailable means that row has unassessed evidence/capability. Neither is a
claim that all conceivable bad data is absent. Positive evidence survives
another unavailable reading; preserve every original reading in the report.

| Fixed order / proposed class | Positive evidence: strict blocker | Negative or unassessed control |
| --- | --- | --- |
| 1. DataChecksumMismatch | Actual core DataChecksumState::Mismatch on a selected source receipt or attached owner witness; corresponding typed DATA Failed reading, with its origin | Verified/Absent are not mismatch. NotChecked, unsupported future state or missing reading stays unassessed, never Failed. No checksum is recalculated |
| 2. SecondaryHeaderFailure | Core-selected secondary checksum ReadingKind::SecondaryChecksum with ReadingStatus::Failed, attributable to the selected owner | Passed/NotApplicable are not failure. Unavailable/unsupported readings and unselected layout alternatives cannot be promoted to failure |
| 3. Cut | Independently retained supported-ASCII cut in the current bound assessment (INT-034/045), including its exact original suffix span | No suffix-cut fact is invented for XML/unsupported format, leading-loss uncertainty, failed DATA, a generic Interrupted event or a registry-pending aggregate. No missing byte count is guessed |
| 4. Ambiguous | Current Aggregate::Ambiguous from structural split (INT-034/048), or a later reviewed, source-bound field ambiguity actually established under INT-048 | Aggregate::Unavailable(PendingReviewedRegistry), no observed duplicate, or a possible-premature-seal flag is not established ambiguity. INT-034's non-semicolon cut-plus-gap case is not a split ambiguity |
| 5. UnsupportedLeadingMarker | Cached INT-037 marker at assembled-text offset zero, with its actual raw marker span | XML FRMT alone, unsupported format, leading-proof unavailable, an interior byte pattern or a high byte elsewhere is not this marker class |
| 6. InvalidDecimal | An actual INT-055 Invalid result from reviewed field/representation/basis dispatch bound to this owner's raw value span | Decimal-looking bytes, arbitrary caller-supplied DecimalLocalRule, unknown definitions, non-decimal bit patterns and Unavailable reads do not establish Invalid. The local decimal kernel alone is not source/definition proof |

Do not merge rows 3 and 4: a cut beside Ambiguous keeps its full blocking
force and both locations. A terminated/sealed record is not necessarily
Complete. Current aggregate unavailability and the coarse pending-registry
reason stay unchanged. SHA status/reason is read for qualification reporting
only: unavailable, absent, placeholder, calculated, or even a future Failed
SHA reading is **not a seventh strict class**. No SHA/flex result substitutes
for DATA, clears a class, upgrades trust C or grants Complete/governing use.

The current private structural slice supplies structural facts only. It has
no activated field-ambiguity/INT-055 discovery inventory. Those portions stay
unassessed until their separate reviewed registry/assessment dispatch exists;
this contract does not approximate them. The selected replay option A exposes only a
coarse PendingReviewedRegistry, not per-definition/capability payloads.
Schema registry_pending remains unavailable pending its separate additive facet.
Nothing here activates pending definitions or bypasses the comparison-review/
export and capability-readiness gates.

### Owner question: unassessed classes — OPEN (ADR-0033)

**Owner sequencing decision — 2026-12-22: HELD, not answered.** The owner
will complete the 733-card registry comparison review first. This strict
unassessed-class A/B/C question and similar registry-dependent policy questions
are held until that review is exported and committed. No option is selected
or inferred from this hold; the alternatives and engineering recommendation
below remain proposals, not runtime defaults. Export and commit are the
prerequisite for resuming the questions, not an automatic policy answer or
implementation authorization.

Q18 and L3-CLI-060 settle the six positive refusal classes. They do **not**
settle eligibility when a class cannot be assessed. The earlier draft's
known-findings behavior was an engineering choice, not a derived owner answer.
The owner must choose one of these options before the conditional decision,
schema and acceptance rules below can be finalized. These are policy options,
not new CLI flags or runtime defaults; **no answer is recorded here**.

| Option | Behavior when inspection completes with no known hit but an unassessed row | Benefit | Cost |
| --- | --- | --- | --- |
| A — known-findings filter | Permit payload with no_known_blocker and exit 0 if delivery/report succeed; retain all unassessed readings | Useful byte extraction while capabilities are incomplete; never mistakes unknown for Invalid | --strict may succeed without having checked INT-055 or all ambiguity; requires a conspicuous partial-coverage explanation |
| B — fail closed | Any unassessed row gives check.unavailable, exit 1 and zero payload; it never becomes a demonstrated bad-data finding | No strict delivery after an unperformed class check; a simple, auditable promise | Current INT-055/field-discovery gaps block general strict delivery until reviewed capability exists; NotChecked DATA also blocks |
| C — distinguish evidence gaps from missing capabilities | Missing/unperformed source evidence (e.g. DATA NotChecked) blocks with check.unavailable/1; proven capability-only gaps may proceed with explicit unassessed rows | Separates damaged/unverified source evidence from features not yet implemented | Needs a reviewed typed cause split; mixed or unknown causes take the blocking branch in this proposed option. The coarse pending-registry reason alone cannot establish that split |

**Engineering recommendation: strict-policy B.** A strict request should not silently pass
an unperformed class check. Its cost is real: current unassessed INT-055 and
field-ambiguity coverage would prevent general --strict success. This does
not defer the required command, remove its positive acceptance cases or make
an always-unavailable implementation acceptable for full 0.1 release. A or C
remain neutral alternatives if the owner prefers explicitly partial coverage.
Recommendation is not approval; choosing B would require the outstanding
registry/dispatch capability before claiming the strict release gate complete.

### Decision rule — conditional on the owner answer

Apply these in order:

1. **Inspection unavailable (fixed):** source/revision cannot be bound or
   inspection cannot complete. Do not write payload; retain the actual cause
   and already known evidence. Unvisited rows remain unavailable, never
   no_finding. This takes precedence over returning a completed-filter verdict,
   even if a known hit was found before inspection stopped.
2. **Refuse (fixed):** completed inspection establishes at least one of the
   six Findings. Report every known hit; no payload destination is touched.
3. **Unassessed row with no known hit (OWNER-PENDING):** A permits
   no_known_blocker; B gives unavailable; C follows its reviewed cause split.
   Payload eligibility/exit 0 in this branch is **not** settled by this draft.
4. **No known blocker (fixed only when no row is unassessed):** completed
   source inspection with no Finding and no unassessed row may proceed. This
   still does not establish Complete, governing use or checksum verification.

In every option, PendingReviewedRegistry, NotChecked, leading-proof/SHA/QI/
governing prerequisites never become fabricated Invalid, Failed or a seventh
bad-data class. Their effect on delivery when a class is unassessed is the
open question above. NoFinding/Unavailable stay explicit, never Passed or
clean-data claims. Source inspection failure itself never permits delivery.

## 3. Ordering and the no-output fence

1. Complete usage checks before acquisition (usage class 2 unchanged).
2. Use core for the normal input traversal, final record inventory and Q-A
   selection. Respect all managed limits; no silent retry/rescan. An input
   fatal error fixes class 3; do not obtain any payload destination.
3. With the selected Record borrow alive, inspect strict eligibility before
   ANY output byte, payload or report, is written. The query takes no writer,
   path, file opener or flush callback. It neither freezes nor assesses a new
   version and does not run replay against a fake/counting/discard sink.
4. On Refuse or any Unavailable decision, do not open, create, truncate, seek,
   flush or write the payload destination; even an empty write is forbidden.
   Payload acknowledged_bytes=0, write_calls=0, prefix_is_exact=true.
   Only after the decision may the required qualification/refusal report be
   emitted to its report stream. “Zero output” at refusal means zero payload;
   it does not suppress that report. Shell redirection is outside tool control.
5. Only No known blocker opens/acquires the payload sink under ADR-0037's
   existing same-handle identity/overwrite rules, then calls the selected
   owner's replay. No Host mutation, new input event, reselection or workspace
   reassignment may intervene. Never replay a different owner after checking
   one, even when the bytes/ordinal/snapshot count happen to match.
6. Every replay outcome still carries its qualification, original I/O error
   and acknowledged prefix under A or B. ADR-0045 applies: legal short writes
   complete; Interrupted/WouldBlock returns immediately; no write_all, flush,
   rollback, silent retry or resumed offset is introduced by this query.

On any owner-permitted path, capture the six readings, class codes, decision,
current snapshot ordinal and actual coarse reasons (Copy values) in a private
CLI report memo BEFORE dropping StrictCheck. Qualification facts come from
check.qualification(), never a different record or an independently recreated
qualification. Include the memo's fixed control
capacity and its overlap with inspection/replay/report in Memory A's admitted
peak; it is not a new public type or an uncharged escape from the workspace.
Then release the inspection loan before borrowing the same workspace for
replay, keeping the ORIGINAL selected Record borrow alive across both calls.
The replay snapshot must match that same current revision/ordinal. Render
strict_preflight from the captured values alongside the replay report; do not
lose it when StrictCheck is dropped or silently replace unavailable with empty.

An allowed decision has no positive strict hits, so there are no positive-hit
locations to retain. Original unassessed packet readings remain in the selected
Record. If rendering needs any additional evidence/location copy, admit its
bounded storage and actual overlap before destination acquisition; do not keep
an iterator borrowing a dropped view, allocate late, or assume a second query
can reuse a workspace still loaned to the replay report. On refusal, stream the
known evidence while StrictCheck remains alive. Never fabricate a post-write
replay report just to obtain qualification. A check/memo is not a transferable
authorization token for other bytes. Borrow, source-switch and missing-memo
mutants must pin this sequence in the implementation.

## 4. Proposed public inspection port — review only

The current #282 Record does not expose its private structural assessment.
CLI must not reimplement completeness/field classification or access private
snapshots. An additive library port is proposed on the owner's selected
**replay option A**. Names/signatures below remain for review only; none exists
today. StrictCheck reuses A's existing proposed Qualification rather than
copying its record/snapshot, structure, aggregate, cut, uncertainty, registry,
SHA or reason accessors. A's Qualification::closure() and Closure enum remain
the closure interface, alongside Qualification::closure_terminal(); there is
no B-style time_seal() accessor on this preflight view.

The #294 contract text is unchanged. This only reconciles the additional
inspection-port proposal to that selected handoff. The separate strict-policy
option C, if chosen for §2, may still need a typed unassessed-cause view; its
surface/count and wire mapping would require explicit review. Selecting
replay option A is not approval of that or of these proposed new signatures.

```rust
impl<'a> core_host::Record<'a> {
    pub fn inspect_extract_strict<'r>(
        &'r self,
        workspace: &'r mut core_host::replay::Workspace,
    ) -> core_host::extract::StrictCheck<'r>;
}
pub mod extract { // proposed inside core_host; fields/constructors private
    #[non_exhaustive]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum StrictClass {
        DataChecksumMismatch, SecondaryHeaderFailure, Cut, Ambiguous,
        UnsupportedLeadingMarker, InvalidDecimal,
    }
    #[must_use]
    pub struct StrictCheck<'a> { /* private */ }
    impl<'a> StrictCheck<'a> {
        pub fn qualification(&self) -> &core_host::replay::Qualification<'a>;
        pub fn decision(&self) -> core_host::ReadingStatus;
        pub fn class_reading(&self, class: StrictClass) -> core_host::ReadingStatus;
        pub fn source_reason(&self) -> Option<core_host::replay::Reason>;
        pub fn evidence(&self, class: StrictClass) -> impl std::iter::FusedIterator<
            Item = (Option<Span>, Option<SetupPacketOrigin>)
        > + Send + Sync + '_;
    }
}
```

decision returns Finding=Refuse, NoFinding=No known blocker, or Unavailable;
its treatment of completed but unassessed rows is conditional on the owner's
answer in §2. No other ReadingStatus is produced. class_reading uses only
Finding/NoFinding/Unavailable as defined in §2. Future unknown values must not
be treated as permission to write. source_reason is Some(actual existing
reason) for source-binding/inspection failure; it is not filled merely to
explain a class-policy block, and no new structural Reason is invented.
For an open owner, the borrowed Qualification's snapshot ordinal, flags and
closure are absent; preserve the actual unknown state.
Evidence tuples carry owner-text spans and/or original packet origins, not
new identities. Missing coordinates remain None; use existing map/receipt
views for exact piecewise file locations rather than inventing a contiguous
range. Iteration retains all positive witnesses, not just the first packet.
Original unassessed readings stay visible in the selected Record/qualification.

All qualification facts are read through check.qualification(): its record()
and snapshot_ordinal() retain the original binding; closure() returns A's
Option<core_host::replay::Closure>, and closure_terminal() supplies the actual
terminal only for that closure. These are the snapshot's actual closure, not
a guess from Record::seal(). Reuse all of #294's remaining accessors unchanged,
including the eleven Reason labels, display-only registry_basis and SHA's
Some-reason-exactly-for-Unavailable rule. No field readiness list, Complete
state or new structural Reason is introduced. StrictCheck adds no public
qualification constructor, clone, into_parts or detached qualification escape hatch.

Inspect using the exclusive workspace first, then construct the borrowed
Qualification/StrictCheck handoff after inspection mutation is finished.
Do not hold a qualification's workspace loan while attempting to mutate that
same workspace. Actual-source safe-Rust lifetime controls must prove this
construction; this signature sketch alone is not such a proof.
StrictCheck has bounded Debug, no Clone/Copy or outcome-only conversion; it
pins the Record/workspace loan. It and its iterators remain Send + Sync under
ADR-0044. Lifetime/auto-trait/negative-construction tests must prove the sketch
in actual safe source before implementation acceptance.

The sketch proposes **two inspection types in addition to** #294's retained
nine replay types: StrictClass and StrictCheck. Qualification and Closure are
reused, not additional public copies. Any extra cause type required by the
still-open strict-policy C must be counted and reviewed separately. Final
workspace inventory and safe construction must match option A; neither a
new into_parts nor a delivery-state change is required. This additive query
still needs final contract acceptance and separate explicit implementation
authorization; the owner's replay selection supplies no code go-ahead.

## 5. Schema 1.0 and exits

The [schema addition](../schema/tmats-report-1.0.md#strict-extraction-preflight)
is an initial 1.0 proposal before any producer exists. It adds strict_preflight
only to extract entries; other command shapes are unchanged. Non-strict
extract uses null (not requested). Strict entries carry the six class readings,
known locations, actual reasons and the bound snapshot ordinal. No class is
inferred from text severity, and no generic Failed/Mismatch is fabricated.

| Outcome | Entry / delivery / process class after successful report output |
| --- | --- |
| No known blocker, replay delivered | success / delivered with real progress / 0; eligibility with unassessed rows is OWNER-PENDING (strict-policy A/B/C), never a settled default |
| Known strict finding | refused / refused, 0 bytes/calls, exact prefix / 1 with check.strict_findings; report all classes found |
| Inspection unavailable, or an unassessed-class block if B/C is chosen | unavailable / refused, 0 bytes/calls, exact prefix / 1 with check.unavailable; preserve the actual source cause or unassessed class reading/prerequisite, without inventing a Reason |
| Usage, input/selection or admission/limit fatal failure | Existing class 2 or 3 and diagnostic rules; no fabricated complete result or payload |
| Payload or report sink failure | Class 4 when it is the first fatal operational failure; actual original I/O cause/progress retained |

Policy refusal is not an I/O error: Delivery.error=null in the wire report;
entry diagnostics identify check.strict_findings, not a new Reason variant.
Qualification.registry_pending remains unavailable until its separate public
facet exists; the strict mapping does not populate guessed definitions.

Q-D first-fatal stays unchanged: usage 2 wins before input. An input fatal 3
followed by a failed stderr diagnostic remains 3. A failed check 1 is NOT an
operational 3/4 latch: if its report write fails, return 4 and discard partial
JSON. A first payload output error fixes 4; a later report error cannot replace
its original cause. Check no payload destination on a refused selection even
if that destination would itself fail to open. Q-F routing remains report on
stdout for file payload, stderr for stdout payload; bytes are never mixed.

## 6. Resources and acceptance

Inspection is explicit query work, never per-packet/delivery work. Its bound
is O((r+w+v+b+1)*(L+1)), for actually visited selected-owner receipts r,
retained witnesses w, evaluated bound validity facts v and raw value bytes b
actually visited by those reviewed local checks. Source-byte visits cannot be
hidden inside a per-fact allowance. No other-owner/archive,
whole-input history scan, numeric-value-sized loop, new SHA computation or
second parser is allowed. Evidence/report traversal is output-sensitive and
separately counted; do not hide it in an O(1) constructor claim. Producer D1
and the frozen counter taxonomy/version-bank architecture remain unchanged.

The chosen replay Workspace must prepay the inspection's real control,
iterator, fixed report memo and any admitted evidence-copy peak at admission,
under Memory A; pin actual native/i686 sizes and overlap rather than adding
guessed charges. Count the reused Qualification control once inside the
inspection/replay peak, not as another flat copy of the same facts. Do not
change Host/Owner charges or allocate another snapshot bank to fit this view.
There is no ledger borrow during inspection or writing, no Drop refund and
no second copy of source. Q9 gates the FIRST inspection/getter/evidence pass
at zero headroom, on alloc/alloc_zeroed/realloc independently, with positive
controls; existing non-setup delivery stays allocation-free. Q22 requires the
same operation after reader/buffer/pool teardown with zero retained credits.
Include read-only refusal/unwind/snapshot/ledger invariance and workspace
loan controls in the same eventual implementation PR.

All cases below are **planned**, using synthetic/in-repo fixtures only.
Independent expected class/decision/coordinates must not come from the mapper
under test. No actual test or diagnostic is implemented by this contract.

| Positive and negative case / must-fail mutant | Required observation |
| --- | --- |
| Each of the six named classes alone, then every combination | Strict refuses before any payload open/write, including empty writes; all actual class hits/locations remain. Default extract still replays exact bytes |
| A later setup contributor has DATA mismatch; attached boundary witness has secondary failure | Hit the correct class from actual attributed evidence; not just first fragment or latest packet; unrelated-owner failures do not block this selection |
| Verified/Absent vs NotChecked/unavailable DATA; selected Passed/NotApplicable vs unavailable secondary | No false failure, no recheck or trust upgrade; original states remain. A real mismatch/failure cannot be downgraded because another reading is unavailable |
| Structural semicolon gap/RCCVER/format split; cut alongside Ambiguous; non-semicolon cut-plus-gap | First cases hit Ambiguous, both known classes survive together; last case hits only independently known Cut, never fabricated split ambiguity |
| Leading marker vs same bytes inside a value or XML FRMT alone | Only cached actual INT-037 leading marker hits that class; no generic format-to-marker mapping |
| Reviewed INT-055 Invalid vs unreviewed caller rule, decimal-looking/binary bytes or pending definition | Only bound reviewed Invalid hits. Unassessed stays explicit; no guessed registry, arbitrary pattern dispatch or Unsupported-to-Invalid swap |
| ClosedTerminated with pending aggregate/leading proof/SHA/QI/governing; NotChecked-only integrity | No Complete/Failed/Invalid invention or extra strict class. Eligibility is OWNER-PENDING: A allows with unassessed rows, B blocks check.unavailable, C follows the reviewed cause split; these are conditional tests, not an adopted outcome |
| Future SHA Passed/Failed, absent/placeholder/unavailable SHA or a flex value | Strict class set unchanged; no digest upgrades DATA, clears a cut or adds SHA as a seventh class |
| Informational findings, name projection notices, suspect-colon warning or Quiet | No severity-based refusal or suppression; only the signed class mapping controls the filter |
| Open source, wrong owner/Host, stale revision, equal bytes or active-slot reuse | Inspection unavailable/identity refusal, zero destination effects; never check one source and deliver another |
| Frozen empty owner and empty contributors | No invented invalidity/mismatch; default/no-known-blocker replay has zero payload writes for empty text |
| Payload opener/writer is a tripwire on strict refusal; report sink remains usable | No payload call; complete failed-check report can still be emitted after the decision, with exact zero delivery progress |
| Explicit -o - with a strict refusal/unavailable decision, then with a permitted decision | Refusal writes zero stdout bytes, including empty writes; complete report goes to stderr. On a permitted path only payload uses stdout; a failed report follows Q-D, not an implicit retry |
| Explicit -o ./- regular-file destination | Refusal never creates/opens/truncates the file named '-'; permitted output uses ADR-0037 file/identity policy and reports on stdout, never treats this path as stdout |
| Inspection stops after some rows/evidence, with and without an already known hit | Decision unavailable, no payload effects, source cause/known hit retained; every unvisited row unavailable, never no_finding. This is a fixed incomplete-inspection control, not the A/B/C policy choice |
| Captured strict memo rendered after inspection loan is released and replay returns | Six readings/reasons/ordinal survive exactly with no dangling view, late allocation, hidden second query or loss of unassessed facts; any evidence copy is prepaid and charged |
| Usage/input fatal then diagnostic failure; strict finding then report failure; output then later error | Q-D yields 2/3/4/4 respectively; no last-error-wins or class-1-hides-output-failure mutant |
| Every short-write prefix followed by Interrupted/WouldBlock; oversize after short progress | No auto-retry; original cause, previous acknowledged prefix and inexact-count flag survive; no post-write attempt to call it preflight refusal |
| StrictCheck/report after reader teardown, zero headroom, all allocator entry points, positive fault controls | Zero query allocations and exact charged inventory; no warm-up or hidden lazy assessment/source copy |

Use separate nonzero lib/integration/doc baselines and per-run timeouts for
applicable mutants. Name actual kill tests and disclose unreachable doc scopes;
do not claim private mutants were killed by a doctest that cannot call them.
Add an end-to-end mounted CLI spy for opening/truncating/writing, not just a
mocked verdict. Public API/rustdoc and semver pins must cover the new port;
no implementation or library dependency is authorized here.

## 7. Remaining gates

The six positive classes, the no-output fence and Q-D/Q-F remain fixed.
**The owner's answer to §2's unassessed-class question is required** before
finalizing the decision rule, conditional schema branch and acceptance cases.
There is no recorded strict-policy answer, default or implementation
permission. The inspection signatures above are reconciled to the selected
replay option A but remain review-only; all code requires separate explicit
implementation authorization after final contract acceptance. Option B of the
replay handoff is not being pursued. The strict-policy A/B/C decision remains open.
The registry/INT-055 field-discovery gate, public qualified replay, CLI runner,
allocator extension and exact schema goldens remain unimplemented obligations;
this contract does not close them or L3-WRT-005. No frozen machinery is expanded.
