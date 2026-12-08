# R4/R5: registry-independent assessments of paged revisions

Status: PROPOSED, docs only. Stop for independent review and merge before
implementation. Base: main `d219177e` (#284, APPROVE at `f254693e`).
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

## 2. Structural facts are not aggregate completeness

Keep independent facets rather than overloading one Complete/Incomplete enum.
The ASCII-boundary outcome rows require an actual supported ASCII-format
binding; XML/unsupported/unavailable format keeps its Unknown interpretation,
physical byte facts and independently known cuts. Rows can contribute several
facets: a terminated body is not proof that split/cut evidence is absent.

| Source-derived observation | Structural report; aggregate remains held |
| --- | --- |
| Empty, layout-only or semicolon-only body | `Incomplete: no substantive attributes`; no invented truncation. |
| Substantive suffix whose last non-layout byte is not `;` at an actual boundary | Located unterminated/cut facet, not discarded padding. |
| Independently proved leading loss or missing required run bytes | Blocking located cut/source facet; a final semicolon never clears it. |
| Actual same-channel gap/CSDW stop at a terminated substantive boundary | Retain competing split/ambiguity evidence; do not manufacture a cut through an attribute. |
| Substantive terminated bytes at supported phase seal or qualified real EOF | `ClosedTerminated` structural facts plus the precise closure basis, NOT Complete. Non-clean terminal/loss qualifiers remain separate and blocking where applicable. |
| XML, unavailable/unsupported format or unsupported leading marker | Retain physical facts; structural interpretation/closure usability is Unknown/Unavailable with its actual reason, never successful ASCII classification. |
| Otherwise terminated seal with actual positive continuous-follower proof | Located possible-premature-seal finding and both readings; an otherwise-Complete dependency is unresolved here, never a silent Complete exception. |

A malformed physical region remains substantive when its bytes are substantive;
a syntax finding is not a fabricated registry assessment. Integrity failure alone never creates Incomplete or a cut when required bytes
remain available; Verified never establishes closure/completeness (INT-051).
Known cuts keep their full blocking force under INT-034/048, independently of every Unavailable facet.
Unknown field ambiguity is not established Ambiguous, and absence of a duplicate
finding is not NonAmbiguous. Aggregate record classification is explicitly
`Unavailable(PendingReviewedRegistry, other prerequisite reasons)`; structural
Incomplete/Ambiguous facts are still shown. This avoids inventing final label
precedence while the field facet is unavailable. No Complete, governing,
checksum/stamping permission, usable N or ambiguity opt-in escape is issued.

User-facing rendering is specified even though exposure is deferred:
`Structure: closed and semicolon-terminated; basis: time-boundary seal (owner policy)`;
`Field assessment: Unavailable — pending reviewed registry`;
`Record classification: Unavailable; semantic use: blocked`.
A cut example must additionally say `Structural Incomplete; blocking cut at …`;
never replace it with only a generic unavailable message. Render prior and
current assessment versions with their supersession state, not an unqualified
“latest valid” badge. These labels are renderer tests for private reports, not
new #282 methods or a shipped CLI. Today users retain the existing physical
Host views; no new public assessment appears until a separate API review.

## 3. Byte identity, assessment versions and bounded retention

A frozen assessment borrow binds the ACTUAL producer, append-only owner and
R3c byte revision, plus its checked local assessment ordinal. Empty/equal bytes,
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

Prepay at most **38 snapshot slots per retained owner**: one initial + at most
32 newly installed role bits + three first join facets + two recent-link facts
(first uncertainty and first resolution). A delivery coalesces all its changes
into one snapshot, so this is an upper bound, not a required emission count.
Arming coincides with the initial freeze; registry/checksum/governing results
cannot later arrive in this slice. Implementation must verify this bound against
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
actual relevant changes (disjoint from f). No old byte/pair/receipt/frame/snapshot/archive term or total-Q term.
No full archive traversal on a terminal, summary handoff, report-root reset or
invalidation. Existing producer and catalog-only q_changed bounds still apply.
Explicit output queries cost their requested output; current lookup/version
check uses a direct prepaid slot, never a history search. Enumerating an owner's
bounded snapshot history is explicit output work, never delivery bookkeeping.

Memory A: price structural cache, 38 snapshot slots, current/staged/version
controls and every borrowed/report/iterator header in enclosing root, incoming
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
  registry reason and blocked aggregate/use status, even for good terminated
  ASCII. Rendering must retain known cuts and the qualified closure basis.
- Version/identity oracle: derive expected updates from actual reducer evidence,
  not new snapshot state. Exactly one initial snapshot per frozen owner, at
  most one per changing delivery, none on generic/summary-only/fused traffic.
  Bound 38 independently; retain every earlier value and supersession link.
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

Must-kill mutations: promote terminated/sealed/Verified/equal bytes to Complete;
turn pending registry into NonAmbiguous/Valid/empty success or consult inactive
rows; lose a cut, skip high bytes or trim values; infer loss from input start/
refusal; treat XML as ASCII; forge leading proof or governing target; apply
SHA/identity exceptions without their unavailable prerequisites; drop late
uncertainty/negative evidence or search past its first resolution; rejoin frozen
bytes; mutate an old snapshot or reuse its version; issue versions on every
summary event; omit an initial or LAST target, publish early/outside the commit
(even if restored), or lazily build on query; accept foreign/reused authority;
wrap/exhaust/evict snapshot history; scan old suffix/maps/receipts/snapshots or
unchanged Q/archive in prepare, validation OR publication; allocate at first
no-text transition; omit peak/retained controls, double-charge payload, refund
retained storage, or commit temporary peak. Rescan mutants must fail concrete
counters, not only output/allocation assertions. Each mutant runs in separate
nonzero lib, integration and doc invocations with selection boundaries recorded.

## 7. ADR-0033 and stop point

No new owner-policy answer is proposed: structural rules, provisional versus
final authority, retained cuts and mutable late evidence already have signed
rules. The pending registry hold is this assignment's explicit boundary, not
owner approval of any field definition. Snapshot layout/bounds and private
staging are implementation design choices requiring independent contract
review, not invented owner decisions. If review finds a policy gap, record the
exact missing decision with options/recommendation under ADR-0033 before code;
do not silently change signed precedence or the #275 reporting cutoff.

This PR changes only Markdown and current-status pointers. No implementation,
new public surface, registry artifact/export, source/hash comparison or
requirement-completion claim. Implement only after this contract is approved
and merged. Public exposure, registry-dependent R4/R5 and full R5 provisional
consumers remain later gates.
