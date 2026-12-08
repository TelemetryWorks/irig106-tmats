# Public core host: API and whole-host acceptance contract

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Status: **REVIEWED CONTRACT**, merged through #280 (`be61578a`) and #281
(`d89856c4`), originally based on main `deff7e10` (#279). The two owner choices
dated 2026-12-04 remain scoped in section 6 and ADR-0044. The owner separately
authorized implementation on 2026-12-08: "Go ahead", as relayed by the coordinator;
no wider policy or release approval is inferred. The
[implementation candidate](2026-12-08-public-core-host-implementation.md) must
carry its whole-host allocator gate in the SAME PR and pass implementation review.
No earlier stub or feature-gated public preview is authorized.

Authority: [coupling / semver contract](2026-12-01-record-producer-coupling-contract.md),
[strict D1](2026-12-03-strict-framed-append-integration-contract.md),
[retirement contract](2026-12-03-strict-paged-retirement-contract.md),
[implementation and exact cut oracle](2026-12-03-strict-paged-membership-retirement.md),
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md),
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md),
[ADR-0042](../adr/0042-phase-trust-c.md) and
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md).
No new trust, governing-record, completeness, retention or input policy is selected.

## 1. One additive module, one source context

Add only `pub mod core_host` at the crate root. Keep every #241
`CoreSetupCandidate`, error and view signature/behavior unchanged, alongside
#256's flat storage/growth/charges. There is no adoption, conversion, shared
mutable candidate, flat mirror, coalescing, or second setup-text copy.
`CoreSetupCandidate` remains the supplied/unqualified single-channel diagnostic
API; `core_host::Host` supplies source-derived multi-owner routing, paged text,
trust-consuming phase findings, receipt summaries and retirement. Neither is a
Complete/governing/usable record, parser, rule basis or configuration timeline.

One Host is one ADR-0043 routing context, across all channels. Recording/input
labels do not merge contexts. Caller owns the sole core reader, PacketBuf and
original Result. tmats never opens, reads, seeks or calls an I/O closure. Source
acquisition, including explicit `-` for stdin, remains a host/CLI concern
([ADR-0038](../adr/0038-owner-lookup-streaming-and-cli-policies.md)).

The following Rust blocks are the **complete proposed public inherent surface**,
not executable declarations in this PR. Struct fields/constructors are private
unless shown. All new enums are `#[non_exhaustive]`; callers need wildcard arms.
Enums implement Clone/Copy/Debug/Eq/PartialEq; all structs implement bounded
Debug. Error additionally implements Display and std::error::Error. Host,
Scope, Pending and read views have no Clone, Default, from_parts, Deserialize,
owned-snapshot or public implementation trait. Iterators allocate nothing and
are fused; their concrete types and internal storage are private. Error implements
Debug, Display and std::error::Error, but **not Clone, Copy, Eq or PartialEq**;
allocation-failure evidence need not support them. Adding these traits later is
additive; removing a promised trait after 0.1 is breaking.

**Owner Q-A, 2026-12-04: "THREAD-SAFE"**
([decision record](../adr/0044-public-core-host-thread-safety-and-input-scope.md)).
Host and every public view are Send + Sync, matching #241. Pin Host, Context,
Premise, Error, all non-generic borrowed views and their returned opaque iterators
as Send + Sync. Pin Scope, Pending and ReadAccess conditionally: Send when their
reader/buffer/result and R are Send; Sync when those borrowed components and R
are Sync. Include positive compile assertions for **every** public type/view and
returned iterator with the pinned core reader over Cursor, plus negative controls
with a non-Send/non-Sync Read implementation. Mutable operations still need
exclusive access; Send/Sync does not introduce concurrent mutation or I/O.

The current private Producer is !Send/!Sync because retained Recent/Plan identity
fields contain raw pointers used only for identity comparison, never dereferencing.
Those stored identities must become plain IDs or address values (not retained raw
pointers), preserving receiver/context binding, stale/foreign rejection and
checked non-wrapping uniqueness. Require a safe-interface prototype and regression
pins. An unsafe impl of Send/Sync is **not an alternative** under the crate's
`#![forbid(unsafe_code)]` policy; no exception, lifetime erasure or weakened identity
check is authorized. #241's existing Send/Sync guarantees remain unchanged.

## 2. Configuration and actual delivery

