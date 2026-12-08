# R3: immutable byte revisions and fragment-backed frame storage

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Status: independently APPROVED as #252 at c8c1e84d, merged e8be1a37.
Storage/identity contract independent of the pending R2c
Q1/Q2 trust choices. Follows the reviewed
[record-producer construction order](2026-12-01-record-producer-construction-contract.md).
No source, public API, record/closure capability, registry activation or new
interpretation is added. A storage review cannot approve an unknown time seal.

## 1. Independence and scope

| Work | Independent result | Continuing gate |
| --- | --- | --- |
| R3a frame-storage admission factoring | Owned coordinates prepared against an actual borrowed source, reusable enclosing-output charging and fresh framing/source validation | No immutable record factory or status is published |
| R3b prospective-append framing preparation | Actual old source plus privately built new fragment, complete framing metadata and its full aggregate peak before append commit | Concrete append/source-proof design and tests before code; no nested standalone admission shortcut |
| R3c immutable representation and producer hand-off | Flat owned frame coordinates; immutable bytes/evidence; borrowed owner-bound views | Actual producer-only transfer route and enclosing storage review. Activation waits on the real R2c/R2d producers; no arbitrary public candidate adoption |
| Structural/semantic use | Not supplied by these mechanisms | R4 structural classification, R5 versioned knowledge and actual record/rule/basis/registry gates remain separate |

For any given appended fragment sequence, original assembled bytes, packet
maps, physical framing, exact source identity, allocation order and rollback
are invariant under either owner answer. A boundary policy can change WHICH
fragments belong to a handed-off revision/extent; this contract selects no
such boundary. Source-end and phase evidence remain separate producer inputs. No source-free Complete enum,
caller seal flag, caller revision number or borrowed frame table proves them.
Do not couple this work to a provisional trust default merely to fill a type.

