# Source-derived record/revision producer: construction order and gates

> Current-status pointer added 2026-12-08: R1/R2 and strict R3b production gates
> are accepted through #282, merged `2381b8aa`; their tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff.md) is accepted through
> #284, merged `d219177e` (APPROVE at `f254693e`). The next proposed adaptation is
> [registry-independent paged R4/R5](2026-12-08-paged-structural-assessment-contract.md).
> Registry-dependent field assessments and release gates remain separate.

Status: independently APPROVED as #242 at `332af275`, merged `6d152731`,
after #241 merged `4f909473`.
This is roadmap step 2, contract first. Public CoreSetupCandidate and its
first-public allocator gate are implemented; their supplied format/version/scope
facts are not an assembled-record producer. This document proposes construction
boundaries and independently reviewed slices, not a new interpretation or public
Rust API. No source code, closure authority or eligible record is added here.
Registry activation (step 3) still waits on the owner's exported review.

## 1. Authority and present gap

Use the signed interpretations, not an invented “latest Complete wins” policy:

- [INT-011](../INTERPRETATIONS.md#int-011): per-channel joining and damaged A;
  known stops remain sticky, unknown-channel findings survive +1 recovery.
- [INT-034](../INTERPRETATIONS.md#int-034): actual source/closure, precise boundary
  layout, independent leading/cut facets, empty/padding reason and provisional
  observations. [INT-048](../INTERPRETATIONS.md#int-048) preserves cut blocking
  while established field ambiguity forces aggregate Ambiguous.
- [INT-045](../INTERPRETATIONS.md#int-045): separately guarded initial/mid-session
  time seals, first-fragment SRCC and revisable premature-seal evidence.
- [INT-028](../INTERPRETATIONS.md#int-028),
  [INT-029](../INTERPRETATIONS.md#int-029),
  [INT-030](../INTERPRETATIONS.md#int-030),
  [INT-032](../INTERPRETATIONS.md#int-032),
  [INT-031](../INTERPRETATIONS.md#int-031),
  [INT-046](../INTERPRETATIONS.md#int-046),
  [INT-051](../INTERPRETATIONS.md#int-051),
  [INT-052](../INTERPRETATIONS.md#int-052) and
  [INT-053](../INTERPRETATIONS.md#int-053): governing, identity, integrity and
  unresolved evidence are independent of source order or a Complete label.
- [ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md) setup copy A,
  [ADR-0041](../adr/0041-bounded-host-provenance-summaries.md) provenance C and
  [the public candidate contract](2026-12-01-public-core-setup-candidate-contract.md):
  one charged text copy, no retained core credits, bounded labelled summaries,
  separate loss and original event return. No per-packet history/export is added.

Source bearings and historical limits are retained in the independently
reviewed [assembly analysis](2026-11-28-assembly-governing-development-analysis.md)
and [historical CSDW review](2026-11-27-historical-csdw-layout-sources.md):

| Source | Boundary supplied |
| --- | --- |
| 106-24R1 Ch11 §11.2.7.2 / Fig. 11-34 pp.11-50–51 | Four-byte CSDW, setup segmentation and configuration-change declarations; not a printed end marker or universal takeover algorithm. |
| Ch11 §11.2.1.1 f p.11-8 | Per-channel modulo-256 sequence; wrap is continuity. |
| Ch11 §11.2.3.2 p.11-24, §11.2.3.3 p.11-26 and Table 11-4 pp.11-6–7 | Initial ordering and recognised time types; INT-045 supplies the separately signed mid-session extension. |
| 106-24R1 Ch9 §9.4.2 p.9-2 | Original physical attribute boundary and comparison context; not proof of complete record, cardinality or eligibility. |

The existing [usable-operand construction contract](2026-12-01-counter-usable-operand-contract.md)
requires actual immutable record/revision context before semantic counter use.
The existing [fragment-aware framing](2026-12-01-fragment-backed-framing-contract.md)
and [admitted frame owner](2026-12-01-admitted-setup-frames.md) supply storage
mechanisms, not closure or revision identity. CoreSetupCandidate checks actual
header/DATA association but accepts supplied scope/profile observations. A
same_record flag, Complete enum, digest, equal bytes or caller revision number
cannot replace any missing producer.

## 2. Produce packet/profile and phase inputs from their actual sources

The library remains I/O-free: the caller owns the sole core reader, as in
[the Chapter-10 boundary](../TMATS-IN-CHAPTER-10.md) and
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md). The producer
consumes source-associated observations; it does not open, read or seek files.
A concrete traversal/end-of-input connector needs review before enabling EOF
classification. Source-end provenance must correspond to that actual caller-
owned traversal and stay labelled; no existing CorePacketSource constructor
proves EOF, and this contract invents no authenticated EOF token or public
Complete/status shortcut. Keep that dependency explicit in R1/R2.

The first implementation slice binds core's actual completed packet to the
reviewed packet-format profile, then derives the available setup fields from
that packet's original CSDW and ranges. Keep PacketFacts header fields and
PacketInfo admission/integrity evidence in their existing separate roles.
Header data-type-version and setup RCCVER are separate mappings. TMATS G\106
is neither a packet-format profile nor a reason to reinterpret historical CSDW.
Use exact per-edition layout sources; reserved/undefined fields stay unavailable,
not modern bits guessed from old packets or invented false/zero values.

Read the four-byte prefix across original DATA seams without coalescing;
copy text only through the existing admission path. Preserve raw CSDW, first
and every later field reading, source keys/packet offsets and required bounds.
SRCC disagreements stay evidence; they neither restart a run nor override its
first-fragment phase eligibility. XML/unsupported format retains raw extraction
and unknown completeness, never a successful ASCII result. Core still owns
packet admission, channel conformance and checksum algorithms.

A session start remains an explicitly caller-asserted, labelled provenance
fact as signed in INT-045. It is not inferred from offset zero, a filename,
first observed packet, sequence or SRCC. Input/recording keys remain opaque
caller provenance, not proof of shared source or session. The producer binds
that assertion to its actual source traversal and keeps missing/cropped start
explicit. A file boundary does not manufacture a new session.

CorePacketSource::new returning None is not EOF: it also occurs before a
completed packet, after clear and on unavailable/tail input. EOF must come from
the actual source traversal result. Preserve raw tail/recovery observations and
operational causes without fabricating a completed setup fragment. Skipped bytes
are separately located possible-loss evidence, not proof that those bytes were
required leading/run TMATS; the latter needs independently established scope.

Binding/phase evidence must be constructed inside that actual producer and
associated with the exact packets/candidate. No public trusted boolean,
same_candidate_phase override, from_parts proof or borrowed proof from a
foreign equal-content source can construct a qualified record. Unknown binding
or required observations remain unknown. A source-bearing private seam must
re-check original PacketInfo and DATA identity before publication.

## 3. Closure evidence is separate from joining and governing

Maintain independent candidate runs per channel through the reviewed join
kernel. Ordinary other-channel traffic never stops INT-011 joining. A recognised
eligible time packet on any channel may independently close phases under
INT-045; this is not a change to the joining predicates. Preserve candidate
inventory in first-contributing-fragment order, not completion order.

Retain the actual start reason, last admitted fragment, stop/unknown/barrier
witnesses, source-availability facts, first-fragment phase evidence, actual
closure cause and its original location. Summary counts cannot reconstruct
missing closure/trust evidence. Additional phase-critical witnesses need their
own bounded prepaid storage, not a hidden full event archive.

| Observation | Required treatment |
| --- | --- |
| Run still open, even ending in semicolon | Explicit provisional observation; no final completeness, EOF, seal or automatic governance. |
| Actual source end | INT-034 end-of-input evidence and labelled completeness where established; a pause, cancellation or resource refusal is not EOF. |
| Same-channel follower that actually ends joining | Retain the original follower and join decision; use INT-034 without treating an otherwise joinable fragment as a follower boundary. |
| Other-channel ordinary packet | Preserve provenance C/return event; no run closure. |
| Applicable trusted recognised time packet | Separate INT-045 boundary with actual profile/trust evidence; never infer trust from PacketInfo existence alone. Marker bytes are not TMATS bytes. |
| Refused/unknown packet or missing required extent | Operational/unavailable evidence; no fabricated fragment membership, inferred cut or synthetic closure. Independently proved missing run bytes retain their cut/source facet. |

For initial time closure, retain the labelled session assertion, complete prefix
assessment and first observed time-candidate evidence. A non-static-Format1
prefix is the signed ordering violation; an earlier untrusted time candidate
cannot be skipped in favour of a later trusted one to claim a clean initial
boundary. Unknown start/binding/prefix withholds authoritative initial adoption.

For mid-session closure, FIRST-fragment SRCC=1 is required by INT-045. First0
followed by later1 never qualifies; repeated1 does not restart. Use the next
trusted recognised time packet on any channel, preserving earlier trust findings.
The initial-only static-prefix guard is not a mid-session interleaving ban.

Marker eligibility needs its independently reviewed edition/format/bounds and
applicable integrity producer. 0x11 is eligible in the checked 07+ profiles;
0x12 only where defined from17. Reserved types, secondary timestamps, IPTS,
TFMT text and NTP/PTP inside other data are not markers. Clock source NONE is
not marker disqualification. Do not introduce a new trust predicate or choose
an RDG-008 reading here; unavailable applicable trust remains unavailable.
Historical channel-use conformance stays separate, with its cited edition scope.

INT-028(d) keeps distributed-mux / pre-106-11 nonzero-channel GOVERNING
unavailable pending a dedicated source-partition rule. Continue retaining and
parsing those legacy setup candidates and core evidence; this governing hold
is not permission to discard them or invent recorder/channel/source partitions.

No finalisation or storage API alone establishes valid takeover. Where
INT-028/053 still requires separately reviewed independent takeover/source
partition evidence, retain unavailable/unresolved results. Do not select an old,
newest or best-checksum governing setup. Keep ungoverned distinct from unresolved.
An independently valid takeover uses its evidenced closure boundary, including
the sealing time packet, never backdated to the last contributing fragment.

INT-031's default after Incomplete/Ambiguous input builds no new description
and does not carry the previous description forward; later governance requires
independently valid takeover. Preserve the distinction between ungoverned and
an unresolved comparison target. An explicit labelled per-query ambiguity
choice is not a remembered session default or authority to use cut text.

INT-028(c): an unverified F7/INT-030 event identity neither blocks nor delays
an otherwise independently established valid takeover. Retain the indeterminate
finding prominently, never assert event presence/absence or waive another guard.
INT-029 comparisons remain findings-only against the INT-053 target, preserving
SRCC claim tables and raw differences; comment/date-only A needs reviewed field
semantics, not generic case/order folding. INT-032 reports actual ungoverned
packet ranges and permits only an explicit labelled per-query caller description,
never remembered carry-forward. Under [owner Q17](../L3-REQ.md#session-formatf7-evidence-acceptance-family-2-batch-38), the ASCII/XML mixture finding
uses Complete records only; non-Complete FRMT stays qualified evidence, not a
silently omitted reading or successful ASCII interpretation.

## 4. Immutable bytes, revision-bound assessments and conservative classification

The [paged registry-independent adaptation](2026-12-08-paged-structural-assessment-contract.md)
proposes the concrete snapshot storage/invalidation required below. It needs
independent review and merge; it activates no registry-dependent assessment.

The producer owns the actual admitted text/maps/history it assembled. Freeze
that byte domain without a second full copy or public adoption of an arbitrary
CoreSetupCandidate. Private ownership handoff is available only from the actual
producer's construction route. A separately reviewed storage layout must retain
framing descriptors against those fragments without a self-referential owner:
store owned coordinates and create borrowed frame views on access, rather than
embedding an AdmittedSetupFrames borrow into its own sequence owner.

Every frame/report/assessment borrows the actual immutable revision and its
producer-bound evidence. Bind both byte revision and assessment revision, even
for empty or equal-content records. Equal bytes, hashes, shared empty-buffer
pointers or externally supplied numbers are never identity proofs. Moving the
owner cannot require a stable stack address. Checked revision/generation
exhaustion refuses operationally, without wrap or partially published identity.

A seal freezes text, not all future knowledge. Later same-channel +1/same
FRMT/RCCVER continuation keeps both readings and the located possible-premature-
seal finding under INT-045; never rejoin backward or append to sealed bytes.
The otherwise Complete seal's later classification is Ambiguous unless an
actually available approved exception applies. Sealed-domain G\SHA verification
must satisfy its own unambiguous verification gates; following-only checksum
never verifies the sealed copy. INT-046 whole-byte identity is bounded by all
its approved guards and the actual governing-target comparison under INT-053,
not previous-copy equality or a guessed target. Neither exception rescues
field ambiguity or a cut; findings remain visible even when classification stays
Complete. Mid-session Complete retains `time-boundary seal (owner policy)`.

Represent changing knowledge through explicit versioned assessments/snapshots
with visible supersession/invalidation, never silently mutate published facts
or transfer old eligibility to a new revision. Preserve earlier findings and
which revision/basis was used for earlier packet interpretation. Snapshot
retention/ownership and invalidation need a reviewed storage contract before
implementation; no hidden second text copy, uncharged shared backing or timeout
that makes a seal irrevocable is permitted. Provisional output never governs
automatically. An explicit edit creates a new revision requiring reassessment.

Structural outcomes follow signed INT-034 exactly: maximal boundary suffix is
SP/00–1F/7F, with high bytes substantive; keep every original byte. Empty,
padding-only or semicolon-only text is Incomplete/no substantive attributes,
without inventing truncation. A substantive unterminated suffix and independently
proved leading loss keep their cut facets; semicolon termination never clears
a cut. Unknown inventory, source refusal and ordinary input-start provenance
are not independent proof of truncation. Framing/encoding guards stay separate.

Field ambiguity assessment depends on actual reviewed definitions. While step 3
is blocked, report unavailable field assessment rather than certify NonAmbiguous
or assume unreviewed attributes singular. Structural closure facts can still be
recorded. When established, INT-048 field ambiguity forces aggregate Ambiguous,
preserving every cut facet and its full blocking force. Integrity failure alone
does not invent a cut/quarantine, and Verified does not establish completeness
or takeover (INT-051). No caller Complete/status enum supplies the assessment.

No eligible-record capability or usable N is issued by this structural slice.
Consumption still requires established scope, actual record/rule/basis, Complete,
uncut terminated substantive text and the signed ambiguity policy; a labelled
per-query option never selects a duplicate counter or cures cut/unavailable
completeness. Registry rows remain inactive until the owner's exported review
and the existing freshness/interpretation/executable gates pass.

## 5. Budget, Q9 and storage review before code

Retain setup copy A: one text copy into managed storage and zero persistent
core blocks/credits. Final record construction never flattens fragments into
TmatsDocument as a shortcut. Reuse raw framing and original packet mappings.
All actual new capacities, nested record/phase controls and retained backing,
including snapshots and old/new overlap, belong to the same managed domain.

Before allocating, perform allocation-free counts and checked full-peak planning,
then ONE reservation for the entire operation, including any temporary inputs.
Validate built lengths/origins, reconcile actual capacities while temporary
owners are alive, then commit once before publication. A private handoff moves
already charged payload/maps; never re-charge or retire their backing. Retire
only explicitly replaced old control/slot backing after the peak check. Any
refusal preserves the prior owner, source position evidence, pointers/capacities,
receipts, assessments and ledger; retry is explicit, with no Drop refund.

The concrete record/channel/framing/snapshot storage layout needs its own review
before implementation. Prepay fixed phase-critical witnesses and completion
controls during initialization/setup admission; prepare capacity required at a
later boundary as setup work. No ordinary non-setup event may trigger per-event
history allocation, a new uncharged owner, silent loss or a Q9 exemption. Do
not evade the rule by relabelling per-packet bookkeeping as setup processing.
The actual host path must have its own sustained allocation test including
routing, projection, boundary handling, pool/refill and bookkeeping; #241's
candidate-only counter does not certify that host. Timed copy-plan step-4
measurement still reports setup bytes/allocations separately, without a new
threshold. Failure to meet these constraints requires redesign/review, not
weaker provenance, synthetic EOF or silently dropped channels.

## 6. Independent slices and decisive oracles

Each row is a separate reviewable slice, with further private storage factoring
if needed. Test names below are planned oracles, not executed coverage/markers.

| Slice | Deliverable and gate | Independent acceptance |
| --- | --- | --- |
| R1 actual packet/profile projections | Source-bound available setup fields and raw first/later CSDW evidence; next unblocked mechanism, not phase/record authority. | Every CSDW seam, original core identity, strict header/offsets, legacy unavailable fields, separate header-version/RCCVER mappings, SRCC disagreement, foreign equal-content refusal; no scalar-only constructor or new reader/checksum algorithm. |
| R2 phase/closure evidence and storage | Actual source traversal plus labelled session assertion, exact marker/trust/profile guards and bounded phase witnesses; gates closure observations. Concrete layout/peak review first. | Independent per-channel interleavings; other-channel ordinary traffic versus eligible time on any channel; untrusted first marker and dirty prefix cannot be skipped; first0/later1 versus repeated1; pause/resource refusal never EOF; all non-setup paths allocation-tested. |
| R3 immutable revision and framing | Producer-only ownership transfer with full source/history/framing association; gates record-bound parser migration. | Foreign equal bytes, reassigned frames, empty records and owner moves; original fragment pointers/maps; no coalescing; full-peak refusal/actual capacity/explicit retry; native/i686 checked arithmetic. |
| R4 structural assessment and later evidence | INT-034 cut/boundary/closure facets, unavailable field assessment, preserved late-continuity findings; gates source-derived classification, not eligible N. | Empty/padding/semicolon-only; high-byte boundary; EOF versus actual follower; leading cut plus final semicolon; gap before terminator versus through an attribute; XML unknown; first/later scalar evidence cannot be guessed from unreviewed metadata. |
| R5 versioned provisional/sealed assessments | Reviewed snapshot storage/invalidation and INT-045/046 later-continuity composition; gates safe versioned consumers. | Semicolon-ending seal later revised without rejoin; known cut never rescued; unavailable SHA/identity never becomes an exception; prior copies/findings and used revision stay auditable; no timeout finality or automatic takeover. |
| Later consumption | Actual activated definitions, bound basis, effective resolution and independently evidenced governing policy; INT-028(c)/(d), INT-029/030/032 and Q17 guards above remain explicit. | Step 3 owner export remains required; wrong revision/basis/query refuses; Complete, SRCC, previous-copy equality and digest never supply takeover. Preserve F7 indeterminate findings without blocking otherwise valid takeover, unavailable legacy governing partitions, findings-only SRCC/comment/date comparison, located ungoverned ranges/per-query descriptions and Complete-only mixture findings. |

Reuse the analysis' named fixtures (`assembly_governing_analysis_*`) and signed
INT-034/045/048/QM oracles; add independent literal/raw-core fixtures before
implementation. Run old and new targets separately without accidental name
filters. Every new rule/code meaning needs its exact source; missing semantic
composition goes to ADR-0033, never a placeholder flag. No interpretation,
requirement ID, dependency, workflow or registry artifact is changed by this
contract. Standalone-text input/closure requires its own honest source path,
not fabricated packet history; full 0.1 read/write/checksum/CLI/time-view and
release obligations are unchanged.


## First R-slice boundary

[R1a](2026-12-01-source-bound-setup-observation.md) implements only source-bound
actual header/raw-prefix/bounds observations. Core's current EditionPolicy
records admission-size policy and does not establish an exact historical CSDW
layout. R1b separately reviews that binding and layout-dependent field decoding;
R1a cannot guess modern flags or use RCCVER/G\106/header codes to bootstrap it.
The #242 non-blocking INT-028(c)/(d), INT-029/032 and Q17 clarifications are
folded above before R2/later consumption. INT-033 field-level WFP defaults
remain outside this source/record work. Registry rows stay inactive.


## R3 independent storage review while R2c policy is pending

The [concrete R3 contract](2026-12-01-immutable-byte-revision-framing-contract.md)
separates mechanical frame admission/prospective-append design from actual
producer-only immutable hand-off. Borrowed owner identity and flat coordinates
do not require a Q1/Q2 choice; final record construction cannot accept an
arbitrary public candidate, a caller seal/Complete flag or a supplied revision
ID. A frozen representation does not supply closure or assessment authority.
The independent storage work cannot bypass the pending phase/host gates.
