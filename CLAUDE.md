# CLAUDE.md

Current strict-route status, main `2381b8aa` (2026-12-08): **#282 is merged**
(APPROVE at `09c8638b`; 16/16 exact-head checks completed/success). Strict D1,
membership retirement/reuse, public Host and its same-PR whole-host allocator
gate are accepted. Their existing tests remain mandatory regressions. Earlier
slice-specific “next”, “pending” and public-host-hold statements below are
historical, not current holds. R3c/R4/R5, registry export and the other 0.1
release obligations remain open. The next step is the
[proposed private paged R3c contract](docs/research/2026-12-08-paged-immutable-revision-handoff-contract.md);
implementation waits for its independent approval and merge.

This file provides guidance to Claude Code (claude.ai/code) and any other coding agent when working with code in this repository.

## Project Overview

`irig106-tmats` is a Rust library for the **Telemetry Attributes Transfer
Standard (TMATS)**, defined in RCC IRIG Standard 106 **Chapter 9**. TMATS is the
text format that describes everything about a flight test's telemetry: data
sources, recorders and their channels, PCM frame formats, bus and message
layouts, measurements, and engineering-unit conversions. It is carried as a
standalone file and as the setup record (Computer-Generated Data Format 1,
data type `0x01`) at the start of every Chapter 10 recording.

It is one crate in the TelemetryWorks IRIG 106 ecosystem (sibling repositories
in the same parent directory): `irig106-types` (shared foundational types),
`irig106-time`, `irig106-core`, `irig106-decode`, `irig106-write`,
`irig106-ch10-reader`, `irig106-studio`, and `irig106-docs`.

### Current state: redesign, documentation first

The retired original implementation was a prototype that could not be made correct
incrementally (it lost data on round trips and mis-mapped Chapter 9 code
names). It is preserved at the git tag **`prototype-0`**. The project is being
rebuilt **documentation first**: use cases → architecture and data flow →
ADRs → L1/L2/L3 requirements → code. **Do not start writing new library code
until the design documents for that area exist and have been reviewed.** Read
`docs/ROADMAP.md` for the plan and the decisions already taken.

Edition 2024, MSRV 1.85 (the edition-2024 floor). Raise the MSRV only for a
concrete language or library feature, and record why here.

Owner Q6, 2026-11-28 (ADR-0015 amendment): the redesigned library keeps a
std feature, on by default and always required, documented as "not a no_std
promise". With defaults disabled, callers explicitly enable std; disabling
it is unsupported. The exact irigtime consumer declaration stays
`irig106-tmats = { version = "0.1", default-features = false, features = ["std"] }`.
The skeleton feature table follows this contract; it is not evidence of
implemented TMATS APIs or build/consumer acceptance beyond scaffold CI.

The owner-decided target (2026-11-21, ADR-0035) is a virtual workspace:
`crates/irig106-tmats/` for the library, `apps/irig106-tmats-cli/` for the
CLI, shared workspace version and an exact-version library path dependency
in `[workspace.dependencies]`. Family 3 now supplies this mechanical layout
at version 0.1.0; the library currently exposes its version constant and
checked raw Span, byte-only `eq_ascii_case_insensitive`, and owned
TmatsDocument source/item spans. `copy_source` copies bytes once and retains
ordered literal frame metadata without interpretation/validation.
`raw_items()` borrows the stored physical field/region views,
with explicit lossy/Latin-1 diagnostic display requests. These do not
materialize a derived-key index or qualify semantic data; the ordered physical
item-span sequence remains the source of truth. Compact frames store only
start/length/syntax facts; `storage_inventory()` reports checked capacities,
not an aggregate budget or heap/RSS bound. Owner "memory A" (2026-11-28)
selects managed-capacity accounting, with allocator overhead outside the budget
and reported as uncertainty, no RSS claim. Owner budget decisions (2026-11-28) select a configurable aggregate 512 MiB
default, all-or-nothing add refusal with prior state unchanged, and explicit
caller retry after relief, without buffering/automatic retry/run termination.
`ManagedBudget` supplies the first checked aggregate ledger/default with
atomic typed refusal and explicit release/retry. `TmatsDocument::admit_source`
reserves source/region/inline charges before private construction, reconciles
actual capacities and rolls back on failure. `copy_source` remains unbudgeted;
aggregate owner tracking and assembler/adapter proof remain required.
Owner setup copy A (2026-11-29, ADR-0036) now requires copying setup text into
the managed budget as fragments arrive, with no core blocks beyond the current
packet. Q22 uses zero retained core credits; other data payloads remain zero-copy.
`OwnedSetupFragment::admit` supplies the first budgeted text-copy primitive
from Format1Data (including a temporary PairedDataSpans source), with raw CSDW
scalar bytes, no source lifetime, fallible exact reserve, actual-capacity
reconciliation and explicit release/retry. It does not yet join runs, retain
owned packet provenance or prove a real core adapter's release/progress.
`OwnedSetupFragments` adds atomic explicit collection retention: charge inline
control, slot/text capacities and old/new slot overlap before replacing storage.
It keeps owned text in pieces with no second full text copy or core lifetime;
joining, original-source provenance and real adapter progress remain pending.
Use one aggregate ledger; drop does not refund, and retry is caller-explicit.
`check_setup_join` compares explicit INT-011 scalar/context evidence only,
with all readings preserved, OtherChannel distinct from a failed same-channel
join. Known failed guards decide against joining even with another guard
unavailable; otherwise missing evidence stays unavailable. It allocates nothing; retained witnesses
still need owner charging. It does not decode packets, track channels, retain
source/PacketInfo provenance, apply INT-045 closure or classify/govern records.
`SetupStream` owns one explicit channel/candidate's text and bounded scalar
first/last/stop/unavailable source witnesses. It derives interruption knowledge
from observations, ignores other-channel traffic at this layer, and advances
only after atomic text admission. Known barriers survive unknowns/full wraps;
refusal does not terminate/taint a run. Complete per-fragment source history,
core PacketInfo, range maps, EOF/phase finalization and actual reader proof
remain separate. Charge inline stream state once, including the embedded
collection header; external event/history/error retention is also in-domain.
Owner damaged A (2026-11-29) supersedes #151's lasting-uncertainty hold:
exact available sequence +1 from the last admitted fragment proves continuity
despite an unknown-channel observation. Keep that observation as finding evidence;
known stops/gaps still stop and other current unknowns retain #150 precedence.
The owner-signed INT-011 clarification independently CONCURS at #156
0ad21bb; the test-only delta APPROVE at #156 c4f55fec is now merged.
`SetupProvenance` separately admits ordered fragment/block source descriptors,
including middle/empty/duplicate metadata, and maps raw ranges without payload
copies or stream decisions. Source spans are caller-supplied/validated geometry,
not authenticated core identity; missing source coordinates remain explicit.
Payload/history atomic pairing and full PacketInfo integration remain pending.
`ProvenancedSetupFragment` atomically admits one current-packet text copy and
its #152 source map under one aggregate reservation, charging enclosing inline,
text capacity and metadata capacities without duplicate child headers. It does
not adopt/re-copy already admitted bodies or change held stream recovery/types/
document work. Core facts, real source association and multi-fragment stream/
history pairing remain separate; no full assembler/record-use claim.
`OwnedSetupSequence` explicitly adopts already charged text/map owners in
caller order without copying their buffers or deciding joins. Growth checks
old/new slot peak before retiring standalone/old-slot control charges, reported
in a receipt; source stays Some on refusal and becomes None only on success.
Do not refund adopted payload/map charges. Raw text/maps remain separate;
framing/semantic use still needs assembled-text scope and qualification.
`text_range` borrows checked sequence-relative raw ranges as nonempty original
fragment subslices without allocation/coalescing or another body copy. It is
raw coordinate access, not framing, joined-record proof or sink output policy.
`OwnedSetupSequence::map_range` borrows original packet-piece locations in
sequence-wide text coordinates, keeping empty-pair ordinals and unknown source
qualifiers without allocation. Geometry is not proof of a joined/usable record;
stream recovery, core facts and assembled-text parsing remain separate.
`Format1Data` borrows already routed non-contiguous DATA, reading one raw
four-byte prefix and borrowing text pieces without coalescing. It does not
retain core owners or prove reader progress. The published core 0.2 API gap
is historical for the former retained-block design; setup copy A removes that
Q22 reserve dependency. Concrete core integration still needs API review. The
original inspection is recorded in
`docs/research/2026-11-29-borrowed-setup-data-and-core-progress-gap.md`.
`PairedDataSpans` admits only span-list/inline metadata and pairs the original
borrowed host evidence/source identity; actual core adapter/owner accounting
remain incomplete. Its two-pass iterator factory must repeat the same slices.
Debug for both span views is bounded and never renders payload/evidence.
Thread-shared ledgers need one external lock covering the entire transaction.
CI includes bounded i686 library unit tests; a module-private synthetic-count
seam pins overflow-to-refusal wiring without allocating a large source.
`RawItem::is_standalone_comment()` recognizes the whole projected name only,
with encoding guards; raw data/findings and value/record qualification remain unchanged.
`TmatsDocument::standalone_comments` now exposes the INT-039 ordered raw
collection using the fixed COMMENT literal lookup. It retains every original
comment/value in physical order, equal/empty/opaque repeats included, plus
located unprojectable-name scan diagnostics (including foreign visible groups).
Entries expose recognition status and original raw item/ordinal, not scalar
keys/proofs. The target cardinality is OrderedCollection, never an assumption
about failed-name diagnostics. Group COM stays a separate reviewed scalar slot;
unreviewed cardinality still refuses while raw multiplicity remains visible.
Marker gating precedes even empty success; EOF/missing-colon names are never
fabricated. The borrowed view allocates nothing, preserves findings/replay and
does not update record ambiguity, choose defaults/values or prove absence.
L3-READ-032 markers cover this document-local view and explicit cardinality
refusal; registry discovery and effective-field classification remain pending.

