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