```rust
// irig106_tmats::core_host; standard/existing tmats/core types are referenced.
use std::{io::Read, iter::FusedIterator};
use irig106_core::{WholePacketReader, PacketBuf, WholeEvent};
use irig106_tmats::{ManagedBudget, BudgetExhausted, AdmissionPhase,
    SetupStreamEvent, SetupPacketOrigin, SetupPacketObservation, SetupJoinScope,
    SetupSummary, Span, FramedRegion, ProvenancedSetupFragment,
    SetupTextRangeError, SetupProvenanceRangeError, SetupMappedRange};

#[non_exhaustive]
pub enum PacketLayout { V04, V05, V07, V09, V11, V13, V15, V17, V19, V20,
                  V22, V23, V24, V24R1 }
pub struct Premise<'a> { /* private */ }
impl<'a> Premise<'a> {
    pub fn supported(layout: PacketLayout, input: Option<u64>, label: &'a str) -> Self;
    pub fn unsupported(raw: u32, input: Option<u64>, label: &'a str) -> Self;
    pub fn layout(&self) -> Option<PacketLayout>;
    pub fn unsupported_raw(&self) -> Option<u32>;
    pub fn input_key(&self) -> Option<u64>;
    pub fn label(&self) -> &'a str;
}
pub struct Context<'a> { /* private */ }
impl<'a> Context<'a> {
    pub fn explicit(premises: &'a [Premise<'a>]) -> Self;
    pub fn premises(&self) -> &'a [Premise<'a>];
    pub fn label(&self) -> &'static str;
}
pub struct Host<'ctx> { /* private */ }
impl<'ctx> Host<'ctx> {
    pub fn admit(context: &'ctx Context<'ctx>, asserted_start: Option<&'ctx str>,
                 active_limit: usize, budget: &mut ManagedBudget) -> Result<Self, Error>;
    pub fn try_scope<'h, R: Read>(&'h mut self,
        reader: &'h mut WholePacketReader<R>, packet: &'h mut PacketBuf,
        recording: Option<u64>, input: Option<u64>, budget: &mut ManagedBudget)
        -> Result<Scope<'h, 'ctx, R>, Error>;
    pub fn record_count(&self) -> usize;
    pub fn active_count(&self) -> usize;
    pub fn record(&self, ordinal: usize) -> Option<Record<'_>>;
    pub fn records(&self) -> impl FusedIterator<Item = Record<'_>> + '_;
    pub fn changes(&self) -> impl FusedIterator<Item = Change<'_>> + '_;
    pub fn prefix_evidence(&self) -> impl FusedIterator<Item = Evidence<'_>> + '_;
    pub fn pending_summary(&self) -> Option<SetupSummary<'_>>;
    pub fn pending_range(&self) -> Option<(SetupPacketOrigin, SetupPacketOrigin)>;
    pub fn terminal(&self) -> Option<Terminal<'_>>;
    pub fn managed_bytes(&self) -> Option<usize>;
}
#[non_exhaustive]
pub enum ReadKind { Next, ExplicitCoreRetry }
#[non_exhaustive]
pub enum Outcome { Packet, CoreRefusal, Terminal, Fused }
pub struct Scope<'h, 'ctx, R: Read> { /* private */ }
impl<'ctx, R: Read> Scope<'_, 'ctx, R> {
    pub fn host(&self) -> &Host<'ctx>;
    pub fn read_access(&mut self) -> Result<ReadAccess<'_, R>, Error>;
    pub fn project<'d>(&'d mut self,
        actual: &'d Result<Option<WholeEvent>, irig106_core::Error>)
        -> Result<Pending<'d, 'ctx, R>, Error>;
}
pub struct ReadAccess<'a, R: Read> { /* private */ }
impl<'a, R: Read> ReadAccess<'a, R> {
    pub fn into_parts(self) -> (&'a mut WholePacketReader<R>, &'a mut PacketBuf, ReadKind);
}
pub struct Pending<'d, 'ctx, R: Read> { /* private */ }
impl<'ctx, R: Read> Pending<'_, 'ctx, R> {
    pub fn actual(&self) -> &Result<Option<WholeEvent>, irig106_core::Error>;
    pub fn packet(&self) -> &PacketBuf;
    pub fn host(&self) -> &Host<'ctx>;
    pub fn read_kind(&self) -> ReadKind;
    pub fn outcome(&self) -> Result<Outcome, Error>;
    pub fn try_apply(&mut self, budget: &mut ManagedBudget)
        -> Result<Option<SetupStreamEvent>, Error>;
    pub fn permit_core_retry(&mut self) -> Result<(), Error>;
    pub fn changes(&self) -> Option<impl FusedIterator<Item = Change<'_>> + '_>;
}
```

PacketLayout is an explicit **physical packet-format premise**, not discovery from
RCCVER, header revision or size policy, and not a Chapter-9 rule basis. Its
fourteen alternatives are precisely the inspected descriptor inventory in
[the layout-binding contract](2026-12-01-setup-layout-binding-contract.md) and
[hash-pinned source record](2026-11-27-historical-csdw-layout-sources.md).
`unsupported.raw` is opaque caller provenance, not a standard edition code.
Empty, unsupported and conflicting premise sets stay available as such; there
is no first-wins resolution. All premises apply to this context and must agree;
input keys are provenance, not a per-channel selector. Context/Premise can be
selectively re-exported audited internal types with only these methods public;
no unsafe slice casts, self-reference or allocated context adapter is allowed.

Host::admit resolves all B immutable premises **once**, in O(B) work, and stores
the supported descriptor OR the Missing/Unsupported/Conflicting result (including
its existing raw/index evidence). Negative results are cached too. It does not
reject admission merely because the layout is unavailable, choose a first premise,
or discard caller labels/premises. Per-delivery binding consumes this cached
result in O(1), retaining packet/receiver qualification checks; it never calls
the current B-scanning select() per packet. Cache controls belong to the complete
admission inventory and are charged once. Test large agreeing and conflicting
premise sets, missing/unsupported sets, and repeated setup dispatches: admission
visits B premises, while delivery work is independent of B. A rescan mutant must
fail the per-delivery counters.

`asserted_start` is a labelled caller assertion. None does not mean lost bytes
or initial eligibility. `active_limit` is an admitted logical index-slot ceiling,
not a standard channel/record limit or an archive cap. It is immutable for this
Host, does not eagerly allocate proportional storage, and may refuse a recording
needing more simultaneous unsealed phases. Retired slots are reused; retained
record count may exceed the ceiling. There is no age/eviction fallback. There is no default active_limit. Rustdoc must
explain that the required ceiling counts simultaneous unsealed phases, including
initial/update owners separately, not just distinct channels. SRCC=0 or untrusted
initial phases can stay active until terminal; a channel count is not a safe
sizing rule. Choose an explicit conservative ceiling within the managed budget;
if it proves too small, abandon and rescan with a larger initial limit.

Zero is allowed: pre-text/no-text processing remains available, but the first
new-owner admission returns ActiveCapacityExceeded. A value exceeding the
internal checked maximum returns SizeOverflow before factories: require checked
`(active_limit + 1) * (64 * L)` to be representable, together with all fixed-control
inventory arithmetic. This is a representation bound, not a standard limit.
No eager active_limit-sized allocation is authorized.