Authority remains [INT-035](../INTERPRETATIONS.md#int-035) literal framing,
[INT-037](../INTERPRETATIONS.md#int-037) original leading-marker handling,
[INT-034](../INTERPRETATIONS.md#int-034) qualified observations and independent
cut/source availability, [INT-045](../INTERPRETATIONS.md#int-045) separate phase
closure, and [INT-048](../INTERPRETATIONS.md#int-048) cut/ambiguity precedence.
R3 adds no Chapter 9 code name, range, cardinality or semantic rule.
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md) setup copy A,
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md), memory A, Q9 and
Q22 constrain retention and accounting throughout.

## 2. Byte identity is an actual immutable owner, not a label

The proposed private immutable representation owns the transferred bytes,
fragment maps and required producer evidence, plus one flat region Vec. It
stores no reference into itself. It exposes no mutable source/candidate/sequence
access, adoption, Clone/Default or from_parts. Moving this owner moves only
owned controls/coordinates; it requires no cached stack address, pointer fixup,
leaked allocation, Pin or unsafe self-reference.

A revision view borrows that actual owner. An item view contains that borrow
plus its checked physical ordinal; raw/name/value spans are coordinates inside
that byte domain. Identity checks between simultaneously live views use their
actual owner references. Rust excludes moving, dropping or mutating an owner
while those borrows are live. No detached address is retained after a view's
lifetime, and no source-buffer pointer or hash stands in for the owner.

Two live empty owners remain distinct even if their empty Vecs share dangling
buffer pointers; so do two owners with equal bytes or identical provenance
labels. A view from one cannot supply the other's identity or eligibility.
Byte-equality comparison over the ASSEMBLED bytes of distinct owners remains
reportable INT-029/046/053 evidence; different fragmentation/maps must not make
byte-identical text compare unequal. Equality never transfers identity or
eligibility. Nonempty source pointer
checks during construction establish origin under the actual receiving source;
they are not a global revision-ID scheme. A serialised address is never an ID.

Any future producer-issued ordinal/generation used for reporting remains a
scoped locator, not standalone identity authority. It must be minted by the
actual producer with checked exhaustion before publication; no wrap/reuse,
caller-supplied numbers or cross-producer equal-number inference. An object
consuming revision-specific evidence still borrows its actual owner. A portable
or independently retained ID API needs separate review; none is proposed here.

Byte identity and assessment identity stay different. Later knowledge can
revise an assessment while these bytes remain fixed. R5's assessments must
borrow this byte owner and bind their actual assessment revision/provenance;
matching a byte hash or old scalar generation cannot transfer current
eligibility. No valid-until-timeout, current-is-Complete cache or automatic
carry-forward is stored in the byte owner.

This contract covers immutable handed-off domains. It does not solve retained
provisional snapshots while a producer keeps appending. A temporary raw borrow
of an open source excludes append while live; it is not a persistent versioned
snapshot. Such snapshots still need their own shared-backing/accounting and
invalidation design (INT-034), with no second full setup copy hidden here
([ADR-0036 setup copy A](../adr/0036-core-reader-and-borrowed-data-spans.md)).

## 3. Reuse literal framing and original maps

Reuse [the reviewed A1/A2 source and framing](2026-12-01-fragment-backed-framing-contract.md)
and [A3 frame admission](2026-12-01-admitted-setup-frames.md), not a second
scanner. One Vec holds full FramedRegion values in physical order, including
every original empty terminated region and raw-only region. No nested item heap,
key capture, property index, sort or text flattening. Exact source spans stay
assembled coordinates; map_range supplies original fragment/piece/packet paths.
Unknown caller labels remain unknown, never authenticated by the map.

INT-035 still uses the first colon, keeps later colons in the value, keeps
missing-colon regions raw-only, and keeps the final unterminated suffix raw-only
even if it has a colon. Empty source emits no region. Layout is not trimmed.
The source's encoding-marker check reads original assembled leading bytes
across seams; raw framing remains available under a marker. No stripping,
transcoding, repair or promoted semantic lookup (INT-037).

On access, create borrowed item views from the immutable owner and ordinal.
raw_text/map_raw return original fragment-backed cursors. Do not fabricate a
contiguous RawItem, &str or TmatsDocument to reuse a semantic API. Existing
contiguous counter/local readers remain unchanged; later fragment-aware
semantic migration needs its own reviewed source binding and rule gates.

R3a's private prepared table retains a borrow of the actual receiving source
until construction validation is complete. Validate full region equality
(including colon/semicolon syntax and every span), exact count and actual source
identity against a fresh traversal. Same-length/equal-byte foreign sources,
changed framing, missing/extra regions and first-excess output refuse. No
builder-supplied length or source-less retained probe supplies identity.

A source-bearing preparation is not a transferable record certificate. Strip
its temporary borrow only inside the private operation that moves the exact
already-validated source owner; no public table adoption or caller-selected
replacement receiver. The actual producer transfer factory remains gated as
shown in §1. Raw-coordinate helpers may be tested independently on actual
sequence fixtures without inventing record provenance or a seal constructor.

## 4. Prepare framing with setup work, not at a clock boundary

The metadata describes the entire current byte extent, including its provisional
unterminated suffix. Each successful fragment append must leave enough admitted
metadata/control capacity for that extent to be frozen without allocating.
Sealing changes neither its bytes nor INT-035's literal colon/semicolon facts;
it cannot promote an unterminated suffix into a framed name/value item.

A fragment boundary is not a field boundary. When more bytes arrive, the prior
raw-only suffix can become a complete field spanning old/new fragments. Never
concatenate independently framed fragment tables or leave duplicate suffix
regions. Prepare the prospective whole-extent frames from the actual old
source and the actual privately built fragment. A fresh whole-source scan is
an allowed correctness baseline; any later incremental optimization must prove
the same result, including cross-seam delimiters and empty fragments. Timed
traversal measurement reports the setup cost separately; no threshold is added.

The prospective source must be a private, source-bound composition of those
actual inputs, not a public trait/caller iterator with a supplied length. The
concrete R3b design must prove fresh validation against both original old
buffers/maps and private new buffers, their order and exact extent, before
infallible append publication. Do not move old payload early and lose atomic
rollback, validate only after commit, or invent a new source by equal bytes.
A generic test builder alone is not the actual prospective-source producer.

Extend the existing append's ONE full-peak transaction to include frame storage
and output controls. Standalone admit_framed_source followed by append/handoff
is not atomic and cannot be used as nested admission. All temporary DATA/piece
capacities, private text/map construction, replacement pair/receipt/frame slots
and old/new overlap must remain in the aggregate peak, as in reviewed E3b.

An ordinary time/non-setup event then uses prepaid phase/output controls and
moves already admitted coordinates/owners only. The boundary hand-off is an
infallible move of the same previously admitted enclosing storage, potentially
through an equal-size opaque wrapper with its layout/accounting proof checked.
It is not a fresh owning admission. The concrete open/frozen layout must retain
all required output controls before the boundary; prove that layout before
coupling it to the producer. No per-marker Vec, frame scan that allocates,
new channel owner, header surcharge or positive ledger debit.
Multi-channel publication must use R2c/R2d's reviewed atomic plan; R3 neither
creates that trust decision nor assumes a post-commit capture can fail safely.

## 5. Enclosing accounting and all-or-nothing transfer

Factor the A3 admission kernel only as needed to preflight the complete
Output inline (the #208 enclosing-output pattern), reserve once, build exact
region capacity with first-excess/capacity checks, validate actual source,
reconcile actual capacities, commit once and finish by infallible moves.
Retain the existing public borrowed AdmittedSetupFrames behaviour unchanged.
Its source stays external/charged separately; its own charge is metadata only.
No public constructor, test hook or new dependency is required for factoring.

For a producer-only owning admission performed as setup work, let B be the
already charged ledger, S all retained payload/map/evidence/frame heap, and R
the old controls or slot backing actually replaced. Plan the entire new enclosing
inline, any newly built region slots and additional capacities/temporary overlap
before construction. Old backing is still charged during that peak. Check
actual peak while temporaries remain alive, then drop temporaries and
commit_replacing(actual retained additions, R). The resulting ledger is
B−R+actual retained additions. S is neither added again nor retired: retained
text/maps/evidence/frame buffers move unchanged. Replacing a frame buffer,
instead of retaining it, charges the whole new capacity before retiring its
old charged backing; never count that backing in both S and R.

New managed_bytes inventories all owned heap capacities plus the new enclosing
inline once, never the old standalone inline as a child subtotal. A borrowed
table does not retire source storage. The later boundary hand-off of this
already admitted representation follows §4 and introduces no new charge;
it must not replay the setup-time owning-admission expression.

Checked native/i686 arithmetic, a one-byte-short enclosing-header refusal,
actual spare-capacity peak refusal and explicit relief retry must pin this.
Any count/build/source/capacity failure drops private output and leaves the
actual source slot, prior owner, pointers, capacities, views and ledger unchanged.
Source ownership is taken only after successful commit; no fallible operation
remains. Drop does not refund, and release is explicit on the complete owner.
External locking covers the entire aggregate operation. No copy/core credit
or memory-budget exemption is introduced by an immutable wrapper.

## 6. Required acceptance and remaining gates

These are planned tests, not executed coverage or new requirement markers:

- Literal descriptors for every partition of `A:b:c;;BROKEN;Z:`, with adjacent
  nonempty and interleaved empty fragments. Match the unchanged A2 scanner and
  independent literal expectations; never one implementation as its only oracle.
- Old `A:b` + new `:c;`, old `BROKEN` + new `:v;`, split colon/semicolon and
  empty fragments: exact prospective whole-source framing, one physical field,
  original pointers and original packet maps across the seams.
- Equal bytes/different sources, distinct empty owners, full-syntax corruptions,
  short/excess builds, substituted receiver and any misplaced/new fragment.
- Moving an owner before borrowing leaves every coordinate/map unchanged;
  borrowed views cannot outlive it or permit mutation/move. Private negative
  compilation probes must fail for lifetime reasons, not merely privacy.
- Same source with different byte-domain/assessment objects cannot borrow
  eligibility from an equal label/hash. Scoped generation exhaustion, if
  introduced, refuses before publication and never wraps.
- Allocation-before-reservation tripwires, full enclosing inline and every
  capacity/overlap component, actual spare capacity, exact failure snapshots,
  source slot retained, no Drop refund and explicit release/retry. A mandatory
  SUCCESS assertion must independently prove ledger == B − R + retained
  additions, not B − R + transient peak: dropped temporary capacity must leave
  no residue. commit_replacing's argument is the retained addition; its old
  actual_peak parameter name does not authorize passing temporary bytes.
  R3a renames it retained_additions to make the distinction explicit.
- No new public surface; old sequence/framing/source/core/candidate suites run
  unfiltered. The actual whole-host tests/-crate alloc/realloc oracle still
  gates closure dispatch, pool/refill and bookkeeping. Private buffer checks
  cannot be advertised as that gate or an allocation count.

The final immutable factory must be reachable only from the actual source/
phase producer's private hand-off. Pending Q1/Q2 can change when that hand-off
is permitted, never how these bytes are framed, identified or charged. R3a's
mechanical factoring and R3b's source/transaction design can progress without
selecting a policy. R3c activation, R4 eligible classification and R5 knowledge
consumption cannot bypass their actual producer/rule/basis gates. Registry
rows remain inactive pending the owner's export and existing review/test gates.


## Contract PR checks

Documentation only; source, public exports, manifests/lock, dependencies, apps,
workflows, registry artifacts and requirement markers are unchanged. Relative
links/anchors, trace freshness and git diff --check pass. Acceptance fixtures
above are planned, not executed R3 coverage. No runtime, host-allocation,
phase-trust or record-eligibility claim follows from this contract review.
The StableSource gloss caveat folded into the same docs touch is factual and
selects no Q1/Q2 answer.


## R3a implementation pointer

The [enclosing-output frame admission](2026-12-01-enclosing-frame-admission.md)
factors only private raw metadata construction and exact retained-ledger
accounting. It changes neither the public borrowed owner nor phase policy.
R3b prospective append construction and R3c producer hand-off remain separate.


## R3b concrete source/storage review

The [prospective frame-append contract](2026-12-01-prospective-frame-append-contract.md)
separates borrowed input counting from private-copy construction, explicitly
prices full metadata replacement and preserves default modes. Review it before
implementation; no phase trust or final witness count is selected. Its F1 fix
is limited to an actual immutable source loan and private immutable ready table;
a different prospective-source model must prove its own before-commit binding.
