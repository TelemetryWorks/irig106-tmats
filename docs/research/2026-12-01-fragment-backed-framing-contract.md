# Fragment-backed framing and source provenance

Status: **independently APPROVED as #220 at ce159faa, merged**.
This is slice A of [#219's approved construction order](2026-12-01-counter-usable-operand-contract.md)
(APPROVE at dc0afb99, merged), and the parser handoff in the
[setup copy plan](2026-11-29-setup-text-copy-plan.md). It needs no active registry,
core/types publication or new dependency. It creates an actual raw-source view,
not a placeholder Complete record or usable counter operand.

## Existing authority and scope

106-24R1 Chapter 9 §9.4.2 p.9-2 supplies physical colon/semicolon framing;
signed [INT-035](../INTERPRETATIONS.md#int-035) specifies literal partitioning,
first-colon handling and raw-only EOF suffixes. [INT-036/037](../INTERPRETATIONS.md#int-036)
keep projection and encoding separate from framing. See the
[framing development analysis](2026-11-28-framing-character-development-analysis.md).
[ADR-0036 setup copy A](../adr/0036-core-reader-and-borrowed-data-spans.md)
requires owned setup text without retained core blocks and managed-capacity
accounting. No new framing, trimming, numeric, joining or recovery rule is chosen.

OwnedSetupSequence already retains ordered ProvenancedSetupFragment owners.
Each contains one CSDW-stripped owned text buffer and its source map. Its
text_range and map_range operate in assembled coordinates, but the sequence
does not prove correct joining or record identity. TmatsDocument instead owns
one contiguous source Vec plus compact FramedRegion metadata, and its RawItem,
projection and token APIs borrow contiguous slices. Copying a sequence into
TmatsDocument would duplicate the full retained text. Reusing RawItem with a
fabricated slice or a per-item text copy would hide the same problem.

## 1. Borrow the actual sequence and traverse original buffers

Introduce an additive raw text view obtainable only by borrowing the actual
OwnedSetupSequence. Store that borrow, not a flattened Vec, caller iterator
factory, arbitrary source length, digest or opaque record ID. Do not adopt or
mutate the sequence in this slice. Its borrow prevents try_adopt while views
remain live. Moving a sequence before borrowing it is valid; no self-reference
or stable owner address across moves is required. Two empty sequences remain
distinct owners even if their empty buffer pointers are equal.

A private forward cursor walks each pair's original text in order, skips empty
buffers without dropping their provenance ordinals, and reports assembled byte
offsets. The cursor stores only iterators/indices and checked offset counters.
Repeated equal buffers remain separate contributions. A scan visits buffers and
bytes once, O(number of pairs + bytes), with fixed control and no heap. Do not
call text_range from the beginning for each byte: that would repeatedly walk all
earlier pairs. No performance threshold or constant-time seek claim follows.

Checked range access returns an iterator of nonempty original borrowed byte
slices, clipping only their intersections with an already validated request.
It can reuse text_range. Out-of-bounds, inverted/unrepresentable requests refuse
with the original request and text length; never clamp a bad request. An empty
request at the end is valid and yields nothing. Every byte pointer must still
refer into its original retained buffer. No UTF decoding, control omission,
padding/BOM removal, CSDW processing, coalescing or second text allocation occurs.

Use a concrete sequence cursor, with any shared abstraction private and limited
to actual library source implementations. No public user-implemented source
trait or iterator callback may substitute a foreign buffer during admission.
Original text/maps are already charged through the sequence; borrowing does not
refund them or charge their capacities a second time. Caller-retained view
control remains in the same aggregate accounting domain.

## 2. Frame in assembled coordinates across every fragment seam

The framing scan consumes that single cursor. Carry region start and first-colon
offset across buffer ends; only a literal semicolon closes a region. Emit the
same FramedRegion syntax and assembled spans as the existing contiguous scanner:
empty terminated regions retained, terminated missing-colon regions raw-only,
present-empty names/values kept, later colons part of the value, and the final
unterminated suffix raw-only even if it contains a colon. Empty source yields no
region; trailing layout remains raw source, not silently trimmed or discarded.
The cursor is fused and a fragment boundary never synthesizes a region or EOF.

Factor a private checked region-construction helper only if needed to share the
existing compact representation. Do not expose public syntax tags/from_parts or
duplicate the framing policy. A private overflow/inconsistent-source condition
must refuse the complete operation, never masquerade as normal scan exhaustion.
Existing contiguous public results and item accessors stay unchanged. A later
migration may share the cursor algorithm only with both old and new tests.

Keep raw framing available on marker-prefixed text as it is today. A separate
leading-marker query must read up to the first four ORIGINAL assembled bytes,
across empty and nonempty buffers, before any projection or layout omission;
reuse INT-037's existing signatures and exact original span. Offset zero belongs
to the whole source, not each fragment. A marker later in the sequence is raw
damage, never a new encoding prefix. No semantic/projection API is introduced
here; when such adapters are added they must apply this source-wide guard first.

## 3. Retain framing metadata with explicit source origin

Add a managed framed-source owner containing ONLY the actual borrowed sequence
and a Vec of compact FramedRegions. Its public construction path takes that
sequence and the aggregate ledger, with no externally supplied frames or counts.
Private fields; no Default, from_parts, conversion from TmatsDocument, public
source substitution or success constructor. An empty framed source still keeps
the original sequence borrow. The name must describe raw framing, not a joined,
Complete or eligible record, and it must not carry caller-supplied eligibility.

Admission: checked allocation-free count over the actual sequence; checked
planned = enclosing inline + count × region size; ONE reservation; fresh private
fallible exact build; first-excess and capacity guards before each push; final
count check; validate every built descriptor against a fresh framing traversal;
commit actual region capacity plus enclosing inline; publish only afterward.
The same actual sequence supplies count, build, validation and the retained
borrow. Any failure drops private storage and restores the ledger and previous
owners exactly. No automatic retry or buffered source, no Drop refund; explicit
release after actual owner release, then caller retry. Native/i686 integer seams
pin multiplication/add overflow before allocation. Existing source/map owners
remain separately charged once; no nested per-region heap or sort index exists.

Item views retain a borrow of this framed-source owner and their original
ordinal/descriptor. A raw_span alone is never a source identity. Expose raw,
name/value and delimiter spans plus checked piece traversal against THAT source;
do not claim raw_bytes returns one &[u8] for a cross-buffer item. A request for
packet provenance delegates the exact assembled range to the same sequence's
map_range, retaining fragment/piece ordinals, block labels and observations.
Unknown packet metadata stays unknown. Span equality and equal text from a
different owner do not authorize substituting its bytes or map.

Source identity is structural: the owner stores the actual sequence borrow,
frames are validated against it, and item access never accepts another source.
No external framed-item adoption is supported. Private corruption seams must
check foreign-source substitution where a buffer/source reference is built;
equal frame descriptors alone cannot reveal which source produced them. Tests
must distinguish this from authentication: packet observations and map geometry
remain host-supplied until the real assembler/core producer is implemented.

The raw framed owner is immutable while borrowed. It supplies concrete source
origin for future record/revision work but neither creates a final revision ID
nor asserts correct join, closure, ambiguity, source admission, governing state,
record completeness or permission to parse semantic fields. A separate reviewed
record producer must derive those facets from real assembly history. Local raw
framing is not an alternative public constructor for that producer.

## Planned oracles and independently reviewed slices

| Slice | Source-backed oracles |
| --- | --- |
| A1: borrowed sequence cursor/ranges | Every partition of a small literal byte fixture, with empty pairs interleaved, produces exactly the original bytes/offsets and original pointers. Duplicate buffers stay distinct; end/empty/bad ranges and fused behavior; actual empty owner identity; no ledger or capacity changes. |
| A2: cross-buffer framing and marker inspection | All partitions of `A:b:c;;BROKEN;Z:` and literal expected descriptors, plus generated punctuation fixtures against a separately written framing oracle. Colon and semicolon at both sides of a seam, single-byte and empty buffers, no final byte, layout/high bytes, all existing marker signatures split at every position, short prefixes and later markers. No fragment EOF or repeated prefix stripping. |
| A3: managed frames/source-bound item and packet views | Count/build/actual-capacity and overflow refusal seams with panicking builders before reservation; short/excess/inconsistent frames; original owner/item identity even empty; exact source pointers and packet mappings across both item and fragment seams; foreign-source substitution at the internal source-bearing seam refuses; allocation failure and spare capacity reconcile; prior owner/ledger preserved and explicit release/retry. |

Each code PR first records literal tests/design, then implements and runs old
contiguous framing/source suites as well as new suites without cargo test-name
filters. Compile-fail tests pin source/view/item lifetimes and exclusion of
mutation while borrowed. Exact small Debug strings and a fixed-size formatting
sink on large payload/many fragments prevent payload printing or traversal-sized
Debug output. No copying payload to build expected source-pointer oracles.

These are future tests, not acceptance markers. After A1–A3, review the actual
assembly-history/record producer and semantic adapter migration separately.
Existing counter APIs still take TmatsDocument until that migration is designed;
do not feed a flattened copy or fabricated RawItem through them as a shortcut.
All registry rows stay inactive pending the owner's hash-bound exported review
and separate freshness/interpretation/test gates. No dependency, workflow/job
rename, publication, record qualification, row activation or merge is proposed.

## Validation boundary

Docs only: 269 relative file links in changed documents resolve; the committed
HTML, manifest and row hashes match comparison-hashes.json. Trace freshness and
diff whitespace checks pass. No crate build or executable acceptance is claimed.
The new source view has not been implemented. Requirement coverage remains
28/487 without new markers. Registry artifacts and checkpoints are unchanged.

Per setup-copy-plan step 4, slice A3 or a measurement follow-up must include
required setup-text copying in timed traversal and report actual region-Vec
bytes/allocation count separately from setup-text copying and other zero-copy
payloads. No threshold or new measurement dependency is selected.

Independent review: #220 APPROVE at ce159faafed52d2453c3356504a14a48cc77222a;
CI 46543817475 succeeded 12/12, CodeQL 46543812029 succeeded 3/3. The measurement
sentence above and the wrapped #219 status fold its two non-blocking nits.
[A1 source traversal](2026-12-01-sequence-text-source.md) starts implementation;
framing, metadata admission and record eligibility remain separate.


Implementation staging: A1 [sequence source](2026-12-01-sequence-text-source.md)
merged after #221 APPROVE at dbfa7818; A2 [raw framing/marker scan](2026-12-01-sequence-framing.md)
merged after #222 APPROVE at a910b4f1. A3 [managed frame metadata](2026-12-01-admitted-setup-frames.md)
retains the actual source and complete raw descriptors under a single reservation,
with exact range/map views. Its code needs independent review; no record/semantic
construction or timed recording-traversal completion is implied by these slices.
