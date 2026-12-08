# Private registry-independent paged assessments

Implementation candidate for the [accepted #285 contract](2026-12-08-paged-structural-assessment-contract.md),
merged as `5c328767`. This is not registry-dependent R4/R5, public assessment
exposure, an eligible-record capability or full provisional-use acceptance.
The #241, #256 and #282 public surfaces stay unchanged.

## Source and classification

The existing incoming-only frame continuation maintains a fixed structural
cache: substantive bytes (everything except `;` and SP/00–1F/7F), last non-layout
byte/offset, first high byte, first physical missing-colon/empty-name finding,
and first field-NUL/internal-name-omission locations. Original bytes, maps and
physical frames remain authoritative. No old suffix, source map or frame is
replayed. INT-037 marker detection precedes layout projection at text offset 0.
Authority: 106-24R1 Ch9 §9.4.1–2 p.9-2 and signed INT-034/035/036/037.

Only actual supported ASCII binding permits ASCII structural classification.
Empty/padding/semicolon-only text is Incomplete/no substantive attributes,
not inferred truncation. Substantive unterminated suffixes keep located cuts;
malformed and high bytes remain substantive. XML, absent/unsupported format
and leading markers retain distinct reasons plus physical facts. Their raw
suffixes are not classified as ASCII attribute cuts. Known independent cuts
remain separately blocking; no such cut is inferred from a missing delimiter
under an unavailable interpretation.
The ordinary input-start label, recovery inventory, resource refusal and DATA
integrity do not fabricate leading loss, cuts, completeness or adoption.

Signed INT-034/048 mechanically establish aggregate Ambiguous for actual
same-channel sequence/FRMT/RCCVER disagreement at a substantive semicolon
boundary. The first retained actual stop supplies the source; ordinary
same-channel headers prove a gap without a SetupJoinCheck,
including the modulo-256 boundary. A continuous first ordinary stop is not
skipped in favor of a later packet. No later favorable packet replaces it. A cut beside ambiguity retains
its full blocking force. After a seal, the mapped intervening preview keeps
header-only fields, while the first late-link resolution also retains the
actual packet's CSDW. When their complete origins match and the packet ordinal
is available, assessment uses that same first packet's fully read observation.
It does not use a later resolution from a different origin to reinterpret the
first stop. The no-first-stop fallback remains defensive; no independently
reachable fallback-only path is claimed.

The `Structure::Cut` arm in the ambiguity predicate is unreachable: `build()`
derives Cut and the last non-layout byte from the same bytes, while the
predicate also requires a terminal semicolon. It is retained as defence in
depth. The renderer seam injects `structural_split` directly and does not make
that predicate arm reachable.
Positive role 31 retains the possible-premature-seal
reading only on otherwise terminated substantive ASCII; it cannot establish
otherwise-Complete/SHA/QI prerequisites. All semantic use stays blocked.

The closed 11-reason enum has the contract's exact renderer strings. Typed
missing-prerequisite details distinguish leading proof, SHA, QI and governing
requirements; requested field assessment is per physical item AND capability.
Every snapshot records `NonePending`, rendered with the library version.
There is no registry entry point, data import, name recognition or default
cardinality. Inactive/prototype/guessed definitions cannot enter these ports.
Future static registry metadata is a library-version event, potentially partial;
its separate additive facet may not consume or supersede structural slots.

## Immutable versions and source-bound publication

Each retained owner physically embeds EXACTLY 38 `Option<Snapshot>` slots,
charged at admission in BOTH incoming and page layouts where they coexist.
Bound: initial + 32 monotone role bits + three first join facets + first recent
uncertainty/resolution. Coalescing makes at most one version per delivery;
real traces need not emit all 38. Count, occupied-slot and exhaustion guards
refuse before commit; no wrap, eviction or late allocation exists.

Only the initial freeze or a changed relevant reducer input prepares a snapshot.
Summary counters, handoff counters and generic events are excluded. Historical
payloads never mutate; direct ordinal lookup derives explicit supersession.
Source references are owner-local role/facet coordinates into immutable first
witnesses, never a mutable generic event. Getters suppress evidence not yet
present in a historical version. The live context S/T envelope is labeled
separately from historical closure and evidence.

Initial planning consumes the actual staged R3c proof's read-only projection.
It does not call the frozen-revision getter early. Later plans borrow the actual
frozen owner. All three producer paths stage assessment scratch beside the
phase plan, validate receiver/count/slot/version/cache/source before the existing
single commit, then publish only fixed scalar writes. Failure/unwind clears
scratch and preserves the same Pending/Result/ordinal for one explicit retry.
No reservation is retained between attempts. A view holds the actual R3c
revision and live owner borrow; moves before borrowing need no pointer fixup.
Equal bytes and reused membership slots supply no assessment identity.

## Memory and counter inventory

These are measured managed-control layouts, not an ABI/RSS promise. No storage
is freed: ledger equals independent recursive inventory, with R=0 and no refund.
All pages, text, input temporaries and enclosing controls remain in setup's ONE
full-peak reservation; actual capacities are reconciled before its ONE commit.

| Control | Native bytes | i686 bytes |
| --- | ---: | ---: |
| Snapshot / physical slots | 200 / 38 | 104 / 38 |
| History (38 slots + count) | 7,608 | 3,956 |
| Assessment prepared plan | 416 | 216 |
| Borrowed assessment | 40 | 20 |
| All assessment query headers | 272 | 140 |
| Producer root | 56,048 | 37,880 |
| Host inline | 56,056 | 37,884 |
| Owner K | 38,176 | 25,516 |
| Strict operation/root controls | 114,480 | 73,456 |
| Initial strict + public controls | 124,000 | 79,180 |

Q <= retained owners <= floor(charged/K) still holds after retirement, with no
Q<=A assumption. The prior [R3c inventory](2026-12-08-paged-immutable-revision-handoff.md#memory-a-and-work)
is historical; this table supersedes it on 2026-12-08.

The structural-cache counter counts one fixed transition per incoming byte.
At most three incoming passes occur on append; new-owner preflight adds one.
There is no old-byte term. The shared existing whole-path raw/page/phase
counters and the catalog-only q_changed counter remain mandatory.

The isolated relevance ledger prices 12 fixed comparisons per visited owner:
count/current slot, frozen projection, role mask, three join facets, two recent
facets and three key equalities. Delegated raw/radix work is bracketed too.
Its allowance is 12 times the independently derived A/changed-Q/S union,
never all retained owners. The separate snapshot guard covers prepare,
validation AND publication, including delegated source/page work: exactly
3*(f+c) fixed metadata operations, with ZERO work for unchanged targets and no
visited/A/Q/history allowance. Actual snapshot writes equal independently
expected f+c before the first query; the existing commit audit catches early
writes even if later restored.

## Executable evidence and scope

The assessment tests contain a contiguous byte oracle outside counted work,
literal reason/rendering tables, per-reducer version and immutable-history
oracles, all partition seams, XML/unsupported/unavailable format seams,
positive/negative first resolution, all role-bit seams, physical 38th/one-past
storage seams and last-target source/count/receiver/version/cache tampering
plus unwind on the same Pending. The existing actual-source compile harness
adds positive assessment ports and E0502/E0505/E0599/E0451 misuse controls.

Existing counted floods now assert assessment work as well: >=65,536 tiny/empty
appends, many-frame/root wraps, multiple long histories, and 4,096 silent links
with 65,536 ordinary plus 65,536 unknown deliveries at Q>A. The independent
non-retiring/reference and public/private comparisons preserve all existing
public results at independently normalized headroom. Both ledgers keep their
own inventories; new admission costs are not hidden.

The SAME `tests/public_core_host.rs` global allocator counts alloc, alloc_zeroed
AND realloc. Its first multi-freeze/terminal windows now execute initial
assessment publication. Additional windows include the actual first late
negative resolution at zero headroom and the first positive TEXT follower.
Positive role 31 requires an actual setup receipt (#267): its text/page admission
is a setup window, not a claimed zero-allocation no-text delivery. Assessment
slots need no backing on either path. Pinned core packets always have a readable
header channel; unknown-channel evidence remains the existing private scalar
seam, tested with first/repeated uncertainty and isolated counters, without a
new public hook. It uses the same fixed assessment transition exercised by the
whole-host allocation windows. Owned evidence/text survive reader/buffer/pool
destruction (Q22); no core lease or second text copy is introduced.

## Mutation evidence

All **81/81** fault injections are killed; no invalid build is counted as a
kill. Each ran as a separate library invocation, integration invocation and
full doctest invocation, with sources restored after each. Allocation-only
faults are killed by the actual public allocator binary; private classification
faults need not affect public results.

| Probe family | Count | Evidence |
| --- | ---: | --- |
| T01–T16: over/under assessment | 16 | ASCII/XML/marker scope, high-only bytes, malformed/layout boundaries, preserved cuts, ordinary gaps/rollover and first-stop precedence; no Complete/Valid or inactive-registry consultation. |
| R01–R15: unavailable reasons | 15 | All 11 exact reason strings independently swapped, plus open/pending/XML/unsupported/unavailable source mappings. |
| V01–V14: immutable versions | 14 | Every role/join/recent input, no generic churn, initial/last target, current advance, old payloads, supersession and no search past first negative resolution. |
| B01–B14: bounds/publication | 14 | Physical/reported 37-slot faults, corrupt/occupied/exhausted slots, foreign receiver, final count/cache/source validation on all paths, omitted writes and premature writes restored before return. |
| W01–W09: work | 9 | Pair/receipt/map/suffix/history replays in relevance, preparation, validation or publication; archive walk. All fail the concrete counters. |
| M01–M05: memory | 5 | Uncharged controls, double charge, refund, temporary-peak commit and omitted full-peak slot. |
| A01–A03: allocator | 3 | First-transition alloc, alloc_zeroed and **realloc-only** faults fail the no-text windows. |
| NC01–NC05: character cache | 5 | SP is printable internally; exact control runs need printable immediate survivors and a genuinely internal position; high bytes/edge padding cannot fabricate omission findings. |

Selection boundaries (all baselines nonzero):

- Library: `cargo test -p irig106-tmats --all-features --lib assessment::tests
  -- --skip initial_and_late_snapshot_work --test-threads=2` (17 tests).
  M05 instead selects `complete_peak_precedes_every_factory_at_payload_and_outer_page_boundaries`
  (one test); W09 selects
  `retirement_end_to_end_4096_silent_links_and_65536_deliveries_have_no_archive_work`
  (one test). The long-history case runs in the unfiltered baseline below.
- Integration: `cargo test -p irig106-tmats --all-features --test public_core_host
  structural_first_boundary_and_late_negative_resolution_have_no_allocator_entry_calls`
  (one test).
- Docs: `cargo test -p irig106-tmats --all-features --doc` (29 tests,
  reported as 4 executable and 25 remaining controls).

The allocation faults show `(alloc, alloc_zeroed, realloc)` of `(1,0,0)`,
`(0,1,0)` and `(0,0,1)`, respectively. The archive walk fails the whole-path
page counter (`2580 > 2578`) without changing output. W01–W08 fail the isolated
relevance/snapshot bounds. B12 publishes then restores the old slot before
return; the actual write/commit-order audit still fails.

The physical-37 probe adjusts the Host inline compile-time pin for that altered
layout so the literal physical-capacity/runtime oracle, rather than an unrelated
compile failure, kills it. The scalar 38th/one-past seam is storage/guard
coverage, not a claim that a real trace emits 38 versions.

Final local unfiltered runs, each separate: **472 library**, **555 workspace
integration** (550 library + 5 CLI) and **29 doctests**, all passing. i686
all-test compile check, MSRV 1.85 workspace check and all-target Clippy pass.
The native inventory pin also executes successfully under Rust 1.85. The
existing CI job executes and prints the i686 pins; local i686 evidence is a
compile check, not a claimed i686 runtime pass. The trace matrix is regenerated.
`cargo-semver-checks` 0.52.0 against merged #285 (`5c328767`), assuming a patch
release, passes all 235 applicable checks (44 skipped): no semver update required.
No exported item/signature or #241/#256/#282 public surface changes.
Registry export/owner comparison, registry-dependent field assessment, public
exposure and full provisional consumers remain open. No owner-policy question
or wider approval is inferred.


### #286 R1–R3: distinguish cuts from post-seal CSDW disagreement

The four `cut_plus_*_is_not_structural_ambiguity` tests use the real reader
and V24R1 producer, independently covering pre-seal/post-seal sequence gaps
and RCCVER changes. Owner 0 keeps the exact `0..3` cut from `A:b`, no
structural split, aggregate `Unavailable(PendingReviewedRegistry)`, and a
visible blocking cut. Each case is a separate test, so a failure in an earlier
case cannot hide a vacuous later one.

`postseal_rccver_change_uses_the_same_first_packet_full_observation`
uses `time`, `setup(7,0,1,"A:b;")`, `time`, then a continuous setup with
RCCVER 13 rather than 14. It pins the header-only first stop and the full
resolution to the same origin/ordinal, then requires a new immutable snapshot
with ClosedTerminated / Ambiguous and no rewriting of the original version.
Before the fix this test fails because the available CSDW change is withheld.
The existing first-ordinary-stop test prevents looking past a different,
earlier packet for a later gap.

The R1 follow-up's original post-seal RCCVER case was vacuous: the old
first-stop priority hid the disagreement. The corrected same-packet reading
makes its semicolon guard meaningful; it is now tested independently.

Focused mutation evidence after the correction:

- S01, removing the semicolon guard, fails each of the four cut tests in its
  own one-test library run. An additional unfiltered run reports 473 passed
  and exactly those four failed. Separate integration (550) and doc (29)
  invocations pass under the mutant, as expected for this private route.
- Removing CSDW disagreement from the split decision fails the new positive
  post-seal test in its own library run. Separate integration and doc runs
  again pass. Source is restored after each mutation.

A scratch before/after public dump extends the in-PR public/private real-reader
corpus to 3,000 deterministic cases with empty, terminated, malformed, high-byte
and cut text, channel-local sequence counters, markers, pauses, zero-headroom
refusals/retries, terminals and capacities 1/8. It prints all public values
compared by that test plus every reading's full accessor tuple and apply
results. The 1,740,671-line dumps are byte-identical (SHA-256
`36f4bb787ccce846fea7cbcfd5733b144349b3283e5688b74bef3dee3ec55827`).
Scratch instrumentation is removed. Rustdoc JSON before/after is identical
with source spans excluded (7,158 index entries and 1,624 paths); no public
signature, item or trait implementation changes.

The clean workspace baseline after restoring all scratch/mutation source
passes in separate unfiltered invocations: 477 library, 555 integration
(550 library + 5 CLI), and 29 doc tests. Formatting, all-target/all-feature
Clippy, trace matrix, diff whitespace and relative links also pass.


### #286 R4: format-only disagreement

`preseal_format_only_change_at_semicolon_is_structurally_ambiguous` and
`postseal_format_only_change_at_semicolon_is_structurally_ambiguous` are
separate real-reader tests. They change only the format flag to XML on the
same channel at sequence +1, keeping RCCVER 14 and SRCC unchanged. Both assert
that owner 0's ASCII `A:b;` stays ClosedTerminated and gains structural
Ambiguous, with no cut. The post-seal test pins the full resolution to the
first stop's origin and checks version 1, supersession and the unchanged
version-0 payload. No incoming XML interpretation is inferred: the fact being
assessed is the change at the retained ASCII owner's semicolon boundary under
signed INT-034/045/048.

R2f removes only the format comparison, retaining RCCVER comparison. Each
new test fails in a separate one-test library invocation. The additional
unfiltered mutant library run reports 477 passed and exactly those two tests
failed; separate integration (550) and doc (29) runs pass. The production
file is restored byte-for-byte after the probe; this follow-up changes only
tests and documentation.

Clean separate unfiltered workspace baselines pass: 479 library, 555
integration (550 library + 5 CLI), and 29 doc tests. Formatting, all-target
Clippy, trace matrix, relative links and diff whitespace checks pass.
