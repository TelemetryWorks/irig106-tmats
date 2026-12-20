# Strict extraction: source-bound pre-write inspection

Date: 2026-12-20. **Draft contract for review, docs only.** No implementation,
new requirement/interpretation, test marker, public API or readiness claim.
The owner-held replay choice is not settled here. Implementation requires a
reviewed additive public contract and explicit owner go-ahead.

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
this contract does not approximate them. Both replay options expose only a
coarse PendingReviewedRegistry, not per-definition/capability payloads.
Schema registry_pending remains unavailable pending its separate additive facet.
Nothing here activates pending definitions or bypasses the comparison-review/
export and capability-readiness gates.

### Decision rule

- **Refuse:** at least one of the six classes has a demonstrated Finding.
  Report every known hit; no payload destination is touched.
- **No known blocker:** source inspection completed and no row has a Finding.
  Payload delivery may proceed, retaining all unassessed rows/qualifications.
  This is the Q18 known-findings filter, **not six passes**, NonAmbiguous,
  full INT-055 coverage, a validation certificate or release acceptance.
- **Inspection unavailable:** the source/revision cannot be bound or the
  inspection cannot complete. Do not write payload; retain the actual reason
  and any already known evidence. This is not a seventh bad-data class.

Semantic unavailability in a completed row is distinct from failure to perform
the source inspection itself. Pending registry, leading-proof/SHA/QI/governing
prerequisites and NotChecked alone never become strict findings or new refusal
classes. A request for stronger positive validation would require a separate
owner decision; it is not silently added to --strict. NoFinding/Unavailable
readings must remain explicit, never rendered as Passed or clean data.

## 3. Ordering and the no-output fence

1. Complete usage checks before acquisition (usage class 2 unchanged).
2. Use core for the normal input traversal, final record inventory and Q-A
   selection. Respect all managed limits; no silent retry/rescan. An input
   fatal error fixes class 3; do not obtain any payload destination.
3. With the selected Record borrow alive, inspect strict eligibility before
   ANY output byte, payload or report, is written. The query takes no writer,
   path, file opener or flush callback. It neither freezes nor assesses a new
   version and does not run replay against a fake/counting/discard sink.
4. On Refuse/inspection unavailable, do not open, create, truncate, seek,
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

On the allowed path, release the inspection workspace loan before borrowing
that same workspace for replay, while keeping the ORIGINAL selected Record
borrow alive across both calls. The replay snapshot must be that inspection's
same current revision/ordinal. On refusal, render directly from the inspection
and selected Record; do not fabricate a post-write replay report to obtain
qualification. A check is not a transferable authorization token for other
bytes. Static borrow tests and actual command-side source-switch mutants must
pin this sequence in the implementation.

## 4. Proposed public inspection port — review only

