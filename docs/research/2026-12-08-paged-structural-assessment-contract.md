# R4/R5: registry-independent assessments of paged revisions

Status: ACCEPTED through #285, APPROVE at `2c887cd0`, merged as `5c328767`.
The [implementation candidate](2026-12-08-paged-structural-assessments.md) is subject
to independent implementation review. Contract base: main `d219177e`
(#284, APPROVE at `f254693e`).
The [construction contract §4](2026-12-01-record-producer-construction-contract.md#4-immutable-bytes-revision-bound-assessments-and-conservative-classification)
sets policy but explicitly defers snapshot storage/invalidation. This adaptation
specifies that boundary for the actual [R3c paged revisions](2026-12-08-paged-immutable-revision-handoff.md).
It neither closes all R4/R5 work nor activates any registry row.

Authority: signed [INT-034](../INTERPRETATIONS.md#int-034),
[INT-035/036/037](../INTERPRETATIONS.md#int-035),
[INT-045/046/048](../INTERPRETATIONS.md#int-045),
[INT-051/052/053](../INTERPRETATIONS.md#int-051),
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md),
[ADR-0042](../adr/0042-phase-trust-c.md),
[ADR-0043](../adr/0043-recording-receipt-summary-recipient.md) and
[ADR-0044](../adr/0044-public-core-host-thread-safety-and-input-scope.md).
106-24R1 Ch9 §9.4.1–2 p.9-2 supplies ASCII/physical attribute framing;
Ch11 §11.2.7.2 pp.11-50–51 and §11.2.1.1 f p.11-8 supply setup segmentation
and channel sequence. Completion/precedence uses the signed interpretations,
not a new claim that the standard defines record-end or adoption markers.

## 1. Exact scope and the registry hold

All new types/ports remain private. No signature, trait, variant or export in
#241, #256 or the #282 `core_host` surface changes. R3c remains producer-only;
there is no public adoption, caller-supplied assessment/status or registry hook.

| Available without registry definitions | Result in this slice |
| --- | --- |
| Original physical frames, byte extent, source maps and receipt facts | Borrow from the actual R3c revision; never flatten or reconstruct a document. |
| Boundary layout and substantive bytes | SP/00–1F/7F is layout; `;` is a delimiter, not layout. A body has substantive content iff some byte is neither layout nor `;`, matching the existing `qualified_presence::qualify` predicate. Invalid/unknown/present-empty attributes are not filtered out. High bytes remain substantive. |
| Last non-layout byte/offset, raw suffix and first physical syntax/character findings | Preserve bytes and original locations; no value trimming, repair, transcoding or inferred encoding. Leading marker detection is at assembled text offset zero, before layout projection (INT-037). |
| Actual closure and competing split evidence | Derive only from source-bound phase/join/terminal evidence, retaining qualifications and the `time-boundary seal (owner policy)` basis. |
| Known cuts and source availability | Keep separately located facets; an input-start label, recovery/unknown inventory or resource refusal is NOT proof of missing required TMATS bytes. If the current producer cannot establish leading loss, report that proof unavailable, not false/clean. |
| First late-link uncertainty/resolution, including positive role 31 | Preserve the actual first same-channel resolution and both seal readings. No backward join or search past a first negative/unavailable resolution. |
| Versioned structural assessments of frozen bytes | Private finite snapshots as specified below; never an eligible-record capability. |

The following remain **Unavailable**, even for plausible ASCII with a final
semicolon: definition discovery, field identity/arity/cardinality, complete
field ambiguity inventory, required-field presence/absence, value/domain/range
assessment, edition-dependent field rules, linked scope, semantic counters and
usable operands. No handwritten G/P/R vocabulary, guessed SingleEntry default,
empty registry meaning “no duplicates”, prototype data or inactive generated
rows may enter this pipeline. Existing explicit-definition diagnostic APIs do
not constitute approval of the source-driven registry.

Field assessment is a typed `Unavailable(PendingReviewedRegistry)` facet,
carrying the [ADR-0040 gate](../adr/0040-preserve-single-owner-comparison-document.md):
owner review of the hash-bound 731-row/733-card comparison, export and the
existing source/freshness/executable gates. This slice cannot flip it to ready.
Do not expose a bool whose default means NonAmbiguous, Valid or Complete.
G\SHA recognition/verification, sealed-domain checksum exception, QI exception
application and governing-target selection remain unavailable; record their
missing prerequisites separately. Prior-copy equality, SRCC, a digest or a
caller label cannot supply an INT-053 governing target or waive the registry.
Packet integrity readings remain the existing core evidence, not G\SHA results.

### Static registry basis and partial readiness

The [reviewed registry plan, slices 2–3](2026-11-29-reviewed-name-registry-plan.md#sequential-review-slices)
generates checked-in static Rust metadata, activated in reviewed table-sized
batches. There is NO runtime registry. “Registry arrives” means a new library
version, potentially with only PARTIAL coverage, not an in-process state change.
Snapshots are in-memory only: no persistence, import or migration format is
introduced. A new library version processes the source again and reassesses
under its own actual R3c owner; old numeric IDs cannot authenticate that owner.

Every structural snapshot records a registry-basis identity: `NonePending` in
this slice, the immutable static metadata hash in a later registry-enabled
library version. Reports render `Registry basis: none/pending` or the actual
static hash, with the library version, so prior/mixed reports are unambiguous.
The hash identifies the compiled metadata set, including active coverage and
capability-readiness metadata, not merely an input CSV/source hash or caller
label. It does not certify full readiness.

Future registry-dependent results are a SEPARATE ADDITIVE facet keyed by
(actual R3c revision, structural snapshot ordinal, registry-basis identity).
They never rewrite or supersede structural snapshots, advance their ordinal,
or consume any of the 38 structural slots. Adding that facet/storage requires
its own reviewed implementation. Existing structural snapshots keep their
original basis, including none/pending; no historical result is silently rebased.

Readiness is per definition AND capability, not one global ready flag. Today
all requested definitions/capabilities in this pipeline are pending. Later,
an active name definition can coexist with a pending neighboring definition,
cardinality or value rule. Only the activated capability may produce its
corresponding result; name-only readiness cannot establish value validity,
NonAmbiguous, required-field absence or usable operands. Pending carries the
requested definition/physical-item locator and capability, without inventing
an identity for an unrecognized name. Missing/unreviewed definitions remain
Unavailable, not an empty successful catalogue or demonstrated Invalid data.

### Closed private Unavailable reasons and rendering

Use exactly these reason kinds for this contract. Structured locations,
requested definition/capability and missing prerequisite details accompany the
kind; arbitrary strings cannot substitute for a reason or erase known facets.
Several applicable reasons may coexist. This list is closed for the private
implementation; adding a kind requires an explicit contract amendment. Any
later PUBLIC exposure of status OR reason enums must be `#[non_exhaustive]`.

| Private reason | Required renderer string |
| --- | --- |
| PendingReviewedRegistry | `Unavailable — pending reviewed registry` (name requested definition/capability and basis) |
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

XML's structural status is Unknown with its named reason, not a successful ASCII
assessment. Other format reasons distinguish unsupported from unavailable.
Unavailable leading proof is not a negative “no leading loss” finding.
Missing SHA/QI/governing prerequisites are not mismatch/failure, a guessed target,
or authority inferred from an equal previous copy. Keep the individual missing
prerequisites beside those reasons. Structural ambiguity/cuts/termination and
packet-integrity findings stay visible alongside every Unavailable reason.

## 2. Structural facts and mechanically decided aggregate ambiguity

Keep independent facets rather than overloading one Complete/Incomplete enum.
The ASCII-boundary outcome rows require an actual supported ASCII-format
binding; XML/unsupported/unavailable format keeps its Unknown interpretation,
physical byte facts and independently known cuts. Rows can contribute several
facets: a terminated body is not proof that split/cut evidence is absent.

| Source-derived observation | Structural report; aggregate rule below |
| --- | --- |
| Empty, layout-only or semicolon-only body | `Incomplete: no substantive attributes`; no invented truncation. |
| Substantive suffix whose last non-layout byte is not `;` at an actual boundary | Located unterminated/cut facet, not discarded padding. |
| Independently proved leading loss or missing required run bytes | Blocking located cut/source facet; a final semicolon never clears it. |
| Actual same-channel gap/CSDW stop at a terminated substantive boundary | Established structural Ambiguous and competing readings (INT-034); do not manufacture a cut through an attribute. |
| Substantive terminated bytes at supported phase seal or qualified real EOF | `ClosedTerminated` structural facts plus the precise closure basis, NOT Complete. Non-clean terminal/loss qualifiers remain separate and blocking where applicable. |
| XML, unavailable/unsupported format or unsupported leading marker | Retain physical facts; structural interpretation/closure usability is Unknown/Unavailable with its actual reason, never successful ASCII classification. |
| Otherwise terminated seal with actual positive continuous-follower proof | Located possible-premature-seal finding and both readings; an otherwise-Complete dependency is unresolved here, never a silent Complete exception. |

A malformed physical region remains substantive when its bytes are substantive;
a syntax finding is not a fabricated registry assessment. Integrity failure
alone never creates Incomplete or a cut when required bytes remain available;
Verified never establishes closure/completeness (INT-051). Known cuts keep
their full blocking force independently of every Unavailable facet.

The aggregate rule is a mechanical derivation of signed INT-034/048, not a
new owner-policy answer: established structural ambiguity makes the aggregate
**Ambiguous**, even while field assessment is pending. Registry knowledge can
add ambiguity reasons, never remove that established result. An actual
same-channel gap or CSDW change at a substantive `;` boundary is such a proof.
If a known cut also exists, keep it with Incomplete's FULL blocking force;
aggregate Ambiguous does not authorize use or an ambiguity opt-in escape.

Where no structural ambiguity is established, aggregate classification remains
`Unavailable(PendingReviewedRegistry, other prerequisite reasons)`: terminated
bytes alone cannot establish Complete, and a cut-only candidate's eventual
Incomplete-versus-Ambiguous label can depend on field ambiguity. Still report
its known structural Incomplete/cut outcome. Unknown cardinality is not
established field ambiguity; absence of a duplicate is not NonAmbiguous. A
possible-premature-seal finding whose otherwise-Complete/SHA/QI prerequisites
are pending is not substituted for an unconditional structural ambiguity proof.
No Complete, governing, checksum/stamping permission or usable N is issued.

User-facing rendering is specified even though exposure is deferred:
`Structure: closed and semicolon-terminated; basis: time-boundary seal (owner policy)`;
`Field assessment: Unavailable — pending reviewed registry`;
`Record classification: Unavailable; semantic use: blocked` for the otherwise
unresolved case. For a proved structural split, render
`Record classification: Ambiguous — structural split; semantic use: blocked`
while retaining the pending field facet and registry basis. A cut example must
additionally say `Structural Incomplete; blocking cut at …`, including beside
aggregate Ambiguous. Never render ClosedTerminated, a known cut or an established
ambiguity only as a generic Unavailable. A supported ASCII interpretation must
not be withheld solely because field definitions are pending.

Render prior/current structural versions and supersession distinctly, together
with the separate registry-facet key/basis, not an unqualified “latest valid”
badge. These labels/reason strings are private-renderer tests, not new #282
methods or a shipped CLI. Today users retain existing physical Host views; any
public assessment exposure needs a separate API review and non-exhaustive
status/reason enums.

## 3. Byte identity, assessment versions and bounded retention

A frozen assessment borrow binds the ACTUAL producer, append-only owner and
R3c byte revision, plus its checked local structural-assessment ordinal and
recorded registry basis. The later registry-dependent facet has its own key;
its arrival never supersedes a structural version. Empty/equal bytes,
hashes, active membership slots and caller numbers are not identity proofs.
Views cannot be fabricated, cloned into detached authority, or survive moving/
dropping/mutating their owner. Snapshot payloads use owner-local coordinates;
do not persist a producer stack address. Moving before a new borrow preserves
access, with no pointer fixup. Stored identities remain Send+Sync scalars and
safe borrows; no unsafe, self-reference, pointer fixup or new core lease.

The initial snapshot is staged with the SAME seal/terminal that freezes R3c.
It is ready before the first query. Later relevant evidence changes append one
immutable scalar snapshot in that owner's prepaid array, advance current once,
and leave all earlier snapshots/findings unchanged. Old ordinals remain
queryable on the same actual owner and explicitly superseded; prior use records
its byte/assessment/basis triple. No packet decoder or per-packet use-log is
added here; future consumers need their own reviewed retention contract.
Querying never constructs a lazy snapshot or
resolves an unknown fact. Snapshot source links name immutable first-occurrence
witnesses/receipts or captured scalar evidence, not a mutable “current event”.

Relevant inputs are exactly: byte/closure facts fixed at freeze; newly installed
phase-role bits; the three first-occurrence mapped join facets; and recent-link
first uncertainty/resolution. Generic per-packet events and ADR-0043 summary
counters/closed_by are live diagnostic envelopes, not snapshot-version triggers.
A qualified context terminal is shared context evidence; it does not cause a
scan/update of already resolved archived owners. It enters a terminal-frozen
owner's initial closure or a changed pending relation/role where actually used.
Unchanged archives get no fabricated terminal snapshot. Reports label historical
snapshot facts and the separate live envelope explicitly; a later S/T value must
not masquerade as a field stored in an old immutable snapshot. Preserve #275's exact
reporting exclusions and its coordinator-derivation provenance unchanged.

Prepay **EXACTLY 38 physical structural-snapshot slots per retained owner at
owner admission**, inside setup's full simultaneous peak: one initial + at most
32 newly installed role bits + three first join facets + two recent-link facts
(first uncertainty and first resolution). All 38 slots, including unused ones,
are allocated/charged then; freeze and late changes allocate no slot/backing.
A delivery coalesces all its changes into one snapshot, so 38 bounds the emitted
history but is not a required emission count. There is no smaller initial array,
late growth, configurable 37-slot cap or uncharged slack.
Arming coincides with the initial freeze; no runtime registry/checksum/governing
result arrives in this slice. Future registry-dependent results use the separate
additive facet, not these slots. Implementation must verify this bound against
EVERY reducer write site, pin native/i686 sizes and the new K, and refuse any
inconsistent/exhausted staging before commit without wrap or eviction. If a
new input would invalidate the bound, return to interface review; do not add
unbounded per-event snapshots, discard old findings, or guess a larger cap.

Open/unfrozen owners have no R3c byte revision and yield
`Unavailable(BytesNotFrozen)` for this frozen-assessment port. Existing/live
provisional observations may say “text ends at ;, run still open”, bound to the
actual owner and current append generation, with no closure/authority. They are
not retained immutable byte snapshots. Owning semantic provisional histories,
edits, cross-file continuation and public assessment APIs are later reviewed
slices; this contract does not claim the full R5 provisional-use gate closed.

## 4. Incoming-only cache and one publication

Maintain fixed structural metadata through the existing strict incoming-byte/
framing kernel: substantive-present flag, last non-layout byte/offset, located
suffix/first diagnostic facts and the actual first format/bounds qualifications.
Do not build a second assembler, rescan the old suffix, restart original maps,
flatten text or mirror all frames. All raw findings stay enumerable through
original R3c frames/maps; snapshots need not copy a per-item finding collection.
The R3c accessor is None before commit: initial assessment planning must use a
producer-only read-only projection of the ACTUAL staged freeze proof/cache,
bound to the same retained owner. Never call the getter early or fabricate a
revision. Expose scalar/disjoint read ports, not another exclusive whole-store
loan or by-value self-referential owner; the actual revision/assessment borrow
becomes available only after both publications.
A full independent oracle may concatenate bytes ONLY in tests outside counters.

Stage initial/updated snapshots in prepaid per-target scratch alongside the
actual R3c/phase/recipient/catalog plans. Select only the existing active /
changed-Q / S target union. Derive whether semantic inputs changed; do not
increment versions on every S counter update. Validate cache before/after,
receiver, byte owner, local version, snapshot count/slot, evidence links and ALL
last targets before the existing ONE commit. After it, only infallible scalar
writes, index publication and existing moves remain. Use only the combined
retirement transaction through its existing permit. Failure/abort/unwind keeps
bytes, caches, earlier snapshots/current, sources, S/P/Q, index and both
frontiers exact. Same Pending/ordinal/actual Result supports explicit relief
and one retry, holding no reservation between attempts. No automatic retry,
drain, EOF, takeover, retirement or freeze is added.

## 5. D1, Memory A, Q9 and Q22

For incoming m bytes, d original descriptors, t new frames and radix depth L,
cache work is a DERIVED fixed multiple of m+d+(t+1)L. Boundary/late assessment
work is C0+Ca*(f+c)*(L+1): f initial freezes, c already-frozen targets with
actual relevant changes (disjoint from f). No old byte/pair/receipt/frame/
snapshot/archive term or total-Q term.
No full archive traversal on a terminal, summary handoff, report-root reset or
invalidation. Deciding whether inputs changed also costs work for EVERY visited
active/changed-Q/S target, including unchanged targets. Charge a fixed DERIVED
comparison cost per visited target to the existing
(t+a+q_changed+P+S) target subtotal. Compare fixed current input fields/direct
current slot, never prior snapshot/history lists. Derive visited count from the
actual target union independently of assessment state.

Isolate two test subtotals: relevance-check work <= Ccheck*visited (inside the
existing target allowance), and snapshot construction/validation/publication
work <= C0+Ca*(f+c)*(L+1), with no visited/A/total-Q/history term in that second
allowance. Guards cover preflight, validation AND publication; unchanged targets
must have zero snapshot work. A hidden snapshot/history scan must fail these
concrete bounds, not disappear inside the target allowance. Existing producer
and catalog-only q_changed bounds still apply.
Explicit output queries cost their requested output; current lookup/version
check uses a direct prepaid slot, never a history search. Enumerating an owner's
bounded snapshot history is explicit output work, never delivery bookkeeping.

Memory A: price structural cache, EXACTLY 38 prepaid snapshot slots,
current/staged/version controls and every borrowed/report/iterator header in enclosing root, incoming
and owner-page layouts, with real native/i686 pins. All simultaneous new pages,
old/new controls and temporaries join setup's ONE full-peak reservation BEFORE
factories; actual capacities reconciled while temporaries live; ONE
commit_replacing(retained additions, 0). Already charged text/maps/frames/core
captures are neither copied, retired nor charged twice. This slice frees
nothing; independent recursive inventory equals the ledger. Updating existing
snapshot slots uses reserve(0)/commit_replacing(0,0), with no Drop refund. Charge
changes need a CHANGELOG note; the memory-derived Q bound uses the revised K.

Q9: no-text/unknown/marker/terminal handling and first assessment changes use
prepaid slots, with zero alloc, alloc_zeroed AND realloc at zero headroom in the
SAME public-host integration allocator binary. No initialization warm-up of a
first seal, first uncertainty, first positive/negative resolution or terminal.
Repeated unchanged traffic consumes neither snapshots nor directory capacity.
Q22: only existing owned scalar PacketInfo/source links, zero retained core
credits; retained text larger than a small pool survives reader/pool destruction.
No allocation count or amortized growth argument substitutes for D1 counters.

## 6. Decisive oracles and must-fail mutants

Before claiming implementation accepted, require:

- Independent byte/closure truth table: every partition of substantive,
  empty/layout/semicolon-only, malformed, trailing-control and high-byte bodies;
  leading markers at zero/across seams/after padding; XML and unavailable format;
  actual supported seal, same-channel stop, clean/non-clean EOF, unknown input,
  refusal and abandonment. High bytes are not padding; invalid fields are not
  removed to make an empty record; ordinary input start is not a leading cut.
- Registry sentinel: no active metadata at all, plus poisoned inactive/guessed
  metadata which panics if consulted. Every report retains the typed pending
  registry reason and blocked use, even for good terminated ASCII. Aggregate
  Ambiguous must still be reported when structural ambiguity proves it; otherwise
  the unresolved aggregate stays Unavailable. Test basis none/pending, mixed
  report identities and future partial-definition/capability readiness as
  separate-facet design controls, with no runtime activation/migration.
  Rendering must retain known cuts, ClosedTerminated and the closure basis;
  reason kinds and their exact strings have a complete table-driven oracle.
- Version/identity oracle: derive expected updates from actual reducer evidence,
  not new snapshot state. Exactly one initial snapshot per frozen owner, at
  most one per changing delivery, none on generic/summary-only/fused traffic.
  Bound 38 independently; retain every earlier value and supersession link.
  Pin physical AND reported capacity to exactly 38 and every slot's charge.
  Private storage-boundary seams exercise the 38th slot and one-past-end before
  writes/commit, plus corrupt count/version staging. This is storage/guard
  evidence, not a claim that a real trace emits every theoretical snapshot.
  Distinct empty/equal/foreign owners, moved producers and reused slots cannot
  substitute byte or assessment identity. Positive/negative/unavailable first
  follower resolves once; matching later text never repairs a negative result.
- Counter floods: >=65,536 tiny/empty appends, many-frame/root wraps, long open
  suffixes and receipt histories, plus 4,096 silent pending links and >=65,536
  ordinary/repeated-unknown deliveries with q>a. Snapshot count/work stays flat
  on unchanged deliveries. Initial multi-owner assessment after long histories
  and terminal over large resolved archives must have no replay/archive term.
  Count actual snapshot writes/commit order before first borrow, including
  publication and writes later restored by a guard. No lazy catch-up on query.
- Differential against #284 on real-reader traces: all existing public results,
  source bytes/maps, phase/recipient/retirement output and error classes stay
  equal. Compare refusals at equal headroom after the independently inventoried
  new controls, not by hiding their cost or promising a numeric private ABI.
- Last-target refusal/unwind/tampered version/cache/slot/source leaves full
  snapshots and ledger exact; retry SAME Pending once, then AlreadyAccepted.
  Factory tripwires at full peak minus one; actual slack refusal and retry;
  inventory==ledger; same allocator windows and reader/pool-drop survival.

The must-fail list is two-sided:

- Over-assessment: promote terminated/sealed/Verified/equal bytes to Complete;
  turn pending registry into NonAmbiguous/Valid/empty success or consult inactive
  rows; lose a cut, trim values, infer loss from input start/refusal; treat XML as
  ASCII; forge leading proof/target; apply SHA/QI without their prerequisites;
  discard late uncertainty/negative evidence or search past first resolution;
  rejoin frozen bytes. Mixed bases/partial coverage must not become globally
  ready; a registry facet must not consume/supersede structural snapshots.
- Under-assessment/over-withholding: supported ASCII becomes Unknown/Unavailable;
  ClosedTerminated or a known cut renders only as generic Unavailable;
  substantive high bytes or malformed regions are filtered/classified as layout,
  or the reverse (`;`/SP falsely substantive); structural gap/CSDW-at-`;`
  ambiguity is absent, downgraded to Unavailable or misreported as a cut.
  Omit Ambiguous when that structural proof coexists with a cut, or weaken the
  cut's blocking force because the aggregate is Ambiguous.
- Reason swaps: BytesNotFrozen, PendingReviewedRegistry and FormatUnavailable
  exchanged; XML/unsupported/unavailable format conflated; leading proof,
  SHA/QI/governing unavailability becomes a false negative/failure or disappears.
  The exact reason/string oracle must fail, not only the generic blocked flag.
- Under/over-versioning: no snapshot for a newly installed post-freeze role bit,
  first uncertainty or first resolution; current does not advance; an old view
  is not marked superseded; mutate an old payload or reuse its ordinal; issue
  versions on every summary/generic event. Registry readiness/results must not
  advance the structural ordinal or consume its slots.
- Bounds/atomicity: a 37-slot physical or reported cap; drop count/exhaustion
  checks (including corrupt count/one-past-end seams); wrap/evict history; omit
  an initial or LAST target; publish before final validation/outside the commit
  (even if restored); lazy query construction; accept foreign/reused authority.
- Work/memory: scan old suffix/maps/receipts/snapshots or unchanged Q/archive in
  relevance checks, prepare, validation OR publication; allocate at a first
  no-text transition; omit full peak/retained controls or one of the 38 slots;
  double-charge payload, refund retained storage or commit temporary peak.

Rescan mutants must fail concrete relevance/snapshot/whole-path counters, not
only output/allocation assertions. Each mutant runs in separate nonzero lib,
integration and doc invocations with selection boundaries recorded. Structural
Ambiguous derivation, reason swaps, each independent version trigger, superseded
status/current advance and literal capacity all need named targeted probes.

## 7. ADR-0033 and stop point

No new owner-policy answer is proposed: structural rules, provisional versus
final authority, retained cuts and mutable late evidence already have signed
rules. The aggregate-Ambiguous choice in §2 follows signed INT-034/048 and is a
mechanical derivation, not a new owner answer. The pending registry hold is this
assignment's explicit boundary, not owner approval of any field definition. Snapshot layout/bounds and private
staging are implementation design choices requiring independent contract
review, not invented owner decisions. If review finds a policy gap, record the
exact missing decision with options/recommendation under ADR-0033 before code;
do not silently change signed precedence or the #275 reporting cutoff.

This PR changes only Markdown and current-status pointers. No implementation,
new public surface, registry artifact/export, source/hash comparison or
requirement-completion claim. Implement only after this contract is approved
and merged. Public exposure, registry-dependent R4/R5 and full R5 provisional
consumers remain later gates.
