# R1b: explicit supported setup-layout binding and raw field reads

Status: independently APPROVED as #244 at `4582adc3`, merged `b0171605`,
after #243 merged `5ddd8424`. R1a supplies original header/prefix/bounds; this is its required
supported-layout/provenance review before decoding. No decoder, public API,
phase producer, active registry row or eligible-record capability is added by
this contract. Names below describe private responsibilities, not frozen Rust
symbols. The existing public CoreSetupCandidate stays unchanged.

## 1. Authority and the selection boundary

The [historical CSDW source inventory](2026-11-27-historical-csdw-layout-sources.md)
retains exact section/figure/page and SHA-256 for all 14 inspected editions.
[INT-016](../INTERPRETATIONS.md#int-016) separates a present recording-version
field from not-declared/reserved values; [INT-012](../INTERPRETATIONS.md#int-012)
is literal version-code meaning, and [INT-017](../INTERPRETATIONS.md#int-017)
is labelled rules fallback. Neither selects a physical CSDW layout.
The [record-producer contract](2026-12-01-record-producer-construction-contract.md)
requires actual source binding and separate phase/closure/eligibility producers.

An exact supported layout must be an explicit interpretation premise with its
provenance retained. R1b must not pretend it discovers the recording's physical
edition from bytes that are being interpreted. Core EditionPolicy records
admission-size policy; header data-type-version, raw low byte, G\106, a filename,
channel, successful parsing or a default baseline cannot select this layout.
Do not reuse Irig106Version aliases as exact layout identities: they cannot
distinguish 106-19 from20 or 106-22 from23/24/24R1.

Propose a closed private supported-layout descriptor for each exact inspected
edition, carrying its source table identity and field availability. Shared mask
mechanics are allowed; source identities remain distinct. Only descriptors
corresponding to the reviewed inventory are supported. No caller mask/shift,
custom descriptor, “reviewed” string or public from_parts factory.

The source/phase producer will supply an explicit layout context referring to
one such descriptor and its actual input/source scope. If that selection is
caller-asserted, label it as an explicit packet-format context premise, not an
authenticated fact discovered from the packet. Retain that distinction for
later consumers. Selection provenance and field extraction alone grant no
record, session, conformance, governing or rule-basis authority.

Missing/unsupported context leaves R1a raw observations available but withholds
layout-dependent reads; never silently choose modern. A later context producer
must retain contradictory explicit layout claims for the same scope and withhold
selection rather than pick first/last. Mere disagreement between an explicit
layout premise and a header version, core size policy or raw version byte is
not, by itself, a newly approved rejection/conformance rule. Keep these evidence
domains separate and do not repair one from another.

The first implementation is private and requires an actual context reference,
not a public selector API. Its context construction/storage and binding must be
reviewed as part of that implementation. No standalone context flag can be used
to construct Complete or bypass later producer/consumer gates.

## 2. Exact field availability, not a modern decoder for every word

All source words remain exactly four original bytes. The baseline CSDW byte
orientation is little-endian under 106-24R1 Ch11 §11.1 p.11-1; packet payload
native order is a separate matter. Confirm the corresponding orientation in
each historical source before implementing that descriptor, alongside its
fingerprinted layout table. Use wire-word bit positions, not host struct layout;
never rewrite any word or reserved bits.
The following mechanical families retain distinct descriptors per edition:

| Exact supported editions | Defined fields | Source in the historical inventory |
| --- | --- | --- |
| 106-04 | No version, SRCC or FRMT; whole word reserved | §10.6.7.1 / §10.6.7.2.2, Fig.10-34, p.10-48 (shared computer-generated word). |
| 106-05 | No version, SRCC or FRMT; whole word reserved | §10.6.7.2, Fig.10-34b, p.10-55. |
| 106-07 | CH10VER bits7–0, SRCC bit8; FRMT not defined | §10.6.7.2 a, Fig.10-50, pp.10-71–72; bits31–9 reserved. |
| 106-09/11/13/15 | CH10VER bits7–0, SRCC bit8, FRMT bit9 | Respectively Fig.10-50 pp.10-67–68, Fig.10-54 pp.10-67–68, Fig.10-36 pp.10-66–67 and Fig.10-36 pp.10-63–64; §10.6.7.2 a; bits31–10 reserved. |
| 106-17/19/20/22/23/24/24R1 | RCCVER bits7–0, SRCC bit8, FRMT bit9 | §11.2.7.2 a: Fig.11-31 pp.11-44–45 (17), Fig.11-32 pp.11-46–47 (19/20), Fig.11-34 pp.11-50–51 (22/23/24/24R1); bits31–10 reserved. |

A bound field read distinguishes `Present(raw value)` from `NotDefinedByLayout`.
Unavailable binding and non-setup input remain different request/read outcomes;
none is `Present(false)` or `Present(0)`. Defined false/zero bits are still
present physical readings, with the actual word location and source descriptor.
For the version byte retain the printed name CH10VER versus RCCVER and its
raw code-space identity. A present raw zero is not a declared edition.

Preserve reserved-bit evidence separately from defined fields: all32 bits for
04/05, bits31–9 for07, bits31–10 for the later layouts. Nonzero reserved bits
are not erased, reinterpreted as missing modern flags or assigned a new severity
by this slice. This contract selects no historical reserved-bit policy.

R1b reads only raw field values and availability under the context premise.
It does not interpret version codes, call the newest shared version decoder as
an old table, apply INT-017 fallback, activate historical TMATS rules, classify
record validity or introduce a policy for conflicting version declarations.
That preserves INT-012/016/017 rather than replacing them with bit fixtures.

Do not mutate R1a's stored observation to insert decoded fields: its receiver
validation must continue to reproduce its original raw observation exactly.
Keep decoded reads as a separate source/context-bound product. In particular,
do not feed a raw version integer into `Some(rccver)` as established join evidence
or map `NotDefinedByLayout` FRMT to false. The later producer composition must
apply the approved availability/interpretation rules before issuing join inputs.
The absence of FRMT in a legacy word neither invents a false bit nor authorises
dropping legacy raw setup candidates; any independently established legacy body
representation remains its own cited evidence.

## 3. Bind the source and the exact context before reading

Propose a private bound field view borrowing BOTH the actual CoreSetupObservation
and immutable layout context. Private fields; no Clone/Default/adoption or
caller-supplied decoded-field constructor. It owns neither packet storage nor
an independent unbudgeted snapshot. No detached “layout verified” boolean.

For a setup read, first use R1a's receiving-source validation; then require the
actual raw setup prefix/text extent and the context's supported descriptor.
A non-0x01 packet cannot gain fields through a layout argument: retain R1a's
header-only result and refuse this setup-specific request distinctly. Short
source stays R1a's typed error, never a fabricated zero word. No new reader,
header parser, checksum algorithm, G\106 scan or text projection.

Read fields only from R1a's original raw prefix under that exact context. Retain
the prefix's actual packet-relative span, descriptor/source identity, context
reference/provenance and availability. Revalidate the original source and context
before a bound result is consumed by a later producer. An equal-content foreign
packet or a separately created context with identical descriptor/label cannot
adopt the first view's binding merely because decoded values agree. Empty text
has the same source/context requirements. Owner moves must not require a stable
address; identities are borrowed within their actual lifetimes.

The implementation must make context identity/provenance checks explicit without
claiming that object identity proves physical edition. A borrowed context binds
an interpretation premise to an operation; a stronger authenticating context
producer is not fabricated by this slice. Missing/contradictory provenance remains
visible and cannot be upgraded by core admission or successful decoding.

## 4. Storage and verification before producer composition

The descriptor set is static source metadata. Context/view controls borrow their
existing backing; there is no heap, text copy, DATA list, nested reservation or
positive ledger debit per packet. Borrowed provenance/backing remains in the same
aggregate domain; future retained context controls and snapshots must be included
in the actual enclosing producer charge. Source borrows end before packet reuse;
no persistent core credit/owned packet is introduced. Keep library unsafe policy
and runtime dependencies unchanged. Whole-host Q9 must include this work when
it becomes part of that path; #241's existing candidate gate is not that claim.

Required independent oracles (planned, not executed coverage):

| Oracle | Required result |
| --- | --- |
| Exact edition table | Recheck source freshness and byte orientation, then literal words for every descriptor, checking raw field availability/value, printed version-field name, reserved evidence and source identity; identical masks never collapse exact editions. |
| Absence versus false/zero | All-reserved words remain NotDefined even with all bits set; 07 word0x00000307 has SRCC1 and CH10VER7 but no FRMT, with bit9 reserved; modern word0x0000030E has both flags1 and raw version14; modern zero word has present false/zero readings, not a declared edition. |
| Bit independence/endian | All256 low-byte values, every one-hot bit, flag combinations and upper-bit adversaries under each availability family; no cross-field contamination or host-endian dependence. Expected values are literal/independent, not generated by the decoder under test. |
| No implicit selector | Unknown/missing context, core admission policies, header versions, raw low-byte variants and G\106-looking payload do not select/override context or repair unavailable fields; unsupported explicit contexts refuse without losing R1a raw access. |
| Bound identity | Real reader sources, every prefix seam, secondary/two-span DATA, empty text and both receiving/context identities; foreign equal-content source/context and separately corrupted field/tag/span refuse. |
| Integrity unchanged | Mismatch, NotChecked and neither-valid secondary readings remain original evidence, never projection refusal or proof of trusted phase/marker. |
| Lifetime/accounting | Live views cannot outlive source/context or survive packet mutation; all controls are bounded borrowed metadata, ledger/pool unchanged; preserve R1a and public candidate regressions without cargo name filters. |

Review this concrete binding first, then implement the private context/view and
raw decoder with tests/design first. A later public context API needs its own
surface review. R2 still needs actual traversal/EOF, profile-qualified marker
trust, phase/binding production and prepaid storage. Registry activation remains
behind the owner's exported comparison and all existing gates. No Complete,
NonAmbiguous, default, governing adoption or usable N is produced here.


## Contract-review validation (#244)

The #244 contract PR changed Markdown plus the misplaced lib.rs comment only.
The comment now directly precedes the source_observation module; Rust tokens,
attributes and public exports were unchanged. No build, bit decoder, allocator
measurement or requirement-marker coverage was claimed for that contract PR. Format, trace freshness,
relative links and diff checks are the applicable checks. Implementation still
requires independent review of this context/source boundary before code.


[The R1b implementation](2026-12-01-bound-setup-layout-fields.md) carries this
contract forward. #244 exact-head CI 46609322641 passed 12/12 and CodeQL
46609316170 passed 3/3. Context construction stays explicitly a premise, not a
stronger authenticating input producer; R2/public surface gates are unchanged.