The current #282 Record does not expose its private structural assessment.
CLI must not reimplement completeness/field classification or access private
snapshots. An additive library port is therefore proposed, separate from
replay's result ownership choice. Names/signatures below are for review only;
none exists today. They use the COMMON proposed Workspace, Reason, Structure
and Aggregate vocabulary of A/B without selecting either ownership facade.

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
    impl StrictCheck<'_> {
        pub fn record(&self) -> core_host::Record<'_>;
        pub fn snapshot_ordinal(&self) -> Option<usize>;
        pub fn decision(&self) -> core_host::ReadingStatus;
        pub fn class_reading(&self, class: StrictClass) -> core_host::ReadingStatus;
        pub fn source_reason(&self) -> Option<core_host::replay::Reason>;
        pub fn evidence(&self, class: StrictClass) -> impl std::iter::FusedIterator<
            Item = (Option<Span>, Option<SetupPacketOrigin>)
        > + Send + Sync + '_;
        pub fn structure(&self) -> core_host::replay::Structure;
        pub fn aggregate(&self) -> core_host::replay::Aggregate;
        pub fn cut(&self) -> Option<Span>;
        pub fn structural_split(&self) -> Option<bool>;
        pub fn possible_premature_seal(&self) -> Option<bool>;
        pub fn time_seal(&self) -> Option<core_host::Seal<'_>>;
        pub fn closure_terminal(&self) -> Option<core_host::Terminal<'_>>;
        pub fn registry_basis(&self) -> &'static str;
        pub fn sha(&self) -> (core_host::ReadingStatus, Option<core_host::replay::Reason>);
        pub fn reasons(&self) -> impl std::iter::FusedIterator<
            Item = core_host::replay::Reason
        > + Send + Sync + '_;
    }
}
```

decision returns Finding=Refuse, NoFinding=No known blocker, or
Unavailable=inspection not completed; no other ReadingStatus is produced.
class_reading likewise uses only Finding/NoFinding/Unavailable as defined in
§2. Future unknown values must not be treated as permission to write.
source_reason is Some(actual existing reason) exactly for inspection
unavailable, not a fabricated registry or bad-data reason. On an open owner
snapshot_ordinal/flags/closure are absent; preserve the actual unknown state.
Evidence tuples carry owner-text spans and/or original packet origins, not
new identities. Missing coordinates remain None; use existing map/receipt
views for exact piecewise file locations rather than inventing a contiguous
range. Iteration retains all positive witnesses, not just the first packet.
Original unassessed readings stay visible in the selected Record/qualification.

The remaining qualification accessors mean the same facts as #294/#307,
including the exact eleven Reason labels and SHA's Some-reason-exactly-for-
Unavailable rule. time_seal must come from the snapshot's actual closure;
Record::seal() alone is not proof. registry_basis is display-only. No field
readiness list, Complete state or new structural Reason is introduced.
StrictCheck has bounded Debug, no Clone/Copy or outcome-only conversion; it
pins the Record/workspace loan. It and its iterators remain Send + Sync under
ADR-0044. Lifetime/auto-trait/negative-construction tests must prove the sketch
in actual safe source before implementation acceptance.

This proposes **two shared inspection types in addition to** either replay
option's type count. It is not hidden within #307's six or nine. The owner's
replay choice determines final module integration and workspace inventory;
review/choice of this query does not approve either replay API. With A it can
project the same qualification facts; with B it projects them before the
indivisible replay report exists. No into_parts or new delivery state is
required in either option. Final signatures/inventory must be reconciled with
the owner-selected replay contract before code; no implementation go-ahead is
inferred from this docs review.

## 5. Schema 1.0 and exits

The [schema addition](../schema/tmats-report-1.0.md#strict-extraction-preflight)
is an initial 1.0 proposal before any producer exists. It adds strict_preflight
only to extract entries; other command shapes are unchanged. Non-strict
extract uses null (not requested). Strict entries carry the six class readings,
known locations, actual reasons and the bound snapshot ordinal. No class is
inferred from text severity, and no generic Failed/Mismatch is fabricated.

| Outcome | Entry / delivery / process class after successful report output |
| --- | --- |
| No known blocker, replay delivered | success / delivered with real progress / 0; unassessed rows and qualification remain explicit |
| Known strict finding | refused / refused, 0 bytes/calls, exact prefix / 1 with check.strict_findings; report all classes found |
| Inspection unavailable | unavailable / refused, 0 bytes/calls, exact prefix / 1 with check.unavailable and actual existing reason |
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
iterator and rendering-query peak at admission, under Memory A; pin actual
native/i686 sizes and overlap rather than adding guessed charges. Do not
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
| ClosedTerminated with pending aggregate/leading proof/SHA/QI/governing; NotChecked-only integrity | No Complete claim, no extra strict class, no false clean six-pass report; completed filter has No known blocker while unknown readings stay unassessed |
| Future SHA Passed/Failed, absent/placeholder/unavailable SHA or a flex value | Strict class set unchanged; no digest upgrades DATA, clears a cut or adds SHA as a seventh class |
| Informational findings, name projection notices, suspect-colon warning or Quiet | No severity-based refusal or suppression; only the signed class mapping controls the filter |
| Open source, wrong owner/Host, stale revision, equal bytes or active-slot reuse | Inspection unavailable/identity refusal, zero destination effects; never check one source and deliver another |
| Frozen empty owner and empty contributors | No invented invalidity/mismatch; default/no-known-blocker replay has zero payload writes for empty text |
| Payload opener/writer is a tripwire on strict refusal; report sink remains usable | No payload call; complete failed-check report can still be emitted after the decision, with exact zero delivery progress |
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

No new owner policy answer is asserted: this derives the closed-list Q18
filter and retains Q-D/Q-F, not a new positive-validation mode. Independent
review must check that mapping, especially the distinction between unassessed
facts and an inspection that could not run. Public signatures are proposals
pending the owner's replay decision and explicit implementation authorization.
The registry/INT-055 field-discovery gate, public qualified replay, CLI runner,
allocator extension and exact schema goldens remain unimplemented obligations;
this contract does not close them or L3-WRT-005. No frozen machinery is expanded.
