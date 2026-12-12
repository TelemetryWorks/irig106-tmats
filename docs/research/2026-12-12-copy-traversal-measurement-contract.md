# Current-route copy and traversal measurement contract

Status: **PROPOSED — docs only**, base main `5879efc9` (#295 merge).
Stop for review/merge before implementing the harness or running timings.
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
for performance. No local packet reader, fake ingress, alternate producer, stream reordering,
source-less fallback, or new public measurement hook. Flat/paged comparison is
limited to their common fixture subset and names their different semantics;
no ratio presented as equal-work speedup where the work differs. Existing
#256 flat growth-repair obligations remain open, whatever its measured rate.
Private building blocks are attributed through these routes, not substitutes
for the public host. Public replay remains owner-held; writing, checksums,
registry lookup/validation and CLI rendering are outside this measurement.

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
| Static Q | Adapt the existing 4,096 silent-link / 65,536 ordinary-delivery wire fixture with A=0 to public Host. Same-channel resolution touches only its channel; terminal closes remaining links once. Follow changes with zero-change deliveries. |
| Refusal/retry | Exact preflight refusal and late actual-capacity refusal, state/ledger unchanged, same Pending plus explicit relief/retry once. A refused/partial scan is never a completed whole-wire rate. |

Physical byte geometry follows existing cited builders: RCC 106-24R1 Ch11
§11.2.1.1 pp.11-5–10, §11.2.1.4 pp.11-11–12 and §11.2.7.2 pp.11-50–51;
Ch9 §9.4.1/2 p.9-2 supplies physical text syntax. Opaque example names assert
no dictionary meaning. INT-011/034/035/045/048 and the accepted route fixtures
supply joining/framing/qualification policy, never a reference tool's output.
Check small literal cases first, then closed-form repetitions of those cases. The old #279 unknown-delivery
loop uses DeliveryScope::unavailable_unknown_for_test, not real core packets.
Keep that private diagnostic as an untimed D1 regression; never put its
synthetic observations into a public-Host wire-rate numerator/denominator.
The flat route ends at actual core EOF without fabricating a candidate
terminal API or a phase/record verdict it cannot return.

The timed matrix has EXACTLY 36 cells: document copy/admit at all three text
sizes (6); flat single-owner at all three fragment counts (3); Host single-owner
(3), interleaved lifetimes (3), static Q (1); core-only over those same seven
Host wires (7); and explicit view walks over the three document, three flat
and seven Host results (13). Interleaved scales have 2/64/4,096 owners with
2/128/2,048 receipts on EACH of the first two owners before subsequent reuse;
keep total fragments within the cap below. The remaining byte/qualification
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
Rust dependency, committed manifest/lock change or benchmark crate. Compile once per source/configuration, not once per case; compilation and
fixture construction are outside timers. Fingerprint copied source and record
every measurement-only hook/probe delta; do not time a rewritten kernel.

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

Copy counters fire at the actual copy/materialization sites, including fragment
copy helpers and document construction, not merely text_len or input visits.
Maintain a reviewed site/category inventory; unknown allocations/materializing
paths must be attributed before accepting the result. Cover exactly one pre-sized payload-buffer construction for a nonempty
text-copy attempt and borrowed-view zero-allocation with the allocator as an
independent check. An allocator cannot observe arbitrary memcpy, and neither
counter measures allocator-internal relocation, private overhead or memory-bus
traffic: retain that uncertainty explicitly. New materialization requires new
attribution; an uninstrumented site is not evidence of zero copying.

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

The implementation must freeze the exact matrix/hash before its first timing:
the 36 required route/fixture/scope cells above;
at most 16 MiB wire, 4 MiB text, 8,192 setup fragments and 4,096 logical owners
per input. Retained setup uses the existing configurable Memory-A budget,
recorded explicitly (512 MiB default, never a new production default).

Initial native Ubuntu 24.04 plan: Rust 1.100.1, release profile, default std,
two build workers, one measurement child at a time; two unmeasured warm-ups,
five raw timed observations and one paired untimed observation per cell.
Warm-ups use fresh state too. Each cell runs in an owned child with an external
20-second wall timeout and a 2 GiB address-space ceiling; compilation is outside
that child limit. Cleanup targets only that owned child/process group, never
global pkill/killall. Outer job deadline 30 minutes; no auto-extension, retries or
background loop. These are private experiment safety caps, NOT a throughput
floor. Missing/timed-out/failed cells stay distinct and invalidate a claim of a
completed full matrix; upload diagnostics even on failure. Change a safety cap
only through a reviewed run-plan update, never discard slow cells after seeing
their times. Run heavy work only in GitHub CI; local checks stay lightweight.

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

Add the measurement job to existing ci.yml, retaining #292's closed filename
inventory and the three inert release workflows. Their checker does not body-
check ci.yml: review and zizmor guard it. Reuse existing SHA-pinned actions;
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

Pass means the full declared matrix completes with the independent work/byte
oracle, existing copy/ownership/Q9/Q22/D1 rules and trustworthy paired counters.
There is NO ns/byte, latency, allocation-for-setup or speedup threshold here.
Measured slow behavior is reported, not optimized or waived by this PR.

| Must-fail mutation (both directions) | Required sensitivity |
| --- | --- |
| Skip/duplicate later fragment, owner, byte or terminal; invent work | Manifest extent/counts, exact original bytes and qualifications disagree |
| Replace ingest with prebuilt output or move setup copy/admission outside timer | Explicit timer-boundary trace and actual operation/copy-site audit fail |
| Add a second text clone/coalescing or copy non-setup DATA; remove required owned copy | Copy-site ledger, text-construction allocation check, lifetime/byte oracle fail |
| Copy or allocator counter becomes a no-op or double counts | Known one-copy/empty-copy controls and independent three-entry-point allocation controls fail |
| Hide failed-copy/retry work, auto-retry, or refund retained storage | Per-attempt trace, same-Pending snapshots and independent ledger inventory fail |
| Walk archive/Q per delivery or hide history in freeze/assessment | Existing route counters fail despite acceptable timing |
| Report zero/partial/timeout/reference NotRun as full traversal or speedup | Artifact validation rejects outcome/extent/scope mismatch and zero denominator |
| Drop a mandatory/slow case or instrument a rewritten kernel | Frozen matrix/source fingerprints and required cell/result inventory fail |

Owner questions (ADR-0033): **none for this measurement-only adaptation**.
It applies existing copy/allocation/ownership policies; it selects no semantic
rule, owner performance budget, new dependency or scanner architecture. Any
such choice discovered during implementation returns for decision separately.
After this docs-only PR, STOP for review/merge. No implementation or heavy
measurement is authorized by a passing docs CI run.