`RawItem::group()` separately recognizes baseline group identifiers with
guards, without validating a full name or choosing private H/V/X grammar.
`index_token(span)` borrows a caller-selected projected decimal token for
canonical-string identity/hash; it does not find pattern positions, parse
numeric field values, collect normalization findings or construct a usable key.
`IndexToken::cmp_numeric` explicitly compares one canonical decimal identity
by digit count then lexical digits, with no integer conversion/allocation or
work sized by the represented value. Equal agrees with Eq/Hash, leading-zero/
control spellings retain their raw bytes/notices, and zero/huge identities remain
observed evidence rather than range approval. No Ord/PartialOrd trait, source/
full-key sorting, compact gaps or counter verdict is introduced. Never route
INT-055 field values through this projected index kernel. Caller-retained
sorted indexes/backing still need aggregate accounting; L3-VAL-003 stays
unmarked until its full compact-gap contract is implemented.
`IndexToken::successor_digits` / `predecessor_digits` add lazy canonical
inclusive-bound digits for future compact gaps, borrowing the token without
integer conversion/allocation. Zero has no predecessor. These are mathematical
endpoints, never observed members/keys, INT-055 field parsing, legal ranges or
counter verdicts; generated retained output still needs aggregate accounting.
Rule-bound interval scanning, member/rule binding and coverage remain pending.
`SortedIndexWitnesses` borrows a caller-ordered array of index-token references,
refusing the first numeric inversion before exposing any groups. It preserves
all supplied occurrences/pointers in canonical-equal groups and reports their
observed distinct count without allocation or sorting. It authenticates no
record/definition/parent binding or source-order relationship and supplies no
counter range/coverage/pass verdict. Caller-owned array/token/backing
retention remains in-domain; L3-VAL-001/003 stay unmarked for this prerequisite.
`SortedIndexWitnesses::interior_gaps` now emits compact mathematical intervals
strictly between consecutive supplied identities, with lazy inclusive endpoint
digits and both complete witness groups retained. No domain N, leading/trailing
coverage, missing-field finding or counter result is inferred. Empty output is
not a pass or semantic absence; zero/excess evidence remains. No allocation or
ledger mutation; caller-collected intervals/digits still require accounting.
`SortedIndexWitnesses::positive_domain_groups` classifies every observed identity
as Zero/Within/Above for a supplied mathematical 1..N, retaining all witnesses.
The bound is an INT-055 RawDecimalToken (no index-based count repair). The API
now returns Result and refuses non-DecimalInteger tags with a typed request error
before cursor construction, even on empty input; no enum field is made Invalid.
Successful comparisons use canonical digit length/lexical order without
index-to-integer conversion.
This does not establish usable counter metadata/operands, range/applicability,
record/parent binding or coverage and produces no pass or field finding. N=0
means an empty positive mathematical domain, never permission for a zero count.
Fresh fused traversal allocates nothing; retained collections need accounting.
`SortedIndexWitnesses::positive_domain_gaps` composes those Within groups into
compact inclusive mathematical missing runs throughout 1..N, including domain
edges, with complete neighboring witness groups or explicit None at each edge.
It reuses the upper-tag refusal; N=0 yields no intervals and no Within identities
yield [1,N] when N>0. Zero/excess groups remain separately observable. No gap
output is a pass or semantic absence: valid/usable count, record/rule/parent
binding, cardinality/domain and compatible damaged-membership evidence still
need independent qualification. Views allocate nothing; retained output/backing
needs aggregate accounting. Rule-bound counter validation remains pending.
`SortedIndexWitnesses::compare_distinct_count` independently compares the count
of all observed canonical groups (zero/excess included) with a guarded raw
DecimalInteger N. The Copy result owns only observed_count and Ordering, never
a pass/field verdict or membership/coverage authority. Actual usize cardinality
is formatted into a fixed stack buffer; no index/upper integer conversion,
allocation or ledger mutation occurs. Equal still requires separate domain/gaps
and full usable-counter/rule/record/parent/damage qualification. Retained report
basis/results/backing still need aggregate accounting.
Next counter work follows the [source-bound counter plan](docs/research/2026-11-30-source-bound-counter-plan.md):
reviewed positional selection first, then document-associated/managed evidence,
explicit property-rule unions, provenance-bearing math and only later qualified
evaluation. No pass API before usable effective operands, record/rule/scope
binding and required damage/coverage proofs. Counter exact-family evidence stays
separate from presence wildcard/EOF compatibility. Registry activation and owner
comparison gates remain unchanged; the plan supplies no new interpretation.
Counter slice 1 now supplies CounterIndexSelection and
`RawItem::select_counter_indices`: metadata position existence, marker/query
arity guards and a fresh exact ASCII source proof precede selected parent/
governed evidence. Other shapes stay Unaligned. Parent order, duplicate roles,
original spans/bytes, unusable slots, first contradiction and ALL unknown-parent
counts remain explicit. Compatible is not a fully known scope or member; no
counter/coverage/pass or rewrite result is produced. Borrowed source/role
metadata and retained control still require aggregate accounting.
`TmatsDocument::counter_index_candidates` now scans every physical region with
its original RawItem/ordinal and selector Result, without filtering duplicates,
errors, unrelated or no-name items. Document-marker/query-arity guards precede
even empty scans. Wrong-shape/damaged framed names retain separate negative-only
parent-prefix constraints; proved exclusions survive, NoContradiction remains
unfinished and no slots are fabricated. No EOF prefix is imported for counters.
No scan exhaustion proves membership/coverage or pass; retained candidate/source/
query/metadata storage still needs aggregate accounting before collection.
Counter slice 3a adds `AdmittedCounterIndexCandidates` through
`admit_counter_index_candidates`: one atomic inline/entry-capacity reservation
retains the entire physical scan, including errors/unaligned/adjacent repeats,
with actual-capacity reconciliation and explicit release/retry. Source and
parent-role metadata remain borrowed and separately charged to the same ledger;
query/pattern need not outlive admission. That 3a API allocates no identity index or sort buffer; the combined 3b API
below adds it. No membership/readiness/counter verdict is produced.
Counter slice 3b adds `admit_counter_identity_index`: one aggregate reservation
admits the full physical entries and a compact source-position index together.
Only exact-shape/readable governed tokens with known matching selected parents
are indexed as structural witnesses; all unknown/contradictory/error/unassigned
entries stay inspectable. In-place unstable numeric sort uses physical position
as a total tie-break; canonical groups retain every alias/repeat in source order.
Both actual capacities and enclosing control are charged, with atomic rollback
and explicit release/retry. No sort heap scratch or self-references are created.
This does not establish reviewed rule membership, usable N, readiness, coverage,
record qualification or pass; property-rule union and bound reports remain next.
Counter slice 4 follows the [property-union request/provenance contract](docs/research/2026-11-30-counter-property-union-contract.md),
independently APPROVED and merged as #200 at 944ade94. `CounterPropertySet`
now supplies 4a's allocation-free borrowed descriptor: explicit group/parent
arity, complete per-property checks before lexicographic family-pair checks,
and typed unsupported-request refusal for repeated/case-equivalent/overloaded
families. This is not Invalid TMATS, semantic role agreement or active metadata.
One physical item must remain distinct from its multiple property assessments;
an exclusion for one property never erases another's unassigned/unfinished
result. `counter_property_items` now supplies 4b: every physical row once,
with a fresh fused traversal of all property assessments. Marker/query guards
precede even empty success; per-property source/prefix/errors remain separate,
with original physical/property ordinals and raw spans. Lazy rows need metadata/
query backing; produced assessments borrow only source/parent roles. No source
collection/admission or semantic reducer is added by that lazy API.
`admit_counter_property_union` now supplies 4c: one aggregate reservation
retains each physical header once, every row-major property assessment, and
the compact cross-property identity index. It borrows the original descriptor
metadata, releases query controls after admission, validates Cartesian/tag/span/
source/index consistency and at most one Aligned property per physical item,
then reconciles all three actual capacities. Refusal publishes nothing and
preserves prior owners/source/ledger; Drop does not refund, release/retry remain
explicit. Unknown/error/unassigned relations stay outside positive indexing
but fully retained. This is structural union only; bound mathematical reports
and effective operand/rule/record/readiness qualification remain slices 5–6.
The [slice-5 observation/report contract](docs/research/2026-11-30-counter-observation-report-contract.md)
was independently APPROVED and merged as #204 at 371640bc. Its first 5a code
slice adds union distinct_count, compare_distinct_count and positive_domain_groups,
borrowing the existing union with full source/property groups. Upper-tag refusal
precedes counting/cursors; shared canonical count/domain math allocates nothing
and leaves all unindexed uncertainty visible. Union positive_domain_gaps now
composes only Within groups into compact inclusive intervals, retaining full
physical/property neighbour groups and explicit virtual edges. Shared canonical
endpoint controls allocate nothing and create no source spans or field findings.
Zero/excess and all uncertain assessments remain separately available; empty
interval output never means coverage or pass. 5b still needs a separately reviewed
actual source/query/rule/basis/effective-operand binding.
The [fresh scoped-admission contract](docs/research/2026-11-30-counter-scope-admission-contract.md)
was independently APPROVED and merged as #207 at 63d0b101. Its first code slice
prepares private typed-output transaction plumbing: reserve/reconcile the actual
enclosing inline once and run the private infallible constructor only after
commit. The public unscoped API and charges stay unchanged; larger-layout tests
are cfg(test) only. `admit_scoped_counter_union` now freshly retains the actual
receiving document object, exact ordered parent-query reference slice and original
union/descriptor under that enclosing transaction. Before commit, every built
item is compared to the receiving raw-item sequence by full framing/span and
raw-subslice pointer/length identity; equal-bytes foreign builds refuse, including
raw-only regions. Empty inputs retain the document/query directly, never infer
identity from a sentinel or positives. Borrowed inputs must remain alive; the
embedded union inventory is a subtotal, so release only the full scoped owner.
This is document/query origin only: no assembled-record/revision classification,
reviewed rule/basis, usable effective operand, coverage or final report follows.
The [counter operand source contract](docs/research/2026-11-30-counter-operand-source-contract.md)
was content-APPROVED and merged as #210 at 87cc3682. Its first code slice adds
CounterOperandBinding: explicit complete counter-name slot/query metadata,
checked arity, data-independent position/query/duplicate/count request validation
and borrowed original mapping order. No source or value is read and metadata
success grants no review/role/basis authority. The second slice adds
[fresh scoped operand candidates](docs/research/2026-11-30-counter-operand-candidates.md):
marker then actual query-arity guards, every physical item in source order,
fresh alignment and canonical comparisons through explicit positions. All
unaligned shapes, errors, repeats and unknown slots remain inspectable; readable
contradictions win without discarding unknown evidence. No values are read and
no allocation or ledger change occurs. #212 was independently APPROVED at
571226bf and merged. The [managed retention slice](docs/research/2026-11-30-admitted-counter-operands.md)
adds one aggregate enclosing-header/slot reservation before a private exact build,
retains every original candidate, validates scoped/document/query/descriptor
identity and reconciles actual capacity. Even empty output borrows the actual
scoped owner and original binding; per-item errors remain entries. Refusal is
atomic, Drop does not refund, and release/retry is explicit. No field/default,
usable N or pass follows. #213 was independently APPROVED at f000120c and
merged. [Per-candidate raw local reads](docs/research/2026-11-30-counter-operand-local.md)
complete #210 stage 4: the candidate method accepts only DecimalRange, checks its
original framed value span in its receiving document for an exact name, and
returns each independent local Accepted/Unavailable/Invalid with warnings intact.
Non-exact names keep their unchanged name evidence; operation errors stay typed.
No allocation, extra retained array, counter selection or usable N follows. The
next work follows the reviewed [candidate-coverage contract](docs/research/2026-11-30-counter-operand-resolution-contract.md)
(#215 independently APPROVED at 2fdec3b3, merged): private zero-copy target adaptation,
bound per-item presence evidence, then a complete diagnostic coverage/local
summary. #214 was independently APPROVED at 6a271e69 and merged. Presence Present
never proves a unique candidate while compatible/unfinished evidence remains.
Keep summary source/query/binding/range origin even when empty; errors withhold
successful aggregates, and no summary is an effective resolver or usable N.
Real rule/basis/applicability/default and assembled-record construction remain
separate gates; do not bridge them with labels, booleans or a foreign raw token.
The [private target slice](docs/research/2026-11-30-borrowed-presence-target.md)
shares actual-position expected-token lookup between a checked legacy key and
the actual scoped counter binding. #212 now uses its scoped target in release;
legacy presence keeps marker-before-key validation and syntactic witness order.
The shared completion witness iterates actual target positions, no captured key
or token array for counter use. #216 was independently APPROVED at a384a5f0
and merged. The [bound per-item view](docs/research/2026-11-30-counter-operand-presence-items.md)
adds diagnostic_presence_items on the retained inventory. Its aligned path uses
fresh #212 position-based reads and first-mapping contradictions, explicitly
avoiding the legacy zip for reordered bindings. A retained name error remains
located; fresh/read disagreement refuses. Unaligned family/prefix/completion
proofs share the unchanged legacy tail, preserving each target's witness order.
Every original candidate remains accessible; the per-item presence view reads
no values or member index and grants no usable N. #217 was independently APPROVED
at 85763c31 and merged. The [complete diagnostic summary](docs/research/2026-11-30-counter-operand-summary.md)
implements #215 step 3: actual inventory/range retained even empty, every physical
presence/local result replayable, checked atomic counts with whole-summary
refusal on errors, and Present kept separate from compatible/unfinished counts.
Only exact names read their own raw value under the supplied range; diagnostic
Absent never means Missing/default or semantic false. No value winner, cardinality
assumption, effective resolver or usable N follows. Further semantic composition
needs a separately reviewed concrete rule/freshness/applied-basis/default and
assembled-record construction; do not substitute caller labels or flags.
#218 was independently APPROVED at 6ecaac35 and merged. The diagnostic
milestone is complete. The [proposed usable-counter construction contract](docs/research/2026-12-01-counter-usable-operand-contract.md)
now orders the remaining work: fragment-backed framing/source handoff, actual
record/revision classification, active reviewed definition and labelled basis,
effective resolution, then private record-gated operand construction. It awaits
independent review before implementation; do not build placeholder authority
wrappers. Fragment-backed framing is the next design slice. Real adapter/types
and registry owner-review gates remain dependencies, not bypassable assertions.
#219 was independently APPROVED at dc0afb99 and merged. Its
[fragment-backed framing storage proposal](docs/research/2026-12-01-fragment-backed-framing-contract.md)
is the next separate review: concrete borrowed sequence cursor/ranges, assembled
framing/marker inspection, then one managed metadata owner tied to the actual
sequence. No full text copy, caller-supplied source factory or fabricated
contiguous RawItem. Raw source provenance is not assembly/record eligibility;
record producer and semantic adapter migration remain separate designs. Review
this storage contract before code; existing contiguous APIs remain unchanged.
#220 was independently APPROVED at ce159faa and merged. Its
[A1 sequence text source](docs/research/2026-12-01-sequence-text-source.md)
adds text_source() with the actual sequence borrow, exact ranges and a fused
located-byte cursor over original buffers. No allocation/coalescing, source
substitution or ledger mutation; empty owners keep actual object identity.
This is raw traversal only. Continue with A2 framing/marker inspection, then A3
managed frame metadata; no record eligibility or semantic N follows from A1.
#221 was independently APPROVED at dbfa7818 and merged. The
[A2 raw sequence framing](docs/research/2026-12-01-sequence-framing.md) adds
framed_regions() across all buffer seams, preserving INT-035 raw spans and
raw-only EOF, plus check_leading_encoding_marker() at original assembled zero.
A typed scan failure withholds any later successful aggregate; inspection does
not allocate, coalesce, mutate the ledger or qualify a record. Contiguous
framing/encoding behavior is unchanged. Continue with A3 managed metadata and
actual source-bound item/packet-map access; semantic adapter and record producer
still require their own reviewed construction paths. All registry gates stand.
#222 was independently APPROVED at a910b4f1 and merged. The
[A3 managed setup frames](docs/research/2026-12-01-admitted-setup-frames.md)
adds admit_framed_source with the actual sequence borrow, one complete metadata
reservation before allocation, fresh descriptor/source validation, actual-capacity
commit and atomic refusal. Items retain their metadata owner/physical ordinal
and traverse original raw pieces and packet maps; empty/repeated/raw-only regions
are not dropped. Source text/maps are charged once, separately; Drop does not
refund. This raw source owner is not an assembled-record/revision classifier or
semantic adapter. Review those next, retaining core/types and registry gates;
timed recording traversal/allocation measurement remains explicitly outstanding.
#223 was independently APPROVED at d19f9bd7 and merged. Its two-region owner/
second-item Debug fixtures are now pinned. The next separate review is the
[coupled mapped candidate contract](docs/research/2026-12-01-mapped-setup-candidate-contract.md):
private shared join-state preview, then one aggregate mapped-text/provenance/
receipt growth transaction with state installation only after commit. No shadow
copy through SetupStream, retroactive caller-supplied history or two-public-
transaction append. This is supplied-evidence candidate construction, not an
authenticated record/revision; actual core/types/phase and registry gates remain.
Review this contract before implementing the new path.
#224 was independently APPROVED at d7f55be6 and merged. Its
[B1a transition preview](docs/research/2026-12-01-setup-transition-preview.md)
is now used by the existing SetupStream: private channel-bound Copy state and
prospective event/state only, no source owner or public proof constructor.
Non-appending events preserve their old immediate state update; Started/Joined
install state only after unchanged prefix/length checks and atomic text admission.
Legacy events, witnesses, damaged-A semantics and managed inventory remain.
Continue with B1b's complete peak-accounting kernel before any mapped candidate
exposure; B1a does not add receipts, phase closure or record eligibility.
#225 was independently APPROVED at 6a78e2ec and merged. The
[first B1b mapped-fragment factoring](docs/research/2026-12-01-prepared-mapped-fragment.md)
prepares one actual current DATA/input association without allocation, reports
heap-only planned/actual cost, and builds owned text/map privately after the
caller reserves its entire transaction. The existing standalone admission uses
this path with its complete inline and actual-capacity commit unchanged. No
public builder, separate pair publication or candidate transaction is exposed.
Complete B1b pair/receipt growth peaks and atomic state/source/history commit
remain next; do not treat this private factoring as the full mapped candidate.
#226 was independently APPROVED at de76264d and merged. The
[B1b coupled transaction kernel](docs/research/2026-12-01-coupled-candidate-kernel.md)
now compiles crate-privately: one full text/map/pair-slot/receipt-slot peak
reservation, post-build pair/source/byte validation, actual-capacity peak check
before old-slot retirement, then infallible moves and state/receipt installation.
No standalone pair is published first. A localized unused-entrypoint allowance
stages this functional kernel until B1c; no public API or eligibility is exposed.
B1c must separately review exposure, error formatting and lifetime/inspection
contracts. Record/phase/core/types/registry and timed-traversal gates remain.
#227 was independently APPROVED at 45c5ca29 and merged as dca87c48.
Coordinator 2026-12-01 confirms core 0.3.0 and types 0.2.0 publication; the
[first published-core source adapter](docs/research/2026-12-01-core03-source-adapter.md)
uses exact crates.io dependencies. `CorePacketSource` borrows the actual completed
PacketBuf and its original PacketInfo; explicit temporary list admission reuses
PairedDataSpans accounting. No DATA/coalescing/checksum implementation is added.
Real-reader tests retain setup copies beyond a small pool's capacity while each
packet clears all payload credits. This is the current-packet boundary proof,
not full Q22/record completion: owned full-sideband/source association, B1c,
phase/revision eligibility and timed-traversal measurement remain separate.
Registry activation still waits for the owner's exported review and all gates.
#228 was independently APPROVED at 22f4b3f7 and merged as fce81160.
Next is the [owned-core evidence storage contract](docs/research/2026-12-01-owned-core-evidence-contract.md):
review full published PacketInfo capture and its association with enlarged inline
receipts beneath one complete candidate reservation. Preserve supplied-path
accounting and load-bearing post-build pair checks. No public unbudgeted snapshot,
parallel history commit, invented block ID or guessed interpretation binding.
Private capture, enclosing storage and actual adapter projections need separate
review; none supplies record/revision eligibility or activates registry rows.
#229's Q9 correction requires E2 to replace #227's unbounded non-appending
receipt history before B1c/E3: text receipts grow only for contributions; at most
three state-transition witnesses use fully prepaid fixed inline slots. Ordinary
non-setup events return without candidate allocation, including first barrier
transitions and sustained post-stop traffic. Host provenance policy is now owner [provenance C](docs/adr/0041-bounded-host-provenance-summaries.md),
owner decision 2026-11-30 (owner local time); #229 concurrence and relay
2026-12-01 (UTC); time zones not otherwise confirmed. Concurrence preceded the
owner's answer under ADR-0033. Use a
bounded labelled summary attached to setup text receipts and paid by setup
processing: full three witnesses, fixed per-class counts/first-last byte offsets,
possible-loss evidence counted/located separately. Return original events before
reuse. No lossless export now, and never label the summary complete per-packet
provenance. Implementation/Q9 acceptance remains separate from this decision.

The [independent E2 bounded-witness correction](docs/research/2026-12-01-bounded-candidate-witnesses.md)
now changes only the private supplied-evidence candidate: text receipts remain
in the charged Vec, while three prepaid inline slots retain state-changing
no-text events. State-unchanged events return without a heap builder or ledger
growth. Retained receipt order uses pair counts, including empty fragments.
No public B1c API, owned core sideband, core-backed entrypoint or host
summary/archive policy is added. Whole-host Q9 still needs its actual allocation
counter and all dispatcher/pool/bookkeeping paths, beyond the bounded oracle.
#230 was independently APPROVED at c72c9a35 and merged as 5f02a124.
The [private E1 core evidence capture](docs/research/2026-12-01-private-core-evidence-capture.md)
now builds a full owned PacketInfo only while a real enclosing reservation is
live. It checks original source association and every known field before
returning an unadmitted inline value; the enclosing caller still owes the full
charge and commit. No public snapshot, additional packet owner or standalone
admission is added. The staged private module is tested but not yet coupled to
core-backed candidate receipts at that slice. Host policy now follows
[provenance C](docs/adr/0041-bounded-host-provenance-summaries.md); HARD
alloc/realloc integration testing at first public B1c/E3 exposure is unchanged.
#231 was independently APPROVED at 7080efab and merged 864ded42. The
[next concrete core-receipt design](docs/research/2026-12-01-core-receipt-transaction-contract.md)
reviews private payload/slot factoring and a source-bound E1 handoff through
commit before implementation. Preserve the supplied instantiation's charge,
three prepaid witnesses and every returned event; never invent PacketInfo for
source-less observations or upgrade raw supplied profile/scope facts. The optional
secondary-reading corruption cases now cover all four readings independently.
No host history policy or public exposure is added by this design/test slice;
the first-public B1c/E3 integration-counter gate remains HARD.
#232 was independently APPROVED at f78e0e3c and merged f38d3579. The
[first source-bound handoff factoring](docs/research/2026-12-01-bound-core-evidence-handoff.md)
now retains E1's actual source borrow for enclosing receiver revalidation and
provides strict Some(header channel/type/sequence) and Some(info.offset)
preflight, with None always mismatched. This header-only check does not prove
CSDW/DATA geometry, supplied interpretation/binding or phase. Generic core
receipt slots and their complete transaction remain next; no public exposure,
host policy or record eligibility is added. The first-public allocator gate
remains HARD and unfulfilled.
NoExact never means Missing/default; local Accepted never
becomes a usable counter or bypasses unresolved candidate/basis/record evidence.
#203 releases query controls;
never reconstruct its fixed tuple from positives or certify a foreign raw N as
a usable same-record counter. Mathematical agreement supplies no semantic gate.
No active member rule, semantic pass or row activation follows from these structural APIs;
new semantic choices still go through ADR-0033 and the owner.
`RawItem::match_name()` matches an entire guarded name against explicit
pattern metadata, retaining segment-attached indices and structural key
equality/hash. It is not a registry, wildcard query or universal private grammar.
`TmatsDocument::name_candidates()` scans one document using explicit reviewed
NamePattern metadata, preserving source order, duplicate raw items, physical
ordinals and matching errors. It is diagnostic structural retrieval only,
not a registry/wildcard query or qualified-record/field result.
`with_bindings` filters explicit occurrence/path index positions by borrowed
canonical tokens; None is explicitly unbound, with typed shape/arity refusal.
This is not a registry wildcard parser or qualified-record access wrapper.
`with_exact_key` filters that scan by the existing complete canonical identity,
with a typed key/pattern-shape refusal and scan errors preserved; scalar states,
qualified access remains separate. `literal_name_candidates()` supplies Q5
raw-name retrieval without registry/private grammar, using approved name
projection and ASCII case equality but no index interpretation. It returns
original items and observable name errors, not effective field/record states.
`NameMatch::storage_inventory()` and `index_storage()` report actual inline/
segment/nested-index capture capacities with checked arithmetic. These exclude
borrowed document storage and do not admit/charge/refund captures automatically;
`RawItem::admit_name_match` now admits a standalone capture via a complete
allocation-free probe, exact reservations and actual-capacity reconciliation
against the shared ledger. Refusal rolls back and retry/release remain explicit.
`admit_name_candidates` now retains one document's ordered matches/projection
errors under a single atomic reservation. Candidate capacity contains embedded
capture headers; only nested capture heaps are added. Actual capacities are
reconciled before return; release/retry are explicit. Source backing is separate.
`admit_literal_name_candidates` separately retains the existing Q5 raw-name
matches/errors under one atomic inline/slot reservation with actual-capacity
reconciliation, no nested capture/text/query allocation, and explicit release.
It borrows document backing; query lifetime ends at the call. It selects no
registry/wildcard or scalar/record use. Scanner handoff over setup fragments
still requires completeness under L3-CH10-012, not mere ownership grouping.
Legacy streaming lookup/match paths remain unbudgeted; collision-group findings,
qualified access and aggregate owner/assembler integration remain separate.
A private growth-request seam keeps production try_reserve(1) behavior while
unit tests inject overflowing requests into the actual Grow reserves; probe/
exact modes never consult the hook. This tests wiring, not real allocator OOM.
`NameMatch::raw_index_spellings()` borrows the original ordered token tuple;
`compare_index_spellings()` first gates on complete canonical key identity.
`AdmittedNameCandidates::index_spelling_collisions()` now yields one borrowed
information notice per canonical key with distinct original tuples, with every
member/location in source order, exact repeats included. It adds no retained
allocation; comparison cost is quadratic and membership traversal linear.
Scalar value resolution, registry discovery and record qualification remain separate.
`AdmittedNameCandidates::scalar_duplicates` now adds located INT-039 findings for
explicit caller-reviewed SingleEntry metadata bound to the scanned definition.
Unreviewed/OrderedCollection cardinality gives typed refusal, not empty success
or inferred singularity. Each full canonical key repeated at least twice emits
one group listing EVERY original member/name location in source order, equal
repeats and bad/empty values included. It borrows admitted storage, allocates
nothing and changes no ledger/source/findings. Empty findings are not proof of
unique values or damage coverage; source errors stay in entries(). No singular
winner, defaults, automatic NonAmbiguous record facts, checksum/stamping verdict
or built-in row activation. Qualified field resolution stays separate; the
standalone COMMENT raw collection view is described below. L3-READ-031 markers cover explicit-pattern
findings only; reader-wide registry discovery remains pending.
`ScalarDuplicate::apply_record_ambiguity` explicitly composes a proved scalar
finding into prior record facets: force Ambiguous, preserve completeness/cut.
`record_evidence_with_scalar_duplicates` supplies a fresh cardinality-gated scan;
one proved group is enough and no finding returns prior exactly unchanged. It
never infers NonAmbiguous/Complete. The host MUST bind proof/metadata/facets to
the same record/document/revision; this is finding accumulation, not a record-ID
authenticator, R0 consistency/assembly classifier or governing selection. Strict
qualified presence/absence then blocks; labelled INT-031 acceptance still never
cures cuts/incomplete/unavailable text. Original errors and all groups remain
available. No digest exception, positive F1/stamping, source or ledger mutation.

READ-029 markers cover explicit-pattern collections only, not reader-wide
registry discovery. The sequential name-vocabulary plan is
`docs/research/2026-11-29-reviewed-name-registry-plan.md`; it does not activate
source rows, value rules or unknown/private grammar. Its source-producing
slice uses owner-approved PDF A (2026-11-29): CI-only pinned Poppler pdftotext,
no project dependency. The registry plan records the verbatim direction and
conditions; actual extraction/hashes, version refusal and human rendered-cell
comparison remain implementation/readiness evidence, not waived by approval.
Registry source slice 1 adds a CI-only pinned extractor and source-only G/P D/F
artifacts under `registry/source/`; it is not runtime registry activation.
Never hand-patch generated rows. Human rendered-cell comparison remains pending;
source-to-Rust generation and name-readiness gates follow separately.
Latest owner direction (2026-11-29): ONE all-tables comparison document;
per-batch/per-table sheet granularity is SUPERSEDED. Its implementation/storage
plan is owner-approved (build it; doc B, 2026-11-29): preserve the measured
27.6 MB HTML directly in Git, with no further compression required. ADR-0040
supersedes the former 25 MB stop for this document. Preserve the
document/reproducible inputs and committed exported owner review with hashes,
support progress across sittings, and retain a fixed CI artifact link. All
rows remain inactive until the recorded owner review; AI/CI do not replace it.
The registry plan preserves both relays and the continuing readiness gates.
Owner confirmation relayed 2026-11-30: '27.7 OK' confirms the corrected
27,744,141-byte single document (#157). The owner now reviews all 733 cards.
Rows remain inactive until the exported review with hashes is recorded; old
716-card checkpoints cannot be imported under the corrected hashes.


`NameMatch::noncanonical_findings()` borrows every occurrence/segment index
spelling-information notice in source order; cross-item collision grouping
and document-wide discovery remain separate.
The token offers an explicit located spelling-information notice and checked
optional u64 conversion; its equality/hash remain canonical-string based.
`write_to` replays source through a supplied writer
without flushing/normalizing. Literal `framed_regions()` supplies raw delimiter/component spans only;
`framing_findings()` supplies located malformed-region/empty-name findings,
merged empty/layout-run information notices and silent EOF layout.
`character_findings()` supplies per-name internal-omission and per-field NUL
information notices with every exact source run. The SP-as-printable reading
has coordinator acceptance (2026-11-28; not an owner sign-off), recorded in
`docs/research/2026-11-28-printable-space-acceptance.md`. `non_ascii_findings()`
locates raw high-byte runs outside a recognized leading-marker prefix.
Raw document/item/projection and scanner/finding Debug implementations now
show fixed scalar/count/span metadata, not source bytes or region/pending arrays.
This is Rust diagnostic formatting, not a schema, labelled raw display request
or CLI truncation rule; raw access/replay and explicit decoding remain unchanged.
`raw_decimal_token` supplies only INT-055's explicitly selected raw 1–10-digit
lexical kernel, canonical borrowed suffix, u64 conversion and warning span.
It does not dispatch registry representations or decide field states: None is
not Missing/Invalid/unavailable, and accepted syntax is not field validity.
`inspect_raw_decimal` adds typed no-token evidence: all present category flags,
first representative/prefix spans and raw ASCII digit count. It scans the full
selected span without allocating; legacy long-span rejection stays fast.
Leading SP never hides other defects; reasons remain facts, not field states.
`RawDecimalRead::classify_syntax` moves existing evidence into local syntax
Digits/Unavailable/Invalid outcomes: only a leading-SP-only defect is unavailable;
any independently proved failure is Invalid, retaining every category. No
rescan/allocation/ledger mutation occurs. This is not effective-field five-state
resolution; dispatch/enum/default/condition/record composition stays separate.
`DecimalRange` checks caller-bound order; `RawDecimalToken::check_range` borrows
an accepted token and compares canonical u64 against inclusive bounds, retaining
raw/warning access on failure. Within is not Explicit or numeric enum membership;
correct reviewed field bounds/basis are still the caller's responsibility.
`RawDecimalToken::check_membership` borrows an explicit nonempty u64 code set,
requiring NumericEnumerationCode and comparing canonical values exactly. Sparse
holes stay NotMember; order/repetition do not select meanings. Raw/warnings stay
available. Correct reviewed set/basis, field resolution and report output remain
separate; empty sets/non-enum tags are typed request errors, not data findings.
`read_decimal_local` now composes raw inspection, syntax precedence and exactly
one caller-selected range/code constraint. It retains tokens/warnings on range
or membership Invalid, and reason evidence on syntax Invalid/unavailable.
`DecimalLocalRule` validates code-set nonemptiness and selects representation
from explicit metadata, never value bytes. Accepted is a local check, not
Explicit; reviewed basis/dispatch, scalar cardinality, defaults/conditions and
record authorization remain separate. No code-set reference escapes in results.
No built-in source row activates; non-decimal/unknown metadata must not enter
this path. INT-055 intensive coverage and field/record qualification remain pending.
`diagnostic_literal_compatibility` supplies INT-042's allocation-free one-component
kernel over already projected diagnostic bytes: whole literal, readable order,
ASCII case folding, high-byte runs as zero-or-more unknown bytes, explicit EOF
remainder. It refuses controls/invalid targets and returns relevance only, never
presence or a key. Whole-document marker/projection, related-family discovery,
readable-parent guards and unknown separator alignment stay with the future
scoped caller; do not infer them from this result. No L3 marker is claimed.
`RawItem::diagnostic_code_name_projection` now borrows actual framed name bytes
through a distinct DiagnosticNameProjection, after the whole-document marker
guard (including raw-only regions). Controls are omitted and whole-name edge SP
trimmed, with high bytes and absolute offsets retained for diagnostics. It never
fabricates an EOF/missing-colon name or creates a semantic projection/key; the
existing high-byte refusal remains. `component_literal_compatibility` now selects
a checked raw range inside that name and feeds a borrowed control-filtered iterator to the shared literal kernel,
without re-trimming component SP or collecting projected bytes. End mode and
component selection are caller-established; related-family/scope and unknown
separator alignment remain separate. Outside-name requests are typed errors.
`RawItem::diagnostic_eof_name` now exposes substantive actual raw EOF suffixes
separately from framed fields: full raw span/bytes, located diagnostic name prefix,
first actual colon (if any), and Complete-name versus EofSuffix-name mode. Colon
closes only the diagnostic name, never the raw item or record. Layout-only tails
stay silent; marker guard runs before None cases. No field/value/key or presence
is fabricated. EOF views can pass their actual name-end mode to the same
component matcher;
related-family/parent alignment, scoped presence and assembly/record authority
stay separate. Supplied text EOF is not session finality.
`diagnostic_parent_compatibility` compares caller-aligned optional readable
IndexToken parent facts with one requested tuple. Unknown positions constrain
nothing; any readable canonical contradiction excludes the scope, with the first
position retained. Array arity mismatch is a typed request error, not a guessed
alignment. Compatible is not bound/complete/pass, including all-unknown facts.
Literal-family checks, same-record evidence, wrong-arity source mapping and scoped
presence/counters remain separate. Counter families still need exact literals;
INT-042's damaged-literal matching does not create counter membership.
The diagnostic source-alignment sequence is recorded in
`docs/research/2026-11-29-diagnostic-source-alignment-plan.md`: exact ASCII shape
probe, aligned source slots, budgeted retention/parent guard, unassigned damage
proofs, then scoped presence. A bad parent never shifts a later governed index
into its slot. The plan adds no owner choice or activation gate.
Source-alignment slice 1 now supplies `RawItem::probe_ascii_name_shape` over
actual framed names and explicit reviewed NamePattern metadata. It reports
raw/name spans plus NoFramedName, interim NeedsDamageAnalysis, LiteralMismatch,
WrongShape or ExactShape. LiteralMismatch includes unequal complete ASCII path
lengths; WrongShape is only bad occurrence/index-slot arity in the exact literal
family. ASCII slot content is not validated: bad/empty slots
can have exact delimiter arity without a key. High-byte analysis precedes any
literal/group exclusion, with no scoped verdict; later proved prefix exclusions
must still apply. EOF evidence stays separate. Parents, membership
and presence remain unassigned. The probe allocates nothing and never loops or
allocates up to a declared arity/index value; no registry row activates.
Source-alignment slice 2 adds `RawItem::aligned_ascii_indices`: a fresh exact
ASCII shape proof exposes a borrowed iterator of occurrence/path index slots.
Empty/bad slots remain explicit Unusable positions, never removed or shifted;
readable slots use INT-038 canonical tokens without range approval. Wrong shape,
high-byte damage and raw-only EOF stay Unaligned with the probe evidence.
Raw token spans keep controls inside the whole-name window, and whole-name edge
layout stays in the original raw name. Position labels do not assign parent roles.
No allocation, managed collection, usable full key or scoped verdict is added;
retention, prefix proofs and presence/counters remain later slices.
Source-alignment slice 3 adds `TmatsDocument::admit_ascii_indices` for ONE
explicit physical ordinal: count actual slots, reserve inline/slot capacity,
privately build with no excess-count growth, and reconcile actual capacity.
Retained evidence borrows the document (not the pattern), preserves RawItem and
ordinal, and keeps unusable positions. There is no nested token heap/source copy.
The parent guard takes caller-reviewed syntactic positions and query identities;
all selected positions must exist before comparing canonical facts. Unknown
values impose no restriction, missing positions are request errors, and no roles
or record association are inferred. Drop does not refund; explicit relief/retry
and one shared ledger remain required. Whole-reader collection, wrong-arity
prefix proofs and scoped membership/presence remain separate.
Alignment slice 4a adds only a borrowed occurrence-prefix proof, not the full
unassigned-evidence layer. `diagnostic_occurrence_prefix` uses a framed name or
actual raw-only EOF diagnostic name. A matching ASCII group, one '-', and a clean
INT-038 token closed by an actual '\' BEFORE header damage proves that occurrence;
later suffix damage/wrong arity cannot erase it. Readable group/occurrence
contradictions exclude those scopes before later analysis. Missing delimiter,
header high bytes or wrong header arity prove no canonical occurrence. Returned
NoContradiction is NOT final compatible/cannot-evaluate/absence/presence or exact
family relevance. EOF remains raw-only; INT-040 counter relevance still requires
its separate exact-literal gate. No allocation/new owned retention is added;
per-path proofs and managed unassigned rule-level retention remain slice-4 work.
Alignment slice 4b adds `diagnostic_parent_prefix`: only exact completed header/
path components in an uninterrupted proven prefix supply canonical facts. Stop
at a wrong literal/arity, high byte or unclosed component; never resynchronise a
later suffix. Actual '\' closes a component; Complete diagnostic name end can
close only the declared final part, while EOF without a colon cannot. Earlier
facts still exclude contradictory parent scopes first. All parent selections
must be declared by caller-reviewed metadata; valid but unproved source slots
are unknown. NoContradiction remains NOT a scoped/family/coverage verdict.
`admit_diagnostic_name` separately retains one RawItem/physical ordinal under an
exact fixed-inline charge, with no pattern/heap/source copy. Drop does not refund,
release/retry are explicit and backing is separately charged to the same ledger.
Retaining raw evidence never establishes rule relevance: use fresh counter shape
or presence diagnostics separately. Full damaged-literal family compatibility,
partial-component/separator-hiding proofs and aggregate rule discovery remain
slice-4 work before scoped presence. #157/registry gates remain held.
Alignment slice 4c adds `diagnostic_family_constraint`, a further NEGATIVE
constraint only: readable group/literal contradictions and impossible actual
path counts exclude. Literal alignment stops at the first high byte, even in an
index/header; do not feed guessed component splits to the wildcard kernel. Actual
separators cannot be erased; too few paths exclude only for Complete ASCII names,
not open EOF or names with hidden paths. Open EOF may lack a literal remainder.
NoContradiction is NOT full family compatibility/cannot-evaluate/coverage/presence.
Known parent exclusions still decide before unfinished analysis. Queries allocate
nothing, store no pattern and do not change managed owner/source charges. Full
separator-hiding/partial-component analysis and aggregate rule discovery remain
pending before scoped presence. Parent request validation (after the encoding
guard) precedes all data/no-name results, pinned for BROKEN;/empty/layout/padding.
Slice 5a adds `RawItem::diagnostic_presence_evidence` for ONE item and a fully
bound reviewed pattern/key. A framed exact canonical identity is Exact regardless
of values/duplicates; aligned ASCII unusable slots without readable contradiction
are CompatibleIndexDamage. Otherwise proven family/prefix exclusions decide
before readiness. A restricted completion witness matches literals with only
alphanumeric expansion and all readable indices equal to the query, confirming
compatible damage without inventing a unique split or key. Failed witnesses stay
AnalysisRequired, never absence/incompatibility/automatic cannot-evaluate. EOF
stays raw-only; NoDiagnosticName is not coverage. No allocation/ledger mutation
or pattern/capture copy; existing query/source/control need aggregate accounting.
The slice-5b document reducer below preserves exact presence over extra damage,
while zero matches require sufficient coverage/analysis. No per-item result alone proves absence,
chooses a scalar/default or authorizes governing/record use. Full alternate-split
and partial-component analysis, registry/qualification and #157 gates stay held.
Slice 5b adds `TmatsDocument::diagnostic_presence`, a borrowed full-key query with
fresh exhaustive items() and complete summary() scans. Marker/request checks
precede even empty results. Every original ordinal/raw item/evidence/error remains
available; duplicates/values/findings are not filtered. Status precedence is any
Exact -> Present; else confirmed compatible damage -> CannotEvaluate; else
unfinished/unframed substantive data -> AnalysisRequired; otherwise Absent for
this supplied available text/key scope. Only proved SP/00-1F/7F layout bodies
(actual semicolon removed) are harmless no-name regions; arbitrary missing-colon
data stays unfinished. Known bool/negation accessors never coerce either unknown
state. Counts are checked, errors withhold partial reports, no public default
summary exists. Query/traversal/reduction allocate nothing or mutate the ledger;
retained control/key/backing still need host accounting. This does not establish
record completeness, linked-scope availability, registry/default/value state or
INT-031 authorization. Full alternate-split/partial-component analysis remains
pending and is observable; #157/human-review/release holds are unchanged.
The composing gate now adds `DiagnosticPresenceQuery::qualified_summary` with
explicit per-call record completeness/ambiguity/cut facts and Strict or labelled
INT-031 ambiguity acceptance. Plain known-bool accessors exist only on the
qualified result: incomplete/unavailable, unaccepted Ambiguous or ANY retained
cut gives CannotEvaluate, including when diagnostic presence was exact. Complete
and non-Ambiguous (or explicit labelled ambiguity-only acceptance) are necessary.
Actual empty/padding/terminated-empty-region text and substantive EOF cuts cannot
be promoted by supplied Complete evidence; a terminator never proves continuity,
closure or no leading loss. Qualified results retain diagnostic counts/facts and
requested policy, with a borrowed label only for admitted ambiguity acceptance.
Raw summary bools are now named `diagnostic_known_is_specified` and
`diagnostic_known_is_not_specified`; never treat them as semantic predicates.
Host document/revision/scope and approved basis binding remain required. No
record classifier, governing adoption, scalar resolution or defaults are added;
other semantic parsing and record classification remain unimplemented. The
`check_leading_encoding_marker()` guard returns a located unsupported-prefix
result only, with no decoding or positive semantic qualification. Raw-backed
code-name/text-value projections use it before control omission and retain
original offsets; numeric parsing, rendering and semantic field/record
qualification remain separate. Both libraries and
the binary crate root forbid unsafe code.
W2 prototype removal is complete. W3 has a reusable help/version runner
and thin main only; no TMATS command or semantic API is implemented.

The two crates are released **in lockstep**: the library `irig106-tmats` and the focused CLI
`irig106-tmats-cli` (binary `tmats`, the Rust successor to irig106.org's
`idmptmat`). One version, one tag, one changelog; the CLI pins the library
with `=X.Y.Z`. Never bump one crate's version without the other. The complete
ecosystem CLI is `irig106-cli`, a separate repository. See
`docs/RELEASING.md`. The root manifest is virtual; source/test roots are
`crates/irig106-tmats/{src,tests}` and `apps/irig106-tmats-cli/{src,tests}`.

## Common Commands

```bash
cargo build --workspace
cargo test --workspace --all-features        # library + CLI, every feature
cargo test -p irig106-tmats-cli              # scaffold + lockstep guard
cargo test --workspace --no-default-features --features std # supported explicit std
cargo run -p irig106-tmats-cli -- --version  # run `tmats`
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
cargo +1.85 check --workspace --all-features # MSRV floor
cargo publish --workspace --dry-run          # package both crates, library first

python scripts/build-trace-matrix.py         # regenerate docs/TRACE-MATRIX.md
python scripts/build-trace-matrix.py --check # fail if it has drifted (CI)
```

Archive reproduction uses Python 3.12+ and current stable Cargo for
`cargo package --workspace --no-verify` / the paired publish dry run. The
Rust 1.85 MSRV is for compiling the crates, not workspace packaging; the
reviewed archive flow works on Cargo 1.99 and is not supported on Cargo 1.85.

Requirements live in `docs/L1-REQ.md`, `docs/L2-REQ.md`, `docs/L3-REQ.md`;
regenerate the matrix after changing them or any test marker (CI runs
`--check`).

## Architecture

Proposed in `docs/ARCHITECTURE.md` (with diagrams in `docs/diagrams/`); being
refined during the design phase. The decisions already taken, which the
architecture must honour:

- **Lossless by default.** The ordered list of attributes as read is the single
  source of truth. Typed accessors are views over it. Parse followed by
  serialize reproduces the input unless the caller asks for normalization.
- **Registry-driven.** Chapter 9 attribute definitions live in one data-driven
  registry, generated into a checked-in source file by a script (no
  `build.rs`). Every entry holds the source text as printed, with its
  citation, and a reviewed, executable interpretation; each interpretation
  records its draft author, one human sign-off by the owner, and an
  independent AI reviewer as a second, non-human check (owner decision,
  2026-11-21; ADR-0033 supersedes ADR-0022's two-human rule). Agents draft
  interpretations with citations; the owner signs them. Source changes
  require re-review. Validation runs four passes over effective values and never
  inserts defaults into the document (ADR-0023).
- **Extensible.** Users can layer their own attribute definitions and
  overrides on the built-in registry, adjust validation severity, and add
  rules. The standard's own extension groups — V (vendor, §9.5.13) and X
  (extensions linked to existing attributes, §9.5.14) — are first-class.
- **Derived parameters are described, not evaluated.** Appendix 9-E
  expressions are parsed with Table E-6 precedence (not C's), validated, and
  exposed with their dependencies and triggers; `irig106-decode` evaluates
  them (ADR-0024). The only evaluator here lives in the tests.
- **A setup record is not a packet.** One setup record may span several
  consecutive packets; the library's assembler joins fragments (with their
  provenance) into complete records, and only complete records are parsed or
  checksummed (ADR-0025). ADR-0036 supersedes the temporary CLI reader:
  core owns packet finding/trust/checksums; tmats consumes header-only PacketFacts
  (irig106-types), core PacketInfo trust/integrity sideband alongside it, and
  borrowed non-contiguous DATA spans for the current packet. Owner setup copy A
  amends retention: copy only setup text into managed ownership and retain no
  core blocks beyond that packet; other data payloads remain zero-copy. Data-checksum evidence is passed through as-is (NotChecked
  until core provides it); no local implementation is permitted.
- **No silent repair.** Validation may *suggest* edits; only an explicit call
  applies them.
- **Two edition declarations, one labelled basis.** `G\106` (the edition that
  generated the TMATS) and the setup record's RCCVER (what the recorded data
  complies with) are kept apart and never turned into a conflict; every
  validation report names the edition applied and its basis (override,
  declared, or fallback), and a compatibility check is never called
  validation (ADR-0028).
- **Shared types come from `irig106-types`** (`Irig106Version`, Chapter 10 data
  type codes, the setup-record CSDW layout). Do not redefine them here.

## Reference docs

- `docs/RELEASE-0.1.md` — full 0.1 release scope plus the bounded time view
  required before irig106-time 0.8.0; API review, uncertainty and owner gates.
- `docs/ROADMAP.md` — forward-looking plan, decisions to record, planned
  releases, and deferred features (XML, WASM, `no_std`, rich diagnostics).
  Completed work is not tracked there.
- `docs/USE-CASES.md` — actors, library boundary, and use cases (design draft).
- `docs/TEST-DATA.md` — real sample recordings and test oracles (local use
  only; CI uses synthesized fixtures and fuzzing), and the defects found in
  `idmptmat` / `irig106lib`, each guarded by a named regression test.
- `docs/CLI.md` — the `tmats` command design (draft); the CLI crate is a
  scaffold until it is reviewed.
- `CHANGELOG.md` — one changelog for both crates.
- `docs/RELEASING.md` — lockstep versioning, crates.io publishing (trusted
  publishing), release binaries, yanking.
- `docs/ARCHITECTURE.md` — the architecture proposal and its diagrams
  (`docs/diagrams/`), design draft.
- `docs/research/` — dated, word-for-word records of the reviews and
  discussions behind the design. Write important decisions and findings
  there and into the governing docs; never leave them only in chat or in an
  assistant's memory.
- `docs/PROJECT_STRUCTURE.md` — what every file and directory is for. Keep it
  current in the same commit that adds, moves, or removes a file.
- `docs/adr/` — architecture decision records (MADR format); read the
  index (`docs/adr/README.md`) before changing anything they cover, and
  supersede a record with a new one rather than editing it.
- `docs/L1-REQ.md`, `docs/L2-REQ.md`, `docs/L3-REQ.md` — requirements (L1
  drafted; L2/L3 foundations through completeness-contract batches drafted, other areas pending); `docs/TRACE-MATRIX.md` — generated live
  status, never edited by hand.
- `docs/INTERPRETATIONS.md` — the interpretation register (ADR-0027).
- `docs/TMATS-IN-CHAPTER-10.md` — what the library is for and what it gives
  the rest of Chapter 10 processing (`irig106-core`, `irig106-decode`, and
  the other consumers); written a section at a time.
- The RCC 106 standards themselves are mirrored, with their original URLs and
  checksums, in the `TelemetryWorks/rcc-106-standards` repository. Chapter 9
  is the governing document for this crate; the RCC 124 TMATS Handbook is the
  companion guide.

Documents from the prototype (`docs/REQUIREMENTS.md`,
`docs/API_GUIDE.md`, `docs/FOR_IRIG106_DOCS_REPO.md`) describe the prototype,
not the redesign. They are replaced during the design phase; do not treat them
as specifications.

The private [generic receipt transaction](docs/research/2026-12-01-generic-core-receipt-transaction.md)
now couples supplied `()` and closed core payloads in the same reserve/build/
validate/actual-capacity commit. Core text binds original DATA slices/pieces and
raw prefix, and pending PacketInfo stays source-bound until commit. Supplied
layout is unchanged; three enlarged fixed witnesses are prepaid. External input
lists remain separately charged, so this is not E3's atomic preparation path.
Host policy follows [provenance C](docs/adr/0041-bounded-host-provenance-summaries.md).
First public B1c/E3 exposure requires the committed integration-crate counting
allocator without weakening unsafe policy.

The approved [atomic private core-input preparation contract](docs/research/2026-12-01-atomic-core-input-preparation-contract.md)
has [E3a shared staging](docs/research/2026-12-01-private-text-transaction-staging.md)
and [E3b original-core input construction](docs/research/2026-12-01-atomic-core-input-implementation.md).
The private core operation counts source spans/pieces, reserves the complete
temporary/retained peak, builds inputs under that token, validates through E3a,
checks actual capacity while inputs live, drops them and commits retained bytes
once. Original header/prefix/range association is strict; observation format,
version and scope remain supplied/unqualified. The private [host provenance C summary](docs/research/2026-12-01-host-provenance-summary.md)
adds a closed host mode with fixed counters and receipt-associated views of the
three full witnesses. Pre-start counts move only on first successful text;
current receipt counts update without allocation until another text commit.
Possible-loss counters stay separate, original event/evidence handoff is
unchanged, and no lossless history is built. Existing supplied/core modes keep
zero-sized summary state and their previous layouts. No real projection/record
producer or public candidate API is added. The HARD first-public integration
allocator counter and whole-host Q9 verification remain required.

The next [concrete public core candidate surface](docs/research/2026-12-01-public-core-setup-candidate-contract.md)
was approved as #240 at 1b88221f and merged 32ee1baa. The
[implementation](docs/research/2026-12-01-public-core-setup-candidate-implementation.md)
is first public B1c/E3 candidate exposure and includes the committed tests/-crate
counting allocator, source construction and observation building measured, with
no library safety-policy change. CoreSetupCandidate keeps the generic engine
private; new class/error enums are non-exhaustive and fallible mutators use try_.
Public PacketInfo means a core-pin change is a tmats API change. Candidate
storage does not qualify supplied scope or construct records; whole-host Q9,
real projections, record/rule production and release acceptance remain separate.

#241 was independently APPROVED at b8c2ad6e and merged 4f909473; exact-head
CI (including macOS) and CodeQL passed. The committed first-public candidate
allocator gate is met; whole-host Q9 and record/rule qualification remain open.
Next review the [record-producer construction contract](docs/research/2026-12-01-record-producer-construction-contract.md):
actual source/profile projections, guarded phase/closure evidence, immutable
revision/framing and versioned assessments. No caller status/scope flag replaces
these producers. Registry activation still waits on the owner's review export;
unknown field cardinality cannot be promoted to NonAmbiguous in the meantime.

#242's record construction order was APPROVED at 332af275 and merged 6d152731.
The next [R1a raw source observation](docs/research/2026-12-01-source-bound-setup-observation.md)
is private: actual header/offset, original four-byte prefix and exact text span,
with format/RCCVER unavailable until R1b's supported-layout binding review.
Core EditionPolicy is size policy, not that layout proof. No new phase/EOF,
record eligibility, public API or registry activation follows from the raw view.

#243 R1a was APPROVED at d8837a2e and merged 5ddd8424. Review the concrete
[R1b layout-binding contract](docs/research/2026-12-01-setup-layout-binding-contract.md)
before field decoding. Exact supported layout is an explicit provenance-bearing
interpretation context, never inferred from core size policy or a version byte.
Preserve NotDefined versus false/zero and retain source/context binding; raw
field values are not join, phase, rules-basis or record eligibility authority.

#244 R1b binding design was APPROVED at 4582adc3 and merged b0171605.
The [private implementation](docs/research/2026-12-01-bound-setup-layout-fields.md)
uses 14 exact sourced descriptors, borrowed explicit premises and separate
source/context-bound raw fields. NotDefined is never false/zero; version meaning,
join inputs and actual phase/record producers remain separate. No public context
API, stronger authentication, registry activation or whole-host Q9 claim.

#245 was APPROVED at b56d2dab and merged b6c3dcc0. Next review the concrete
[R2 traversal/phase/closure contract](docs/research/2026-12-01-phase-closure-evidence-contract.md):
actual reader results and terminal causes, representation/marker composition,
prepaid phase storage and producer coupling. Fused None cannot replace a prior
terminal cause; raw layout fields cannot become trusted marker/join facts by
conversion. No classification/public API is added by this contract; registry
activation and whole-host Q9 remain separate gates.

#246 R2's construction contract was APPROVED at df31db44 and merged 1cf8f25f.
The next [R2a private traversal ingress](docs/research/2026-12-01-traversal-ingress.md)
projects actual core results, checked packet ordinals and bounded terminal causes,
requiring explicit positioned-refusal retry. It performs no I/O and cannot
authenticate a host's call sequence. No closure classification/source-end
consumption is enabled until the real connector review. R2b carries channel-use
conformance separately; R5 carries the reviewed sealed-text G\SHA exception.

#247 R2a was APPROVED at 4848fd2d and merged 7cd63fe0 (CI 12/12 including
macOS, CodeQL 3/3). Next review the concrete
[R2b representation/marker guard contract](docs/research/2026-12-01-representation-marker-guard-contract.md):
source-bound literal join operands, exact-edition time-type/body citations,
core-selected checksum qualifications and separate channel-use findings.
No raw reserved version becomes a known edition, undefined FRMT is not false,
and no guard view alone grants trusted closure. Source/prefix consumption,
phase storage, public surface and whole-host acceptance remain separate.

#248 R2b was APPROVED at 639e2fc4 and merged 612c6bc3. The next
[private producers](docs/research/2026-12-01-record-input-guard-producers.md)
retain source/context-bound literal join operands and individual time-profile,
revision/geometry, checksum, clock and channel-use readings. No raw version
fallback or unknown-to-success upgrade. Unsupported profile/revision/shape is
separate from failed/unavailable checksums. No public surface, phase mutation,
composite trusted flag, registry activation or whole-host-Q9 claim follows.

#249 R2b was APPROVED at 4e4db262 and merged 6917924e. The next
[R2c phase-trust contract](docs/research/2026-12-01-phase-trust-composition-contract.md)
separates signed local marker/phase rules from pending size-admission and
CSDW-integrity scope questions for the coordinator under ADR-0033. No option
is selected; docs approval is not owner sign-off. Trust-consuming transitions
and the final phase witness inventory wait on that resolution and storage
review. Raw bytes/joining, classification and governance remain separate.

#250's R2c docs were APPROVED at 1a8d0752 and merged ae966b94; #251's
ExactEof gloss was APPROVED at 7d4fbfad and merged add92e46. Owner Q1/Q2 are
still pending. Do not implement their consuming transitions or final witness
inventory. Independent work: review the
[R3 immutable-byte/framing contract](docs/research/2026-12-01-immutable-byte-revision-framing-contract.md)
for borrowed owner identity, flat coordinates, prospective append framing and
full enclosing charges. No seal/Complete/caller ID or arbitrary candidate
adoption supplies a record. R3c activation still needs the actual producer.

#252 R3 storage was APPROVED at c8c1e84d and merged e8be1a37. The next
[R3a enclosing frame admission](docs/research/2026-12-01-enclosing-frame-admission.md)
keeps the public borrowed frame API unchanged while charging complete private
Output controls, checking transient capacity and committing only retained
additions after source validation. Mandatory success ledger: B − R + retained
additions, with no dropped-temporary residue. No record/source adoption,
trust transitions or final phase witness inventory; Q1/Q2 still await owner.

#253 R3a was APPROVED at a3998ab8 and merged afa2ed89. Next review the
[R3b prospective-append source/transaction contract](docs/research/2026-12-01-prospective-frame-append-contract.md)
before new source/framing-mode integration. It specifies borrowed preflight
versus private-copy build views, shared A2 scanning and full replacement peaks
without changing current modes. F1 keeps one full validation in immutable-source
prepare and a receiver-pointer check at commit; the error-order fixture pins it.
No new append mode, actual hand-off, trust decision or witness inventory yet.

## Conventions worth preserving

- **The standard is the authority, and every claim cites it.** A code name,
  keyword set, range, or rule enters the registry, a requirement, or a test
  only with a citation (edition, section or table, and row). If you cannot
  cite it, do not encode it. The prototype's worst bugs were plausible code
  meanings written from memory.
- **Tests assert the standard, not the implementation.** A test that derives
  its expected value from the same code path it checks proves nothing (the
  prototype's counter property test could not fail). Prefer spec-sourced
  fixtures, round-trip multiset checks, and never-panic properties.
- **Never drop input.** Unknown, vendor, extension, duplicate, and malformed
  attributes are preserved and reported, not discarded. Lenient parsing
  recovers per attribute; it never returns an empty document in place of
  diagnostics.
- **TMATS is not case sensitive, and attribute order is free** (Chapter 9
  §9.4.2): code names, keywords, and link values compare with ASCII case
  folding. Blanks inside values are intentional. Semicolons never appear in a
  data item.
- **Links never pick a winner.** A link resolves, is unresolved, or is
  ambiguous with every candidate listed; keys are unique per attribute, so
  equal `P-d\DLN` and `D-x\DLN` values are the link, not a conflict
  (ADR-0026).
- **Suspect findings stay visible.** A finding the owner holds in doubt is
  listed in the ROADMAP's "Suspect findings to confirm against real data"
  until real recordings settle it; do not drop the mark without that check.
- **Reference tools are not authorities.** `idmptmat` and `irig106lib` are
  useful oracles with known defects; every defect found in them gets a named
  regression test here (`docs/TEST-DATA.md`), and a disagreement is settled by
  the standard.
- **The CLI hand-rolls its argument parsing** (owner decision, as in
  `mie-decoder`). Do not add `clap` or any other argument-parsing crate;
  keep the parser table-driven and test every flag and usage error.
- **The roadmap is forward-looking only** and never mints requirement IDs or
  records counts.
- **Requirement markers on tests** use a `/// Requirements: L2-XXX-NNN, ...`
  doc comment directly above the `#[test]` item, which the trace-matrix script
  collects. A test that pins an interpretation also carries
  `/// Interpretations: INT-NNN`.
- **Record every interpretation.** Where the standard is inconsistent,
  incomplete, or silent, add an entry to `docs/INTERPRETATIONS.md` (sources
  quoted verbatim, behaviour, reason, test) before relying on it; never
  assume the Chapter 9 tables are complete (ADR-0027). Every entry requires
  intensive testing and deep analysis during development — a written
  analysis in `docs/research/` and tests beyond the focused one, as the
  register's conventions define — before its code is written.
- **Keep `docs/PROJECT_STRUCTURE.md` current** in the same commit as any
  structural change.

## Git conventions

Do **not** add `Co-Authored-By: Claude ...` trailers to commit messages on this repo, even if the harness's default instructions suggest it. Commit messages are the human-authored record of intent; tool attribution belongs in tool logs, not history. This overrides the default trailer behavior.

Commit subjects follow the Conventional Commits style used across the
TelemetryWorks crates: `type(scope): summary` (`feat`, `fix`, `docs`, `test`,
`refactor`, `chore`, `ci`), with `!` after the type for a breaking change.

#254 APPROVED a79c256b, merged 1cfbf732. D1 is a HARD public-reachability gate:
review [bounded suffix continuation](docs/research/2026-12-01-bounded-suffix-framing-contract.md)
and then its actual WHOLE framed-append implementation and adversarial
work-counter tests, including pair/receipt/map slot growth and moves. Neither
whole-text rescans, suffix replay on every append, nor full prefix frame-Vec
copies meet the required per-append bound. The
cfg(test) model is design evidence only, not production/gate acceptance.
N3 pins equal-content foreign-source rejection before capacity reconciliation.
Q1/Q2 and trust-consuming transitions remain gated.

D1 also requires repairing existing public try_adopt/mapped exact-growth paths
before 0.1. The [release checklist](docs/RELEASE-0.1.md#delivery-and-release-gates)
requires checked geometric growth for those flat stores, charged actual slack,
actual move-counter bounds and no near-limit exact fallback. New framed mode
still needs paged per-append bounds. One D1, no D2; no repair is implemented yet.

#255 merged 06394651. The [public growth repair](docs/research/2026-12-01-public-setup-growth-repair.md) implements checked geometric flat-store growth first; actual old-header moves are counted, slack stays charged, and near-limit refusal has no exact fallback. Strict paged framing and its whole-append counter gate remain pending.

#255 merged 06394651. The [concrete paged-slot staging substrate](docs/research/2026-12-01-paged-slot-staging.md) supplies the required private ownership/interface review before source-bound framed integration. Store-only work counters do not close whole-append D1.

Owner trust C is recorded in [ADR-0042](docs/adr/0042-phase-trust-c.md). Q1/Q2 policy is resolved; historical pending wording is superseded by that record. Exact-owner-quote and synthetic executable guide are mandatory. Final phase-role inventory/storage/source review still gates trust-consuming transitions.

The [R2c named phase inventory/transaction contract](docs/research/2026-12-01-phase-role-inventory.md) proposes 32 monotone roles, source-bearing receipt/capture links, aggregate setup publication and one-commit multi-owner marker updates. Review that concrete finite storage/source protocol before transition code; no caller trusted flag or sequential partial publication.


[R2c implementation scope](docs/research/2026-12-01-phase-transition-kernel.md): private source-bound first proof and prepaid transitions; no arbitrary candidate adoption, caller trust flag or per-target partial commit. First-public whole-host allocator and framed D1 gates remain open.

The private `mapped::phase` bank stages first evidence against the actual E3b Started/ordinal-zero ready receiver and publishes all marker targets after one commit. Its configured fixed inventory is not the dynamic R2d host; [the record](docs/research/2026-12-01-phase-transition-kernel.md) lists hard allocator, strict-framed-work, source-connector and role-31 gates that remain unclosed.

#260's private R2c kernel was APPROVED at 0f0673e8 and merged 97268a4c.
Next review [R2d delivery/ownership coupling](docs/research/2026-12-01-record-producer-coupling-contract.md):
ingress delivery and producer acceptance have distinct cursors; explicit tmats
retry reuses the same pending delivery. Dynamic routing, aggregate new-owner
admission, follower association and actual host sequencing need their own
source/storage review. No public EOF/trusted token or hidden I/O callback.
Whole-host allocator and strict framed D1 gates remain hard.

#261's R2d coupling contract was APPROVED at 2554d38f and merged ec15b956.
[R2d-a delivery scope](docs/research/2026-12-01-producer-delivery-scope.md)
implements only the private borrowing/retry boundary: no library I/O, public
surface, dynamic routing or host allocator acceptance. No unaccepted delivery
may be silently re-observed or bypassed by another read in the same scope.

#262's private delivery scope was APPROVED at 599e1277 (macOS passed on attempt
3) and merged ab3a48d6. Next review [R2d-b1 owner/index transactions](docs/research/2026-12-01-producer-owner-index-contract.md)
before dynamic storage integration. Its cfg(test) model checks list/order/
rollback logic only, not production paged work or source proof. Physical
retirement is not permission to stop provenance or late-continuity updates;
recipient/lifecycle composition stays a separate integration gate.

#263's owner/index design/model was APPROVED at c267ad5a and merged 85b053fe.
The [active-index production/oracle slice](docs/research/2026-12-01-active-index-production-oracle.md)
implements private paged membership mechanics, with extended N1–N4 oracles.
It has no source/retirement authority. The named pre-text inheritance gate,
owner payload/source coupling and summary/follower recipients must be reviewed
before replacing the configured bank; public allocator and strict D1 stay hard.

Owner [recipient 2](docs/adr/0043-recording-receipt-summary-recipient.md) resolves summary handoff: ONE destination
per admitted producer routing context (coordinator mapping of "per recording"),
switching on every successful text receipt, not seal. Late continuity remains
a separate derived link. Review the [recipient/P/role-31 contract](docs/research/2026-12-03-recipient-integration-contract.md)
before production coupling. Pre-text source inheritance, actual old/new follower
proof, atomic retirement and whole-host allocator/strict D1 stay hard gates.

The [private recipient integration](docs/research/2026-12-03-production-recipient-context.md) applies ADR-0043
to the admitted configured bank, using a closed no-broadcast mode, one pending
summary, actual E3b destination handoff and separate first-readable recent-seal
resolution. Only a joined comparison plus an actual new ready installs role 31.
Dynamic paged-owner/P activation and archive exclusion remain the next source/
storage gate, not acceptance supplied by the fixed bank. No public exposure;
whole-host allocator and strict framed D1 stay hard.

#267 was APPROVED at 5f6de962 and merged 1c146ceb. Before new dynamic owner
publication, review the [concrete activation transaction](docs/research/2026-12-03-dynamic-owner-activation-contract.md):
shared E3b prepare-under-token, stable borrowed incoming slot, fully prepaid
operation controls, owner/index page staging and P/recipient/late-source atomicity.
A text commit followed by page admission or a movable self-referential ready
is forbidden. This contract adds no implementation/public host; source factories,
uncertain-membership retention, archive exclusion, strict D1 and allocator gates
remain explicitly separate.

#268 merged 7a1b3371. [R2d-c1 shared text preparation](docs/research/2026-12-03-activation-text-preparation.md)
factors E3b under an existing aggregate reservation, keeps a borrowed incoming
receiver stable and exposes private page/index header-composition terms.
Dynamic source/P/routing/recipient activation is not enabled by this refactor.
Numeric P/Q/routing inventories (N1) remain mandatory before that integration;
an unavailable private seed permits explicit scope abandonment only (N2).

#269 merged 6d97badc. [Private dynamic activation](docs/research/2026-12-03-dynamic-owner-activation.md)
implements source-derived NEW-run admission under one text/page/P/recipient
commit, with P=1 (32 sources), Q<=A (one recent relation per live owner), paged
fanout 16 and complete prepaid operation controls. No retirement is enabled;
all owners remain bounded live obligations. Existing-run append/unavailable
membership retain the pending delivery; abandonment cannot reset its ingress
through a fresh scope. Public API, whole-host allocator and strict framed D1
remain hard gates; #241 is untouched.

#270 was APPROVED at e74b269b and merged 6a722370. Next review the
[concrete strict framed integration contract](docs/research/2026-12-03-strict-framed-append-integration-contract.md):
shared sealed storage/source ports, fixed-frontier multi-frame batch staging,
disjoint current-owner/rest loans and whole-transaction D1 evidence. Keep #241's
flat public items unchanged. Retirement needs its own recipient/routing review
and actual slot-reuse re-pin; first public host API exposure and the tests/-crate
whole-host allocator gate MUST land together. Docs/model approval is not D1.

#271 merged b22c749f. [Strict D1 substrate slice](docs/research/2026-12-03-paged-batch-and-split.md)
implements private multi-page Copy-metadata staging and safe target/rest slice
loans, with actual-module compile-fail borrow tests BEFORE transaction reliance
(N1) and pinned native/i686 fixed frontier costs (N2). No current producer or
public candidate path changes. Next factor the shared continuation/storage ports
and integrate actual strict Joined append with WHOLE-path counters. Substrate
bounds do not close D1; retirement/reuse and the public-host allocator stay gated.

#272 merged 43286bf0. The [next D1 slice](docs/research/2026-12-03-incoming-frame-continuation.md)
factors one checked byte transition and integrates incoming-only cached framing
with actual new page staging and the shared pair/source validator. It keeps the
flat/public layouts unchanged. This clean component boundary has no strict pair/
receipt store or producer caller yet. Next factor shared E3b ports, integrate
paged pairs/receipts, then ActiveIndex/ADR-0043 and WHOLE-path counters/mutants.
No component bound closes D1 or authorises retirement/public host exposure.

The [private strict paged producer](docs/research/2026-12-03-strict-paged-producer.md) now composes original pairs/maps,
paged receipts/frames, ActiveIndex and the shared ADR-0043/phase reducers.
Its per-append byte/radix/phase bounds and successful tiny/empty floods are
submitted for D1 review; retirement/reuse and public-host allocator acceptance
remain separate hard gates. #241 and #256 public layouts/behaviour are unchanged.

#274 merged 19a24991 after APPROVE at 4c3de03c. Next gate is the
[private strict retirement contract](docs/research/2026-12-03-strict-paged-retirement-contract.md):
accepted in #275 (42ae6ec0), covering source-derived removal, separate pending
Q/S/P/T recipients, post-reuse logical identity, locator and retained charges.
Do not assume Q<=A or refund retained archive/free-slot capacity. Public host
and its same-PR whole-binary allocator gate remain subsequent work.

#275 review refinement: retirement STORAGE may have q>a, but DELIVERY work uses
only q_changed (channel-resolved, first-uncertain or terminal-closed relations).
Unchanged Q is never a traversal allowance. Require the static-4,096-Q / 65,536-
delivery counter gate and the explicitly normalized #274 observation-scope
oracle.
COORDINATOR DERIVATION from ADR-0043, confirmed by the coordinator on
2026-12-03, reported to the owner, NOT owner-approved.
#275 is approved and merged as 42ae6ec0; implementation acceptance remains
open under the reviewed contract.

Private retirement locator/Q prerequisite (2026-12-03):
[component note](docs/research/2026-12-03-retirement-locator-queues.md).
The radix-u16 locator, exclusive checked loans and changed-only intrusive
queue primitives are not called by the producer yet. Their static-Q flood and
layout evidence do not close #275's real-reader retirement/reuse/differential
gates. Review the concrete safe-Rust interface before reliance; #241/#256
and the public-host allocator boundary stay unchanged.

#277 R1 composition: combined deliveries use the private `Queues::transaction`
builder/ready, borrowing locator/queues/store ONCE for change -> optional install
-> ascending arms under ONE commit. Single-operation wrappers are cfg(test)-only; production cannot sequence
them with fallible validation after commit. Arm scratch is inline and
cleared on error/abort/unwind; source/phase integration and complete Owner K
remain open under #275.

### Private producer-backed retirement catalog, first split

The [producer-backed catalog integration](docs/research/2026-12-03-producer-retirement-catalog.md) wires actual source-derived
newest-owner lookup, changed-Q publication and multi-owner seal arms into the
strict producer's one aggregate commit, with a frozen non-retiring real-reader
differential, independent native/i686 inventory and same-Pending refusal/unwind
tests. This is a private split after #277: no membership removal, reused-slot
producer acceptance, final Owner K or retirement reporting cutoff is enabled.
The remaining #275 merge/retire/reuse, static-Q whole-producer counters and exact
reporting-cutoff differential are named gates; the first public host and its
whole-binary allocator test remain later. #241 and #256 are unchanged.

### Strict paged membership retirement (2b)

The [private retirement implementation](docs/research/2026-12-03-strict-paged-membership-retirement.md) adds the ordered A/changed-Q/S
merge, sealed/terminal membership removal, free-first reuse with fresh scoped
logical identity, generation-qualified output and the exact #274 reporting-cut
oracle. It pins final Owner K on native/i686, R=0 independent inventory, the
4,096-Q/65,536-delivery end-to-end counter flood with Q>A, and two long histories
with 4,096 reuse cycles. Earlier catalog-only open-gate statements describe
#278's non-retiring head. This slice awaits implementation review; the public
host API and its same-PR whole-binary allocator gate remain separate. #241 and
#256 are unchanged.

### Public core host: implementation and same-PR acceptance

#280/#281 are merged through d89856c4. Owner implementation authorization dated
2026-12-08 is "Go ahead"; it does not authorize release or broader policy.
The [implementation record](docs/research/2026-12-08-public-core-host-implementation.md)
describes one additive `core_host` facade, cached premises, safe identity-only
addresses and Send + Sync pins, the complete refusal matrix and qualified
ExactEof/retirement views. #241 and #256 keep their public contracts.
The SAME implementation PR contains the whole-binary tests/-crate alloc,
alloc_zeroed AND realloc gate, deallocation pairing and real read/refill/return
windows; no dependency or library unsafe exception is introduced. #282 is
approved and merged as `2381b8aa`; other 0.1 obligations remain open.
