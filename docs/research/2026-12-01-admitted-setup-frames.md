# Managed sequence-backed framing metadata (#220 A3)

Tests/design first. Authority: [approved storage contract](2026-12-01-fragment-backed-framing-contract.md),
#222 APPROVE a910b4f1, merged; ADR-0036 setup copy A. Actual raw-source identity,
not correct joining, closure, final record/revision, semantic field or usable N.

OwnedSetupSequence::admit_framed_source produces AdmittedSetupFrames<'s> with
private original-sequence borrow and Vec<FramedRegion>. Allocation-free checked
count from A2, checked complete enclosing inline + region slots, ONE reserve,
fresh exact fallible build, first-excess/capacity and final-count checks, actual
source-pointer and fresh-frame validation, actual-capacity commit, then publish.
Any scan/allocation/consistency/budget failure drops all private storage and
restores exact ledger/prior owners. No Drop refund, buffering or automatic retry.
The existing sequence text/maps stay charged once to the same aggregate ledger.

Private build results retain their source reference as well as the frames, so
an identical-bytes foreign or distinct empty sequence is refused at the actual
source-bearing seam. Equal coordinate descriptors alone do not authenticate
origin. No public builder, adoption, source replacement, Default or from_parts.
All frames from the actual sequence stay in physical order, including empty,
missing-colon, repeated and raw-only EOF regions. Marker-prefixed raw framing is
retained; no semantic encoding guard is bypassed or inferred by admission.

Owner exposes sequence/source, immutable regions, region capacity/heap bytes and
complete managed_bytes. items() borrows this owner and yields each descriptor
with original ordinal. Items expose owner, region, raw_text() (checked original
buffer pieces) and map_raw() (the same sequence's exact packet-piece map).
Arbitrary spans/name/value access use the owner's actual source view; no API
takes a substitute source. Raw span alone never becomes a source identity.

Borrowed item controls cannot outlive the metadata owner, and the owner cannot
outlive/mutate the sequence. Piece/map cursors may outlive temporary item controls
while borrowing the original sequence. Metadata-only Debug and Error/Display
must print no payload. Add Display/Error on SetupFramingError and the admission
error; chain Scan/Allocation causes without disguising operational errors as
malformed fields or missing record data.

Tests: independent text pointers and per-byte fragment/piece/packet/block oracle
across raw-item and source-piece seams; actual distinct empty identities;
adjacent repeats, raw marker prefix, source accounting without double charge;
aggregate refusal preserving prior pointers/charge and explicit retry/release;
large bounded Debug; compile-fail source/item/mutation lifetimes. Private seams
pin inline/slot preflight independently before a panicking builder, native/i686
count/multiply/add overflow, real CapacityOverflow, short/excess builds, late scan
failure, foreign source, forged syntax, spare capacity and exact reconciliation.

The actual region capacity bytes are reported. Timed whole-record traversal and
its allocation measurement remain the explicit copy-plan step-4 follow-up; this
primitive is not that recording traversal and does not claim an allocation count
from a ledger alone. No new threshold/dependency or registry activation.

## Validation

Design/tests committed first at db220889; the initial red run reported the
missing owner/API. MSRV 1.85 full workspace/all-features: 651 passed, including
119 lib units (seven new admission tests), four new integration tests and
12 library doctests (three new compile-fail lifetime/mutation cases). Stable
workspace Clippy all targets/features and rustdoc with warnings denied pass.
Fmt, trace freshness, 333 relative Markdown file links and diff whitespace pass.
No new requirement/INT marker; coverage remains 28/487. No registry/comparison/
checkpoint, manifest/dependency, workflow or required job-name changes. Native
validation does not claim local i686; existing bounded lib CI runs the integer
seams without a workflow change.

Twenty compiled mutations killed, with full lib plus admitted_setup_frames,
sequence_framing and setup_text_ranges integration targets selected using
--no-fail-fast and NO name filter. Mutations omitted/doubled enclosing inline,
omitted slots, built before reserve, committed planned charge, reconciled len
instead of capacity, reported managed/heap bytes by len, removed final count,
skipped validation/source identity/fresh tail, compared only raw span, removed
count/capacity push guards, reserved zero, swallowed count/build scan errors,
changed ordinals and narrowed packet mapping to the value. Production restored.

Private foreign-source builders carry the foreign reference explicitly; equal
coordinate descriptors alone are not claimed to authenticate source. Fresh
validation compares every full FramedRegion, and both missing and extra frames
refuse. Injected reserved capacity >=8 with only two regions pins actual-capacity
refusal and exact reconciliation after explicit relief. All failures publish
nothing and preserve the prior charge; actual production has no custom builder.
The Debug fixture checks each compact/pretty value in its own fixed 256-byte
sink; concatenating four bounded metadata values was corrected during development.
No allocator count is inferred from unchanged ledger values.

Only raw metadata is admitted. Source controls and maps retain their original
managed charge, no body is copied and no packet/core owner is retained here.
Item views are tied to the metadata owner; byte/map iterators borrow the actual
sequence. Record/revision classification, fragment-backed semantic migration,
active rule/default/basis construction and timed recording-traversal measurement
remain separate reviewed work. The owner's exported registry review is still
required; this implementation activates no rows or semantic counter operand.


Independent review: #223 APPROVE at d19f9bd7af52187b717c640510b170781778a278,
now merged. CI 46549739980 passed 12/12; CodeQL 46549734226 passed 3/3.
Reviewer killed 25 of 27 compiled mutations, with separate unit/integration/
doctest invocations. The two remaining Debug-only mutations (constant owner
count and item span from region 0) now fail the two-region owner and second-item
literal Debug assertions. Production is unchanged. The reviewer's independent
allocation/map probe is supporting evidence, not a new committed benchmark or
allocator test. Actual timed traversal remains outstanding.
