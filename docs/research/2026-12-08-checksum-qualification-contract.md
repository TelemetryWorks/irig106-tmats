# Private checksum-domain and flex-reference qualification

Status: ACCEPTED in #287, merged as `b8a88848` (APPROVE at `15d08f98`).
Option-C implementation and evidence: [#288 record](2026-12-09-checksum-qualification-implementation.md).
The [checksum analysis](2026-11-28-checksum-domain-development-analysis.md)
and [flex acceptance](2026-11-27-flex-compatibility-acceptance.md) establish
policy but leave the concrete reference API, executable oracles and paged
revision boundary unqualified. This contract covers that prerequisite slice,
not record-facing verify/stamp, registry activation or checksum-based adoption.
Authority remains [ADR-0014](../adr/0014-tmats-checksums.md),
[ADR-0029](../adr/0029-transactional-edits-and-checksum-stamping.md), signed
[INT-018–021](../INTERPRETATIONS.md#int-018),
[INT-043](../INTERPRETATIONS.md#int-043),
[ADR-0038 Q15](../adr/0038-owner-lookup-streaming-and-cli-policies.md), and
[ADR-0042 trust C](../adr/0042-phase-trust-c.md).

**Coordinator selection: option C.** This slice implements only the checked
domain recipes, independent vectors and pinned flex (Fletcher32) reference
qualification. The SHA-256 half is **DEFERRED**: no `sha2` dependency and no
in-crate SHA-256 primitive. A production Rust flex port is also outside this
reference-qualification slice. Later calculation/workspace/consumer obligations
below are not permission to add those kernels now.

## 1. Sources and exact domains

Baseline rules below are RCC **106-24R1**. Earlier edition availability is
not inferred from RCCVER; retain the historical limits in the analysis.
The Chapter 6, 9 and 11 PDFs were checked against the archive
[manifest at `10719995`](https://github.com/TelemetryWorks/rcc-106-standards/blob/10719995d63426c2fe62d1548acb21ae0238b44c/manifest.toml); hashes match the analysis: Ch6 `762d9634…b8c893`, Ch9
`dfc5ebfb…740cb`, Ch11 `0f63792d…6d263e`. Page numbers below are
printed pages; links select PDF pages.

| Domain rule | Source / authority |
| --- | --- |
| Standard digest covers the original TMATS text, with only the recognized checksum item's raw name-through-`;` interval omitted, inclusive. The packet-text extraction boundary is the separately labelled tmats policy below. | Ch9 Table 9-2, MESSAGE DIGEST/CHECKSUM (`G\SHA`), [p.9-13, PDF 19](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=19); Ch6 §6.2.3.11 f, [p.6-22, PDF 28](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter6.pdf#page=28). |
| With no checksum item in an established complete document, the whole raw text is the domain; no placeholder is inserted for computation. | Directly Ch6 §6.2.3.11 f p.6-22 ("if present") and Ch9 Table 9-2 p.9-13 (exclusion); no INT-019 interpretation is needed for absence. |
| Preserve case, controls, layout, comments and every byte outside the exclusion. Leading layout before the first contributing G/g stays hashed; internal projected-name omissions stay inside its raw interval. Never find an exclusion by substring search inside another value. | Ch9 §9.4.2 [p.9-2, PDF 8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=8) and Table 9-2 p.9-13; signed INT-018/036/038 supply the projection/location interpretation, not a rewrite rule. |
| Algorithm 2 is SHA-256; canonical spelling is `2-` and 64 lower-case hex digits. Projected value interpretation does not alter hashed bytes. | Ch9 Table 9-2 p.9-13; Ch6 §6.2.3.11 f p.6-22. Upper-case comparison, zero-padded designators and placeholder behavior are signed INT-020/043, not extra standard wording. |
| A defined exclusion can coexist with a malformed stored value. Duplicates, damaged compatible names, cuts, blocked interpretation or unestablished completeness cannot be turned into authoritative verification by a raw hash. | Signed INT-018/019/021/034/048 and L3-SUM-001–005 interpret the preceding standard rules; the standard does not select a duplicate winner. |
| **tmats extraction policy, derived:** the Format 1 text domain excludes CSDW, primary/secondary header, filler and packet checksum. Core supplies the CSDW-stripped owned-text port; no packet-range reinterpretation is added here. | Ch11 §11.2.7.2 pp.11-50–51 and §11.2.1.4 [p.11-11, PDF 19](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=19); this is a mapping of packet structure to Ch9's TMATS-file rule, not a quotation of Ch9. |
| Packet DATA checksum covers the packet body (including its CSDW) plus filler; it excludes primary/secondary headers and the checksum itself. Secondary-header checksum has a separate header-only domain. Neither is G\SHA. | Ch11 §11.2.1.4 p.11-11 and §11.2.1.2 c p.11-10; consumed only as core evidence under ADR-0042. |
| Computer-Generated Format 4, FRMT `000 0100`, is a separate SHA2-256 carrier: 32 binary bytes after its own CSDW, calculated IAW Ch6 §6.2.3.11 f, with each 32-bit portion big-endian. The Ch6/G\SHA note relates binary and hexadecimal representations, not an established Format 1 association. | Ch11 §11.2.7.5 a/c and Table 11-34, [pp.11-62–63, PDF 70–71](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=70). Its byte-order note cites FIPS 180-2. |
| Flex has its own reference-prepared line domain, filters and arithmetic. It is never the standard digest, a G\SHA value or core packet integrity. | ADR-0014 / ADR-0038 Q15 and the pinned source in §3. **No IRIG standard defines this compatibility algorithm.** |

Ch6 examples on pp.6-23–24 are not golden vectors: their exact preimage is
not established. No Chapter 6 command transport (`END`, response `*`, etc.)
is added to a TMATS-text domain. The source citations define policy; semantic
eligibility and complete-name recognition remain later producer work.

**Format 4 status: out of scope and unconsumed in this slice.** Its binary
SHA packet is not a G\SHA attribute/value and never verifies or corroborates
a Format 1 setup here, even if the numeric digest matches. Do not infer a
binding from channel, adjacency, time or digest equality. Future consumption
requires its own domain, association and big-endian byte-order contract plus
OQ1 below. This exclusion is the present slice boundary, not an owner decision
permanently ruling out future uses. Raw hashing an explicitly supplied byte
fixture remains a raw calculation, not consumption of a Format 4 checksum.

## 2. Private implementation boundary and R4/R5 handoff

All new Rust items remain private. #241, #256 and the #282 `core_host` items,
signatures, layouts and behavior stay unchanged. Current option-C deliverables:

- A checked raw-domain recipe: whole supplied text, or one nonempty in-bounds
  raw exclusion. It binds to the actual source and extent, never a reusable
  ActiveIndex slot. Invalid/stale/foreign recipes refuse before hashing.
- Independent vector artifacts and the external CI-only flex-reference
  qualification, including independent Fletcher arithmetic traces.

The deferred Rust calculation interface must provide:

- Streaming calculation over borrowed spans, including an exclusion crossing
  pairs. No flattening, second text copy, repaired framing or packet recapture.
- A raw calculation result with algorithm/domain/source identity, plus flex
  revision/options where applicable. **It is not a Verified/Complete result.**
  A fixture's manually annotated exclusion is not a production G\SHA lookup
  or caller-granted checksum eligibility.

Any calculation in the qualification tools or later authorized kernel has
exactly two outcomes: **Calculated** (raw digest/signature value with
algorithm/domain/source identity) or **Refused(reason)**. Refused preserves
the actual validation/admission cause or missing prerequisite and is shown
as **Unavailable**, never Mismatch or Failed. No comparison with a stored
checksum is performed here. Later reviewed verification alone may report
Mismatch when its usable stored value and established domain actually
disagree (L3-SUM-004). A placeholder stays unverified (L3-SUM-005).

**Trust C stays a separate dimension.** Preserve core's DATA state unchanged:
Verified/Passed, Mismatch/Failed, NotChecked, or absent. NotChecked maps to
Unavailable, never Failed; an absent DATA checksum satisfies ADR-0042's DATA
condition without inventing a Passed state. Neither raw calculation, G\SHA nor flex substitutes
for or upgrades DATA state, and DATA state does not change their independently
determined outcome. Thus a matching G\SHA cannot make an SRCC=1 first
fragment with DATA NotChecked eligible. DATA Failed cannot force G\SHA
Mismatch or turn admitted available text Incomplete (INT-034 / ADR-0042).
The secondary-header checksum stays separately qualified too. This does not
grant access to rejected/unavailable packet bytes or bypass core admission.

For paged input, use the actual frozen R3c revision, never an open owner or
raw caller owner ID. Bind by never-reused logical owner ID plus a live borrow;
check wrong producer, wrong extent and reused-slot coordinates. A plain
borrowed byte fixture can test domain arithmetic without claiming a recording
revision, leading proof, completeness or packet provenance.

Future record-facing qualification will consume the R3c revision, applicable
structural snapshot ordinal, library version, registry-basis identity and
reviewed checksum-item/domain evidence. Its additive checksum facet must not
rewrite or consume #286's 38 structural slots. A changed revision or relevant
assessment needs its own qualification; an old raw digest is not a new proof.
This contract does **not** implement that consumer or the sealed-text SHA/QI
exception. Registry basis remains `none/pending`, per-definition/capability
Unavailable stays visible, and all current SHA/QI/governing prerequisites
remain withheld. In particular, a raw Calculated result never clears the
existing `ShaPrerequisitesUnavailable`, `PendingReviewedRegistry`, or any
per-definition/capability pending item. A Refused result cannot become a
negative semantic verification. **No new assessment `Reason` variant** is
added; preserve the existing eleven reasons and their renderer strings.
The owner's 731-row/733-card review/export is not bypassed.
No registry row, field-validity approximation or guessed required attribute
is introduced. Standard name/exclusion and verify/stamp fixtures may be
specified now; their pending semantic producer must be named honestly.

## 3. Pinned flex reference: qualify before porting

Use only original `bbaggerman/irig106lib` commit
`1e9c5d731566c20868e94d6617faa3e1f4d594a4`. The
[existing pin and complete three-file hashes](2026-11-28-owner-policy-signoffs.md#flex-qualification-pin)
were freshly checked against the remote files for this contract. A branch,
fork, latest release, GUI binary or irig106lib's defective SHA routine is not
an alternative oracle. No upstream source is copied into this repository.

The active API is `enI106_Tmats_Signature(SuTmatsLine*, unsigned long, int,
int, uint16_t*, uint32_t*)`; the older raw-buffer signature is under `#if 0`.
Source: [tmats.c lines 1221–1400](https://github.com/bbaggerman/irig106lib/blob/1e9c5d731566c20868e94d6617faa3e1f4d594a4/src/i106_decode_tmats.c#L1221)
and [header lines 177–199](https://github.com/bbaggerman/irig106lib/blob/1e9c5d731566c20868e94d6617faa3e1f4d594a4/src/i106_decode_tmats.h#L177).
A direct-line wrapper alone cannot qualify raw-byte preparation.

The implementation PR must provide a source-derived preparation/selection
and arithmetic record before a Rust compatibility port:

- Run synthetic raw bytes through the **reference's own** buffer-to-lines
  preparation (the public decoder or actual upstream preparation path), then
  its signature entry. Also use direct `SuTmatsLine` fixtures to isolate
  selection/arithmetic. No tmats parser or copied replacement preparer may
  generate the reference input lines.
- Record exact C-string/NUL, first-colon, semicolon, empty/malformed line,
  whitespace/control/high-byte and length behavior. Prove which inputs have
  defined behavior. Locale is explicitly `C`; compare signed/unsigned-char
  builds and record platform differences rather than inventing normalization.
- Source reconstructs `name:value;`, uppercases for compatibility and uses
  `strtok`-based filters. Qualify all 16 flag combinations and version 0/1
  (0 resolves to default 1), including actual COMMENT/COM behavior, G/V
  classes, exact R token/prefix comparisons, neighboring nonmatches and D7's
  repeated MPOC4 / omitted DPOC4. A flag description alone is not proof that
  a line survives later filters. These are compatibility strings, not registry
  definitions or meanings of Chapter 9 attributes.
- Pin the parameter edge behavior explicitly: negative `iSigVersion` passes
  the source's `> 1` check and reaches opcode `v & 0xF`; flag bits above
  `0x000F` do not affect the filters and are masked out of the opcode. Do not
  silently equate negative versions with default 0. The header's INC_G
  `0x0008` comment says "Exclude G fields", while the code includes G when
  that flag is set: source execution, not the comment, decides compatibility.
  The malloc/realloc calls for `szLine`/`szLINE` are unchecked, and both
  buffers leak on every call that passes the version guard (even zero lines);
  isolate calls and bound process memory rather than reproducing a leak in
  Rust or accepting an allocation-failure crash as a checksum result.
- `Fletcher32` initializes both sums to zero; packs consecutive bytes as
  low-byte then high-byte (odd final byte has zero high byte); reduces each
  sum modulo 65535 per word; returns `(sum2 << 16) | sum1`. Per-line values
  are accumulated modulo 2^32. Pin opcode, resolved version and flags
  separately. Derive these facts independently from the pinned function;
  do not substitute a generic whole-document Fletcher implementation.

Respect the existing [CI-only reference execution boundary](../ROADMAP.md#remaining-flex-source-qualification-and-acceptance):
no local reference compile/run. The later implementation PR adds a bounded
CI qualification job, not this docs PR. Verify commit and the three hashes
before building; record the full checkout/tree and every compiled source,
compiler/version/target/flags, locale, wrapper hash, input bytes, statuses,
opcode and output. Use existing runner tools; new build/runtime dependencies
also require approval. Do not fetch unpinned submodules or silently patch
reference source. Use isolated processes, finite fixture counts, timeouts and
memory/output caps; reference allocation/leak behavior is not a Rust guarantee.
Only synthetic input goes to CI. The reference is an external test process,
never linked or called through FFI by the Rust library.

Unknown/undefined/platform-sensitive cases get a named qualification gap,
never an invented numeric golden or a positive compatibility claim. A product
choice exposed by such a gap stops for ADR-0033 review. No Rust flex port is
accepted until reference output **and** independent arithmetic agree on its
claimed domain. Source inspection here is not executed reference evidence.

## 4. Independent vectors and acceptance artifacts

Keep expected preimages, exclusion spans, line selections, opcode and values
literal in fixtures, each with provenance; tests never compute expectations
through code under test. Separate raw-domain correctness from eligibility.

### Pinned SHA sources (retrieved 2026-12-08 UTC)

Hashes are of the downloaded bytes, including the response file's original
line endings. No source is pinned merely by its title or moving website page.

| Source / exact URL | SHA-256 |
| --- | --- |
| [FIPS 180-4, August 2015 algorithm reference](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.180-4.pdf), §§5–6 (not itself the worked-example vector file) | `0455b406d89648d20cbde375561e19c245b9815e894164c2670772e3d54deb82` |
| [NIST SHA-256 worked examples, `SHA256.pdf`](https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/SHA256.pdf), six pages, one-block `abc` and two-block example with intermediate values | `7006b6549dad2fc8c6f29417a921f2e48208157ef496a7e1e1d7d17c5cc1e7db` |
| [CAVP SHAVS byte-oriented archive, `shabytetestvectors.zip`](https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Algorithm-Validation-Program/documents/shs/shabytetestvectors.zip) | `929ef80b7b3418aca026643f6f248815913b60e01741a44bba9e118067f4c9b8` |
| Member `shabytetestvectors/SHA256ShortMsg.rsp` of that exact archive URL (byte extraction, not text conversion), CAVS 11.0 generated 2011-03-15 | `75e1cb83994638481808e225b9eb0c1ebd0c232d952ac42b61abce6363be283c` |

Use all 65 ShortMsg cases (`Len` 0..512 bits in byte steps), including
55/56/63/64-byte seams. Respect `Len`: the `Len = 0` placeholder `Msg = 00`
means an empty message, not a one-byte NUL. The 65-byte seam is **not** a
ShortMsg case. Generate it from a literal 65-byte preimage (hex bytes `0x00` through
`0x40`, inclusive), label it tool-generated, and pin its value independently.

Expected-value generation must use a standalone script that **never imports,
loads or builds this crate/kernel**, never calls its CLI/helpers and never
invokes Cargo/rustc. Extract the pinned published vectors and cross-check the
explicit synthetic preimages with at least **two different implementations**:
OpenSSL SHA-256 and GNU coreutils `sha256sum` using its built-in gnulib backend,
for example. Record versions, backend/build/package provenance and commands;
prove that coreutils is not another OpenSSL wrapper (including static linkage).
If backend independence cannot be established, use another demonstrably
independent implementation or leave the gate open. Python `hashlib` plus
OpenSSL alone is insufficient. Check in the script, literal inputs, expected
values and provenance **before any checksum kernel is added**; run later
acceptance read-only against those artifacts, never regenerate them in place.
This docs PR only pins the sources; it adds no generator/kernel or new golden.

The four fixed
[analysis preimages/digests](2026-11-28-checksum-domain-development-analysis.md#independent-bytedigest-and-located-span-oracles)
are reusable independent seeds, not conforming/eligible whole TMATS claims.

### Domain and flex cases

- Hand-annotate first/middle/last/absent exclusion, leading/trailing layout,
  CR/LF within the excluded name, controls outside it, COMMENT/value-contained
  `G\SHA`, empty contributors, NUL/high bytes and cross-pair splits. Assert
  exact domain spans and bytes before the digest. D5/D6 must fail regardless
  of a coincidental digest. Test every partition of short seeds and selected
  radix/pair boundaries; never compare only total lengths.
- Flex: check in independently fixed raw-input and direct-line vectors,
  reference statuses/opcodes/results, an independently written mathematical
  word/sum trace, pin/build metadata and explicit gaps. Cover each filter and
  option, D7, odd lengths, 2049/2050/2051 line-storage seams, carry/modulus and
  32-bit accumulation wrap, permutation and repeated-line multiplicity.
  A reference job compares against fixed values; it must not regenerate and
  overwrite its own expected artifact during an acceptance run.

Reference qualification can be its own clean implementation PR, before the
Rust arithmetic port. Results/derivation must be reviewed before claiming
bit-for-bit support. The qualification job must check the complete declared case-ID set/count,
not only a nonzero success count. No checksum-kernel test pass or reference
execution is claimed by this contract.
Later verify/stamp must separately satisfy all L3-SUM-001–010 guards, original
source maps, canonical stamping and independent final-byte verification;
placeholder, malformed value and undefined domain remain distinct.

## 5. D1, Memory A, Q9 and Q22

Apply the recipe/span-walk bounds now. Hash-state and kernel allocation
requirements are obligations for the later authorized calculation kernels;
option C adds no SHA hash state or corresponding workspace charge.

This is explicit checksum work, **not** automatic work on each packet, seal,
terminal or assessment borrow. Strict append D1 remains unchanged. A full
revision calculation may visit its bytes and pair directory once: bound
concrete work by `C0 + Cb*M + Cp*(p+e+1)*L`, where M is supplied text bytes,
p includes empty pairs, e is 0/1 exclusions and L is radix height. No receipt,
frame, snapshot, other-owner or archive term is allowed. Feed exactly the
independently specified domain bytes once; do not restart a cursor and replay
a prefix to reach the second range. Count byte visits,
radix accesses, span transitions and workspace work separately. An explicit
full-record hash is not evidence of an incoming-only append bound.

Memory A: admit a separate, finite private checksum workspace against the
existing aggregate budget **before** construction/factories. Include inline
hash/iterator/recipe/result controls and any simultaneous temporary capacity;
pin actual native/i686 sizes once the approved implementation is known.
Reserve once, reconcile actual simultaneous peak, drop temporaries, commit
retained controls once. Borrowed source backing is already charged and must
not be re-debited. Refusal/unwind preserves source, recipe, workspace and
ledger; no reservation survives the return, no Drop refund or smaller fallback.
Use a checked independent inventory. Host controls are not silently enlarged
by an unused qualification workspace.

Q9 applies to host delivery, not an explicit whole-text query. Retain the
existing whole-host allocator tests. Separately require zero alloc, alloc_zeroed
and realloc for the private calculation after workspace admission. Measure
the actual private kernel in a tests/ actual-source harness with the real
budget types; test the actual paged adapter in library tests against the same
span fixtures. Do not export a hidden public hook or replace the kernel with
a test implementation. This is not yet a whole-public-checksum-query claim;
that later route needs its own allocator window. Setup/workspace admission is
measured separately. No-text/marker/terminal deliveries must do **zero checksum work**,
including the first transitions and long-history/Q floods. No output rendering
or reference-process allocation is hidden inside a Rust zero-allocation claim.
Q22: no retained core block/credit, packet capture or coalesced copy. Borrow
owned text/maps; checksum results and unchanged source survive reader/pool
drop subject to their actual source borrow. No result upgrades core evidence.

## 6. Two-sided must-fail probes

Current C probes exercise domain recipes, vector provenance and the actual
reference/independent-arithmetic oracles. Rows involving a deferred Rust
calculation kernel or record-facing verification remain explicit later gates;
a wrapper mock cannot be reported as their completed coverage.

Each valid mutant runs in separate nonzero lib, integration and doc invocations;
record the scope that kills it, restore sources, and distinguish equivalent
or unreachable mutants from kills. Add allocator-only positive controls.

| Mutant class | Required independent probe |
| --- | --- |
| Over-exclude / under-exclude | Include CSDW/header/filler, omit outside layout/comment/control bytes, hash excluded bytes, exclude through the byte after `;`, or use D5's last-item length: exact raw-domain oracle and literal SHA vectors fail. |
| Wrong recognition/preparation | Use a substring in COMMENT/value, normalize input, silently repair a delimiter, use tmats projection for flex or the disabled raw-buffer API: source/pin/preparation fixtures fail. Semantic lookup not implemented yet is an explicit hold, not claimed coverage. |
| Over-withhold / false calculation | Refuse a valid raw recipe, lose empty spans or truncate at NUL, discard high bytes, or reject a defined exclusion solely for its bad stored value: mechanical fixtures fail without granting semantic eligibility. |
| False authority / stale result | Treat raw equality/hash as Verified/Complete, consume it as a reviewed SHA/QI fact, reuse an old revision/structural ordinal or a reused-slot/foreign plan: source-bound rejection and unchanged-assessment fixtures fail. Registry-pending stays pending. |
| False Fail | Render a Refused result, missing prerequisite or undefined domain as Mismatch/Failed; treat core NotChecked as Failed: explicit Unavailable/reason fixtures fail. Mismatch is unavailable in this slice, not a fallback for refusal. |
| Unavailable / Failed swapped, both ways | Turn NotChecked into DATA Failed, or hide actual DATA Mismatch as Unavailable; turn a missing checksum prerequisite into a negative verification, or erase a real supplied failure: independent state/projection tables fail without conflating core and calculation results. |
| Wrong carrier/domain, both ways | Accept packet DATA, secondary-header checksum, Format 4 binary SHA packet or flex value as G\SHA, or use G\SHA to satisfy any of those domains: carrier/source identity and unconsumed-Format-4 probes refuse even when numeric bytes coincide. A raw byte fixture never grants carrier authority. |
| Trust C leakage, both ways | A G\SHA/flex/raw match upgrades SRCC=1 DATA NotChecked/Failed eligibility or changes DATA evidence; DATA Failed/NotChecked forces G\SHA Mismatch or text Incomplete, or DATA Passed upgrades a missing/blocked checksum: compound source-bound/supplied-outcome fixtures preserve both independent dimensions. Raw Calculated never clears the existing SHA/registry pending reasons. |
| Flex over/under-filter | Drop a contributing neighbor, retain a filtered token, deduplicate lines, "fix" D7, conflate options or repair malformed input: literal per-option reference vectors fail in both directions. |
| Flex arithmetic / identity | Wrong initialization, endian/odd padding, modulus, whole-document checksum, saturation/host-width sum, ignored flags/version or standard-SHA label: arithmetic traces and pinned numeric/opcode vectors fail. |
| Oracle bypass | Wrong commit/hash/build, mocked/stubbed preparer, production-generated goldens, changed expected file during a run, skipped case or UB treated as a match: qualification job fails visibly. No successful empty corpus. |
| Work / memory | Repeat the permitted source/pair pass or visit receipt/frame/other-owner archives, invoke hash on an ordinary delivery, flatten text, allocate/reallocate after admission, double debit/refund, retain a reservation/core credit or publish on refusal: concrete work/allocator/inventory and source snapshots fail. |

## 7. Dependency approval, owner questions and stop point

### Coordinator engineering decision: C selected; SHA-256 deferred

The coordinator selected **option C**, closing the immediate sequencing
question. Domain/vector and flex-reference qualification may proceed after
contract acceptance and merge. Choosing a SHA-256 provider or private primitive
is a **later** engineering decision, not part of this selection:


| Option | Consequences / approval needed |
| --- | --- |
| A — RustCrypto `sha2`, `default-features = false` | New runtime dependency graph; the exact version/target/features determine transitive crates (including digest, block-buffer, crypto-common, generic-array, typenum, cfg-if and cpufeatures in the familiar 0.10 graph). Submit the resolved graph, exact versions, backend/feature behavior, licenses and MSRV through the coordinator for explicit **owner approval** before any new dependency or Cargo/build change. No graph-size estimate is approval. |
| B — private in-crate FIPS 180-4 SHA-256 | No new runtime crate; safe Rust, no alloc, fixed/prepaid workspace. This is a new cryptographic primitive implementation, requiring explicit coordinator approval, the pinned independent vectors above, focused algorithm mutants and implementation review. It is not implicitly permitted to avoid dependency approval. |
| **C — selected: domain recipes, vectors and flex-reference qualification only** | No `sha2` crate or in-crate SHA-256 now. SHA calculation stays unavailable until a later A/B decision; a production Rust flex port also needs its later reviewed qualification evidence. No SHA verification is claimed. |

The reviewer's recommendation of B after C is recorded as a recommendation,
not approval of B. Neither A nor B is selected now. **Any new dependency
requires explicit owner approval**, including build/test dependencies; no
coordinator sequencing choice or contract merge supplies that approval.
An in-crate primitive likewise requires the later explicit engineering
decision and implementation review. These are engineering/dependency matters,
not ADR-0033 interpretation votes.

### OQ1 (ADR-0033): deferred and non-blocking for this slice

May a Format 4 SHA2-256 packet ever corroborate a setup record?

- A: keep it out of scope and report it unconsumed. **Current slice position**,
  selected by the coordinator; not an owner decision.
- B: only against its own Format 4 streaming configuration record, under a
  future domain/association/byte-order contract.
- C: against a Format 1 setup. Not recommended: no binding between the two
  is established here by the standard cross-reference.

**OQ1 remains DEFERRED.** No owner answer is supplied or inferred.
This slice consumes no Format 4
checksum, so OQ1 can remain deferred; any future consumption reopens the
question and requires its own reviewed contract/decision. A deferred question
is not permanent owner rejection of other options.

If qualification also finds incompatible defined platforms or undefined
input on a required path, stop and present concrete examples/options
(qualified subset with explicit unavailability versus explicitly platform-
labelled compatibility), with a recommendation. Do not silently choose.
Registry activation and final record-facing verification/stamping remain
separate review gates.

At #287 contract review, only Markdown changed: standard text/pins/hashes
were inspected and NIST files retrieved/hash-pinned. No C reference or
redesigned checksum implementation had run, and no qualification gap was
then closed. #287 is now approved and merged; option-C execution is recorded
in the linked implementation note. SHA-256 remains deferred and future
dependencies need owner approval.
