# E2 core-receipt payload transaction: concrete private factoring

Status: independently APPROVED as #232 at f78e0e3c, merged f38d3579.
Original baseline: #231 APPROVE 7080efab, merged 864ded42.
The original #232 PR changed docs and the requested E1 secondary-reading
corruption fixtures only, with no production implementation or public exposure. This is an independent
storage slice; it does not need or decide the pending host provenance answer.

Authority: the [approved owned-evidence contract](2026-12-01-owned-core-evidence-contract.md),
[bounded candidate correction](2026-12-01-bounded-candidate-witnesses.md),
[private E1 capture](2026-12-01-private-core-evidence-capture.md), ADR-0036 setup
copy A and memory A. Keep the signed join, cut, closure, ambiguity and governing
rules unchanged. The concrete factoring below is API/storage design, not a new
TMATS recovery interpretation. Missing semantics follow ADR-0033.

## 1. One private engine, two closed receipt payloads

Factor the existing private MappedCandidate by its inline receipt payload,
with two concrete constructions only: supplied evidence uses (); core-evidence
storage uses a private closed payload with Packet(OwnedCoreEvidence) and
NoPacketInfo alternatives. NoPacketInfo means no PacketInfo exists for this raw
observation, not a field-validity or record classification. Keep Receipt's
scalar event/scope/extents/pair ordinal unchanged, wrapped with its payload in
the stored text entry. The
three Option transition witnesses store that same entry type plus the existing
pair count and edge bits. There is no parallel evidence Vec or post-hoc archive.

No public generic, callback extension point, from_parts, adoption or payload
setter. Private raw storage may be parameterized, but the two constructors and
entry paths remain concrete; do not allow a caller to choose a flag that claims
core evidence was supplied. Supplied mode stores no PacketInfo and retains its
current sizeof/charge behavior (pin both pointer widths). Core mode charges the
actual larger entry and all three inactive witness slots at initial admission.
OwnedCoreEvidence is moved; no new Clone/Default or uncharged duplication.

For an operation with an actual CorePacketSource, Packet payload is mandatory
for every retained entry; a builder cannot discard that sideband by choosing
NoPacketInfo. Source-less supplied no-text observations must remain representable
(e.g. unknown channel), with explicit unavailable sideband, original facts and
scope. They are not relabelled as core-emitted packets or supplied with invented
PacketInfo. The source-less route cannot admit text or fabricate a successful
contribution. This is an API-support restriction, not TMATS invalidity: a
would-be contribution without its required source refuses operationally with
candidate unchanged, never a fabricated stop/EOF. Real error/partial-observation
production and qualifications remain an E3 review gate; raw absence alone does not establish the origin of an event.

Both instantiations must run real private operations and be exercised by tests;
merely compiling unused generic scaffolding is not core-receipt integration.
The existing supplied engine's tests remain acceptance tests, not fixtures to
replace with expectations derived from the refactor. Shared join preview, raw
text/map building and post-build pair validation remain one implementation.

## 2. Keep E1's borrowed source binding through the enclosing commit

#231 capture returns an unadmitted owned value after checking the reference
carried by its own builder. The enclosing transaction also needs to validate
that the receipt payload belongs to ITS receiving source. Do not infer that
association from equal PacketInfo bytes or numeric origin keys.

Factor a private source-bearing capture result in core_evidence, containing
both the actual borrowed PacketInfo reference and the validated owned evidence.
Its fields/constructor stay private there; no from_parts/Default/Clone. Existing
capture may delegate to this helper without changing its validation or public
surface (there is none). The enclosing builder carries this bound result until
its own validation. It checks ptr-equality to the expected CorePacketSource's
info and the complete known fields, using the E1 comparison, not Debug equality.
Only after the last check and budget commit does an infallible move discard the
temporary source reference and put OwnedCoreEvidence into the final receipt.
No source borrow, core packet, pool, block credit or persistent address remains.

Validate availability alternatives too: an actual receiving packet requires
bound Packet evidence; an explicitly source-less no-text input requires
NoPacketInfo. An unexpected alternative is a construction refusal, not permission
to discard sideband or fabricate a packet. NoPacketInfo carries no E1 capture
and cannot be used on the text-contribution route.

The private corruption seam must substitute an actual equal-content second core
packet/capture; matching bytes alone never bypass the receiving-source check.
If a seam lies about an unreported origin while supplying identical scalars,
scalar comparison cannot detect it; this is source-bearing construction
consistency, not authentication. Do not mint an authority wrapper from that limit.

## 3. Reserve the complete enclosing peak before either builder

