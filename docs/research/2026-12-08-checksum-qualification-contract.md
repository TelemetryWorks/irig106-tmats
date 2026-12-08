# Private checksum-domain and flex-reference qualification

Status: PROPOSED; docs only. Base: main `73cb49a7` (#286, APPROVE at
`3b0358e1`). Stop for contract review and merge before implementation.
The [checksum analysis](2026-11-28-checksum-domain-development-analysis.md)
and [flex acceptance](2026-11-27-flex-compatibility-acceptance.md) establish
policy but leave the concrete reference API, executable oracles and paged
revision boundary unqualified. This contract covers that prerequisite slice,
not record-facing verify/stamp, registry activation or checksum-based adoption.
Authority remains [ADR-0014](../adr/0014-tmats-checksums.md),
[ADR-0029](../adr/0029-transactional-edits-and-checksum-stamping.md), signed
[INT-018–021](../INTERPRETATIONS.md#int-018),
[INT-043](../INTERPRETATIONS.md#int-043), and
[ADR-0038 Q15](../adr/0038-owner-lookup-streaming-and-cli-policies.md).

## 1. Sources and exact domains

Baseline rules below are RCC **106-24R1**. Earlier edition availability is
not inferred from RCCVER; retain the historical limits in the analysis.
The Chapter 6 and Chapter 9 PDFs were checked against the archive
[manifest at `10719995`](https://github.com/TelemetryWorks/rcc-106-standards/blob/10719995d63426c2fe62d1548acb21ae0238b44c/manifest.toml); hashes match the analysis: Ch6 `762d9634…b8c893`, Ch9
`dfc5ebfb…740cb`. Page numbers below are printed pages; links select PDF pages.

| Domain rule | Source / authority |
| --- | --- |
| Standard digest covers the original TMATS text, with only the recognized checksum item's raw name-through-`;` interval omitted, inclusive. No CSDW, packet header, filler or packet checksum is part of that text. | Ch9 Table 9-2, MESSAGE DIGEST/CHECKSUM (`G\SHA`), [p.9-13, PDF 19](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=19); Ch6 §6.2.3.11 f, [p.6-22, PDF 28](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter6.pdf#page=28). Text/CSDW boundary: Ch11 §11.2.7.2, pp.11-50–51; the existing core/owned-fragment port supplies it. |
| With no checksum item in an established complete document, the whole raw text is the domain; no placeholder is inserted for computation. | Same Ch6 §6.2.3.11 f p.6-22 (item optional), interpreted by INT-019 / L3-SUM-002. |
| Preserve case, controls, layout, comments and every byte outside the exclusion. Leading layout before the first contributing G/g stays hashed; internal projected-name omissions stay inside its raw interval. Never find an exclusion by substring search inside another value. | Ch9 §9.4.2 [p.9-2, PDF 8](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/Chapter9.pdf#page=8) and Table 9-2 p.9-13; signed INT-018/036/038 supply the projection/location interpretation, not a rewrite rule. |
| Algorithm 2 is SHA-256; canonical spelling is `2-` and 64 lower-case hex digits. Projected value interpretation does not alter hashed bytes. | Ch9 Table 9-2 p.9-13; Ch6 §6.2.3.11 f p.6-22. Upper-case comparison, zero-padded designators and placeholder behavior are signed INT-020/043, not extra standard wording. |
| A defined exclusion can coexist with a malformed stored value. Duplicates, damaged compatible names, cuts, blocked interpretation or unestablished completeness cannot be turned into authoritative verification by a raw hash. | Signed INT-018/019/021/034/048 and L3-SUM-001–005 interpret the preceding standard rules; the standard does not select a duplicate winner. |
| Flex has its own reference-prepared line domain, filters and arithmetic. It is never the standard digest, a G\SHA value or core packet integrity. | ADR-0014 / ADR-0038 Q15 and the pinned source in §3. **No IRIG standard defines this compatibility algorithm.** |

Ch6 examples on pp.6-23–24 are not golden vectors: their exact preimage is
not established. No Chapter 6 command transport (`END`, response `*`, etc.)
is added to a TMATS-text domain. The source citations define policy; semantic
eligibility and complete-name recognition remain later producer work.

## 2. Private implementation boundary and R4/R5 handoff

All new Rust items remain private. #241, #256 and the #282 `core_host` items,
signatures, layouts and behavior stay unchanged. This slice supplies:

- A checked raw-domain recipe: whole supplied text, or one nonempty in-bounds
  raw exclusion. It binds to the actual source and extent, never a reusable
  ActiveIndex slot. Invalid/stale/foreign recipes refuse before hashing.
- Streaming calculation over borrowed spans, including an exclusion crossing
  pairs. No flattening, second text copy, repaired framing or packet recapture.
- A raw calculation result with algorithm/domain/source identity, plus flex
  revision/options where applicable. **It is not a Verified/Complete result.**
  A fixture's manually annotated exclusion is not a production G\SHA lookup
  or caller-granted checksum eligibility.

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
remain withheld. The owner's 731-row/733-card review/export is not bypassed.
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

- SHA primitive known answers and 55/56/63/64/65-byte padding seams: use pinned
  published NIST vectors and external tools (e.g. Python `hashlib`
  and OpenSSL), independent of the code under test. Record exact byte hex,
  tool/version and backend; two wrappers sharing OpenSSL are not two
  independent implementations. The four fixed
  [analysis preimages/digests](2026-11-28-checksum-domain-development-analysis.md#independent-bytedigest-and-located-span-oracles)
  are reusable independent seeds, not conforming/eligible whole TMATS claims.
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
not only a nonzero success count. No vectors or execution are claimed by
this contract.
Later verify/stamp must separately satisfy all L3-SUM-001–010 guards, original
source maps, canonical stamping and independent final-byte verification;
placeholder, malformed value and undefined domain remain distinct.

## 5. D1, Memory A, Q9 and Q22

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

Each valid mutant runs in separate nonzero lib, integration and doc invocations;
record the scope that kills it, restore sources, and distinguish equivalent
or unreachable mutants from kills. Add allocator-only positive controls.

| Mutant class | Required independent probe |
| --- | --- |
| Over-exclude / under-exclude | Include CSDW/header/filler, omit outside layout/comment/control bytes, hash excluded bytes, exclude through the byte after `;`, or use D5's last-item length: exact raw-domain oracle and literal SHA vectors fail. |
| Wrong recognition/preparation | Use a substring in COMMENT/value, normalize input, silently repair a delimiter, use tmats projection for flex or the disabled raw-buffer API: source/pin/preparation fixtures fail. Semantic lookup not implemented yet is an explicit hold, not claimed coverage. |
| Over-withhold / false calculation | Refuse a valid raw recipe, lose empty spans or truncate at NUL, discard high bytes, or reject a defined exclusion solely for its bad stored value: mechanical fixtures fail without granting semantic eligibility. |
| False authority / stale result | Treat raw equality/hash as Verified/Complete, consume it as a reviewed SHA/QI fact, reuse an old revision/structural ordinal or a reused-slot/foreign plan: source-bound rejection and unchanged-assessment fixtures fail. Registry-pending stays pending. |
| Flex over/under-filter | Drop a contributing neighbor, retain a filtered token, deduplicate lines, "fix" D7, conflate options or repair malformed input: literal per-option reference vectors fail in both directions. |
| Flex arithmetic / identity | Wrong initialization, endian/odd padding, modulus, whole-document checksum, saturation/host-width sum, ignored flags/version or standard-SHA label: arithmetic traces and pinned numeric/opcode vectors fail. |
| Oracle bypass | Wrong commit/hash/build, mocked/stubbed preparer, production-generated goldens, changed expected file during a run, skipped case or UB treated as a match: qualification job fails visibly. No successful empty corpus. |
| Work / memory | Repeat the permitted source/pair pass or visit receipt/frame/other-owner archives, invoke hash on an ordinary delivery, flatten text, allocate/reallocate after admission, double debit/refund, retain a reservation/core credit or publish on refusal: concrete work/allocator/inventory and source snapshots fail. |

## 7. Dependency approval, owner questions and stop point

**No new dependency is approved or added.** Before any Cargo/build dependency
change, submit the exact SHA implementation/version/features, resolved graph,
license and MSRV for explicit coordinator approval. Do not write a new SHA
primitive merely to bypass that approval. Reference qualification and fixture
work can proceed independently of that choice after contract acceptance.

**ADR-0033 owner policy questions: none currently.** Existing signed checksum
rules and Q15 already select domains and reference identity. If qualification
finds incompatible defined platforms or undefined input on a required path,
stop and present concrete examples/options (qualified subset with explicit
unavailability, versus an explicitly platform-labelled compatibility mode),
with a recommendation; do not silently choose either. Dependency approval is
separate from an interpretation decision. Registry activation and final
record-facing verification/stamping remain separate review gates.

This PR is Markdown only. Standard text/pins/hashes were inspected; no C
reference or redesigned checksum implementation ran, no dependency/workflow changed,
and no qualification gap was closed. Stop for review and merge.
