# Strict D1 slice: shared continuation and incoming-only frame pages

Status: private implementation for independent review after #272, merged
43286bf0. This is a clean boundary WITHIN
[#271's integration plan](2026-12-03-strict-framed-append-integration-contract.md),
not acceptance of the entire strict route. No production producer calls this
new stage yet. No retirement or public host is introduced.

## Scope and authority

The byte transition is the existing literal rule: IRIG 106-24R1 Chapter 9
§9.4.2 p.9-2 and [INT-035](../INTERPRETATIONS.md#int-035). A real semicolon
ends a region; its FIRST colon separates name/value. A trailing suffix retains
raw bytes but no components. Fragment seams and an empty append have no
framing meaning. The cached original prefix uses the existing
[INT-037](../INTERPRETATIONS.md#int-037) marker detector, without decoding,
stripping, whitespace skipping or semantic qualification. No interpretation,
requirement ID, trust composition, export or registry activation changes.

This slice factors the flat sequence reader's byte transition into one private
kernel and uses it in the actual incoming-only paged frame stage. The flat
reader keeps its fields, layout, Debug output, errors, fused behaviour and
public interface. The contiguous `FramedRegions` code is UNCHANGED as the
independent oracle. #241 public items/lib.rs/mapped/public.rs and #256's flat
pair/receipt storage, growth, charging and behaviour stay unchanged. mapped.rs
adds only a private module declaration; its existing kernel bodies are intact.

The stage is metadata composition, not a second assembler: it owns NO text,
pairs, receipts, channel state, phase evidence or summary recipient. Its source
is the incoming original Format1Data/pieces/observation and the actual privately
copied ProvenancedSetupFragment. It reuses E3b's `validate_pair` AND
`validate_source`, including exact bytes and original per-pair map/source facts.
It does not replace Mode/header/core association validation by the enclosing
E3b caller, or derive authoritative observations from caller labels.

## One shared scanner, no old-source replay

The shared `sequence_framing::kernel::State` holds absolute suffix start/end
and its first-colon RELATIVE offset. The flat reader starts it at its actual
cursor. The private paged stage starts empty with its real owner and only
continues the owner-bound cached state; there is no import or lazy cache rebuild.

Frame preflight checks the new extent/generation and scans ONLY the original
incoming text spans. Format1Data has already checked the DATA length and removed
the FOUR logical CSDW bytes once, across seams. Short DATA fails before a frame
plan exists. Build scans the privately copied NEW pair and the original NEW
source in parallel, comparing every full descriptor and final cache. A fresh
scan of ONLY that copied pair then compares its full syntax against the ACTUAL
new retained page entries, using a fixed-directory staged lookup. It never
walks an old frame/pair/map/text prefix or rescans the old unfinished suffix.

The <=4-byte original marker prefix extends only from new bytes while shorter
than four, then freezes. The prefix and hidden colon remain paid inline
controls. Empty TEXT still increments the contribution generation but changes
neither frame backing nor cache. This is not a no-text packet/receipt reduction;
those dispatch paths stay outside frame preparation and require integration.
A raw scan end or suffix is neither a core EOF nor a seal/Complete finding.

`Batch::generated` looks up only new retained entries: fixed edge directory,
then at most one radix path, or the inline old-leaf tail. It has no old-store
reference and rejects old/out-of-range ordinals. Independent residue tests
compare every staged new value, enforce the lookup bound and preserve the old
store. Page occupancy remains 16, including allocator-overcapacity cases.

## Ownership, full peak and atomic publication

The frame plan holds `&mut Frames` continuously through prepare/finish/apply.
No caller can mutate/move the receiver while that loan exists. Prepare checks
the cached before-state and generation before building; finish checks them
again plus actual page receiver identity and the shared pair/source validator.
Prepared holds the original source AND an immutable incoming-pair loan through
combined-peak validation. Finish ends those source/pair loans; Ready holds only
the frame receiver, owned new pages and validated scalar cache. After the
ENCLOSING commit, apply performs only the reviewed page moves/cache publication.
No frame method reserves/commits a ledger or consumes a caller-owned pair.

The enclosing caller must prepay FramePlan and post-finish Ready controls (or
include them in its full peak). The reported planned/actual frame peak replaces
the raw Batch<FramedRegion> header with the complete PreparedFrames header ONCE.
If a future enclosing ready already embeds that header, subtract it once from
both peak terms. Actual page capacities/slack remain in retained backing; never
subtract them as a header. Pair/text/map/input/recipient/index controls and
backing are separate coexisting terms owned by the enclosing transaction.

The TEST driver prepays its explicit fixed controls (Frames + FramePlan +
ReadyFrames). It makes ONE reservation for the frame prepared peak AND the
shared new pair heap/inline control, then builds, checks the combined actual
peak while the pair is live, finishes, commits frame backing + the actual
standalone pair once, and applies. It returns that charged standalone pair.
Most fixtures explicitly drop/release it; the flat differential adopts it only
into its existing public comparator OUTSIDE the frame operation/counters. This
is not the future strict pair-page install, and there is no production flat
mirror or text adoption. Root wrap retires nothing; Drop refunds nothing.

Actual type sizes are measured/pinned, not inferred by halving native values.
The i686 values first come from the target compiler's emitted layout constants;
the unchanged i686 CI job executes the same assertions and prints them.

| Frame control | 64-bit bytes | i686 bytes |
| --- | ---: | ---: |
| Frames (includes cache + page-store header) | 120 | 60 |
| FramePlan | 304 | 176 |
| PreparedFrames (includes Batch<FramedRegion>) | 10,040 | 2,900 |
| ReadyFrames (includes Batch<FramedRegion>) | 9,840 | 2,776 |
| TEST fixed control sum, excluding transient Prepared | 10,264 | 3,012 |

These are NOT an invented new producer inventory or RSS guarantee. The future
real enclosing ready/owner must be counted from its own actual instantiated
layout; these test controls cannot be relabelled as that producer.

## Evidence and bounded work

The counted window includes the shared pair builder/new map checks, original
source/frame preflight, copied build, fresh staged-descriptor validation,
source/cached receiver finish and page/cache publication. Page Work counts
radix reads/writes, slot requests/header/item moves; the existing input counter
counts actual new-byte/map/source passes. The ceiling is
`128 * (m + d + (t+1)*L)`, L=usize::BITS/4+1, for incoming bytes, original DATA-span PLUS map-piece
descriptors (including empty/CSDW-only spans), and newly terminated frames. It is per operation, NOT amortized. The
independent expected peak, whole-source/original-map/report oracles, reader
I/O and caller-owned input admission are OUTSIDE this component window.
Consequently this is NOT the whole-host or whole-producer counter gate.

Evidence exercises the ACTUAL production frame stage, not the earlier model:

- All length-0..5 words over colon/semicolon/high-byte/text, all partitions and
  empty appends, checked at every extent against unchanged contiguous scanning.
- Literal suffix/colon and marker seams, including every DATA/CSDW seam; hidden
  colon stays hidden until a real terminator and the prefix never skips bytes.
- Four independent 65,536-success tiny streams (semicolon-free, colon-rich,
  all terminators and short fields), plus empty-text floods with unchanged frame
  roots/capacities/charge. A separate REAL reader stream has 65,536 packets.
- One source with 131,074 new frames and a REAL Chapter 10 packet with 65,537
  new frames, wrapping several root levels under the same stage/reservation.
- 96 REAL-reader flat/continuation differentials after each copy. The flat
  comparator is also checked against a separate pre-refactor byte loop and
  unchanged contiguous scanning; maps are checked at publication and flat copies survive reader/pool drop.
- Independently counted planned-minus-one refusal before a PANICKING pair
  factory at leaf/root boundaries; retained-fit/combined-peak-refused actual
  spare-capacity injection with exact rollback/retry and retained inventory.
- Last-new-frame failure AND unwind, plus a built frame with the right raw
  span but wrong colon syntax: fresh validation refuses with old roots/cache/
  generation/charge and caller pair pointer unchanged. Cache/generation/source/
  foreign receiver faults at prepare/finish also refuse before publication.

## Remaining clean boundaries — D1 is still OPEN

1. Factor the shared E3b transaction/read ports, then retain actual pairs AND
   receipts on pages alongside this frame stage, with incoming per-pair source
   maps. Preserve existing modes/charges and actual-ready receipt proof.
2. Integrate that strict candidate with ActiveIndex, the #272 split loan,
   source routing, ADR-0043 recipient/P and recent-seal publication under ONE
   full enclosing peak/commit. No archive scan or old-source replay.
3. Review the WHOLE-path oracle/counters, including sustained no-text/receipt
   floods and actual rescan/suffix replay/frame-prefix-copy/one-slot pair AND
   receipt growth/old-map-replay mutants failing its COUNTERS. This frame-only
   slice cannot certify pair/receipt or old-map paths that do not yet exist.

Retirement/actual slot-reuse re-pin and the first public host API WITH its
whole-binary tests/-crate alloc/alloc_zeroed/realloc gate stay later slices.
The #271 release gates are unchanged. No public reachability is authorised.

### Component mutation discrimination

Separate focused library-target runs (`--lib setup_sequence::mapped::framed`,
no individual-test filter) start from twelve passing tests. Nine compiled
production mutations are killed. Three fail the explicit per-operation work
assertions: a full old-frame rescan in planning; an old-suffix-length work loop;
and a copy/read of every old frame header before apply. The suffix-sized
injection is honestly a WORK analogue: this interface has no old byte source to
replay. Actual producer old-byte/old-map replay injections remain in the OPEN
whole-path gate above; no component result substitutes for them.

The other six are: skipping fresh staged syntax comparison; omitting original
pair/source validation; omitting the actual prepared-control peak; skipping
finish's cache/generation validation; choosing the last colon; and resetting the
cached marker prefix. Each fails the source/shape/peak/association or independent
oracle assertions. All mutations are restored before final verification.

Final local verification: 926 workspace tests pass (372 library, 16 library
doctests), as do clippy with `-D warnings`, formatting, Rust 1.85 workspace
check, trace matrix, relative links/anchors and `git diff --check`. The unchanged
CI matrix must verify the same final head, including macOS/i686, before delivery.

## Follow-on whole-path composition

The [strict producer integration](2026-12-03-strict-paged-producer.md) consumes
this stage with actual pair/receipt/owner/index/recipient publication. It removes
the redundant original/copy parallel scan and generated drain (F7/F13); fresh
descriptor/cache and original-source validation remain. Its whole-path derived
byte/radix bounds supersede the component 128x envelope for D1 acceptance.
