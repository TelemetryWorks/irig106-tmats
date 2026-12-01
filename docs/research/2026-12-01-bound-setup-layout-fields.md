# R1b implementation: private explicit context and bound raw fields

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
| 106-05 | §10.6.1 p.10-16, generic little-endian packet / Fig.10-6 | 20 |
| 106-07 | §10.5.3.2 p.10-24, data-format structure byte order | 28 |
| 106-09 | §10.5.3.2 p.10-23 | 33 |
| 106-11 | §10.5.3.2 p.10-23 | 33 |
| 106-13 | §10.5.3.2 p.10-21 | 33 |
| 106-15 | §10.5.3.2 p.10-20 | 32 |
| 106-17/19/20/22/23/24/24R1 | §11.1 p.11-1, data-format structure byte order including CSDW | 9 each |

The 04/05 evidence is the generic packet representation, not a falsely quoted
later normative sentence; neither edition defines the three decoded fields.
Directory big-endian definitions and native payload ordering are not CSDW
ordering. An initial automated search hit definitions/contents pages; those
were discarded and the actual structural passages inspected instead. PDF tools
are external inspection tools only, not project/runtime/test dependencies.

## Planned executable checks

Literal per-edition source metadata/field examples; all256 low bytes, flags,
one-hot bits and zero/all-one adversaries; original source/word/context identity;
missing/unsupported/conflicting and duplicate-consistent premises; no implicit
selection from core/header/payload; secondary/two-span source, empty text and
integrity Mismatch/NotChecked; private corruptions; bounded Debug and unchanged
ledger/pool. Existing R1a seam and public allocator tests must run unfiltered.
No private allocation-counter hook or library unsafe-policy change.
Whole-host Q9 and actual phase/context/traversal production remain gated.
