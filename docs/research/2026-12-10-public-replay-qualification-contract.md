# Public qualified replay of frozen setup text

Status: **PROPOSED, docs only**. Base main `b77f39ae` (#293 merge).
Implementation stops until independent review, contract merge and the
coordinator's plain-English owner showing/implementation authorization.
This is an additive public API proposal, not an owner approval of that API.

Authority: L3-WRT-004–009, [ADR-0041](../adr/0041-bounded-host-provenance-summaries.md),
[ADR-0042](../adr/0042-phase-trust-c.md),
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md),
[ADR-0044](../adr/0044-public-core-host-thread-safety-and-input-scope.md),
[ADR-0045](../adr/0045-write-to-interrupted-without-auto-retry.md),
[#285's assessment contract](2026-12-08-paged-structural-assessment-contract.md),
[#290's replay contract](2026-12-09-paged-lossless-replay-contract.md) and
[#291's private implementation](2026-12-09-paged-lossless-replay.md).

## 1. Boundary and exact public surface

Add one method to #282's `core_host::Record` and one public nested module,
`core_host::replay`. Existing Host, views, errors, #241, #256 and standalone
`TmatsDocument::write_to` signatures/behavior stay unchanged. No new dependency,
registry, hash kernel, destination lookup, file/CLI writer, packet output,
normalization, counter rewriting or stamping is included.

The ten new public types are exactly the four structs and six enums below.
Fields and constructors are private except `Workspace::admit`. No public
traits, conversions from bytes/IDs, serialized certificates, source factories,
coordinates, private revisions/assessments, page stores or permits are exported.
Signature inventory below omits bodies/private fields; it is not executable
code in this docs PR. Reuse the existing public types named in the signatures.

```rust
impl<'a> core_host::Record<'a> {
    /// Replay original frozen text; the report includes its qualification.
    pub fn replay_to<'r>(
        &'r self,
        writer: &mut dyn std::io::Write,
        workspace: &'r mut core_host::replay::Workspace,
    ) -> core_host::replay::Report<'r>;
}

pub mod replay { // added inside the existing core_host module
    pub struct Workspace { /* private */ }
    impl Workspace {
        pub fn admit(budget: &mut ManagedBudget) -> Result<Self, core_host::Error>;
        pub fn managed_bytes(&self) -> usize;
    }
    #[must_use]
    pub struct Report<'a> { /* private */ }
    impl<'a> Report<'a> {
        pub fn qualification(&self) -> &Qualification<'a>;
        pub fn delivery(&self) -> &Delivery;
        pub fn progress(&self) -> Progress;
        pub fn into_parts(self) -> (Qualification<'a>, Delivery, Progress);
    }
    #[must_use]
    pub struct Qualification<'a> { /* private */ }
    impl Qualification<'_> {
        pub fn record(&self) -> core_host::Record<'_>;
        pub fn snapshot_ordinal(&self) -> Option<usize>;
        pub fn registry_basis(&self) -> &'static str;
        pub fn structure(&self) -> Structure;
        pub fn aggregate(&self) -> Aggregate;
        pub fn cut(&self) -> Option<Span>;
        pub fn structural_split(&self) -> Option<bool>;
        pub fn possible_premature_seal(&self) -> Option<bool>;
        pub fn closure(&self) -> Option<Closure>;
        pub fn closure_terminal(&self) -> Option<core_host::Terminal<'_>>;
        pub fn sha(&self) -> Sha;
        pub fn reasons(&self)
            -> impl std::iter::FusedIterator<Item = Reason> + Send + Sync + '_;
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Progress { /* private */ }
    impl Progress {
        pub fn acknowledged_bytes(self) -> usize;
        pub fn write_calls(self) -> usize;
        pub fn prefix_is_exact(self) -> bool;
    }
    #[non_exhaustive]
    pub enum Delivery { Accepted, Refused(Reason), Failed(std::io::Error) }
    #[non_exhaustive]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Structure {
        NoSubstantiveAttributes, Cut, ClosedTerminated,
        Unknown(Reason), Unavailable(Reason),
    }
    #[non_exhaustive]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Aggregate { Ambiguous, Unavailable(Reason) }
    #[non_exhaustive]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Sha { Unavailable(Reason) }
    #[non_exhaustive]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Closure { TimeSeal, Terminal }
    #[non_exhaustive]
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Reason {
        PendingReviewedRegistry, BytesNotFrozen, XmlFormat, UnsupportedFormat,
        FormatUnavailable, UnsupportedEncodingMarker, LeadingProofUnavailable,
        RequiredSourceUnavailable, ShaPrerequisitesUnavailable,
        QiPrerequisitesUnavailable, GoverningPrerequisitesUnavailable,
    }
    // Reason also implements std::fmt::Display with the exact strings in §3.
}
```

Workspace, Report, Qualification and Delivery implement bounded **Debug only**:
no Clone/Copy/Eq, no raw text, caller label, internal type name or formatting of
an arbitrary I/O error payload. Delivery's debug may show its variant/error kind.
Every new type and returned iterator is Send + Sync, without unsafe, matching
ADR-0044. There is no Send/Sync bound on the caller's Write: no sink reference
escapes the call. Positive compile pins include all types/tuples/iterators and
a usable Rc-backed non-Send sink whose returned Report remains Send + Sync.

The single `'r` loan pins both the record and workspace. Qualification carries
the workspace loan even after `into_parts`; its child record/views borrow the
qualification. Delivery and the Copy Progress are loan-free after into_parts;
their caller-side storage is accounted as specified in §5.
A workspace cannot serve another call until the qualification
and dependent views are gone. No stored cursor, busy flag or Drop refund is
needed for safety; forgetting a report must not corrupt state/accounting.
Prototype this shape early, before building the port on it, in safe Rust
with actual-source positive controls and intended-code negative controls:
Host mutation/move/drop and workspace reuse while borrowed, cloning, private construction, and calling
the method on bytes/IDs. Bind the Record before borrowing it in rustdoc examples.

## 2. What is handed off

Let T be the selected owner's ORIGINAL admitted text buffers concatenated in
pair order, including empty contributors. Accepted means exactly T reached the
sink once, not that T is Complete, valid, governing or checksum-verified.
Replay includes G\SHA, cut suffixes, malformed/unknown items, layout and all
control/high bytes. It emits no CSDW/header/filler/checksum/receipt/summary.
No missing source is guessed or rebuilt from frames/maps/rendered values.

Only the actual R3c descriptor plus current assessment of the same never-reused
logical owner supplies the source and qualification. Capture/bind the current
snapshot ordinal BEFORE any sink call; no lazy freeze, scan, new assessment or
version advancement is allowed. The live Host borrow prevents change during
and after the call while the qualification lives. Empty retired owners stay
distinct. Equal text/counts/channels, another Host or a reused active slot is
not identity. Existing Record selection chooses an actual retained owner;
it does not authenticate an arbitrary saved scalar or serialized certificate.

The qualification projects existing #285 facts, not a new completeness engine:

| Facet | Required projection |
| --- | --- |
| Frozen supported ASCII | NoSubstantiveAttributes, Cut or ClosedTerminated as the cached snapshot says; malformed substantive material is not filtered |
| Frozen XML | Unknown(XmlFormat), with the exact reason text below |
| Unsupported/unavailable format or leading marker | Unavailable(actual reason); physical bytes and independently known evidence remain |
| Structural split at substantive `;` | Aggregate::Ambiguous, derived from INT-034/048, even with registry pending |
| Cut alongside ambiguity | Keep the cut's full blocking force and located span; no ambiguity opt-in authorizes use |
| Otherwise | Aggregate::Unavailable(PendingReviewedRegistry); terminated/sealed bytes alone never yield Complete |
| Closure | Actual snapshot TimeSeal or Terminal; closure_terminal only for the latter, with its original clean/tail/error qualification |
| Known suffix cut | Original owner-relative Span, never a fabricated missing-byte range; None alone does not establish absence of loss |
| Open/source-refused | No snapshot/closure; Structure and Aggregate are Unavailable(actual refusal reason); split/premature flags are None, not false |

For a valid frozen snapshot the two flags are Some(actual cached bool), and
snapshot_ordinal is Some(current). An old seal's later context terminal never
becomes its closure terminal. `record()` gives the SAME owner's existing
receipts/evidence/seal/continuity views, retaining locations and provenance;
no evidence is summarized away to make the status look positive.

Keep ADR-0041 bounded summaries and ADR-0043 retirement/reporting cutoff.
Archived owners receive only the previously specified late-link evidence,
not resumed per-packet history. The #275 cutoff remains a **COORDINATOR
DERIVATION from ADR-0043, confirmed by the coordinator on 2026-12-03,
reported to the owner, NOT owner-approved**. Replay neither emits nor modifies recipient receipts,
P/S/Q, phase events, terminal, witnesses or assessment history.

## 3. Unavailability, registry and checksum domains

The public Reason enum has exactly #285's eleven kinds, with these Display
strings. Later public growth remains non-exhaustive and needs a reviewed
contract; strings cannot substitute for typed reasons or known cut facts.

| Reason | Exact Display |
| --- | --- |
| PendingReviewedRegistry | `Unavailable — pending reviewed registry` |
| BytesNotFrozen | `Unavailable — bytes not frozen` |
| XmlFormat | `Unknown — XML completeness not assessed` |
| UnsupportedFormat | `Unavailable — unsupported setup format` |
| FormatUnavailable | `Unavailable — setup format unavailable` |
| UnsupportedEncodingMarker | `Unavailable — unsupported leading encoding marker` |
| LeadingProofUnavailable | `Unavailable — leading-loss proof unavailable` |
| RequiredSourceUnavailable | `Unavailable — required source bytes or bounds unavailable` |
| ShaPrerequisitesUnavailable | `Unavailable — sealed-domain SHA prerequisites unavailable` |
| QiPrerequisitesUnavailable | `Unavailable — byte-identity exception prerequisites unavailable` |
| GoverningPrerequisitesUnavailable | `Unavailable — governing target or adoption proof unavailable` |

For a valid frozen snapshot, reasons follow the private order: pending registry,
leading proof, SHA, QI, governing, then its format/encoding reason if applicable;
each applicable kind appears once. Open/source refusals yield only the actual
BytesNotFrozen/RequiredSourceUnavailable reason. No false Failed/Mismatch,
missing-byte count, negative leading-loss proof or guessed governing target.

registry_basis is a DISPLAY LABEL, `none/pending` today, not a stable parsing,
comparison or registry-identity key. Its wording has no compatibility promise;
callers must not infer per-definition readiness from it. The actual snapshot
basis remains bound privately. A future machine-readable basis requires a
reviewed additive typed API, not parsing this label. Reports have no redundant
library_version accessor: callers already have `irig106_tmats::VERSION` for
this same in-memory process.
The registry is compiled static data, activated per definition AND capability
in later library versions, never during a run. This API exposes no field
assessment, global readiness Boolean, defaults, cardinality or usable operands.
Pending means the dependent assessment is unavailable under this basis, not
that an unknown field was proved valid/invalid. Detailed private prerequisite
and per-definition/capability state stays private. A future public field facet
requires its own additive contract, keyed by actual revision, structural
ordinal and static basis hash; it cannot rewrite structural snapshots or
consume their 38 slots. Reports are in-memory live borrows, not importable
certificates; another library version reassesses the source.

`sha()` returns Sha::Unavailable(ShaPrerequisitesUnavailable) for a frozen
valid snapshot; an open/source refusal returns Sha::Unavailable(actual refusal
reason). Choose this dedicated non-exhaustive enum rather than a status/Option
pair: it cannot represent contradictory status/reason combinations, and future
reviewed Passed/Failed variants can carry their own appropriate data without
forcing a fabricated unavailable reason or changing the method signature.
Those variants and verification are NOT implemented by this slice. Pin the
current variant/reason mapping in rustdoc and runtime tests, with an external
compile-fail control proving that matching Sha must allow future variants.
No computation, verification, placeholder stamping or flex signature occurs.
No raw calculation/matching spelling clears SHA, QI,
governing or pending-registry reasons. No Complete variant exists in this
slice; a future one needs all actual reviewed prerequisites, never delivery
success or the absence of one finding.

DATA integrity remains the original core reading in
`Receipt::packet_info().ranges.data_checksum` for each receipt selected from
`qualification.record().receipts()`, with original framing/secondary
readings in the existing evidence views. DATA Verified/Failed/NotChecked/absent
are not this SHA facet. NotChecked is unavailable, never Failed. Absence
satisfies ADR-0042's DATA condition without inventing Passed. No SHA/flex or
replay result changes DATA trust, and DATA failure cannot become SHA Mismatch
or alone manufacture a cut. Format 4 SHA packets remain unconsumed: no carrier
substitution or inference of setup identity.

## 4. Refusal, I/O and progress matrix

Report is always returned for a returning replay call, with qualification,
delivery and progress TOGETHER. There is no io::Result<()> or conversion that
silently erases qualification. `into_parts` returns all three; the original
std::io::Error remains owned in Delivery::Failed, not wrapped/cloned/formatted.
`#[must_use]` discourages ignoring the report; callers can consciously discard
information, but the library never silently returns a bare success.

| Situation | Delivery / progress / next action |
| --- | --- |
| Workspace admission budget refusal | Existing core_host::Error BudgetExhausted with Preflight and exact accessors; no workspace, source selection or sink call; explicit relief and retry |
| Admission checked arithmetic/invariant failure | Existing Error SizeOverflow/InconsistentEvidence respectively; sink/ledger unchanged; do not guess a workspace |
| Actual open owner | Refused(BytesNotFrozen), 0 calls/bytes, exact prefix true; drop report, accept a real seal/terminal, then obtain a new report |
| Frozen descriptor/assessment unavailable or misbound | Refused(RequiredSourceUnavailable), 0 calls/bytes; no bytes guessed, state unchanged; report inconsistency rather than automatic retry |
| Frozen cut/ambiguous/XML/unsupported/pending/failed-DATA owner with retained source | Replay normally; qualification remains attached, never over-withhold on interpretation |
| Empty source or pair | Empty pairs skipped; whole empty source Accepted with 0 calls/bytes |
| Legal Ok(n), 0<n<=offered | Count only acknowledged n and advance that remainder; next pair only after this one drains |
| Ok(0) on nonempty offer | Failed(WriteZero), no retry; previous prefix retained/exact |
| Err(e), including Interrupted/WouldBlock | Failed(the ORIGINAL e) immediately; kind, OS code and cause intact; failing call adds no acknowledged bytes |
| Ok(n)>offered | Failed(InvalidData) before indexing, prefix_is_exact=false; acknowledged_bytes is only the prior valid-call prefix, not a claim about that bad call |
| Actual source exhausted | Accepted only with acknowledged_bytes==T.len(); exact prefix true, no completion poll or flush |
| Impossible corrupt paid control (private fault only) | Failed(InvalidData) before any sink call, 0 progress/exact true; no invented source/quality reason |
| Writer panic | Unwinds; no report is fabricated, source/assessment/ledger/control retention unchanged; no rollback promise for external effects |

For legal Write behavior, acknowledged_bytes identifies exactly T[0..n] already
accepted; write_calls includes the failing attempt. Every later invocation
starts at T[0]. Drop the qualification to release the workspace/Host loan,
then choose a fresh/reset destination or manage the external prefix yourself.
No automatic error retry, write_all/write_fmt/io::copy, flush, seek/close,
destination selection or retained resume offset: L3-WRT-007/008 and ADR-0045.
ErrorKind is not an error-origin tag: a sink may itself return WriteZero or
InvalidData. Preserve that original error; callers inspect its cause and the
reported progress rather than assuming the kind proves library generation.
Counts/flags are the only library-provided progress distinction; there is no
separate origin tag, and a sink can return the same kind at the same progress.
Existing public errors/methods are unchanged; adding Workspace admission does
not make any existing error row newly reachable.

## 5. Memory A, D1, Q9 and Q22

Workspace is separate, inline, source-independent, exclusively borrowed
capacity; admission itself needs no heap allocation (AllocationFailed is
unreachable through this new constructor). An admitted workspace always has
an exact charge, so managed_bytes intentionally returns usize, unlike Host's
Option<usize>; do not align those signatures.
Its admission reserves the FULL public/private control inventory before any
factory: one reserve -> prepare -> check_actual -> commit_replacing(K,0).
Refactor private admission internally if needed; never nest a second ledger
debit for its existing 192/100-byte private controls. Include outer Workspace,
real Revision/current-assessment binding, cursor/flight/work/error, Report,
Qualification/loan, Delivery/Progress, admission result/reservation, and one
query of each exposed view/iterator. Count embedded headers once, account
actual simultaneous overlap and fixed prepaid operation capacities explicitly.
Report, Delivery and Progress are returned in caller-side/stack storage, not
stored in Workspace; their fixed single-flight control capacity is prepaid,
not a second heap allocation. Qualification alone keeps the workspace loan.
After into_parts, retaining a Delivery or copying Progress does not retain that
loan: subsequent caller-owned errors/progress copies and error payloads are
caller resources, not additional workspace-backed slots or a managed bound on
all escaped values. Include the one returning report's controls once, never
charge every later caller copy or imply the workspace owns escaped errors.
Pin the independent actual native/i686 inventory in the SAME implementation PR.
No guessed K, source double charge, hidden extra Host/Owner charge or late growth.

The private replay control amount is included ONCE in the combined inventory;
it is not blindly added to overlapping outer headers. Constructor actual-size
and K-1 factory-tripwire tests must independently expose undercharging.
Host admission, Owner K and prior refusal headroom stay unchanged. At admission,
ledger becomes original charge+K, matched by independent inventory: existing
Host/inputs/config controls plus Workspace, each counted once. No Drop
refund or reservation/ledger borrow between attempts; caller releases declared
controls explicitly only after workspace/qualification use ends. Sink buffers,
original error payloads, allocator overhead and RSS are outside that managed
capacity guarantee. Built-in errors use nonallocating ErrorKind forms.

Capture source/snapshot under the Host borrow first, run private replay while
holding the unique workspace loan, then construct the affine public handoff.
Do not hold a mutable workspace reference inside a qualifier while also passing
it to emit; no self-reference, unsafe or post-write source revalidation. Report
construction may not allocate, scan source or format error payloads.

D1: producer incoming-only bounds are unchanged; replay never runs implicitly
on dispatch/seal/terminal/queries. Public qualification construction/validation
has its OWN concrete subtotal <= Cq*(L+1), independent of selected M/p,
assessment count, premise count, other owners, receipts, frames/maps, archives
and total Q. Immutable premises remain resolved once at Host admission.
Pin equal costs at assessment ordinals 0/37 and beside long unrelated histories;
a bounded 38-slot walk must not hide in Cq. Existing raw replay work stays
exactly M+p (p includes empty pairs), radix <= p*L, and sink calls exactly c;
whole explicit call <= Cq*(L+1)+M+p*(L+1)+c with fixed documented bookkeeping.
For a legal returning sink c<=M+1; M=0 gives c=0. Re-offered tail lengths and
sink-internal work are not library byte visits. Explicit view traversal costs
are output-sensitive and separately declared, never hidden in construction.

Q9: extend the SAME tests/ whole-host counting global allocator implementation
PR. Count alloc, alloc_zeroed AND realloc independently, dealloc pairing and
positive controls including a realloc-only defect. Admit workspace outside the
window; measure the FIRST public call and its report/query/into_parts paths
with preallocated nonallocating sinks and preconstructed errors, at zero
headroom, with no warm-up. Cover success, refusals, every prefix/error/short
write, empty, cut/ambiguity and unsupported retained bytes. Admission refusal
must precede any factory or sink access. Existing 4,096-Q/65,536-delivery floods
keep zero implicit replay work and their catalog-only bound.

Q22: no source/control stores a reader/buffer/pool credit. Public replay and
qualification queries work after reader/buffer/pool drop under the live Host
borrow. Caller sink/error payloads are caller resources. Source, assessment
ordinal, producer output/terminal and ledger stay unchanged through success,
refusal, error, explicit retry and caller-caught unwind.

## 6. Required rustdoc/guide examples

The implementation must provide an introductory paragraph before examples:
“This replays original setup TEXT and returns the same record's qualification.
A seal, accepted bytes or matching packet checksum is not Complete or governing
use. All examples are synthetic, and callers own output-error retry.”
Include standard citations beside the bytes, separated from tmats policy.

### Synthetic baseline and cut variant

These are small teaching packets, not complete compliant recordings. Header
fields are little-endian; offsets restart per packet. Explicitly supply
PacketLayout::V24R1 and a labelled caller assertion of session start.

```text
setup (32 bytes, DATA length 8, no DATA checksum):
25 eb 00 00 20 00 00 00 08 00 00 00 09 00 00 01
00 00 00 00 00 00 56 ec 0e 01 00 00 41 3a 62 3b

following time (36 bytes, DATA length 10, no DATA checksum):
25 eb 09 00 24 00 00 00 0a 00 00 00 06 00 00 11
00 00 00 00 00 00 62 fc 11 00 00 00 00 00 00 00
01 00 00 00

cut setup alternative (32 bytes, DATA length 7, last byte is filler):
25 eb 00 00 20 00 00 00 07 00 00 00 09 00 00 01
00 00 00 00 00 00 55 ec 0e 01 00 00 41 3a 62 00

checksummed setup alternative (36 bytes, DATA length 8):
25 eb 00 00 24 00 00 00 08 00 00 00 09 00 01 01
00 00 00 00 00 00 5b ec 0e 01 00 00 41 3a 62 3b
00 00 00 27
```

| Bytes / domain | RCC 106-24R1 standard reference |
| --- | --- |
| Header 0–23: sync, channels 0/9, lengths, versions, sequences, flags/types, RTC and sum | Ch11 §11.1 p.11-1; §11.2.1.1 a–j pp.11-5–10 ([PDF 13](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13)); Table 11-4 p.11-6 |
| Setup 24–27: RCCVER 0e, SRCC bit8=1, FRMT bit9=0; selecting text after it is tmats extraction policy | Ch11 §11.2.7.2 introduction/a / Figure 11-34 pp.11-50–51 ([PDF 58](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=58)); §11.2.1.1 d supplies DATA length; RCCVER is not the physical layout premise |
| Cut setup byte31 is filler, excluded by DATA length; checksummed setup 32–34 filler, byte35 checksum27 | Ch11 §11.2.1.4 a–b pp.11-11–12 ([PDF 19](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19)); DATA sum covers CSDW/body/filler, not headers |
| Time 24–27 selector11, 28–33 day001, 34–35 filler | Ch11 §11.2.3.2 a, Figures 11-12/11-13 pp.11-23–25 ([PDF 31](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=31)) |
| Text A:b; versus A:b | Ch9 §9.4.1/9.4.2 p.9-2 ([PDF 8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=8)); byte preservation and seal/cut classification are tmats ADR/INT policy |

The PDFs were downloaded and SHA-256 checked against the accepted archive pins:
Ch11 `0f63792dcac39f6010df371ee0afc46a396017918f4155cba9ebab6c2d6d263e`,
Ch9 `dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`.
The cited printed pages were checked with pdftotext; viewer offsets are +8
for Ch11 and +6 for Ch9. §11.2.7.2 has an introduction and item a, not an item b.
Independent byte arithmetic checks all four lengths and header sums
(ec56/fc62/ec55/ec5b); the checksummed setup's DATA sum is **27**, not a SHA
result or runtime verification. These authoring checks never import/build tmats.

After accepting setup+time through the REAL public Host, baseline replay is
Accepted, T=`A:b;`, ClosedTerminated, TimeSeal, Aggregate unavailable/pending;
SHA unavailable and DATA absent stays absent. The cut variant replays exactly
`A:b` (never filler), with Cut and Span(0,3) kept fully blocking. Neither is
Complete. Admission/scope/read/project/apply are the existing #282 example,
not a new reader helper or source-construction API.

Future executable rustdoc tail, after that real ingestion and workspace admission:

```rust
let record = host.record(0).unwrap();
let mut output = Vec::new(); // caller-owned; allocator tests use fixed sinks
let report = record.replay_to(&mut output, &mut workspace);
assert_eq!(output, b"A:b;");
assert!(matches!(report.delivery(), Delivery::Accepted));
assert!(matches!(report.qualification().aggregate(), Aggregate::Unavailable(_)));
assert_eq!(report.qualification().sha(),
    Sha::Unavailable(Reason::ShaPrerequisitesUnavailable));
assert_eq!(report.progress().acknowledged_bytes(), 4);
let (qualification, delivery, progress) = report.into_parts();
// Handle Failed(e) while retaining qualification and the known prefix count.
// Drop qualification before reusing workspace or mutating host.
```

Checksummed bytes with DATA verification disabled must retain NotChecked and
its unavailable trust reading; with verification enabled and final `27` changed
to `26`, retain Failed. In BOTH cases replay the unchanged T after actual freeze,
SHA stays Unavailable, no integrity-only cut is invented, and first-SRCC update
eligibility is not upgraded. Initial ordering/seal and update eligibility remain
distinct, exactly as [guide cases 6–8](../guide/time-seal-trust.md).
Replay the existing TEN guide fixtures publicly: WithinSoft/NextHeader framing
Passed (exact NextHeader offset), ExactEof Supported “unconfirmed, last packet”
with possible-loss evidence, StreamOptIn Withheld, absent DATA satisfying only
that dimension, secondary-only failure separate. Stream/untrusted cases do not
freeze as a replay side effect; before real freeze they refuse, after actual
terminal freeze they retain qualifiers and bytes. Case5's future authorization
fallback stays a private negative seam, never fabricated core evidence.

## 7. Acceptance, mutants, semver and stop

Independent oracle: literal T built from pre-admission fixture bodies, plus
independent accepted-prefix/call traces. Compare every qualification field to
the private CURRENT assessment and original core evidence, not public getters
calling themselves. Preserve all #291 partition/page/retirement/reuse and
#293 error-policy tests. Positive counter/allocator controls must fail when
a counter is disabled; thresholds alone are insufficient.

| Two-sided must-fail class | Decisive probe |
| --- | --- |
| Under/over replay | Drop/duplicate first/last pair/byte, suffix, malformed/control/high byte or G\SHA; insert header/filler/newline, normalize or reconstruct: literal T equality fails |
| False authority / over-withholding | Accepted becomes Complete/Verified/governing, or frozen cut/ambiguous/XML/pending/Failed-DATA bytes are refused: typed qualifications and byte oracles fail |
| Qualification loss / stale binding | Return bare success/error, wrong owner/Host/reused slot/equal empty body, wrong current ordinal/basis, advance snapshot on query, suppress known cut or split/premature/terminal qualification: independent field/identity oracle fails |
| Under-assessment / reason swaps | Hide structural ambiguity, supported ASCII -> Unknown, cut -> generic unavailable, BytesNotFrozen/Pending/format swapped, XML -> successful ASCII, missing reason erased: isolated positive/negative facet cases fail |
| Trust-domain leakage both ways | DATA NotChecked -> Failed, replay/SHA upgrades DATA or first-SRCC trust, DATA failure -> SHA Mismatch/cut, flex/Format4 used as G\SHA: original evidence and the typed Sha::Unavailable(actual reason) oracle fail |
| Partial-output lies / retries | Offered length counted as acknowledged, lost/duplicated tail, oversized-after-short accepted or exact flag true, zero/Interrupted/WouldBlock retry, wrapped/lost cause/OS code, false rollback or hidden resume: every prefix/cap/boundary trace fails |
| Over/under completion | Extra empty/completion poll or flush, empty falsely refused, one-byte accepts truncated, late-armed error polled: exact call counts and byte vectors fail |
| Memory/work/source abuse | Unpaid/double/nested debit, missing public/result/query controls, refund on Drop, reservation held across error, allocation on first call/query, source/other-history rescan or implicit delivery replay, retained core credit: inventory/counters/global allocator/reader-drop fail |

Run each valid mutant separately with nonzero baselines, bounded timeout,
source restoration and the actual killing scope reported. The SAME PR must
contain allocator sensitivity and borrow/Send+Sync controls, not promise them
for later. Native/i686 pins and real public path tests are mandatory.

Semver: before unreleased 0.1.0, add only this module/method. Do not modify
existing signatures, error kinds, auto traits, refusal charges or views. Pin
the exact public item/method sets and enum traits via rustdoc JSON plus
cargo-semver-checks against merged main; document the additive CHANGELOG entry.
Later breaking API/auto-trait changes need the repository's 0.x major step.
No persistence/wire schema is introduced. New public variants remain
non-exhaustive, but new meaning/registry activation still needs review.

**Owner questions (ADR-0033): none identified as new semantic policy.** Exact
replay, no auto-retry, trust C, retirement cutoff and unavailable registry
assessment are already decided/derived with their recorded provenance. The
public names, affine handoff and admission inventory are engineering proposals
for independent review, not invented owner wording. If review finds a new
semantic choice, return under ADR-0033 rather than silently choose it.

After this docs-only PR: STOP. The coordinator shows a plain-English API and
qualification summary to the owner after review. Implementation waits for
contract approval/merge AND that owner showing/authorization; it is one PR
with the public allocator-gate extension. No release or publication is authorized.