The concrete initial charge is sizeof(the actual engine instantiation),
including state, sequence/entry Vec headers and three inactive Option witnesses.
For a text contribution, checked additional peak is:

`new text/map heap + replacement pair capacity * sizeof(pair)
 + replacement text-entry capacity * sizeof(actual stored entry)`.

Old pair/entry storage remains charged and live. New core evidence has no
nested heap at the pinned core version; its inline is already paid in the entry
slot. Never add a standalone OwnedCoreEvidence subtotal or retire one that was
never charged. Re-audit on pin changes, as #231 requires. Count, multiplication,
addition and retirement arithmetic is checked on native and i686.

Take ONE reservation of that full peak. Pass its actual borrow to the private
builder and E1 bound capture, then construct the new map/text, empty replacement
buffers and bound receipt payload privately. A live token enforces transaction
ordering, not correct sizing; the engine's concrete sizeof/capacity arithmetic
must prove the full amount. No capture before reservation, standalone snapshot
admission, pair publication or intermediate candidate mutation.

Validate original DATA-view association, pair consistency, source observation,
all pieces/blocks/ordinals and bytes as #227 does; retain its post-build
validate_pair call. Validate the bound core payload against the receiving source
and the receipt's observation as well. Then reconcile actual text/map/slot
capacities, check simultaneous peak BEFORE retiring only replaced old slot
backing, commit once, and perform only infallible owner moves/entry pushes/state
installation. Payload capture, pair copy or either buffer failure publishes
nothing, with all old pointers/capacities/receipts/witnesses and ledger identical.
Drop does not refund; release once for the whole final owner and explicitly retry.

For a state-changing no-text packet event, use a zero-additional-byte reservation
against already prepaid fixed storage before E1 capture. Validate all source/
payload association before commit(0), filling the fixed slot and installing
state. A source-less transition stores its explicit unavailable payload in that same
prepaid storage without inventing a capture. No heap builder, span list, piece
Vec or new ledger charge. This includes
first stop/unknown/barrier at zero headroom; combined facets retain one payload.
Unchanged-state no-text events and OtherChannel return their original events
without capture, reservation or candidate retention. All events still reach
the host; no summary/discard/archive policy is selected here.

## 4. Source/projection boundary is explicit, not silently upgraded

This is private storage coupling, not the complete packet adapter entrypoint.
Every Packet payload must come from the actual receiving CorePacketSource. Its
header channel/type/sequence and original packet offset must agree with the
retained observation; reject a mismatched association, never repair it.
Agreement is strict for a Packet payload: fields.channel, fields.data_type and
fields.sequence must each be Some(the corresponding raw header value), and
origin.packet_offset must be Some(info.offset), including Some(0) at offset
zero. None is a mismatch for all four because a complete core header provides
them. Do not fill, normalize or weaken missing observations. The other host
origin keys remain explicitly supplied; no recording/input/ordinal is inferred.
Preflight these header associations before preview/routing, including an event
that might be returned unretained, with no capture/allocation or ledger effect.
Recheck the association against the bound payload before enclosing commit.
Only unknown scope/FRMT/RCCVER evidence can supply a same-channel unavailable
barrier on this complete-header path; an unreadable header sequence belongs to
an explicitly source-less observation, not a Packet payload with None sequence.
raw_csdw and text_span still require the independent DATA-association checks
below; header agreement alone does not establish them. Keep
supplied recording/input/ordinal keys as supplied, not authenticated record IDs.
Core metadata does not establish FRMT/RCCVER decoding, reviewed binding or phase.
The existing supplied format/version/scope evidence stays explicitly supplied
until its real producer is reviewed; a PacketInfo payload cannot upgrade it.

For a text contribution the core-source/DATA association also needs proof,
not just equal lengths. Validate original nonempty text-slice pointers against
the current packet's actual CSDW-stripped DATA, preserve the four original prefix
bytes, and validate packet-relative span/piece geometry against core's DATA
ranges with checked offsets. No fixed 24-byte-header assumption, invented block
label, clamping or text coalescing. Unknown block labels remain unavailable.
If the planned storage code cannot prove an association, refuse that request;
do not expose a success type that postpones this proof to a caller promise.

Borrowed input lists already held/charged by the caller remain external input
owners during this private operation. Their existence does not implement a
complete atomic packet-to-candidate entrypoint. E3 must count/reserve any NEW
temporary reference-list/source-piece capacities in its full simultaneous peak
before they allocate. Calling #228's standalone list admission followed by this
engine does not prove atomic admission of the entire concrete E3 operation.
Review that lifecycle separately, and do not hide a second setup copy.

