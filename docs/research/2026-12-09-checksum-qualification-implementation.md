# Private checksum domains and flex-reference qualification

Implements merged [#287's option C](2026-12-08-checksum-qualification-contract.md)
on main `b8a88848`. SHA-256, a production Rust flex port and record-facing
verification/stamping remain deferred. No dependency, public item, Host field,
assessment reason, registry row or checksum eligibility rule is added.

## Domains and the frozen source port

`checksum_domain` admits a separate finite workspace. A recipe is whole raw
text or exactly one checked, nonempty in-bounds exclusion. It is mechanical:
the caller's annotation is **not** recognition of a G\SHA item, proof of
completeness, a usable stored value or permission to verify. The raw vectors
include first/middle/last/absent exclusions, a malformed value, projected-name
CR/LF, COMMENT-contained text, outside layout, NUL and high bytes.

The actual adapter implements the sealed source port for R3c's frozen
`Revision`, binding producer address, live owner address and never-reused owner
ID. An exclusive workspace loan carries the recipe through its final
receiver/source/extent check. The single cursor walks the original pair pages,
including empty contributors. It splits an overlapping chunk without restarting
at the prefix, copying text or traversing maps, receipts, frames or assessments.
Open owners cannot supply this port; no reusable coordinate is an input.
Compile controls pin exclusivity, lifetime, construction, non-Clone and absence
of a verification method. The actual-source allocator harness compiles the real
module, Span and budget in their **non-test configuration**, with no stubs or
hidden public hook. It measures query and admission separately.

The underlying rules remain RCC **106-24R1** Ch9 Table 9-2, MESSAGE
DIGEST/CHECKSUM, p.9-13; Ch6 §6.2.3.11 f p.6-22; Ch9 §9.4.2 p.9-2;
and INT-018/036/038. Packet-text extraction is tmats policy derived from
Ch11 §11.2.7.2 pp.11-50–51 and §11.2.1.4 p.11-11, not a quotation of Ch9.
The [accepted contract's source table](2026-12-08-checksum-qualification-contract.md#1-sources-and-exact-domains)
has edition/page-anchored originals. No header/CSDW/filler/checksum is added.

## Independent fixed artifacts

Commit `13bb80a4` checked in the 12 hand-annotated preimages, 65 published
NIST ShortMsg cases and 1,094 independent flex expectations **before domain
code**. Acceptance is read-only. The original NIST CRLF bytes are preserved
with `-text`; a CI hash failure caught Git's default newline normalization
before qualification proceeded. Source/file hashes and retrieval provenance
are in `tests/data/checksum/manifest.json`. Eleven additional weighted-word
traces have their own immutable artifact/generator manifest.

The standalone generator never imports/builds the crate or calls Cargo/rustc.
It cross-checked all 65 NIST cases and synthetic preimages using OpenSSL and
GNU coreutils 9.1's built-in gnulib SHA backend. The installed executable
matches the downloaded Debian arm64 package byte-for-byte; its published
buildinfo names that package hash and has no OpenSSL development/static
library package, and `readelf` lists only libc and the loader. Versions,
commands, package/buildinfo/source-control URLs and hashes are retained in
`backend-provenance.json`. This is published build provenance, not a claimed
local reproducible build or PGP-signature verification. Python hashlib is used
for file integrity, **not** as a purported second independent SHA backend.
The 65-byte case is explicitly tool-generated, not a NIST ShortMsg case.
There is still no Rust SHA kernel to validate or expose.

## Original flex reference and bounded CI

Only CI builds/runs original `bbaggerman/irig106lib`
`1e9c5d731566c20868e94d6617faa3e1f4d594a4`, tree
`4252c74595b6c7dec61a4f607ca503184591b6a0`. Before compilation the driver
checks that commit and all **13 compiled upstream file SHA-256 pins before
every gcc build**, including the sensitivity controls. After each build its
non-system `.d` dependency set must equal those 13 files plus the wrapper;
newly reached headers refuse. System compiler/libc headers are separately
identified and recorded. The full tree,
compiled dependency-file hashes, compiler/target/flags, locale, wrapper hash,
wire inputs, case identities, raw statuses, prepared lines, per-line values,
opcodes and totals are recorded in the CI artifact. The reference runs in its own job with `permissions: {}` and no
subsequent Rust tests in that VM; subprocesses receive only PATH and LC_ALL=C.
No upstream source is
vendored, modified, linked to Rust or called by FFI.

The wrapper includes the **unmodified original translation unit**, sets its
actual allocation context and calls its real `TmatsBufferToLines`, then the
active `SuTmatsLine*` signature API. Direct-line fixtures separately isolate
selection/arithmetic. It does not copy the preparer, invoke a tmats parser or
select the disabled raw-buffer API. C locale and four profiles (native/i686 ×
signed/unsigned char) must agree with **every one** of the 1,094 fixed case IDs.
No empty/skipped corpus is accepted. The original per-call unchecked mallocs
and leaks stay isolated in finite child processes: 256 MiB address space,
3 CPU seconds, 5 seconds wall time, 4 MiB output-file cap and no core dumps.
Allocation failure/crash is a qualification gap and stops the job, never a
numeric or semantic checksum result. Existing CI gcc/multilib tools suffice.

The source-derived model records CR/LF removal, C-string/NUL termination,
first-colon and semicolon tokenization, malformed/empty and unterminated lines,
whitespace and high bytes. Source reconstruction uppercases `name:value;`.
Bare COMMENT never contributes, even INC_ALL (the later missing-code filter);
COM and G/V/R filters are checked under all 16 flags. The repeated MPOC4 and
unfiltered DPOC4 are preserved, not repaired. Version 0 means 1; negative
versions retain their low-nibble opcode; versions above 1 refuse. High flag
bits are ignored/masked. INC_G includes G despite the header's opposite comment.
These are compatibility strings, **not registry definitions**.

The independent arithmetic is the mathematical weighted sum of little-endian
16-bit words (odd high byte zero), residues modulo 65535, then a per-line
sum modulo 2^32. Literal traces include the 32-bit wrap and storage seams
2049/2050/2051. No generic whole-document Fletcher implementation substitutes.
CI sensitivity controls change only the project's wrapper, leaving pinned
upstream bytes untouched, to prove missing preparation, ignored options,
stubbed/swapped results, normalization, deduplication and false-Fail output
are rejected. Qualifying this subset is not approval of a Rust flex port.

## Trust C and later consumers

Calculation tools emit only Calculated (raw, source/options identified) or
Refused(reason), rendered Unavailable. Recipe validation likewise retains a
specific refusal, with no Mismatch/Failed/Verified/Complete state. Missing,
changed or invalid evidence is not a negative semantic verification.

Core's Passed/Failed/NotChecked/absent DATA readings and secondary-header
checksums are unchanged in both directions. NotChecked means Unavailable,
not Failed. **Absent satisfies ADR-0042's DATA condition without inventing a
Passed state.** A raw result cannot upgrade SRCC eligibility; DATA Failed
cannot make raw text incomplete or force G\SHA mismatch. Real-reader tests
preserve the entire producer snapshot across these four integrity cases,
including the assessment's SHA and per-definition registry prerequisites.
No new variant is added to #286's eleven reasons or its 38 slots.

Format 4 (Ch11 §11.2.7.5 a/c and Table 11-34 pp.11-62–63) stays unconsumed.
It, DATA, secondary-header and flex carriers refuse as a raw TMATS domain,
even if byte/numeric values coincide. Supplying a raw byte fixture grants no
carrier association. OQ1 remains deferred, with coordinator option A the slice
position, not an owner decision. Later checksum facets must use revision,
structural ordinal, library version and reviewed registry basis; none is
implemented here. SHA/registry prerequisites never clear on calculation.

## Memory A and work

The separate workspace charges its source view plus Recipe, Parts, both Result
controls, Work and Admission. The backing text/pages are already owned/charged
and are not debited again. Reserve once **before** the factory, reconcile the
fixed actual peak and commit retained controls once with retired = 0. No
reservation escapes admission, no Drop refund and no exact/smaller fallback.
A failed/panicking factory leaves the original charge untouched. With these
borrow-only implementations planned and actual are equal; actual reconciliation
is deliberate defence in depth, not an independently reachable spare-capacity
case. The caller must explicitly remove/release an ended private query scope.
Host admission and Owner K remain byte-identical to main.

| Separate query control charge | Native (64-bit) | i686 |
| --- | ---: | ---: |
| Raw fixture workspace | 400 | 200 |
| Frozen R3c revision workspace | 400 | 200 |

These are independently summed `size_of` terms and literal target pins, not
allocator/RSS claims. Source framing remains the R3c descriptor's job. The
actual-source harness measures zero alloc/alloc_zeroed/realloc after admission;
its three positive controls include a realloc-only failure of `zero()`.
Q22 tests drop reader, buffer and pool before the real paged query.

Per explicit query, raw visits are **M+p**, radix work ≤ **p·L**, emitted chunk
transitions ≤ **p+1** and no source restart occurs (e = 0/1). The tests count
these separately from output bytes and compare exact output coordinates.
An owner with fixed bytes has identical work beside another owner's 4 versus
4,096 empty receipts. Existing counted dispatch and catalog-delivery helpers
also assert **zero checksum query steps** on packet/marker/unknown/terminal
paths, including first transitions and the long-history/Q floods. There is
no per-packet checksum calculation or new host work allowance.

## Validation and mutation evidence

The 34 domain mutants D01–D34 are killed. The committed maintenance driver restores
sources after every valid mutant and runs separate nonempty lib, actual-source
integration and doc scopes; only the killing scopes are credited. SHA kernel,
Rust flex-port and record-facing verify/stamp mutants remain **DEFERRED**,
not mocked or represented as closed by recipe/reference tests.

The [machine-readable domain report](../../scripts/checksum/evidence/domain-mutations.json)
records **separate, filtered** nonempty scopes for each mutant: 9 checksum-related lib
tests (including existing trust-C tests), one actual-source integration test and
29 doctests. It credits only killing scopes; no doctest kill is invented.
The allocation-only mutants are killed by the integration allocator window.
Domain arithmetic, over-withholding, refusal/reason mapping, all four wrong
carriers, final binding guards, source replay, debit/refund/preflight and all
three source identity terms have concrete failures. The maintenance driver
restores sources in `finally`, including on an invalid or surviving mutant.

Nineteen independent preparation/filter/arithmetic mutants F01–F19 are killed
by Python's read-only literal oracle assertions (including direct numeric
comparison without relying only on hash rejection). Each also ran separate
nonempty 9-lib/1-integration/29-doc Rust invocations, which correctly pass:
these mutations change qualification tools, not a Rust kernel. See the
[oracle report](../../scripts/checksum/evidence/oracle-mutations.json).
Changed/missing/empty artifacts, wrong source pins, skipped case sets and
malformed/status-swapped reference output are additional isolated refusal
controls in the seven-test Python suite. The original C runs only on CI.

Four additional directory mutants walk other-owner, receipt, frame or source-map
archives. Each fails in the lib scope; the one-leaf query's exact two descriptor
visits leave no padding for unrelated directory work. Their separate nonzero
lib/integration/doc results are in the same domain report. The eight CI wrapper
sensitivity mutants C01–C08 also fail independently in reference acceptance;
they are not represented as Rust test kills. The
[executed reference summary](../../scripts/checksum/evidence/reference-qualification.json)
links the full build/input/status/output artifact, and exact-head CI reruns it.

Initial local workspace baseline at `98b5234e`: **486 lib, 551 library integration, 5 CLI and
29 doc tests**, all passing (1,071 total). The additional Parts alias/non-Clone
compile controls passed in a separate actual-source integration rerun.
Seven Python qualification tests pass. The same-toolchain/all-features rustdoc
JSON comparison against main `b8a88848` is identical across **7,158 entries and
657 named paths**, including methods and synthetic trait implementations.
The committed graph comparison ignores only compiler IDs, source spans, docs
and link IDs; a changed public signature/trait shape changes its fingerprint.
#241/#256/#282 behavior and all existing public-host allocator gates are retained.
No SHA/provider, Rust flex-port, registry export or verify/stamp gate is closed.

## #288 review follow-up (C1–C3)

C1 expands the upstream pin set from three to all thirteen actually compiled
files, using the reviewer's independently checked hashes. Each hash is verified
before invoking gcc, and every normal/sensitivity build checks the exact
non-system dependency closure afterward. Ten Python tests include per-file
corruption/removal controls that never reach the mocked compiler, and
missing/extra/foreign dependency refusals. No original C is compiled locally.
The fixture manifest's source-pin and oracle-source metadata was updated;
**no expected preimage, digest, signature, trace or case set was regenerated**.
The weighted traces reuse the Python preparation/selection model and are
independent of the C reference, not a third independent oracle.

C2 excludes Python-only JSON/RSP artifacts from the published library package.
They remain repository CI inputs, while `domains.tsv` stays in the package for
both Rust `include_str!` test modules. Package count/size evidence follows
below after the dry run. No dependency changed.

C3 adds explicit raw and actual-paged positive controls for the query counter.
Each proves an exact delta of **4** (one recipe, two returned chunks, draining
None), then **5** after an additional fused call. These literal assertions give
the zero-query delivery checks sensitivity to a disabled counter. R14's
unfiltered lib kill and the final restored baseline are recorded below.

The dead-code allowance now applies only outside tests. Its removal trigger
is the first production checksum-domain consumer, recorded in ROADMAP. The
NIST response keeps its original CRLF/hash with `-text -whitespace`, so Git's
whitespace gate remains usable.

C2 package evidence: `cargo publish --workspace --dry-run --allow-dirty`
succeeds with **237 library files, 3.3 MiB (676.0 KiB compressed)**; the
separately retained `.crate` is **692,265 bytes**, versus the reviewed
729,949 bytes. Its only `tests/data/checksum/` member is `domains.tsv`.
The existing shipped-archive gate now enforces that exact set before running
its CLI tests. The CLI archive remains 9 files. No publication occurred.

R14 is killed in a separate **unfiltered** lib run: **486 passed / 2 failed**,
exactly the raw and paged counter-positive controls. Separate integration
(551) and doc (29) runs pass, as expected for this test-only instrument. See
[the R14 report](../../scripts/checksum/evidence/review-r14.json). Sources were
restored byte-for-byte. The earlier D/F reports remain historical **filtered**
kill evidence (their recorded command lines name the filters); they are not
represented as unfiltered runs.

Restored follow-up baseline: **488 lib, 551 library integration, 5 CLI and
29 doc tests** pass in the full workspace/all-features run (1,073 total).
The ten Python tests pass; formatting, trace-matrix and whitespace checks pass.
No production Rust instruction, field, layout, charge or public signature
changed in this follow-up (the conditional dead-code annotation is metadata).

## Dependency-only preflight hardening after #288

#288 is accepted and merged as `78c06162` (APPROVE at `3d379303`). The follow-up
adds a **gcc `-M` dependency-only pass before real compilation**, using the same
profile/preprocessor flags. All 13 upstream hashes are checked first; the
preflight dependency closure must equal those pins plus the wrapper. The
existing post-build `-MD` closure and hash checks stay load-bearing.

The extra-include control uses a valid synthetic header in the project's own
wrapper; no upstream file is edited. On CI it must produce a preflight list
containing the unexpected header, then refuse without either a binary or a
real-build `.d` file. No unexpected include reaches C compilation or execution.
The Python compiler-spy test separately pins this order without compiling C
locally. Existing post-build corruption controls force a valid preflight and
assert that the build is reached before the post-build refusal.

All 11 Python tests pass. Removing only the preflight closure validation is
killed by `test_extra_include_is_rejected_before_real_compilation`; the source
was restored. The isolated, no-permissions CI job and minimal environment
remain unchanged. No Rust source, public API, dependency, expected vector or
checksum-domain policy changes.

### Preflight missing-dependency sensitivity (#289 R1)

The compiler-spy control now removes each of the 13 pins and, separately, the
wrapper from the preflight list. Each case refuses after exactly one `-M`
invocation, with neither binary nor real-build `.d` file created. If a weakened
preflight reaches the fake real build, the spy supplies a valid post-build
list: this independently pins the preflight guard rather than reusing the
post-build refusal as its oracle.

All 12 Python tests pass under `python3 -I`. Q7 (preflight accepts missing
entries while still refusing extras; post-build equality unchanged) is killed
by all 14 subcases. The source was restored byte-for-byte. This follow-up changes
only the test and this evidence note; no original C was compiled locally.
