# R3b: prospective append source and one-transaction frame replacement

Status: proposed concrete source/storage contract after R3a #253 APPROVE at
`a3998ab8`, merged `afa2ed89`. This precedes prospective-source/append code.
The accompanying F1 change only restores one full validation scan in the
existing immutable borrowed-frame path. No trust-consuming transition, final
phase witness inventory, immutable record factory or public API is proposed.
Q1/Q2 and actual R2c/R2d construction gates remain unchanged.

## 1. Authority and existing code boundary

[The R3 contract](2026-12-01-immutable-byte-revision-framing-contract.md)
requires full prospective framing, no independent per-fragment framing,
original maps, one aggregate peak/commit and prepaid output at a later boundary.
[INT-035](../INTERPRETATIONS.md#int-035) and the existing A2 scanner supply all
literal framing semantics. [INT-037](../INTERPRETATIONS.md#int-037) retains
leading-marker handling over original assembled bytes. No new Chapter 9 name,
meaning, keyword, range or validity rule enters this work.

Source/storage bearings are the existing sequence_framing.rs,
setup_sequence/mapped.rs, mapped/inputs.rs and admitted_setup_frames.rs.
The E3b core path counts before temporary allocation, builds under one full
reservation, validates source/pair/packet association and actual temporary
capacity, drops temporary DATA views, commits retained additions and performs
infallible moves. It does not yet build append-time frame metadata.
No standalone admit_framed_source followed by append may substitute for that
transaction. Raw framing of an extent supplies neither source EOF nor a seal.

## 2. Two prospective views, with no copy before reservation

A private preflight view composes the actual old OwnedSetupSequence with the
actual borrowed incoming text. For supplied mode, the latter is the existing
Format1Data text cursor. For core mode, traverse the actual receiving packet's
original DATA spans, skip the CSDW's first FOUR LOGICAL bytes once across the
span sequence, and retain original source/range/header association. Do not
allocate PairedDataSpans or copy a fragment just to count frames.

Its total length is checked old.text_len + actual incoming.text_len. Offsets
are continuous assembled coordinates, with checked addition and original byte
references. An error is typed, latched and fused, never silently turned into
EOF. No public iterator/length constructor or successful probe supplied by the
caller exists. A private pure scanner seam can accept fault-injection iterators
in unit tests; that is not the actual source factory or a record certificate.

After reservation and the existing one-copy pair construction, a separate
private owned-input view composes the SAME actual old sequence with the actual
privately built ProvenancedSetupFragment. It borrows old/new owners, never
stores references into its own fields, and never recreates equal bytes in an
alternate buffer. Existing post-build validate_pair, validate_source and core
DATA geometry/pointer checks stay load-bearing. The new pair's text must still
match the original incoming source before its framing can be retained.

The preflight and owned-input views must yield identical byte extents; their
counts must agree. Build frame coordinates from owned inputs, then validate
full framing against a fresh traversal of those same actual inputs. Compare
full raw/name/value/colon/semicolon facts, source order, count and original
buffer association. Equal bytes or matching raw_span alone is not origin proof.
Do not join separately scanned fragment tables: `A:b` + `:c;` yields one field,
while a preceding raw-only suffix changes its syntax/extent when terminated.
Empty fragments remain provenance pairs with no artificial byte/frame seam.

## 3. Reuse A2 without exposing a source-free proof factory

Factor its scanning mechanics into one private kernel over a bounded located-
byte cursor. The public SetupFramedRegions remains a wrapper around the real
SetupTextSource cursor, with the same item/error type, fused behaviour and
metadata Debug. Both prospective views drive the same kernel. Do not copy the
scanner into a second framing algorithm or add a public trait/constructor that
can supply asserted source length, offsets or successful frames.

The source-bearing wrappers, not plain FramedRegion values, establish where
the bytes came from. They keep framing separate from record identity,
classification and interpretation. The end of a prospective text extent is
only its current literal scan end, not a new core EOF observation.

## 4. Private framing policy and unchanged existing modes

Proposed factoring: an orthogonal sealed framing parameter on the private
mapped candidate/transaction, defaulting to an unframed zero-sized state.
Existing supplied/core/public-host paths retain that default, their exact
inline/capacity charges and behaviour. They must neither scan for frame metadata
nor allocate a frame Vec. Pin standalone layouts/accounting on native/i686;
a dummy equality assertion against the same changed type is insufficient.
No new public alias, constructor, mode flag or candidate-adoption route.

A new private whole-extent framing state holds ONE retained Vec<FramedRegion>.
Payload/evidence and summary modes keep the existing core/supplied ownership
rules; a framing choice cannot choose a checksum policy, phase or supplied scope.
There is still one join preview, pair copy/map builder and source-validation
path. Review the concrete sealed interfaces/layout before implementing this
factor; do not fork a second assembler or duplicate the E3b transaction.

For positive incoming text length, the baseline replaces the complete frame
Vec. It counts and privately builds a fresh table even if the old table has
spare capacity: source coordinates/syntax can change, and old published metadata
must survive any failure. There is no second persistent scratch/frame index.
The old frame backing stays live and charged until commit; only its actual
replaced backing is retired. This is explicit replacement work, not a claim
that unused old capacity can safely be mutated before validation.

For zero incoming text length, reuse the existing frame table without a new
frame allocation or retirement: the byte extent is identical. Empty input still
has zero frames. The pair/map/receipt and original empty-fragment provenance
follow the existing text-transaction rules; do not erase that occurrence.
No-text/OtherChannel/witness/summary routes return before prospective frame
counting/preparation, and preserve the frame Vec pointer/length/capacity.

Cost is explicit: the correctness baseline re-scans existing text and rebuilds
frame metadata for each positive-text append. It can require more setup CPU
and temporary old/new frame capacity than an incremental algorithm. A source
that fits the final ledger can still refuse the simultaneous peak. Keep the
operational refusal and explicit retry; do not pretend retirement creates early
headroom, weaken provenance or relabel the source malformed. Record traversal
bytes/allocations separately as setup processing under the copy-plan step 4;
no new performance threshold. Any incremental/scratch-reuse alternative needs
its own source-equivalence, accounting and atomicity review.

## 5. Aggregate plan and publication lifecycle

Count the prospective regions allocation-free before reserving or copying the
new body. Extend the existing full plan with the actual complete enclosing
control and replacement frame-slot charge. Include text/map heap, pair/receipt
slots, DATA/piece temporaries, old/new overlap and every frame capacity.
Use checked arithmetic on native and i686. No second frame reservation,
standalone frame-owner subtotal, buffered retry or header surcharge at a seal.

Under that ONE reservation: capture actual packet evidence; build the pair and
slot buffers; validate pair/source/receiving packet; build the prospective frame
Vec with exact reserve, first-excess/capacity tripwires and a final exact count;
validate the complete owned-input source/framing; then check the ACTUAL
simultaneous peak while temporary owners remain live. Drop temporary views,
commit retained additions once, retire only replaced backing, and perform
infallible publication/moves. The success equation is mandatory:
ledger == B − R + retained additions, never B − R + retained + temporaries.
No second setup-text copy or persistent core credit (ADR-0036 setup copy A/Q22).

Preparation borrows the actual old sequence and private new pair while scanning.
Those loans must end before moving the pair/table into the final private ready
state; do not introduce a self-reference or unsafe Pin/repair. The exclusive
append operation and sealed ready state must ensure neither input changes
between full validation and publication. No mutator/caller callback may replace
or modify old/new buffers after preparation. At the commit boundary, verify the
actual receiving owner and the operation-local old/new buffer association,
including substituted equal-content private output; no cached raw pointer is
kept in the published frame store or treated as global revision identity.

The concrete ready-state/interface review must prove this lifecycle in Rust,
including how identity checks survive infallible ownership moves. Do not merely
remove source borrows and call the now-unbound coordinates a proof. If a design
cannot maintain input immutability, it must revalidate before commit; it cannot
rely on F1's optimization for a different source model. No fallible post-commit
scan, allocation, SourceChanged decision or record-classification operation.

Before any failure, old sequence/pair/receipt/frame buffers, bytes/maps/evidence,
state/summaries, prior views and ledger remain exact. On success the published
frame table covers the actual resulting sequence, including its raw-only final
suffix; no stale frame revision can be rebound to it. Drop does not refund;
release/retry remains explicit. External locking covers the entire aggregate
operation (memory A). Original event return and ADR-0041 summaries remain intact.

## 6. F1: single validation in the existing immutable borrowed-source path

The R3a prepared table holds &OwnedSetupSequence throughout its lifetime.
There is no interior source mutation or public mutable prepared-table access.
Keep full validation in prepare, before capacity/peak reconciliation. At commit,
checking ptr::eq(receiver,built.sequence) suffices: the actual borrowed source
and validated private coordinates have not changed. The generic Output type
and one commit/finish discipline remain unchanged.

This removes the redundant second FULL validation scan, not source validation.
Public admission returns from four full traversals (count/build/validate/
revalidate) to three (count/build/validate), matching the pre-R3a baseline.
The existing foreign-receiver test must still refuse at commit. A mandatory
ordering fixture supplies inconsistent syntax plus oversized spare capacity:
it must return InconsistentBuild from prepare, not a later ActualCapacity
BudgetExhausted. Deleting prepare-time validation must be killed.

F1 is limited to this immutable borrowed path. It neither proves the new
prospective ready-state immutability nor waives §5's old/new association checks.
No mutable/public record factory is introduced.

## 7. Acceptance and staged implementation

1. Private prospective cursors and shared scanner factoring: literal old/new
   composition, exact source offsets/bytes/pointers, zero-length tails, every
   delimiter/CSDW split and latched overflow/inconsistency; unchanged public A2.
2. Private framed transaction/storage: count-before-allocation, one full-peak
   reservation, exact builds/fresh validation, pointer/geometry corruptions,
   correct actual capacities and retirement, no default-mode change.
3. Actual producer integration only after its storage/source route is reviewed;
   R2c trust and final phase witness inventory are not inferred or implemented.
   No public exposure or R3c authority is bundled into these mechanisms.

Required independent fixtures include `A:b` + `:c;`, `BROKEN` + `:v;`, consecutive
empty fragments, unchanged extent on zero-text append, several new semicolons,
EOF suffix becoming framed, embedded/later colons, marker splits and high bytes.
Compare against literal expectations and the unchanged public contiguous scanner
as well as A2; never generate the only oracle from the same new kernel.

Use real core E3b packets for original DATA maps/secondary/trailer boundaries,
wrong contiguous piece splits, missing/extra pieces, equal-content foreign old
sequence/new pair/receiver, scan errors and first-excess tripwires. Refusal
snapshots must include frame pointers/capacities/content, all original payload/
map/receipt/witness/summary controls and ledger. Pin retained-fit/peak-refused
cases with actual spare capacities, followed by explicit successful retry and
an independent complete retained inventory. Failures publish nothing.

Pin existing default-mode managed-byte/layout inventories, full public borrowed
frame behaviour, F1 prepare-before-peak ordering and foreign receiver rejection.
No-text routes must not invoke frame preparation, allocate or grow the ledger;
counting alloc/realloc in a real tests/ host crate remains mandatory when that
path becomes publicly reachable. No private buffer check is called an allocation
counter or whole-host Q9 acceptance. Preserve library forbid(unsafe_code), pinned
dependencies, workflow names and inactive registry rows. No new requirement IDs.

## This PR's executable scope and validation

Only F1 is implemented here: the old immutable-source commit boundary replaces
its second full scan with the receiver-pointer check, retaining full validation
in prepare. The new source-error-before-capacity test passes. Five compiled
mutants were killed in separate full-library runs (221 tests, no name filter):
remove prepare validation; remove commit identity; reduce prepare to identity
only; compare raw_span instead of full syntax; move validation after peak
reconciliation. Source was restored before final checks. No integration mutant
coverage is claimed.

MSRV 1.85 workspace/all-features: 775 tests pass, including 221 library tests,
five admitted-setup-frames integration tests and 16 doctests. Stable warning-
denied Clippy/rustdoc, formatting, trace freshness, 463 relative links/13 anchors
and git diff --check pass. No allocator/timing measurement or local i686 run
is claimed. The scan-count improvement is structural, not a benchmark claim.
Public exports, manifests/lock, dependencies, apps, workflows, registry and
unsafe policy are unchanged. All other R3b source/framing-policy/append fixtures
and algorithms above are proposed acceptance/design, not implemented coverage.
