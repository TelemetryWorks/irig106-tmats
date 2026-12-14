# Current-route copy and traversal measurement contract

Status: **ACCEPTED** through #296, merged `b2bbfaaf` (reviewed at `044ebaa8`).
Implementation: [current-route harness](2026-12-12-copy-traversal-measurement-implementation.md).
The original contract base was main `5879efc9` (#295 merge).
No measurement, dependency, public API, optimization or throughput floor is
introduced here. Heavy runs belong in GitHub CI, never the agent sandbox.

Authority: L1-PERF-001/002, L2-PERF-001–003, L3-PERF-001–009,
[ADR-0036 copy A](../adr/0036-core-reader-and-borrowed-data-spans.md),
[ADR-0038 Q9/Q24](../adr/0038-owner-lookup-streaming-and-cli-policies.md),
[the original evidence requirements](2026-11-27-performance-evidence-requirements.md)
and [the setup-copy plan](2026-11-29-setup-text-copy-plan.md#sequence).
The original requirements do not pin the implemented paged/public route,
copy-counter categories, paired windows or a finite current-source run matrix.
This adaptation supplies those details without approving proposed ADR-0021.

## 1. Exact operation families

| Row family | Actual operation; scope of accepted evidence |
| --- | --- |
| Document ownership | TmatsDocument::copy_source and admit_source, SEPARATE rows: original text copy plus literal framing. Not registry/semantic parsing. No preconstructed document inside an ingest timing. |
| Flat candidate | #241/#256 CoreSetupCandidate::admit, try_append_packet and try_observe_packet fed by the real core reader. Use a declared, single-candidate-compatible stream; no claim that this API discovers every logical record or retires owners. |
| Paged public host | #282 Host::admit -> try_scope -> read_access/project -> Pending::try_apply through actual terminal, with the current paged producer, R3c freeze and structural assessments. Include setup-copy A, activation, retirement, locator/queues and required bookkeeping. |
| Core-only diagnostic | Same core WholePacketReader/PacketBuf and full wire, retaining no TMATS owners. A traversal baseline, NOT equivalent TMATS work, record discovery, or permission to remove setup copying. |
| Explicit view traversal | Separate post-ingest rows: document raw regions; flat text/range/map/receipt views; Host records and their text/range/map/frame/receipt/evidence views. Fully drain the declared views, including retired owners. Not dispatch work or ingest throughput. |

Use the real locked core/types dependencies, explicit layout/session premises
and core-default DATA verification. Record all policy flags; opt-outs are not
silently substituted into the baseline. No trust/qualification is upgraded
for performance. No local packet reader, fake ingress, alternate producer,
stream reordering,
source-less fallback, or new public measurement hook. Flat/paged comparison is
limited to their common fixture subset and names their different semantics;
no ratio presented as equal-work speedup where the work differs. Existing
#256 flat growth-repair obligations remain open, whatever its measured rate.
Private building blocks are attributed through these routes, not substitutes
for the public host. L1-PERF-001 is read/find work: #291 private replay,
#293 TmatsDocument::write_to and future #294 public qualified replay are ALL
out of scope. Replay measurement belongs with the owner-held #294
implementation, not this baseline. Checksums, registry lookup/validation and
CLI rendering are also outside this measurement.

## 2. Authorized fixtures and independent work oracle

Only generated SYNTHETIC bytes and existing in-repo synthetic fixtures.
No private/local recordings, new sample downloads or data from another machine.
Fixture generation and hashes happen outside measured windows. Freeze a
checked-in recipe/manifest before timings: literal bodies, source fingerprint,
wire/text sizes, packet/header counts, fragment ordinals, channel/sequence/SRCC
schedule, per-owner original text, expected regions/maps, phase/retirement/Q
changes and terminal/refusal qualifications. Derive these from hand-checked
fixture schedules/base literals, never production parser/producer output.
Do not recreate core's packet-finding algorithm to compute the oracle.

| Mandatory family | Cases and independent distinctions |
| --- | --- |
| Standalone text | Repeated opaque A:b; units at 4 KiB, 256 KiB and 4 MiB; empty, layout, malformed, controls/high bytes and unterminated suffix variants from existing fixtures. Literal bytes/physical region inventories, not valid-field claims. |
| Single logical owner | 2, 128 and 8,192 setup fragments, empty contributors included, plus other-channel ordinary traffic and actual core EOF; fragments are not records. Include a multi-span/refill-boundary packet. |
| Interleaved lifetimes | At least two long histories; append, new-owner activation, seal, free-first membership reuse and terminal. Include SRCC 0/1, continuous per-channel sequences, gaps, nonclean tails, and logical S distinct from append target. |
| Static Q | Adapt the existing 4,096 silent-link / 65,536 ordinary-delivery wire fixture with A=0 to public Host, preserving real core wire and its later owner on channel 0xfffc (4,097 logical owners total). Same-channel resolution touches only its channel; terminal closes remaining links once. Follow changes with zero-change deliveries. |
| Refusal/retry | Exact preflight refusal and late actual-capacity refusal, state/ledger unchanged, same Pending plus explicit relief/retry once. A refused/partial scan is never a completed whole-wire rate. |

Physical byte geometry follows existing cited builders: RCC 106-24R1 Ch11
§11.2.1.1 pp.11-5–10, §11.2.1.4 pp.11-11–12 and §11.2.7.2 pp.11-50–51;
Ch9 §9.4.1/2 p.9-2 supplies physical text syntax. Opaque example names assert
no dictionary meaning. INT-011/034/035/045/048 and the accepted route fixtures
supply joining/framing/qualification policy, never a reference tool's output.
Check small literal cases first, then closed-form repetitions of those cases.
The old #279 unknown-delivery
loop uses DeliveryScope::unavailable_unknown_for_test, not real core packets.
Keep that private diagnostic as an untimed D1 regression; never put its
synthetic observations into a public-Host wire-rate numerator/denominator.
The flat route ends at actual core EOF without fabricating a candidate
terminal API or a phase/record verdict it cannot return.

The timed matrix has EXACTLY 36 cells: document copy/admit at all three text
sizes (6); flat single-owner at all three fragment counts (3); Host single-owner
(3), interleaved lifetimes (3), static Q (1); core-only over those same seven
Host wires (7); and explicit view walks over the three document, three flat
and seven Host results (13). The document walks use admit_source results,
not copy_source results. The three flat cells use the IDENTICAL three
single-owner wires as the Host cells, hence core-only covers those too.
Interleaved scales have 2/64/4,096 owners with
2/128/2,048 receipts on EACH of the first two owners before subsequent reuse;
at the largest scale, 2 * 2,048 + 4,094 = 8,190 fragments, leaving only
two fragments for additional continuations under the 8,192 cap.
The remaining byte/qualification
variants and refusal/retry probes are untimed acceptance controls, not missing
timed cells. Freeze exact body sizes/chunks and ordinary-traffic schedules in
the implementation manifest before its first CI timing, within these rules.

Before accepting ANY sample, check full consumed extent, original bytes,
item/fragment/logical-owner counts and qualified outcomes against the manifest.
Use an independent ordered byte/entry accumulator, black_box the real outputs,
and perform complete byte/state comparisons outside the timer. An accumulator
alone is not a correctness oracle. Wrong/early-empty/first-setup-only results
invalidate a sample even when its elapsed time looks good.

## 3. Timed boundaries and paired observations

Baseline is a native release-profile informational IGNORED test harness,
explicitly invoked by CI, not Criterion. Reuse the actual-source private-probe
and separate test-allocator mechanism already used by #291 where needed;
normal library forbid(unsafe_code) and public exports stay unchanged. No new
Rust dependency, committed manifest/lock change or benchmark crate. Compile
once per source/configuration, not once per case; compilation and
fixture construction are outside timers. Fingerprint copied source and record
every measurement-only hook/probe delta; do not time a rewritten kernel.
The copied-source probe must use Cargo --release with the workspace release
profile mirrored in its temporary manifest, not #291's direct-rustc debug
build. Archive the actual verbose rustc invocations and resolved settings:
opt-level=3, codegen-units=1, lto=fat (workspace lto=true), panic=unwind,
debug-assertions=off and overflow-checks=off. Validate against Cargo.toml and
record target/features, dependency build configuration and ambient flags;
omitted default flags must still have a recorded effective value. A direct
rustc build is not accepted unless all these settings and release dependency
artifacts are shown equal. A mismatch is invalid measurement, never a release
latency. These are the [Cargo release defaults](https://doc.rust-lang.org/cargo/reference/profiles.html#release)
plus the existing [workspace profile](../../Cargo.toml) overrides.
No profile/manifest change to the published crate is authorized.

The SAME measurement build, fixture, core policy, budget and operation run with
counters disabled for timing, then enabled in an untimed paired pass. Retain
identical result/qualification checks for both. Disclose disabled-but-compiled
hooks/allocator-wrapper overhead; never call it compiled-out instrumentation
or an exact production-binary latency. Collection/formatting, counter resets
and report allocation are outside the timer. Hooks must not add production
Host/Owner fields, change managed charges or alter nonmeasurement behavior.
Instrumentation must be nonallocating inside observation windows and have
sensitivity controls. Prepay tracking storage outside the windows from the
maximum fixture inventory; tracker overflow must fail, never drop events.

Ingest timing starts BEFORE owner/reader/pool/context admission and ends after
the accepted terminal/result plus its observable tallies. This includes premise
resolution once, mandatory setup copies, framing, metadata/index growth and
phase work. Input acquisition here is a resident byte slice/Cursor, NOT disk
I/O or a cold-cache claim. Oracle validation and teardown are excluded and
labelled; report teardown separately, without summing unrelated medians.
Use fresh owners, reader, buffer, pool and ledger per operation, including
repetitions: ADR-0044 permits one input per Host. Do not amortize admission,
borrow another run's context cache, or hide setup work in warm-up.

View rows start with the declared state already ingested; identify their
separate byte/entry denominators and iterator/range selections. Fully consume
each selected byte/entry; include the small observation fold in the scope.
No per-delivery archive enumeration disguised as explicit view traversal.
A core-only rate must stay labelled core-only, never full tmats traversal.

## 4. Copy, allocation, work and retention definitions

Let W be supplied recording bytes, S the sum of successful setup TEXT lengths,
D supplied standalone text bytes, and P the delivered packet/observation count.
Also report actually consumed wire extent, attempted text bytes and output
entries. Empty text contributes a fragment/receipt, but zero payload-copy bytes.

| Untimed counter/category | Definition and policy check |
| --- | --- |
| New standalone source | Actual bytes written by document source-copy operations; D for a successful ownership construction. Framing visits are not copies. |
| New setup text | Actual owned payload writes from current-packet text spans; S in a successful no-refusal scan. CSDW/header/filler/checksum bytes must not enter this category. |
| Old retained text | Bytes recopied/materialized from already retained text during ingest or borrowed views: zero under the current routes. Moving Vec headers/descriptors is metadata, not text. |
| Other packet payload | Explicit tmats copies of non-setup payload: zero. Do not relabel core's necessary transport-to-pool Read transfer as forbidden tmats copying. |
| Core transport/metadata | Read transfer bytes and descriptor/scalar work, separately named, never pooled into setup-text copies or a hardware memory-bandwidth claim. |
| Allocation | Separate alloc/alloc_zeroed/realloc/dealloc calls and requested sizes; live/high-water requested storage with pairing, by initialization/setup/non-setup/view/teardown window. Retained capacities and managed charge are separate quantities. |

Copy counters fire at actual copy/materialization sites, not text_len or input
visits. BEFORE compilation/timing, mechanically check a committed reviewed
inventory over the exact copied library/probe/harness source closure. Pin the
complete file set, per-file hashes/totals and per-site location, call fingerprint,
category and counter hook. Inventory copy_from_slice, extend_from_slice,
to_vec/to_owned/clone of byte containers, Vec/Box From<&[u8]> (including into),
write/write_all into Vec and io::copy; include byte-iterator extend/collect
materialization too. Conservatively list ambiguous clone,
From/into/write calls too and explicitly classify nonpayload sites; no silent
exclusion based on guessed types. Include generated source and macros; refuse
any source form the inventory cannot account for. This uses no new Rust parser
dependency. Reviewed fingerprints cover manual loops/aliases and same-count
site substitutions as well as named primitives. Unknown file/site/hash/count
or missing attribution FAILS CLOSED before the measurement child runs.

Do not regenerate expected inventory from candidate source at run time. A new
site (even a nonallocating copy into reserved storage) requires reviewed
attribution plus an updated pinned inventory. Recheck copied source before
execution and record hashes/deltas with artifacts. Sensitivity inserts such a
new copy_from_slice/extend_from_slice site with no allocator event and proves
preflight refusal. Site removal/substitution and unknown generated files must
also refuse. This mechanical check, rather than the allocator or final bytes,
covers the previously invisible new-copy case.

Use allocation checks independently for one pre-sized payload-buffer
construction per nonempty text-copy attempt and zero-allocation borrowed
views. An allocator cannot observe arbitrary memcpy; neither counter measures
allocator-internal relocation, private overhead or memory-bus traffic. Keep
that uncertainty explicit. The site inventory is a reviewed source boundary,
not permission to claim a hardware-copy count or trust arbitrary dependency
internals. Runtime sensitivity must independently exercise counters/gates via
declared test seams after a valid inventory check; a fingerprint rejection
alone is not proof that a Q9 or copy-byte assertion is load-bearing.

For refusal, count actual attempted/discarded copies separately from committed
text. Preflight budget refusal must copy zero text; a late refusal may copy
text that is discarded. Count its explicit retry separately: do not falsely
assert S total across refusal+retry, or hide the failed attempt in a success
rate. No automatic retry, buffered refused source or fabricated EOF.

Memory A remains ledger == independent live inventory at checkpoints, including
peak old/new coexistence and prepaid controls; no new Drop refund or nested
debit. Report test input/report/instrumentation storage outside that production
ledger, not as bounded RSS. Q22 remains zero retained core credits: drop the
reader/buffer/pool, then verify original retained text/maps/receipts still work.

Q9: the existing real-host windows and all three allocator entry points remain
load-bearing. Report cold initialization/setup separately; measured steady
non-setup paths include actual reader/refill/host bookkeeping, after declared
initialization. No allocations may be hidden as reporting, warm-up or another
thread. Keep existing first-boundary no-text allocator gates too; stop/report
upstream allocation instead of silently shrinking a window. Positive controls
must expose alloc, alloc_zeroed AND realloc, including a realloc-only defect.

D1: preserve the existing strict raw/page/phase/catalog/freeze/assessment bounds
with independently computed changed-target sets. Report counter values alongside
source dimensions; no A or total-Q allowance in the catalog-only subtotal,
no history scan hidden in freeze/snapshot work. Flat-route work is separately
reported, not granted the strict route's asymptotic guarantee. View/archive
walks are output-sensitive explicit queries, never a dispatch allowance.

## 5. Finite CI plan and artifacts

Owner-authorized cadence amendment, 2026-12-14 (practicality audit D): the
heavy job is ON-DEMAND ONLY in separate on-demand.yml, with the literal guard
`github.event_name == 'workflow_dispatch' && inputs.copy_measurement`.
This supersedes #296's main-push-only cadence. It runs neither on PR nor main
push. PR/main CI retains the same small untimed inventory/oracle/counter/
classifier controls. The measurement job is NOT a required status context.
Making it required needs separate owner/coordinator ruleset action.
Manual runs can qualify a selected branch before merge: record its exact
source and parents, run ID and all 36 completed cells. The accepted main
baseline remains historical evidence, not silently replaced by a branch run.
Compare its matrix, byte hashes, flags and gates, with timings still report-only.
See [run commands](../../scripts/measurement/README.md#on-demand-operation).
No schedule is added; run before releases and deliberate performance reviews.

Freeze the 36-cell matrix/hash before its first timing: at most 16 MiB wire,
4 MiB text, 8,192 setup fragments and **4,097 logical owners** per input.
The last bound allows static Q's 4,096 links PLUS the later 0xfffc owner;
interleaved cells still use at most 4,096 owners and 8,190+2 fragments.
The public-Host adaptation keeps real core packets, not unknown-hook events.
Retained setup uses the existing configurable Memory-A budget, recorded
explicitly (512 MiB default, never a new production default).

Initial native Ubuntu 24.04 plan: Rust 1.100.1, release profile, default std,
two build workers, one child at a time; two unmeasured warm-ups, five timed
observations and one paired untimed observation = EIGHT operations per cell.
All use fresh state. Replace the unjustified 20-second cap with a 300-second
external child wall cap and a 2 GiB address-space ceiling. Its scope is the
ENTIRE cell: fixture generation/hashing, tracker initialization, all eight
operations, complete oracle checks, teardown and result serialization.
Compilation/tool setup are outside the cell and capped separately at 10 min.

Planning allowance: eight passes over at most 16 MiB = 128 MiB input work;
at a deliberately conservative 1 MiB/s that is 128 s. Allow another 128 s for
bounded metadata/framing, allocator/tracker work, generation/oracles/teardown,
then 44 s scheduling/startup margin: 300 s total. This is a generous experiment
allowance, NOT a proven runtime bound, minimum rate or performance policy.
Metadata/flat work may take longer; classify that honestly as incomplete.
The suite runner has an additional 15-min wall cap, leaving 5 min for artifacts
within a 30-min outer job. A cell timeout stops dispatching new cells; label
remaining cells NotRun, retain partial diagnostics and upload on failure.
Cleanup targets only owned children/process groups, never global pkill/killall.

Timeout, runner/resource interruption, unexpected execution failure or missing
output is Incomplete/Infrastructure (runner exit 2), NOT Copy/Q9/D1 failure.
A witnessed policy/correctness violation is PolicyFailure (exit 1); unknown
sites/counter/window/build mismatches are InvalidInstrumentation (exit 3).
Only complete valid evidence exits 0. The optional job can be red for incomplete
evidence without claiming the library violates a policy. Timing values remain
report-only; do not infer zero work/counters from killed or unresolved cells.
No automatic retries/extensions/background loop; caps or matrix changes need
a reviewed run-plan update, never post-hoc removal of slow cells. Heavy work
runs only in GitHub CI; local checks stay lightweight.

Record source HEAD and checkout/merge parents, CI run/job/attempt URLs, rustc -Vv,
Cargo/target features and target-cpu, OS/architecture/runner image/CPU, fixture
hashes, commands, scope/mode, raw durations plus min/median/max, actual consumed
work and paired counters/inventory. Report W-based and S/D-based rates with
explicit units (decimal Mbit/s versus binary MiB/s); no division by zero or
infinite rates when text is empty or clock resolution is insufficient.
Resolution-limited rows have unavailable timing and do not count as timed
baseline coverage; do not silently extend their sample counts.
The artifact format is internal evidence, not a new public/CLI schema. Cite
completed matching-head CI run IDs in the implementation record; an ignored
test, job declaration or older-head pass is not executed measurement evidence.

Keep manual jobs in separate on-demand.yml, with no names colliding with
required checks. ci.yml keeps its normal per-change triggers, never dispatch
skips that could satisfy required contexts. Add on-demand.yml deliberately to
#292's closed filename inventory (seven files); the three inert release bodies
are unchanged. Their checker does not body-check CI/tool workflows: review and
zizmor guard them. Reuse existing SHA-pinned actions;
any new tool/action needs a reviewed SHA/hash pin, not an install-script pipe.
No workflow publishing authority or repository settings change.

No idmptmat execution or new external reference build in this slice. It would
need its own pinned/qualified build, same authorized inputs, resource plan and
completion/extent proof; #288's checksum-function qualification is not an
idmptmat qualification. Record NotRun, never a speedup ratio. Private/sample
and reference comparisons remain OPEN under L1-PERF-001/L3-PERF-006; synthetic
baseline evidence does not close the full performance/release gate. Historical
100 Mbit/s is comparison context only, not an approved pass/fail floor.

## 6. Pass/fail and sensitivity

The report records GITHUB_REF/GITHUB_REF_NAME as ref/ref_name. Its
accepted_baseline flag requires refs/heads/main as well as a completed full
matrix; branch qualification always reports false. Superseding the historical
accepted baseline still requires explicit human review.
A baseline is accepted only when all 36 cells complete with valid observation
windows/build/site inventory and the independent work oracle. Incomplete or
invalid instrumentation is not policy failure and is not accepted evidence.
The following mapping is normative; report-only fields never decide a policy
verdict. All timings/rates are informational, including slow completed runs.

| Family/window | FAIL gate (completed, valid observations) | REPORT ONLY / not applicable |
| --- | --- | --- |
| Document ownership | Extent/bytes/regions oracle; new source copy == D, old-retained/other payload copies == 0. admit_source: ledger == independent inventory at live checkpoints, explicit release/no Drop refund. | Initialization/setup allocations and work. copy_source is unbudgeted: report its storage inventory; do not invent a managed-ledger guarantee. |
| Flat ingest (three cells) | Oracle and actual receipt/qualification scope; successful no-refusal new setup copy == S, old-retained/other payload == 0; ledger == inventory; Q22 post-reader/buffer/pool-drop views. | ALL flat ingest allocation/work counts, including #256 growth behavior. Q9 is NOT applied to these candidate cells; no whole-host or strict-D1 claim. Existing #241/#256 correctness tests/obligations are not waived. |
| Host single/interleaved/static-Q paired passes | Oracle; no-refusal setup copy == S, old-retained/other payload == 0; ledger == inventory; Q22 post-drop views; existing strict D1 bounds; STEADY non-setup alloc == alloc_zeroed == realloc == 0. | Initialization/setup allocation counts and timings; they are outside the steady Q9 window and separately labelled. |
| ALL 13 view rows, including flat views | Byte/entry/qualification oracle; alloc == alloc_zeroed == realloc == 0; old-retained/other payload copies == 0. Budgeted source stays consistent with its live inventory. | Output-sensitive traversal work and timings; flat INGEST's report-only rule does not exempt flat VIEW allocation. |
| Core-only (seven cells) | Actual input extent/packet/core-integrity oracle only; a valid attributed window. | All core-only allocation/copy/work/time observations; no TMATS owner, Memory-A, Q9 or record-discovery claim. |
| Refusal/retry controls (untimed) | Expected refusal, same-Pending/state/ledger snapshots; preflight copy 0; explicit retry once. Attribute late discarded copies per attempt, not against successful-only S. | Discarded-plus-retry aggregate bytes, reported separately from committed text. |
| Teardown | Existing ownership/release invariants still hold; no new Drop refund. | Teardown allocations/work/durations; no new zero-allocation teardown rule. Compare live ledger/inventory before destruction and after explicit caller release, not a transient unreleased charge after Drop. |

Q9 in this matrix is the public HOST only; no flat allocation is silently
relabelled Host work. Conversely a Host steady window cannot be excused as
#256. There is no ns/byte, latency, setup-allocation or speedup threshold.
Harness/oracle/report allocations or tracker storage growth inside a window
invalidate the measurement; do not subtract them or blame the library. The
declared NONALLOCATING counter-recording events inside the paired window
are expected and are not contamination.

| Must-fail mutation (both directions) | Required sensitivity |
| --- | --- |
| Skip/duplicate later fragment, owner, byte or terminal; invent work | Manifest extent/counts, exact original bytes and qualifications disagree |
| Replace ingest with prebuilt output or move setup copy/admission outside timer | Explicit timer-boundary trace and actual operation/copy-site audit fail |
| Add a second text clone/coalescing (including an uninstrumented copy into existing capacity) or copy non-setup DATA; remove required owned copy | Mechanical file/site inventory refuses a new/unattributed site even with no allocation; declared runtime fault seams separately trip copy-byte/lifetime oracles |
| Copy or allocator counter becomes a no-op or double counts | Known one-copy/empty-copy controls and independent three-entry-point allocation controls fail |
| Hide failed-copy/retry work, auto-retry, or refund retained storage | Per-attempt trace, same-Pending snapshots and independent ledger inventory fail |
| Walk archive/Q per delivery or hide history in freeze/assessment | Existing route counters fail despite acceptable timing |
| Report zero/partial/timeout/reference NotRun as full traversal or speedup | Artifact validation rejects outcome/extent/scope mismatch and zero denominator |
| Drop a mandatory/slow case or instrument a rewritten kernel | Frozen matrix/source fingerprints and required cell/result inventory fail |
| Count core transport or header/CSDW/filler bytes as tmats setup text | Known W/S/domain-range control keeps those categories separate; changing only observer attribution is InvalidInstrumentation, not a production Copy-A verdict |
| Move harness/oracle/report allocation or tracker growth inside a window | Empty/zero-allocation operation with an injected observer allocation rejects the window as InvalidInstrumentation; never subtract it or call it a Host Q9 failure |
| Flag known flat #256 growth as Host Q9 failure | Flat-ingest classifier control with positive allocation/work counts remains report-only; the corresponding Host steady-allocation control must fail Q9 |
| Treat runner slowness, timeout or clock resolution as policy failure or zero work | Valid slow completed trace remains report-only; timeout and resolution-limited controls are incomplete/unavailable with partial/unknown counts, never PolicyFailure or fabricated zero |
| Present disabled-hook/allocator-wrapper timings as production latency | Build/probe manifest and report-label control require the instrumentation-overhead qualification; false production label is InvalidInstrumentation |
| Flag a late refusal's discarded S plus retry's S as forbidden double copying | Per-attempt control accepts one discarded S then one committed S (total 2S), with state preserved; a second copy WITHIN either attempt still fails |

Owner questions (ADR-0033): **none for this measurement-only adaptation**.
It applies existing copy/allocation/ownership policies; it selects no semantic
rule, owner performance budget, new dependency or scanner architecture. Any
such choice discovered during implementation returns for decision separately.
After this docs-only PR, STOP for review/merge. No implementation or heavy
measurement is authorized by a passing docs CI run.
