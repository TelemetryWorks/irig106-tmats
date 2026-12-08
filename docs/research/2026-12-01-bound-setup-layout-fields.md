# R1b implementation: private explicit context and bound raw fields

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Follows [#244's supported-layout contract](2026-12-01-setup-layout-binding-contract.md),
APPROVED at `4582adc3`, merged `b0171605`. Tests/design first; no public API,
join/phase input, version-code interpretation, record eligibility or registry
activation. R1a remains immutable and its format/RCCVER fields remain None.

## Concrete context and source boundary

Use 14 closed exact-edition descriptors, with the fingerprinted setup source
and independently rechecked byte-order citation retained per descriptor. Shared
mask mechanics never collapse edition/source identity. No Irig106Version alias,
core admission policy, version byte, G\106 or payload chooses a descriptor.

A private SetupLayoutContext borrows the complete slice of explicit caller
premises. Each premise retains a supported exact descriptor choice or raw
unsupported request plus its optional input key and borrowed label. Keys/labels
are provenance only, never source authentication or a “reviewed” flag. The
context's label explicitly says it is a packet-format interpretation premise,
not authenticated edition discovery. No heap, cloned labels or public factory.
The stronger real input/context producer remains R2 work.

Request diagnostics are data-independent context checks after receiving-source
and setup-type checks: missing context/empty premises; first unsupported request
in input order; first exact-edition disagreement with premise0. Multiple
identical exact-edition claims are not contradictory and may select that unique
descriptor; every original claim and label stays retained, without dedup or a
first-definition winner. Unsupported/conflicting contexts withhold fields and
leave R1a raw access intact. These are request diagnostics, not packet-invalid
or standard recovery rules.

BoundSetupFields borrows the actual R1a object and exact context. bind first
validates the receiving core source through R1a, refuses non-setup distinctly,
then reads the actual raw prefix under the selected closed descriptor. It
retains word span, descriptor identity, context and tagged raw fields. Validation
re-checks the receiving source, context object identity, fresh descriptor/fields
and exact word span before consumption. Equal-content foreign packet/context,
wrong tags/values/spans or substituted same-shape descriptor refuse. No
Clone/Default/from_parts or adopted decoded success proof.

RawField::Present(false/0) stays distinct from NotDefinedByLayout. Unsupported
binding is an error, not either field state. CH10VER/RCCVER name, all reserved
bits and four original bytes remain inspectable. A raw version code is never
interpreted or copied into a join rccver; a missing FRMT is never made false.
Existing public candidates, source observation and future validity/basis gates
are unchanged. The private pure decoder returns values only, not source proof.

## Fresh source verification before descriptors

All 14 local archived PDFs were SHA-256 rechecked against the reviewed
[historical inventory](2026-11-27-historical-csdw-layout-sources.md). Their setup
field definitions are the exact cited rows in that inventory. Byte orientation
was re-extracted from those same fingerprinted PDFs:

| Edition | Orientation source | PDF page |
| --- | --- | --- |
| 106-04 | §10.6.1 / Fig.10-5, p.10-17, generic 32-bit little-endian packet including channel-specific data | 275 (full volume) |
| 106-05 | §10.5.3.2 / Table10-5 p.10-15, data-format structure byte order | 19 |
| 106-07 | §10.5.3.2 p.10-24, data-format structure byte order | 28 |
| 106-09 | §10.5.3.2 p.10-23 | 33 |
| 106-11 | §10.5.3.2 p.10-23 | 33 |
| 106-13 | §10.5.3.2 p.10-21 | 33 |
| 106-15 | §10.5.3.2 p.10-20 | 32 |
| 106-17/19/20/22/23/24/24R1 | §11.1 p.11-1, data-format structure byte order including CSDW | 9 each |

The 04 evidence is the generic packet representation, not a falsely quoted
later normative sentence. For 05, the R2 contract PR strengthens the original
illustrative Fig.10-6 citation to the normative §10.5.3.2 / Table10-5 passage,
freshly checked in the same fingerprinted PDF (page19). Neither 04 nor 05
defines the three decoded fields.
Directory big-endian definitions and native payload ordering are not CSDW
ordering. An initial automated search hit definitions/contents pages; those
were discarded and the actual structural passages inspected instead. PDF tools
are external inspection tools only, not project/runtime/test dependencies.

## Executable checks

Literal per-edition source metadata/field examples; all256 low bytes, flags,
one-hot bits and zero/all-one adversaries; original source/word/context identity;
missing/unsupported/conflicting and duplicate-consistent premises; no implicit
selection from core/header/payload; secondary/two-span source, empty text and
integrity Mismatch/NotChecked; private corruptions; bounded Debug and unchanged
ledger/pool. Existing R1a seam and public allocator tests must run unfiltered.
No private allocation-counter hook or library unsafe-policy change.
Whole-host Q9 and actual phase/context/traversal production remain gated.


## Implementation validation

Tests/design first at `61fd10c5`; draft #245 opened before implementation.
Six committed R1b library tests pass. Their independent expectations pin exact
edition/citation/hash identity; all 256 low bytes × four flag combinations per
descriptor, all 32 one-hot bits, literal zero/all-one words, absence versus
present false/zero, both source/context identities, request ordering and full
premise retention. Real secondary/two-span and prefix-only sources preserve
original integrity and R1a facts, metadata-only Debug and the prior ledger/pool.
The existing R1a partition oracle is reused unchanged in the full suite.

Twenty compiled mutants were killed in separate full-library invocations with
196 tests and no name filter: empty-context modern fallback; later unsupported
premise skipped; shape-based/ignored conflicts; missing source/context/descriptor/
span/field checks; context slice substituted for context object identity; wrong
endian/flag bits; invented 07 FRMT or old fields; erased reserved bit; zero made
absent; wrong word span; CH10VER renamed; last conflict reported first. Sources
were restored before final checks. No integration mutant coverage is claimed.

Three temporary in-crate negative compilation probes (not committed UI tests)
rejected context escape and raw-object escape with E0515 and live packet mutation
with E0502. Their source was restored; no public testing hook, new dependency or
library safety-policy change is used to reach private types. The borrowed type
signatures are the committed lifetime mechanism; existing public compile-fail
suites remain unchanged.

MSRV 1.85 workspace/all-features: **749 tests pass**, including **196 library
tests** and **16 doctests**, with old/new targets unfiltered. Stable Clippy
all targets/features, warning-denied rustdoc, formatting, trace freshness,
whitespace and 418 relative Markdown links/nine anchors pass. No local i686
run or allocator measurement of this private binder is claimed. Ordinary CI
runs the new unit seams on i686; whole-host Q9 remains a future gate.

R1a, public exports, manifests/lock, runtime dependencies, apps, workflows and
registry artifacts are unchanged; lib.rs adds only the private module. No raw
field is converted to join inputs, phase/trust evidence, rules basis, Complete,
NonAmbiguous or usable N. Review R2's actual context/representation/traversal/
marker/phase producers and storage before coupling this conditional read into
record construction. Registry activation still waits on the owner export.


## Independent review and next slice

#245 was independently APPROVED at `b56d2dabed6eed88f5a19b57f08bc65b9a18e278`,
merged `b6c3dcc0e9a3a3e654ee306ae86a8de06505e745`. Exact-head CI 46613973484
passed 12/12 and CodeQL 46613965246 passed 3/3. The reviewer killed all23
compiled mutants in separate unfiltered target invocations. The optional
106-05 normative-orientation citation is folded into the next contract PR;
its metadata assertion changes no decoding mechanics.

Next review the [R2 traversal/phase/closure contract](2026-12-01-phase-closure-evidence-contract.md)
before constructing actual source-end or marker authority. No registry
activation or whole-host acceptance follows from R1b.
