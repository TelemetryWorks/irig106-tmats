# R2b implementation: borrowed record-input guard producers

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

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

BoundMarkerGuards retains the actual CorePacketSource, exact context, selected R1b descriptor, static
profile and copyable readings. The descriptor/context remain inspectable even
for unsupported 04/05 marker profiles. Unsupported 04/05, reserved 12-before-17 and
unrelated types remain distinct. Revision mismatch and unsupported shape/selector
are separate from failed/unavailable checksum readings. It returns original
PacketInfo by borrow, including admission/recovery and both secondary readings.
Its validation checks actual PacketInfo pointer identity and exact context,
then freshly reconstructs and compares every reading/profile/descriptor. No from_parts,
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

## Implementation validation

Eight new library tests pass. The all-code/flag/profile and marker matrices
reuse each actual packet across explicit contexts, preserving every combination
while avoiding repeated reader initialization. Tests also pin exact secondary-
header-aware CSDW/body spans, reserved bits/ITS availability, clock NONE,
foreign equal-content sources, equal-but-distinct contexts and all stored
reading/profile/descriptor corruption checks. Original sideband stays borrowed;
there is no owned snapshot or invented checksum evidence.

Twenty-six compiled mutants were killed in separate full-library runs
(214 tests each, no name filter): inverted/missing FRMT, version normalization,
missing join validation or premise identity; reserved-type/old-profile upgrade;
revision ignored; word/OR checksum selection; unchecked/mismatch promoted;
wrong DATE bit, selector bound, excess shape or endian; missing marker source,
context, reading, descriptor or profile validation; wrong ITS/reserved bits,
channel finding/offset; missing prefix-length check. Source was restored before
final checks. No integration mutation coverage is claimed.

MSRV 1.85 workspace/all-features: 767 tests pass, including 214 library tests and
16 doctests. Stable warning-denied Clippy/rustdoc, formatting, trace freshness,
439 relative links/13 anchors and git diff --check pass. No local i686 or
private alloc/realloc measurement is claimed. Original public candidate gate
runs unchanged in the workspace; whole-host acceptance remains future work.

Production changes outside the new private module: lib.rs adds only its private
mod, and R1b select becomes pub(crate) with the exact same algorithm. Public
exports, manifests/lock, dependencies, apps, workflows and registry artifacts
are unchanged. This is not R2c's trust composition, phase storage or closure.


## Independent review and R2c hand-off

#249 was independently APPROVED at `4e4db262c65d64da0dfccd4cac6ec3a27d59aaa3`,
merged `6917924e1de4cf316cbfee3023adb0b85a1170b3`. CI 46628137869 passed 12/12;
CodeQL 46628130169 passed 3/3 at that exact head. The reviewer independently
exercised 6048 real-reader packets and measured zero allocations across read /
validate_receiver; this is supporting review evidence, not a committed whole-
host allocation gate. Of 30 reviewer mutants, 27 were killed, two equivalent
core-invariant defences survived and one failed to compile. No open items.

Next is the [R2c trust-composition contract and coordinator questions](2026-12-01-phase-trust-composition-contract.md).
R2b's APPROVE covers independent local readings, not the pending phase policy.
No source/end/candidate authority or new joining predicate follows implicitly.