Host admission prepays its complete public/private fixed controls, including
scope/access/pending/output/error/read-view controls, in ONE full-peak
reservation/commit. Private constructor factoring must avoid double debits.
`try_scope` validates a fresh Host and attaches the reader/buffer once through a
zero-byte transaction using those prepaid controls. No per-packet scope admission.
A second attachment, including after abandonment, returns ScopeAlreadyAttached
without mutation. This implements owner Q-B, 2026-12-04: "ONE INPUT PER HOST"
for 0.1. There is no cross-file continuity. The
[hash-verified RCC 106-24R1 audit in ADR-0044](../adr/0044-public-core-host-thread-safety-and-input-scope.md#q-b-standard-audit-rcc-106-24r1)
records the exact provisions and PDF pages:

- Chapter 10 §10.5.1 a–c, pp. 10-17–18: the multiple-file clause describes
  simultaneous recording in separate files, not a sequential file chain. Each
  compliant file starts with its own Format 1 setup record, then a time packet
  as the first dynamic packet.
- Chapter 10 §10.5.2 / Table 10-7, pp. 10-19–22: file entries have no
  previous/next-file or recording-membership field. Item g, p. 10-22, denies
  presumed temporal ordering; directory-block links are not file-chain links.
- Chapter 10 §10.11.4, pp. 10-38–39: filennnn and create/close times are a
  naming convention, not setup-continuity evidence.
- Chapter 11 §11.2.1.1 f, pp. 11-7–8 (item f on p. 11-8): per-channel session
  counters need not start at 0x00 and cannot identify continuity between files.
- Chapter 11 §11.2.7.4 e / Table 11-32, Root Index File Size, p. 11-60:
  split-media file size supports index-offset recalculation, not setup carryover.

The standard defines neither a requirement for nor an in-band signal of setup
continuity across files. That audit conclusion is distinct from the owner's
one-input API choice. Directory, name and time metadata are caller-side hints
at most. [INT-045](../INTERPRETATIONS.md#int-045) forbids inferring a new session
from a file boundary. A future additive API in a later 0.x release could continue
with the next file only as an explicit caller assertion, with a reviewed
ADR-0043 context/continuity decision. Neither a boundary, metadata nor apparent
sequence continuity supplies that assertion automatically.
Context and its caller-owned premises outlive Host; no self-borrowed Host layout.

`read_access` lends the same objects and marks AwaitingProjection. Caller makes
exactly one core call, outside tmats, retains its original Result, then projects
once. Source association is checked, not authentication of caller I/O: do not
replace the reader/buffer, seek/reset, replay Results or make extra reads within
a scope. Rust excludes their reuse while Pending/borrowed views remain live.
A failed projection still yields a Pending retaining the actual input;
`outcome`/`try_apply` report the stored projection error: InconsistentEvidence
for a detected foreign/stale/replayed source association, SizeOverflow for ingress
ordinal exhaustion, or ProjectionUnavailable for an unsupported projection. Protocol misuse may make
`project` itself refuse; it never takes ownership of the caller's Result.

`try_apply` dispatches actual packets (Some event for text; None for no-text),
reduces actual terminals once, and accepts fused terminal observations with
empty changes. A core refusal requires `permit_core_retry`, never EOF or an
unavailable-text fallback. Successful permission allows the next **actual** core
call labelled ExplicitCoreRetry; it does not accept a packet or advance the
producer cursor. Failed tmats admission instead retries this SAME Pending,
without re-reading, re-projecting or changing its ordinal. A second acceptance
refuses. `changes` is None until successful apply, Some for committed packet/
terminal/fused outcomes (empty on fused), and None after core-retry permission.
`host().changes()` always means the last accepted delivery, never the refused
current one. A Pending holds no budget reservation or ledger borrow on return.

Pause keeps Scope/Pending alive. Drop/abandonment neither drains nor generates
EOF/refunds; an unaccepted delivery blocks further reads. Unavailable membership,
seed or projection has no automatic recovery: only explicit scope abandonment
is supported here. ActiveCapacityExceeded requires a larger initial ceiling for
a separate scan, not discarding owners; budget refusal permits explicit credit
relief and retry. No in-place ceiling expansion or resume-after-abandon API.

## 3. Borrowed records and qualified evidence

```rust
#[non_exhaustive]
pub enum Phase { Initial, Update }
pub struct Record<'a> { /* private, bound to this Host */ }
impl<'a> Record<'a> {
    pub fn ordinal(&self) -> usize;
    pub fn channel(&self) -> u16;
    pub fn phase(&self) -> Phase;
    pub fn is_active(&self) -> bool;
    pub fn text_len(&self) -> usize;
    pub fn fragments(&self) -> impl FusedIterator<Item = &'a ProvenancedSetupFragment> + 'a + use<'a>;
    pub fn text_spans(&self) -> impl FusedIterator<Item = &'a [u8]> + 'a + use<'a>;
    pub fn text_range(&self, span: Span)
        -> Result<impl FusedIterator<Item = &'a [u8]> + 'a + use<'a>, SetupTextRangeError>;
    pub fn map_range(&self, span: Span)
        -> Result<impl FusedIterator<Item = SetupMappedRange<'a>> + 'a + use<'a>, SetupProvenanceRangeError>;
    pub fn frames(&self) -> impl FusedIterator<Item = FramedRegion> + 'a + use<'a>;
    pub fn receipt(&self, ordinal: usize) -> Option<Receipt<'a>>;
    pub fn receipts(&self) -> impl FusedIterator<Item = Receipt<'a>> + 'a + use<'a>;
    pub fn join_witnesses(&self) -> impl FusedIterator<Item = Receipt<'a>> + 'a + use<'a>;
    pub fn evidence(&self) -> impl FusedIterator<Item = Evidence<'a>> + 'a + use<'a>;
    pub fn has_finding(&self, finding: Finding) -> bool;
    pub fn seal(&self) -> Option<Seal<'a>>;
    pub fn continuity(&self) -> Option<Continuity<'a>>;
}
pub struct Receipt<'a> { /* private */ }
impl<'a> Receipt<'a> {
    pub fn record_ordinal(&self) -> usize;
    pub fn ordinal(&self) -> Option<usize>;
    pub fn event(&self) -> SetupStreamEvent;
    pub fn scope(&self) -> Option<SetupJoinScope>;
    pub fn before(&self) -> usize;
    pub fn after(&self) -> usize;
    pub fn pair_ordinal(&self) -> Option<usize>;
    pub fn packet_info(&self) -> Option<&'a irig106_core::PacketInfo>;
    pub fn installs_first_stop(&self) -> bool;
    pub fn installs_first_unavailable(&self) -> bool;
    pub fn installs_unavailable_barrier(&self) -> bool;
    pub fn summary(&self) -> Option<SetupSummary<'a>>;
    pub fn closed_by(&self) -> Option<Receipt<'a>>;
    pub fn pretext(&self) -> Option<(SetupPacketOrigin, SetupPacketOrigin)>;
}
pub struct Change<'a> { /* private */ }
impl<'a> Change<'a> {
    pub fn record(&self) -> Record<'a>;
    pub fn event(&self) -> Option<SetupStreamEvent>;
    pub fn late_evidence_changed(&self) -> bool;
    pub fn terminal_applied(&self) -> bool;
    pub fn label(&self) -> &'static str;
}
pub struct Seal<'a> { /* private */ }
impl<'a> Seal<'a> {
    pub fn origin(&self) -> SetupPacketOrigin;
    pub fn packet_end(&self) -> u64;
    pub fn packet_info(&self) -> Option<&'a irig106_core::PacketInfo>;
}
#[non_exhaustive]
pub enum ContinuityStatus { Pending, Packet, Terminal }
pub struct Continuity<'a> { /* private */ }
impl<'a> Continuity<'a> {
    pub fn status(&self) -> ContinuityStatus;
    pub fn first_uncertainty(&self) -> Option<SetupPacketObservation>;
    pub fn event(&self) -> Option<SetupStreamEvent>;
    pub fn text_receipt(&self) -> Option<Receipt<'a>>;
    pub fn packet_info(&self) -> Option<&'a irig106_core::PacketInfo>;
    pub fn terminal(&self) -> Option<Terminal<'a>>;
}
pub struct Evidence<'a> { /* private */ }
impl<'a> Evidence<'a> {
    pub fn findings(&self) -> impl FusedIterator<Item = Finding> + 'a + use<'a>;
    pub fn origin(&self) -> Option<SetupPacketOrigin>;
    pub fn observation(&self) -> Option<SetupPacketObservation>;
    pub fn packet_info(&self) -> Option<&'a irig106_core::PacketInfo>;
    pub fn receipt(&self) -> Option<Receipt<'a>>;
    pub fn terminal(&self) -> Option<Terminal<'a>>;
    pub fn raw_prefix(&self) -> Option<[u8; 4]>;
    pub fn readings(&self) -> impl FusedIterator<Item = Reading<'a>> + 'a + use<'a>;
}
```

Record is an **observed setup candidate**, not completeness certification.
Ordinals are Host-local display/query coordinates, never global IDs or mutation
capabilities; no mutator accepts them. Links resolve to borrowed Receipt views
through the retained logical store, not reused active slots or another Host.
Views cannot outlive Host or overlap its mutation. There are no public active
coordinates, adopt/move-out, eager Vec/slice facade or conversion to
OwnedSetupSequence. Range/map spans are assembled-record coordinates; map output
retains original packet coordinates and global fragment ordinals. Empty text
has a real fragment and receipt; no-text witnesses have no fragment/receipt
ordinal/summary. A combined witness reports all installed facets once.
Receipt::pair_ordinal and the three installs_* predicates deliberately match
#241. Host::pending_summary intentionally differs: Some is the pre-first-receipt
P summary; after its transfer it is None, rather than #241's empty summary view.
This exposes P's presence without duplicating the designated receipt's summary;
#241's method and behavior are unchanged.

Frames include the current unterminated suffix with hidden colon, using cached
metadata, not a rescan. Raw chunks/maps remain byte-exact, including duplicates.
Evidence.observation returns only a retained receipt/unavailable observation,
not a reconstructed packet observation. Map fragment ordinals are record-global;
piece ordinals remain local to their original fragment, as in #241.
Explicit traversal of records/fragments/receipts is output-sensitive and may
visit archives; it is not performed inside read/project/apply/changes or Debug.
`managed_bytes` is an explicit checked inventory query and may traverse retained
owners; use budget.charged() for O(1) per-delivery ledger observation.

Changes enumerate the current ordered A / changed-Q / S union, deduplicated by
logical owner. event is the generic per-delivery event for pre-delivery A/S,
not a fabricated event for an archived Q-only recipient. late_evidence_changed
labels first uncertainty or resolution of an already-armed link (new arming
is reported by Seal/findings); terminal_applied labels only actual
current A/Q/S terminal publication. Empty changes do not imply missing input:
the original Result remains available. Accessors inspect stored scalar/source
facts without another capture, text copy or allocation.

### Finding/readings/terminal vocabulary

```rust
#[non_exhaustive]
pub enum Finding {
    FirstTimeCandidate, InitialOrderingViolation,
    SourceInventoryUnavailable, LayoutBindingUnavailable,
    InitialFirstCandidateUntrusted, FirstSrccDisagreement,
    MarkerUnsupportedProfile, MarkerReservedType,
    MarkerUnsupportedRevision, MarkerShortCsdw,
    MarkerUnsupportedShape, MarkerUnsupportedSelector,
    MarkerSecondaryFailed, MarkerSecondaryUnavailable,
    MarkerDataFailed, MarkerDataNotChecked,
    MarkerDataUnsupportedFuture, FramingStreamOptIn,
    FramingUnsupportedFuture, MarkerChannelUseFinding,
    FirstSrccZero, FirstSrccUndefined,
    FirstSrccDataFailed, FirstSrccDataNotChecked,
    FirstSrccDataUnsupportedFuture,
    /// Derived composition: coordinator ruling layered on generic owner Q1,
    /// reported without objection, not explicitly owner-approved.
    /// See ADR-0042, derived-first-srcc-framing-condition; guide example 10.
    FirstSrccFramingWithheld,
    InitialStartUnavailable, BindingConflict,
    RecoveryBeforePacket, InitialSealBoundary,
    UpdateSealBoundary, FirstContinuousFollower,
}
#[non_exhaustive]
pub enum ReadingKind {
    Layout, Framing, SetupVersion, SetupSrcc, SetupFormat, SetupReserved,
    MarkerEligibility, MarkerRevision, MarkerGeometry, MarkerSelector,
    ClockDate, ClockFormat, ClockSource, ClockIts, ClockNtf, ClockTs,
    ClockReserved, SecondaryChecksum, DataChecksum, ChannelUse,
}
#[non_exhaustive]
pub enum ReadingStatus {
    Present, Supported, Passed, Failed, NotChecked, NotApplicable,
    NotDefined, Unavailable, Unsupported, Conflicting, Withheld, Finding, NoFinding,
}
pub struct Reading<'a> { /* private */ }
impl Reading<'_> {
    pub fn kind(&self) -> ReadingKind;
    pub fn status(&self) -> ReadingStatus;
    pub fn label(&self) -> &'static str;
    pub fn layout(&self) -> Option<PacketLayout>;
    pub fn expected(&self) -> Option<u64>;
    pub fn actual(&self) -> Option<u64>;
    pub fn offset(&self) -> Option<u64>;
    pub fn word_span(&self) -> Option<Span>;
    pub fn body_span(&self) -> Option<Span>;
}
#[non_exhaustive]
pub enum TerminalKind { Clean, Tail, Error }
#[non_exhaustive]
pub enum TerminalError {
    NoCompletePacket, Io(std::io::ErrorKind), Admission, Pool, Header,
    RecoveryLimit { limit: u64 }, Unsupported,
}
pub struct Terminal<'a> { /* private */ }
impl Terminal<'_> {
    pub fn kind(&self) -> TerminalKind;
    pub fn position(&self) -> u64;
    pub fn tail(&self) -> Option<irig106_core::Tail>;
    pub fn recovery(&self) -> Option<irig106_core::Recovery>;
    pub fn error(&self) -> Option<TerminalError>;
    pub fn label(&self) -> &'static str;
}
#[non_exhaustive]
pub enum ErrorKind {
    BudgetExhausted, AllocationFailed, SizeOverflow, ActiveCapacityExceeded,
    ScopeAlreadyAttached, ReadRequired, ProjectionOutstanding, UnfinishedDelivery,
    AlreadyAccepted, WrongOutcome, CoreRetryRequired, SourceOrder,
    ProjectionUnavailable,
    UnavailableMembership, UnavailableSeed, InconsistentEvidence,
}
pub struct Error { /* private, no retained core Result/credit */ }
impl Error {
    pub fn kind(&self) -> ErrorKind;
    pub fn budget(&self) -> Option<BudgetExhausted>;
    pub fn admission_phase(&self) -> Option<AdmissionPhase>;
    pub fn requested_additional(&self) -> Option<usize>;
}
```

has_finding(false) means not recorded, not that a guard passed.
Finding names preserve the reviewed [32-role inventory](2026-12-01-phase-role-inventory.md).
Numeric discriminants/ordering are unspecified; no stable repr, mask API,
validity verdict or Complete conversion is promised. Growing the internal saturated mask requires a reviewed
storage/bound change even though the public enum is non-exhaustive. Evidence
retains combined first-occurrence findings from each actual event, not one
arbitrary first-bad-packet summary. No public evidence constructor/authority.

Reading projects retained facts, never another decoder or Boolean seal override:

| Kind | Status/value semantics |
| --- | --- |
| Layout | Supported with layout; Unavailable if missing; Unsupported with actual opaque raw premise; Conflicting with expected/actual premise indices |
| Framing | Passed for WithinSoft/NextHeader; Supported for ExactEof, with label "unconfirmed, last packet"; Withheld for StreamOptIn; Unsupported for future authorization; offset only for NextHeader; original authorization stays in PacketInfo |
| SetupVersion/Srcc/Format/Reserved | Present with actual raw byte/bit/mask, NotDefined under that layout, or Unavailable binding; label retains the actual version-field name |
| MarkerEligibility | Supported recognised kind or NotApplicable/Unsupported; actual is the unchanged header data type |
| MarkerRevision | Supported/Unsupported with expected/actual revision, or NotApplicable |
| MarkerGeometry | Supported with CSDW/body spans; short word Unavailable with expected 4/actual length; Unsupported shape with expected/actual length |
| MarkerSelector | Unsupported with actual selector when geometry withholds it |
| Clock fields | Present raw selector/mask; ITS NotDefined if its layout does not define it; no clock interpretation or seal authority |
| SecondaryChecksum | Passed/Failed/Unavailable/NotApplicable from the core-selected reading; alternatives remain in PacketInfo |
| DataChecksum | Passed/Failed/NotChecked/NotApplicable/Unsupported; never relabel NotChecked as Failed |
| ChannelUse | Finding with offset, NoFinding, Unavailable historical scope, or NotApplicable; separate from marker support |

ExactEof supports sealing under ADR-0042 but is not confirmed size admission.
Its distinct Supported status and qualified label are mandatory; retain core's
Unconfirmed(ExactEof) in PacketInfo and ADR-0041's unconfirmed-size possible-loss
evidence in the summary. Public guide replay must assert these three together,
separately from the Passed WithinSoft/NextHeader cases.

FirstSrccFramingWithheld rustdoc must link
[ADR-0042's derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition)
and guide example 10, and retain the coordinator-ruling/non-approval qualifier
shown in the sketch. It must not call that composition owner-approved.

Only applicable stored readings are enumerated. Missing source/readings yield
no reading, not a fabricated pass/zero; unused scalar/span accessors return
None. Numeric conversion is lossless (all stored raw fields fit u64); labels
are diagnostic, not identifiers. Core PacketInfo, raw prefix and observations
preserve original qualifiers. No omitted time DATA/checksum bytes are claimed
retained. Terminal is a bounded cause/location/recovery summary, not a lossless
retained core Error. Its label states context scope, never per-archive EOF.

## 4. Refusals, reporting visibility and guarantees

All mutator errors preserve Host, text/maps/frames, summaries/P/Q, index/free
chains, output and accepted cursor, and the pre-attempt ledger. A projection
can already have advanced ingress: Pending retains that single projection.
Original Result/PacketBuf remain caller-owned on every outcome. Error formatting
is bounded, diagnostic and not a wire schema. Do not box/copy core Error into
Host error history. Known Full, overflow and allocation failures must retain
their categories through private error mapping; current private generic
Storage/Capacity adapters must be refined before public exposure, without
changing #241. No legitimate resource refusal is InconsistentEvidence or
malformed input. requested_additional is None on unrepresentable requests;
budget() exists only when actual BudgetExhausted evidence is available.

The method matrix is exhaustive for public ErrorKind results. Core I/O/admission
errors stay in the original core Result and are not tmats allocation errors.
Checks of protocol state precede projection/reduction checks; no variant below
permits skipping a delivery. All failures leave the producer/ledger unchanged;
only project creates the one ingress projection, successful read_access changes
the read gate, and successful permission changes the retry gate.

| Method | Possible ErrorKinds | State and supported next action |
| --- | --- | --- |
| Host::admit | BudgetExhausted, AllocationFailed, SizeOverflow | No Host published, exact pre-attempt ledger. Explicit relief/revised representable configuration, then new admission. Layout-unavailable results are cached, not errors; active_limit=0 is valid. |
| Host::try_scope | ScopeAlreadyAttached, BudgetExhausted | Attachment flag unchanged on failure. BudgetExhausted is conservative: reserve(0) can refuse only on an already-overdrawn ledger, unreachable through the public ManagedBudget API (test-only fixture below); explicit relief permits retry on the fresh Host. ScopeAlreadyAttached is permanent for this Host, including after abandonment; use a new Host for another scan. |
| Scope::read_access | ProjectionOutstanding, UnfinishedDelivery | Gate unchanged. AwaitingProjection requires projecting the outstanding actual Result. Pending requires resolving that SAME Pending; dropping it cannot reopen reading. |
| Scope::project | ReadRequired, UnfinishedDelivery | Protocol refusal leaves gate/ingress unchanged: obtain read_access first, or resolve the existing Pending. With an outstanding read it returns Ok(Pending), even when association/projection fails; that Pending retains the actual Result and stored error, never a fresh read opportunity. |
| Pending::outcome | InconsistentEvidence, ProjectionUnavailable, SizeOverflow | Read-only; reports the stored projection error. Detected foreign/stale/replayed Result association is InconsistentEvidence, unsupported projection is ProjectionUnavailable, exhausted ingress ordinal is SizeOverflow. These are permanent for this delivery: inspect evidence and abandon; no re-projection. Otherwise returns the stored Outcome, including after acceptance. |
| Pending::try_apply | AlreadyAccepted, CoreRetryRequired, BudgetExhausted, AllocationFailed, SizeOverflow, ActiveCapacityExceeded, SourceOrder, ProjectionUnavailable, UnavailableMembership, UnavailableSeed, InconsistentEvidence | On success accepts exactly once. AlreadyAccepted changes nothing. CoreRetryRequired requires explicit permit_core_retry. BudgetExhausted/AllocationFailed leave SAME Pending retryable after explicit relief, with no held reservation. All other errors are permanent for this scope: preserve evidence, abandon, and where applicable rescan with corrected initial configuration. Stored projection errors propagate unchanged. |
| Pending::permit_core_retry | AlreadyAccepted, WrongOutcome, InconsistentEvidence, ProjectionUnavailable, SizeOverflow | Only an unaccepted actual CoreRefusal succeeds, reopening the gate as ExplicitCoreRetry without producer acceptance. A non-refusal is WrongOutcome; Pending remains usable by its proper operation. AlreadyAccepted includes a second permission. Stored projection errors propagate unchanged and require abandonment. |

SizeOverflow occurs only at admit's checked controls/ceiling arithmetic, at
project's stored ingress ordinal exhaustion (reported by outcome/try_apply/
permit_core_retry), or at try_apply's checked page/text/map/frame/receipt counts,
logical owner IDs, generations, extents and peak/retained inventory arithmetic.
It never wraps, retries automatically or becomes AllocationFailed. Neither
try_scope nor read_access performs a fallible size calculation after admission.
Association checks are structural source checks, not a promise to authenticate
indistinguishable fabricated Results; the original-result/one-read caller
preconditions still apply. SourceOrder denotes producer cursor/terminal-order
refusal after a valid projection; it does not replace a detected source mismatch.

ActiveCapacityExceeded is **terminal for this scope**, even though its first
refusal is atomic. The same Pending cannot succeed on retry: immutable capacity
cannot grow, and later input cannot retire an owner before this delivery is
accepted. Recovery is explicit abandonment and a separate scan with a larger
initial ceiling, never eviction or dropping the pending packet. Unavailable
membership/seed likewise permits abandonment only. Resource retries alone may
use the same Pending after relief; no smaller/exact fallback or implicit retry.
The public ManagedBudget invariant is charged <= limit: try_set_limit below
live charge refuses with LimitBelowCharge, leaving the ledger unchanged. Thus
try_scope's reserve(0) cannot produce BudgetExhausted through supported public
calls, even at zero headroom. Pin that invariant and successful zero-headroom
attachment in the public tests. Exercise the defensive refusal/relief path only
with an existing cfg(test)-only overdrawn-ledger fixture inside budget's private
test module, as in #262; add no public setter or fault hook and do not claim a
publicly reachable refusal fixture.

The implementation must pin every reachable matrix row, precedence, and
terminal/retryable classification with public-path tests; the unreachable
try_scope budget case uses the private fixture above. Include foreign/replayed Results,
second attachment after abandonment, zero/overflowing active_limit and wrong
core-retry outcomes.

One summary per context follows every committed text receipt, including Joined
and empty text. Incoming packet/loss belongs to the new receipt; failed handoff
publishes nothing. P transfers whole to the first receipt; terminal before text
reports P without a fake receipt. Summary labels retain ADR-0041's bounded/
non-lossless scope and separate ordinary/loss dimensions. A time seal never
closes the summary interval. Nothing is silently repaired or deleted.

Retirement changes membership only, on the reviewed sealed handoff (all Q/S
recipients established) or real terminal. Payloads/findings remain retained;
active slots reuse at the tail with new never-wrapping logical IDs. Q resolves
on the first readable same-channel packet, remains uncertain through applicable
unknown evidence, and closes on a real terminal. A Packet continuity resolution
may be positive, negative or unavailable: event/check/source remain exposed.
Only actual related text + reviewed binding + Joined installs
FirstContinuousFollower. No search beyond a first contrary resolution.

The cutoff is the [#275 coordinator derivation](../adr/0043-recording-receipt-summary-recipient.md#retirement-observation-scope-coordinator-derivation),
confirmed 2026-12-03 and reported to the owner, NOT owner-approved. Exactly:
(1) retired non-S owners cease generic per-delivery events, but changed Q has
qualified Change/Continuity evidence; (2) after Q resolves AND S hands off,
later no-text join facets/witnesses freeze; (3) terminal is one qualified context
cause, with terminal_applied only on actual current A/Q/S targets. No other
exclusions. Earlier uncertainty, negative/unavailable resolution, text, maps,
frames, receipts, summaries/loss and findings remain inspectable. No Complete,
governing, valid/invalid time, text Incomplete or usable-N conclusion follows.

Memory A: ONE full-peak reservation before any text/capture/page/input factory;
actual capacities/slack checked while all temporaries coexist; ONE commit then
infallible publication. Retained charge excludes dropped temporaries; R=0 for
this retirement route. Public controls/views/errors are inventoried once on
native/i686 rather than assumed to equal #279's private sizes. No Drop refund.
Caller uses the SAME aggregate ManagedBudget and external lock across each
operation. Borrowed configuration/source storage and caller-owned output
collections need their own known charges in the declared aggregate domain;
Host cannot infer their capacities or treat unknown quantities as zero.
managed_bytes reports Host-owned controls/backing, not allocator overhead/RSS
or core pool capacity. After actual last-owner destruction, caller may explicitly
release that amount using ManagedBudget; no release while views remain alive.

Q9: successful tmats no-text/terminal/return bookkeeping allocates nothing,
including first transitions at zero headroom, using prepaid controls. Whole-host
zero-allocation claims are limited to the concrete admitted reader/pool and
allocation-free synchronous input fixture tested below, not arbitrary Read
implementations or formatted caller exports. Q22: retained setup copies once
and holds zero core credits; it can exceed the small current-packet pool and
survives reader/buffer/pool destruction. D1: try_apply plus bounded changes
costs a fixed derived multiple of
`m + d + (t + a + q_changed + P + S + 1)*L`: m new text bytes, d incoming
source/map descriptors, t new terminated frames, a current active phases, and
q_changed only links actually changed by this delivery. P=S=1; L is fixed radix
depth. Host admission alone costs O(B) for B caller-supplied premises;
its cached supported/negative resolution makes per-delivery premise work O(1).
Unlike #274's uncached `40(B+1)` byte/source allowance, this public route must
replace premise selection with the admission cache. Derive and pin its fixed
cached-binding coefficient in the public whole-path counters; do not merely
rename B a constant. A real terminal may close all pending Q once;
unrelated/repeated traffic cannot visit them. No old byte/map/receipt/frame,
archive N or total-Q term; not an amortized promise. Explicit archive/range
queries may walk retained fragments/archives and cost O(N*L + output); arbitrary
host I/O time is also separate. Neither cost is hidden in apply/changes.

Kept private: Producer/ports, phase State/Plan/Role mask, ingress projection,
ready/pending capture internals, PagedSlots/forests/split loans, ActiveIndex and
coordinates, locator/queues/Publication, factories/fault seams/counters, context
binding proofs and core-authorization forging/future test constructors. No public
observe_unknown injector: complete core packets have readable header channels;
unreadable bytes arrive as actual recovery/tail/error evidence, never fabricated
completed unknown packets. The private fully-unavailable seam stays private.

## 5. Rustdoc and acceptance cases required in the implementation PR

The public rustdoc must show the actual host-side sequence (sketch below), plus
an explicit SAME Pending budget-relief retry, a separate core-retry example,
and caller abandonment that is not EOF. No read callback is hidden in tmats.

```rust
let access = scope.read_access()?;
let (reader, packet, kind) = access.into_parts();
let original = reader.next_packet_into(packet, deadline); // HOST performs I/O
let mut pending = scope.project(&original)?;              // exactly once
let accepted = pending.try_apply(&mut budget);            // no automatic retry
// original is still caller-owned, even on Err; pending.actual() borrows it.
// On Err: inspect/report original, keep this Pending for explicit relief/retry,
// or explicitly abandon. Do not read/project another packet to retry tmats.
if accepted.is_ok() {
    if let Some(changes) = pending.changes() {
        for change in changes { consume_borrowed_change(change); }
    }
}
```

Add compile-fail rustdoc/actual-source controls with positive controls: views
cannot escape Host; live Record/Receipt/Evidence/Change or Pending prevents
Host/reader/buffer reuse/drop; Pending is not Clone/constructible; private
producer/coordinates/capabilities remain unnameable. If safe view/loan composition
cannot express these signatures, return to interface review; do not substitute
owned snapshots, unsafe lifetime erasure or an unreviewed public signature.
Show that a returned Error
holds no reservation: budget limit edits work while the same Pending lives.
A `try_apply` error followed by explicit retry accepts one original ordinal
once; a second apply is AlreadyAccepted. Last-target error/unwind keeps text,
roots, slots, P/S/Q, output, context and ledger exact before the retry.

Replay the [ten synthetic guide examples](../guide/time-seal-trust.md) through
the public facade and compare the reader sideband, findings/readings, seal and
SRCC outcomes against their existing generated bytes. Keep their verified PDF
citations, synthetic/non-conforming stress labels, standard-versus-policy
labels, and coordinator-derivation provenance. Cases 1–4 and 6–10 must exercise
actual public delivery, not a second test reducer. Case 5's future authorization
is not constructible in core 0.3.0: retain its private fail-closed mutation probe
and label its public reachability unavailable; do not expose a forging hook.
Legacy, missing/conflicting/unsupported context and unasserted start get
additional cases, keeping unavailable distinct from false/failed.

### SAME-PR whole-host allocator gate (hard exposure gate)

Add `crates/irig106-tmats/tests/public_core_host.rs`, its own integration-test
crate using ONLY the public facade and real core reader. The global allocator
wraps the entire binary, with **separate alloc, alloc_zeroed, realloc** counters,
plus dealloc and successful pointer/size pairing. Use the existing test-only
System-forwarding safety pattern in public_setup_candidate.rs; library
forbid(unsafe_code), dependencies and public hooks stay unchanged. Do not move
an allocator shim into the library or add a runtime/test-helper dependency.

Preinitialize scoped thread-local counters and a fixed-capacity allocation
tracker outside measured windows; forwarding callbacks cannot allocate, format,
lock a growing map or recurse. Counter/tracker overflow invalidates the test,
never drops records silently. Realloc failure keeps the old allocation live;
success records the replacement even at the same address. Positive controls
must independently detect all three allocation entry points, including a
realloc-only defect that an alloc-only counter misses. Disable tracking before
assertions/formatting, including on unwind. No off-thread/deferred work loophole.

| Window | Counted boundary and required oracle |
| --- | --- |
| Initialization | Source creation, pool/reader/buffer construction, explicit core storage admission/priming, context/Host/scope controls. Report these allocations; no transition is warmed away. |
| Setup | Actual read/refill, source creation, ingress, routing, closure/phase dispatch, single setup copy/pages/maps, summary/retirement and returned-event bookkeeping. Allocations are expected and identified, with checked full peak/inventory. |
| No-text | START counting BEFORE each actual reader call and STOP AFTER projection, reduction, closure dispatch, findings/changes/source-view enumeration and return bookkeeping. All three allocation counters must be zero on the admitted fixtures, not merely unchanged ledger/capacities. |
| Teardown | After all views/scopes are dropped, drop Host and reader/buffer/pool; check setup/init allocation/deallocation pairs. Live setup need not balance inside a no-text window, and deallocation is not a ledger refund. |

No-text windows include first pre-text findings, first markers/seals, first
late resolution, loss/recovery, other/new channels, repeated post-seal traffic,
real clean/non-clean terminals, fused EOF and positioned core refusal/retry at
zero tmats headroom. Sustained mixed streams cross **actual core block/refill
boundaries**, not just thousands of packets inside one buffer. Use explicit
initial pool admission if needed; count/report it, and never move a real read,
projection, first state transition or output step outside the measured window.
Core policy refusal, loss and terminal outcomes keep their original Result.
If an unavoidable upstream allocation prevents a required zero window, stop
exposure and report the concrete result for review; do not quietly exclude the
stage, change dependencies or weaken the gate.

Unknown-channel sideband has no completed-packet producer in the pinned public
core adapter. Cover public unreadable-source traffic as actual recovery/tail/
error evidence without inventing a packet count. Preserve private unknown-Q
floods and unavailable-source regressions as companion evidence, explicitly
not a substitute for the whole-public-connector test. Test actual reachable
allocation-free source errors; arbitrary caller Read allocations are not
certified zero or excluded from a measured fixture after the fact.

Public gate fixtures also retain setup text **larger than the small core pool**,
continue real refill traffic, drop the source and inspect owned text/maps/
PacketInfo afterwards. Verify zero retained tmats core credits. Keep native/
i686 complete control/inventory checks, full-peak-minus-one refusal before
factories, actual slack, atomic refusal/retry, paged root boundaries, empty
text, and 65,536 successful tiny appends. Re-pin public-wrapper D1 counters on
4,096 silent Q / 65,536 deliveries with Q>A and long interleaved reuse histories;
public changes/reading iteration cannot add an archive scan or eager Vec.
Retain the #274 exact-cut oracle, #279 append-with-retired-S regression and all
prior counter/source/retirement mutants. Add alloc/zeroed/realloc/return-stage
allocation mutants: each must fail the whole-host allocator test, separately.
Private counters, #241's candidate-only gate and manual Result replay are not
acceptance for this boundary.

## 6. Owner decisions (ADR-0033)

The owner choices dated **2026-12-04**, as relayed by the coordinator, are recorded in
`coordination-work/owner-decisions-2026-11-28.md` (outside this repository).
The supplied date's time zone is not separately specified. The quotes below
preserve the supplied choices only; they are not wider approval of this contract.
[ADR-0044](../adr/0044-public-core-host-thread-safety-and-input-scope.md) records them
under [ADR-0033](../adr/0033-owner-signoff-and-independent-ai-interpretation-review.md).
Independent contract review remains required; the reviewer's earlier
recommendation is not a claim of final concurrence on this revision.

**Q-A — Thread safety for 0.1: answered.**

> THREAD-SAFE

The owner selected Host and its views Send + Sync, matching #241. Section 1
specifies the safe identity replacement, conditional reader bounds and compile
pins. The alternative was !Send/!Sync in 0.1 with disclosure and a later additive
Send/Sync change; it was not selected. Option A was the reviewer's recommendation.

**Q-B — Reader attachment: answered.**

> ONE INPUT PER HOST

The owner selected one input per Host for 0.1, with no cross-file continuity.
This was the reviewer's recommended option. Sequential scopes were the
alternative, not selected. Section 2 and ADR-0044's pinned Chapter 10/11 audit
separate parallel files, directory/naming metadata and index offsets from setup
continuity, and limit a future continue-with-next-file API to an explicit caller assertion,
additive in a later 0.x release with reviewed context/continuity semantics.

The relay supplies no answer about explicit active capacity. That remains a
proposed contract term for review, not an owner-approved choice or a separate
owner-answer gate: section 2 requires an explicit active_limit and sizing guidance.

## 7. Compatibility and stop point

This contract is the separate public API review authorized by #261; it chooses
an **additive-only** first exposure. No removal, rename, deprecation or behavior
change of CoreSetupCandidate or its errors/views is authorized. All decisions
are settled before 0.1.0; the implementation must add a CHANGELOG entry explaining
which API to choose, its different source authority/paged views and the reporting
cut. No migration away from #241 is required. Any later proposed change to #241
before 0.1 needs a separate API decision and migration note, not interpretation
of this document as permission. After 0.1.0, a breaking change is semver-major
for this 0.x line (e.g. 0.1 → 0.2), never a patch.

Public reader/buffer/event/Error/PacketInfo/Tail/Recovery types make the exact
core pin part of tmats API compatibility, extending #241's existing rule. A pin
change requires compatibility and scalar-copy/storage/trust/allocator re-audit.
Non-exhaustive additions do not license changing existing meanings, available
fields, refusal atomicity, bounds or qualifiers. Borrowed types have no stable
repr/size promise; their **actual** capacities/control sizes stay accounted.

The contract approval/merge gate is satisfied by #280/#281. Owner implementation
authorization dated 2026-12-08 is recorded in the implementation note; it does
not approve broader policy or release. Public types, facade, rustdoc tests and
the whole-host allocator gate must land together in ONE implementation PR after
independent implementation review and exact-head CI acceptance. Other 0.1
semantic/release gates remain open.