No unchecked projected observation, placeholder binding flag, same_record bool,
Complete enum or caller-supplied successful receipt supplies missing producer
proof. Raise underivable wire/semantic composition under ADR-0033 before code.
The enclosing storage's raw association checks are not record qualification.

## 5. Independent acceptance oracles and remaining gates

- Supplied instantiation: all existing text-copy/map/receipt/fixed-witness,
  scope, edge-mask, empty-pair-order, source/refusal and last-spare-slot tests
  remain. Its independently inventoried inline/entry charge is unchanged.
- Core instantiation: sizeof(full owner) and actual core-entry sizes are
  independently necessary before a panicking builder. Omit each charge component,
  try spare capacities, peak-only shortfall and all private failures; ledger,
  existing body/map pointers and full core payloads remain exact. Both real
  instantiations run; no test-only pretend core owner.
- Equal-content foreign core packet/payload, foreign DATA view, swapped source
  observation, bad header facts/packet offset, changed source geometry or changed
  evidence refuse before publication, with explicit relief/retry. Corrupt every
  SecondaryIntegrity reading independently, not only its stored word.
- Each contributing pair and retained transition has its original complete core
  payload, not the most recent packet's info. Independent literal packet/header/
  DATA fixtures pin ordering and ranges through empty pairs and slot growth.
  Reader/packet reuse and drop leave retained text/maps and evidence intact with
  zero core credits. Failed/unchecked checksums and unconfirmed admission remain
  evidence; they never filter candidates or invent cuts.
- Core no-text path: pre-start and sustained post-stop/interleaved calls, all
  three first facets, hidden barrier before stop, combined facets, full ledger
  and wraps; stable buffers, zero ledger growth and heap-builder tripwire.
  This private committed oracle is not an allocation-counter claim.

The HARD gate at the first public B1c/E3 exposure is unchanged: a committed
untimed alloc/realloc counter in a separate tests/ integration crate, without
weakening library forbid(unsafe_code) or adding a hidden public hook or new
dependency.
No public reachability can be accepted without that test. Whole standalone/
mounted-host Q9 additionally covers dispatcher, event handling, pool/refill and
bookkeeping. Independent disposable reviewer probes remain supporting evidence,
not committed counter tests or L3-PERF-009 acceptance.

The ADR-0033 host-provenance answer remains pending. No host summary, drop,
archive format or opt-in exemption from Q9 is implemented/selected. Return-to-host
alone does not fulfill INT-011 recording. Candidate storage can proceed without
that answer; complete host provenance and semantic record/governing use cannot.
No phase/revision identity, record eligibility, default, usable N or counter
pass follows from retained core info. INT-066 A remains out of scope for rewriting;
future recompute follows its signed complete-members/contiguous-1..k/no-unassigned/
within-own-range conditions exactly, with no insertion/renumbering and original
kept on refusal. All registry rows remain inactive pending the owner's export
and all freshness/interpretation/test gates. Review artifacts/hashes stay fixed.


## Original #232 executable scope

At #232, only the requested #231 corruption cases changed: byte_sum, word_sum and reserved
were independently altered in the existing seam, in addition to stored.
The matrix has 16 field corruptions plus the equal-content foreign source.
Production before cfg(test), public exports, manifests/lock, workflows and
registry/comparison artifacts remain unchanged. The concrete engine factoring
above requires review before its own tests-first implementation; this PR makes
no claim that core receipts are already coupled or that a counter gate is met.


## Original #232 validation

MSRV 1.85 full library: **147/147 passed**. All four compiled partial-secondary
mutants (stored only, omit byte sum, omit word sum, omit reserved) are killed;
each run included the full library and core_source integration target with no
positional name filter. Mutated source was restored. Stable Clippy across all
workspace targets/features with warnings denied, formatting, trace freshness,
whitespace and all 365 relative Markdown file links in changed files pass.
Production before cfg(test) is byte-identical to main 864ded42; manifests,
lock, workflows, public exports and registry artifacts are unchanged. No full
workspace rerun, allocation counter, implemented receipt coupling or public
exposure is claimed for this design/test-only slice.


#232 independently APPROVED at f78e0e3c, merged f38d3579: CI 46571103211
12/12 and CodeQL 46571100958 3/3. The reviewer re-killed stored-only,
omitted-byte/word/reserved and presence-only secondary comparisons. The strict
Some(header)/Some(offset) agreement clarification above is folded into the
[first private bound handoff](2026-12-01-bound-core-evidence-handoff.md), before
the generic engine implementation. No public allocator gate or host policy moves.
