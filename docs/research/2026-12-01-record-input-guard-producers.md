# R2b implementation: borrowed record-input guard producers

Follows [#248's contract](2026-12-01-representation-marker-guard-contract.md),
APPROVED at `639e2fc4`, merged `612c6bc3`. CI 46625141820 passed 12/12;
CodeQL 46625137562 passed 3/3. Tests/design precede implementation. No public
surface, composite trusted/adoption bool, phase mutation or record use.

## Concrete types and source boundary

One private record_inputs module has two borrowed, immutable producers:
BoundJoinOperands retains the actual BoundSetupFields reference and a derived
SetupPacketObservation. It validates the actual receiver/context first and
rebuilds that projection on revalidation. Original R1a is unchanged; its None
fields remain None. FRMT/version map by their Present/NotDefined tags, never
by fallback or reserved-code filtering. Binding agreement is Some(true) only
for the same actual context/descriptor, Some(false) for different profiles,
and None for distinct equal-profile premise objects. Phase/intervener scope
is never supplied or inferred here.

BoundMarkerGuards retains the actual CorePacketSource, exact context, static
profile and copyable readings. Unsupported 04/05, reserved 12-before-17 and
unrelated types remain distinct. Revision mismatch and unsupported shape/selector
are separate from failed/unavailable checksum readings. It returns original
PacketInfo by borrow, including admission/recovery and both secondary readings.
Its validation checks actual PacketInfo pointer identity and exact context,
then freshly reconstructs and compares every reading/profile. No from_parts,
Clone/Default, caller success flag, packet reconstruction or owned snapshot.

MarkerProfile entries retain exact edition and source strings from #248's
fingerprinted table; the same R1b descriptor supplies the PDF hash/byte-order
citation. Reuse R1b's selection by making select crate-visible; no selection
algorithm or public API changes. Fixed-span extraction is a private pure helper
with four-byte stack scratch and checked counts, not a source-proof constructor.
It supports arbitrary DATA seams without a reference list, coalescing or copy.
Time fields remain raw. Selected core byte_valid and original DATA checksum
state give separate tagged readings, never a local checksum implementation.

Every view/reading is inline; no allocation or ledger mutation. The eventual
retaining producer must prepay its own controls/witnesses. Borrowed packet/views
cannot survive reuse, and no retained core credit or library I/O is added.
The actual host allocator gate and R2c source/prefix/phase consumption remain
separate. Registry activation waits on the owner's review export. R5's sealed
G\SHA exception remains reviewed verification work, never a marker shortcut.

## Test plan

Independent literals cover all 14 exact profiles and 256 raw version bytes,
absence, both FRMT flags, source/context identity and corruption seams; all
header marker types/revisions, both DATE lengths, Format2 selectors, original
CSDW/body spans, short/excess shapes and channel-use findings. Real readers
cover core-selected byte only, alternative word only, both/neither/absent,
reserved secondary words and DATA Absent/NotChecked/Verified/Mismatch.
A pure extraction oracle covers every partition with/without empty spans;
real two-block oversized DATA remains unsupported while all evidence survives.
No private counting allocator or library unsafe-policy change is claimed.
Run old/new targets unfiltered, and report actual mutant target counts.
