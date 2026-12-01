# R2: source traversal, phase and closure evidence

Status: independently APPROVED as #246 at `df31db44`, merged `1cf8f25f`.
Concrete construction contract after #245 APPROVE at
`b56d2dab`, merged `b6c3dcc0`. R2 follows the
[record-producer construction order](2026-12-01-record-producer-construction-contract.md).
This PR adds no phase engine, record classification or public API. Registry
activation still waits on the owner's export. Closure evidence is not takeover,
governing authority, NonAmbiguous, a description or a usable counter operand.

## 1. Authority and prerequisites

The rules remain [INT-011](../INTERPRETATIONS.md#int-011),
[INT-034](../INTERPRETATIONS.md#int-034),
[INT-045](../INTERPRETATIONS.md#int-045),
[INT-048](../INTERPRETATIONS.md#int-048) and
[INT-051](../INTERPRETATIONS.md#int-051). Source bearings are the exact passages
in the parent construction contract: 106-24R1 Ch11 §11.2.7.2 / Fig.11-34
pp.11-50–51 (setup), §11.2.1.1 f p.11-8 (sequence), §11.2.3.2 p.11-24,
§11.2.3.3 p.11-26 and Table11-4 pp.11-6–7 (initial ordering/time formats).
INT-045 supplies the signed mid-session extension, not a printed universal
end marker. Historical marker eligibility needs its own exact-edition citations.

[R1a](2026-12-01-source-bound-setup-observation.md) supplies fresh actual
header/offset/raw prefix. [R1b](2026-12-01-bound-setup-layout-fields.md) supplies
conditional raw fields under an explicit interpretation premise. Neither
supplies a trusted time marker, authenticated edition discovery or join facts.
A raw version byte is not an interpreted version. NotDefinedByLayout FRMT is
not false. No default modern layout or version fallback is introduced here.
Before composing join inputs, review the exact representation/version mapping,
including legacy layouts lacking fields; keep legacy text/evidence readable
while any composed guard remains unavailable. INT-028(d)'s legacy governing
hold remains separate from retaining and parsing those candidates.

## 2. Actual traversal ingress, without library I/O

The caller owns the sole core reader under
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md). The tmats library
opens, reads and seeks no input. The connector must inspect the actual result of
core 0.3.0 WholePacketReader::next_packet_into before another call can clear or
replace its evidence. Packet projection uses the actual CorePacketSource and
fresh R1a receiver validation, not caller labels as identity proof.

| Actual reader outcome | Required retained distinction |
| --- | --- |
| Packet | Actual completed packet, original offset/ranges/admission/integrity; source construction returning None is an association refusal, never EOF. |
| Fresh clean exhaustion | Labelled source end at the actual traversal position, only when not already terminal through another cause. Not inferred from an empty PacketBuf. |
| Tail | Original Tail offset/bytes/kind and optional Recovery. This is EOF-backed tail evidence, not a packet or proof the tail belongs to a setup run. |
| NoCompletePacket error | Preserve its distinction and optional tail, including empty input with no tail. Never invent a setup record from an empty traversal. |
| Positioned resource/admission refusal | Original error/position/refused-header evidence, where actually available. No EOF/cut/fragment is inferred and no input is buffered or automatically retried. |
| Other error or interrupted traversal | Original error returned; source-end/continuity remains qualified by the actual cause. Cancellation or a host pause is not EOF. |
| Later call after a terminal outcome | Fused state, not a second source-end observation and never a replacement clean EOF. |

This table is based on the pinned core's whole.rs, ErrorKind, WholeEvent,
Tail and Recovery definitions. They are non-exhaustive; unknown outcomes must
withhold unsupported conclusions, not become clean exhaustion. Core's logical
position excludes restored lookahead. A refused header is not a completed
packet and does not prove that its declared body was consumed.

The connector retains whether the traversal is open, explicitly paused/refused,
or terminal with its original cause. A positioned retry is explicit and follows
core's actual supported retry protocol. It must not process a packet twice or
lose a refused operation's input. A fresh input/seek needs a new labelled input
scope; equal offsets or caller recording/input keys do not prove continuity.
Checked local ordinals refuse on exhaustion without wrapping or partial state.

A public caller-supplied None, Complete enum, same_record flag or trusted boolean
cannot stand in for this control flow. Source-end information remains labelled
as originating in the actual host traversal; this contract invents no
unforgeable EOF token for an I/O-free library. Before EOF classification is
accepted, review and test the real host connector, including error followed by
fused None. Private synthetic fixtures alone cannot satisfy that prerequisite.

## 3. Independent marker and phase producers

A labelled caller assertion establishes session start under INT-045; offset
zero, filename, first packet, sequence and SRCC never do. Retain the assertion's
scope separately from the packet-format interpretation premise. Missing scope
or a cropped/untrusted prefix remains unavailable, not implicitly initial.

A marker read must retain the actual packet, exact supported time-format/profile
source, original bounds and applicable integrity evidence. Type 0x11 is eligible
in the checked 07+ profiles; 0x12 only from17. Earlier reserved types are not
markers. No positive 04/05 marker support is guessed. Secondary timestamps,
IPTS, TFMT text or NTP/PTP in other packets are not time markers. Clock source
NONE alone is not disqualifying. Core PacketInfo existence alone is not trust;
Mismatch/NotChecked must remain inspectable. Do not select an RDG-008 reading
or invent a trust predicate from the two secondary-checksum readings.

Before implementing marker qualification, its concrete review must enumerate
per-profile source citations, required bytes/checks, unavailable cases and how
core's evidence supplies each guard. Missing composition goes to ADR-0033;
a placeholder 'trusted' flag or a test-only constructor is not an implementation.

The phase reduction preserves these separate observations:

- Initial: actual prefix ordering, first observed time-candidate evidence and
  its trust/eligibility. A non-static-Format1 prefix is the signed ordering
  violation. An earlier untrusted first candidate cannot be skipped in favour
  of a later trusted marker to claim clean initial adoption.
- Mid-session: FIRST-fragment SRCC=1, then the next trusted recognised time
  packet on any channel. First0/later1 never qualifies; repeated1 never restarts.
  Earlier unknown/trust findings survive. The initial static-prefix rule is
  not a mid-session interleaving ban.
- Follower: an original same-channel observation and the actual join result;
  an otherwise joinable fragment is not fabricated into a follower boundary.
- Source end: the actual labelled traversal evidence from §2, independent of
  follower/time closure and independently proved missing run bytes.

Sealing freezes the text domain, not future assessments. The time packet is
boundary evidence, not appended TMATS text. Keep the INT-045 label
`time-boundary seal (owner policy)`. Later +1/same-FRMT/version continuation
retains the possible-premature-seal finding and both readings, never rejoins
sealed bytes. Its assessment revision belongs to later R5, with INT-048's cut
and field-ambiguity precedence unchanged. EOF completeness and the precise
INT-034 layout/substantive-boundary test belong to R4; a semicolon alone does
not clear cut evidence. XML completeness remains unknown.

## 4. Storage and transaction review before coupling

Phase evidence is not a per-packet event archive. Retain bounded first-event
witnesses for monotone blockers and the actual closure boundary, with original
capture order and named roles. One event may carry several roles. The concrete
engine review must inventory every role and prove a finite slot bound against
all transitions, including unknown-before-stop and initial first-candidate
blocking. The candidate's three INT-011 witnesses do not substitute for phase
witnesses. Do not publish an engine until this inventory and its accounting
have been reviewed. Later revision evidence needs its own prepaid bound.

Prepay phase controls and future boundary/output slots at initialization or
setup admission. Do not allocate, grow history, create a new channel owner or
debit positive bytes for ordinary non-setup packets/time seals. Closing several
active channels traverses existing owners without a temporary per-marker Vec
or sort index. Framing/output capacity needed at closure must have been admitted
with setup work, rather than allocating when the marker arrives.

Owned packet witnesses use the existing source-bound capture and full field
validation under an enclosing reservation, with no retained core blocks.
Tail/Recovery are fixed scalar evidence. Return original errors to the caller;
a bounded retained cause/location summary must be labelled as such, never
advertised as a lossless error archive. ADR-0041's ordinary summary and separate
possible-loss dimension continue unchanged; every event still reaches the host.

Follow memory A: count → checked full simultaneous peak → ONE reservation →
private construction/validation → actual-capacity reconciliation → ONE commit →
infallible publication. Move already charged text/maps rather than copying or
charging them twice. Keep old/replacement overlap and temporary capacities in
the peak. Any refusal preserves prior state, witnesses, pointers and ledger;
Drop does not refund, release/retry is explicit. A resource refusal neither seals
nor poisons a run. Keep core pool and tmats ledger separate (Q22).

## 5. Independently reviewable delivery and acceptance

| Slice | Concrete deliverable and gate |
| --- | --- |
| R2a traversal ingress | Private actual-result projection and terminal-cause protocol from §2; real-reader tests before source-end evidence can be consumed. No closure classification. |
| R2b representation/profile composition | Cited join inputs and marker eligibility/trust guard table, preserving legacy unavailable fields and explicit premise provenance; review before marker/phase code. |
| R2c bounded phase engine | Named-role slot inventory, storage sizing and source-bound phase/closure transitions; review before coupling to text ownership. |
| R2d producer coupling | Atomic channel/text/phase ownership and actual caller-owned traversal connector; no arbitrary public candidate adoption. Whole-host test is required before claiming host Q9. |

Each implementation PR starts with independent literal tests and its concrete
storage design; it cannot infer approval of an unspecified trust predicate or
public surface from this contract. R3 immutable byte/revision identity, R4
structural classification and R5 later assessments follow separately. Step3
registry activation remains blocked on the owner's export; unknown field
cardinality is never certified NonAmbiguous. INT-028/029/031/032/046/053 and Q17
later-consumption constraints in the parent contract remain in force.

Required oracles: empty source; packet then clean EOF; every tail kind;
NoCompletePacket with/without tail; positioned refusal and explicit retry;
terminal error/tail followed by fused None; pause versus EOF; foreign/equal-byte
source substitution; scope and ordinal exhaustion; no fabricated tail membership.
Phase fixtures cover first untrusted candidate then trusted, nonstatic initial
prefix, cross-channel marker, first0/later1, repeated1, absent historical fields,
unsupported profile and unavailable integrity, clock NONE, follower versus join,
EOF versus time seal, continuation after seal and unchanged cut facets.

Run old candidate/projection/layout suites and new suites separately, without
cargo name filters. At the actual host boundary a tests/ integration-crate
alloc/realloc counter must cover routing, source projection, marker/phase work,
core pool/refill and bookkeeping over sustained traffic. Separate initialization
and setup copying; count first transitions as well as steady state. #241's
public candidate gate is already met but is not this whole-host gate. Keep the
library unsafe policy unchanged. Q22 tests must show zero retained core credits
and progress with retained setup exceeding a small core pool. Copy-plan step4
traversal timing and metadata/allocation reporting remain separate acceptance.


## Contract PR validation

The only production-source change is the 106-05 byte-order citation string:
§10.5.3.2 / Table10-5, printed p.10-15 (PDF page19), freshly inspected in the
fingerprinted archived edition. A literal metadata assertion pins it. Decoding,
public exports, manifests/lock, apps, workflows and registry artifacts are
unchanged. MSRV 1.85 workspace/all-features tests pass (749 tests, including
196 library tests and 16 doctests); stable formatting, trace freshness, relative
links/anchors and whitespace checks pass. These checks validate this contract
and existing behaviour, not the unimplemented R2 acceptance oracles.


## R2a implementation hand-off

The [private traversal ingress](2026-12-01-traversal-ingress.md) follows §2;
it does not classify closure. Carry two #246 review reminders forward:
R2b's marker table must report the separate INT-045 channel-use conformance
finding for channel0 time packets in 106-17+, without changing their format.
R5 must include the G\SHA-on-sealed-text-alone exception, with reviewed
unambiguous verification required to keep an otherwise Complete sealed
candidate Complete. Neither changes source-end evidence or permits rejoining.


The next concrete [R2b representation/marker guard contract](2026-12-01-representation-marker-guard-contract.md)
provides exact-edition source rows, literal join-operand projection and individual
profile/geometry/core-checksum/clock/channel readings. Review it before producer
code; individual readings do not waive actual source/prefix or phase authority.


R2b #249 APPROVE 4e4db262 is merged 6917924e. Next review
[R2c's trust-composition contract and ADR-0033 questions](2026-12-01-phase-trust-composition-contract.md)
before composing guard readings into phase transitions. Local checksum/support
rules are settled; the proposed admission/CSDW trust mappings are explicitly
unselected. No documentation approval supplies owner sign-off or completes the
finite witness inventory and atomic multi-owner storage review.

## R2d construction boundary after the private engine

#260's configured private R2c kernel is reviewed and merged. Review the
[concrete delivery and producer-coupling contract](2026-12-01-record-producer-coupling-contract.md)
before dynamic host code: ingress delivery publication is not producer
acceptance, and an admission retry must reuse the original pending delivery.
Actual connector/source scope, dynamic index/owner admission, closure handoff
and continuous-follower association remain separately tested constructions.
No component result replaces whole-host allocator or strict framed D1 gates.
