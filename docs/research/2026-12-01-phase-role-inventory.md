# R2c: closed phase roles and atomic publication contract

Status: concrete implementation design for independent review before consuming
transitions. Stacked on the accepted trust C record/guide in #258. No new trust
policy, Rust API, phase engine, requirement marker or registry activation.
The [R2c parent contract](2026-12-01-phase-trust-composition-contract.md)
requires a named finite role inventory and concrete atomic storage/source
review; owner trust C resolves its policy questions, not that storage proof.

## 1. Inputs and authority

Authority is [INT-011](../INTERPRETATIONS.md#int-011),
[INT-028](../INTERPRETATIONS.md#int-028),
[INT-034](../INTERPRETATIONS.md#int-034),
[INT-045](../INTERPRETATIONS.md#int-045),
[INT-048](../INTERPRETATIONS.md#int-048),
[INT-051](../INTERPRETATIONS.md#int-051),
[INT-052](../INTERPRETATIONS.md#int-052),
[INT-053](../INTERPRETATIONS.md#int-053),
[ADR-0042](../adr/0042-phase-trust-c.md) and the
[synthetic guide](../guide/time-seal-trust.md). No rule for time-value decoding,
reserved bits, adoption, a default, uniqueness, Complete or usable N is added.

Only actual R2a packet/terminal observations, fresh R1a/R1b/R2b bindings and
source-bound trust C local readings enter the producer. PacketInfo existence
alone is not trust. A caller label is provenance, not source identity; a
labelled explicit session-start assertion is required for initial authority.
Do not infer it from the first frame, offset 0, sequence or SRCC. Binding
premises remain explicit interpretation premises, not discovered editions.

A first-fragment SRCC reading must be associated with the ACTUAL first
validated text admission, never a freely chosen later BoundSetupTrust view.
Require the private E3b ready state's Started event, ordinal zero, receiver,
original packet, CSDW/range and binding association BEFORE commit. Later
fragments retain their fields and disagreement evidence; they cannot repair,
restart or replace that first eligibility. No public candidate adoption,
from_parts, caller trusted/sealed flag or scalar record/revision ID.

Initial and update phases stay distinct. Apply INT-045's signed initial
first-candidate/static-prefix and first-trusted-marker closure rules, retaining
the earlier candidate/blockers and never using a later good marker to certify
it as the initial first-time boundary. Update eligibility uses only the first
SRCC proof. Ordinary mid-session interleaving is not an initial-prefix ban.
A closure marker's bytes are never appended as text. The closure evidence
includes the actual sealing packet through its checked end (INT-028(a));
it is not backdated to the last text fragment. Freeze raw extent identity
without rejoining later text. R3/R4/R5 still derive revisions, completeness,
cut/ambiguity precedence, premature-seal readings and the sealed-text G\\SHA
exception; none follows from local marker support alone.

## 2. Proposed closed inventory: 32 roles, u32 mask

Each role is first occurrence only within its phase; role bits never clear.
A physical event that installs several new roles gets ONE witness with their
combined mask. A later event installing a different role gets its own witness.
Byte equality never deduplicates distinct events. At most 32 witnesses can
exist: every new witness consumes at least one previously unset role.
No generic 'first bad packet' stands in for these independent dimensions.
All 32 bits of the u32 are occupied. Adding a role requires a reviewed mask
and storage-layout change, updated slot/payment proofs and executable gates;
it is not a silent extension of this inventory.

| Bit | Named role | Evidence/trigger |
| --- | --- | --- |
| 0 | FirstTimeCandidate | First source/profile-qualified candidate under INT-045, including an untrusted candidate; never replaced |
| 1 | InitialOrderingViolation | First established non-static-Format1 event in the initial prefix; not mid-session interleaving |
| 2 | SourceInventoryUnavailable | First actual unavailable source inventory/tail/terminal evidence; not pause or positioned resource refusal |
| 3 | LayoutBindingUnavailable | First missing/unsupported binding reading, explicitly unavailable |
| 4 | InitialFirstCandidateUntrusted | That first candidate cannot support the initial proof; later good markers do not erase it |
| 5 | FirstSrccDisagreement | First later fragment whose readable SRCC differs from the retained first reading; does not change first eligibility |
| 6 | MarkerUnsupportedProfile | R2b Eligibility::UnsupportedProfile, never an inferred modern profile |
| 7 | MarkerReservedType | R2b's reserved time type under the actual profile; never promoted to a recognised marker |
| 8 | MarkerUnsupportedRevision | R2b revision mismatch with expected/actual literal retained |
| 9 | MarkerShortCsdw | R2b short-CSDW reading |
| 10 | MarkerUnsupportedShape | R2b expected/actual geometry reading |
| 11 | MarkerUnsupportedSelector | R2b selector reading |
| 12 | MarkerSecondaryFailed | Core-selected byte reading failed; alternative word reading never chosen |
| 13 | MarkerSecondaryUnavailable | Required secondary evidence unavailable, distinct from failure |
| 14 | MarkerDataFailed | Actual core Mismatch |
| 15 | MarkerDataNotChecked | Actual core NotChecked, unavailable rather than failed |
| 16 | MarkerDataUnsupportedFuture | Unknown checksum outcome withheld until reviewed |
| 17 | FramingStreamOptIn | Trust C withholding with original authorization kept |
| 18 | FramingUnsupportedFuture | Unknown size authorization withheld until reviewed |
| 19 | MarkerChannelUseFinding | Located channel-0 / 106-17+ time finding, separate from marker support |
| 20 | FirstSrccZero | Actual first receipt's defined zero; later one cannot qualify |
| 21 | FirstSrccUndefined | Actual first binding has NotDefinedByLayout; never false/zero |
| 22 | FirstSrccDataFailed | First receipt's DATA failure with readable SRCC retained |
| 23 | FirstSrccDataNotChecked | First receipt's not-checked/unavailable DATA qualification |
| 24 | FirstSrccDataUnsupportedFuture | First receipt's unsupported checksum qualification |
| 25 | FirstSrccFramingWithheld | First source lacks trust C framing support; raw bit remains; [explicit derived composition](../adr/0042-phase-trust-c.md#derived-first-srcc-framing-condition), tested by guide example 10 |
| 26 | InitialStartUnavailable | Explicit start assertion absent/unavailable; absence is a control fact, not evidence that bytes were lost |
| 27 | BindingConflict | First actual conflicting binding premises, retaining their distinction from missing premises |
| 28 | RecoveryBeforePacket | Actual recovered/skipped-byte evidence, separately located; no automatic run cut |
| 29 | InitialSealBoundary | Actual selected initial closure event, with first-candidate/prefix findings retained separately |
| 30 | UpdateSealBoundary | Actual selected SRCC-update closure event, with earlier findings retained separately |
| 31 | FirstContinuousFollower | First producer-proved post-seal related +1 follower; only R5 consumes the ambiguity/classification consequence |

These are storage roles, not new validity findings. Raw outcomes and each
original guard remain independent. A reserved type cannot install a positive
recognised-marker boundary. An unsupported binding cannot supply eligibility.
First-source conditions already represented by a text receipt use a checked
private receipt link, not a second PacketInfo/text copy. Assertion absence is
stored as a labelled control fact/receipt anchor, never fabricated PacketInfo.
The continuous-follower role needs the actual R2d/R5 old/new source/binding
comparison; it cannot be populated from a caller same_record flag. A bounded
per-channel recent-seal/continuity link must avoid scanning archived records;
known same-channel barriers stay sticky across wrap, and +1 arithmetic alone
after missing observations cannot revive an old relation.

## 3. Witness shape and payment

Proposed phase owner: immutable first-receipt link, labelled phase/session
premises, monotone role mask, capture count/order, selected closure coordinate
and `[Option<PhaseWitness>; 32]`. Slots are prepaid inline. A witness contains
its new-role mask, original source order/origin, all applicable fixed raw guard
readings, and a CLOSED payload: actual owned E1 PacketInfo, checked first/text
receipt link, or actual bounded R2a ingress summary with no PacketInfo.
The prepaid witness-array cost per owner is exactly
`32 * size_of::<Option<PhaseWitness>>()`, in addition to the role mask,
coordinates and other enclosing controls; it is not 32 mask bits alone.
The largest closed payload includes owned core PacketInfo, so control storage
can dominate a tiny record. Concrete native/i686 byte
counts and inventory assertions are required in the implementation review;
this design does not invent a size for an as-yet undefined Rust witness.
Archived sealed owners keep all 32 prepaid slots and their full charge.
There is no seal-time compaction or refund; any later compaction would need
its own fallible-before-commit peak/accounting review. Repeated small records
may reach ordinary BudgetExhausted from controls alone, with explicit retry
and no malformed-input implication.

Only source-bearing private factories construct these alternatives. No Clone,
Default/from_parts or public construction of witnesses/phase owners.

Time CSDW guard scalars/prefix are metadata; retain them and original spans,
not a copied time body. PacketInfo retains stored/byte/word/reserved checksum
readings and the exact admission qualifier. No second text copy, persistent
core reference/credit, allocated string/error rendering or per-event archive.
All other events still reach the caller with original evidence before reuse;
ADR-0041's labelled summary and separate possible-loss counts remain required.

Charge the COMPLETE producer-owned enclosing control once, including every
fixed slot, context/label backing and prepaid active-owner routing/scratch
capacity. If text starts a new owner, extend E3b's ONE full peak before any
copy/build/capture; do not admit a child phase after text has already committed.
First receipt links are validated against that same ready source and actual
receiving owner before the single commit. No independently admitted public
CoreSetupCandidate becomes an authenticated record by handoff.

Native/i686 tests must independently inventory all controls/capacities, pin
checked overflow before allocation, actual simultaneous peak, exact rollback,
release/retry and success ledger B - R + retained additions. No Drop refund.
Density and initialization refusal remain operational BudgetExhausted; no
malformed/cut claim or hidden budget exemption. New phase owners arise only
from initialization/setup processing, never because an ordinary time packet
arrived. Retain first-contributing-fragment order without assigning governance.

## 4. Non-setup update and multi-owner atomicity

Let A be the explicitly admitted capacity of the host's prepaid active-owner
index, fixed during initialization/setup processing. Simultaneously active
owners cannot exceed A; attempting to add another owner requires an ordinary
setup-time admission before publication, never allocation on a marker.
A marker may visit at most A indexed active owners and a fixed number of
32-role passes per owner, plus current-packet spans/profile premises. This
is O(A * 32), not a channel-count-independent constant. A counts initial and
update owners separately; no unproved one-owner-per-channel assumption is
used. Growth of the active-owner index itself follows the applicable D1
storage rules: paged storage for the strict per-append route, or checked
geometric growth where D1 permits the tested total-linear move bound. Never
grow exact-by-one or fall back to smaller/exact growth after refusal or near
the limit. Charge actual capacity including slack and the full old/new peak
before retirement. Index moves and routing visits belong in the whole-append
work counters; a geometric subtotal alone does not certify the strict route. Implementation must report/limit A, count routing visits against that
admitted bound and test a full index. Archived owners are excluded. This is
a resource bound, not a rule dropping candidates or selecting governance.

Preview all affected phase owners allocation-free in actual source order.
Compute every new-role mask, available fixed slot and boundary/source relation
before mutation. A zero new-role mask with no other transition makes no capture
or reservation. New roles consume prepaid slots under reserve(0)/commit(0)
and must work at zero headroom. One event carrying several facets never
consumes several slots. Never allocate a Vec/sort index to stage a marker.

For a marker affecting several active owners, sequential per-owner commits
are forbidden. The real host's prepaid active-owner index supplies ALL affected
targets; an arbitrary caller subset is not authority. Validate all target/source/
context and slot associations before any publication. A proposed private
batch capture permit retains the actual immutable source &PacketInfo and
checks E1 identity/full-field equality under the enclosing reservation. It
also fixes the target count/capacity proof. After the ONE commit, copying the
already-validated all-scalar core-0.3.0 metadata into proven slots is infallible;
no validation, allocation or source-substitution failure remains after commit.
No public unbudgeted snapshot/Clone API is introduced. Re-audit before a core
pin change; this is not a generic promise about future PacketInfo layouts.

The concrete Rust batch-permit and producer/source lifecycle require review
with implementation. No heap pending-capture Vec, lost source borrow or
caller Boolean may replace that proof. Hold the actual packet borrow and the
external ledger lock throughout. Any pre-commit failure preserves ALL owners,
role masks, capture order, boundaries, text/maps/receipts and ledger exactly.
Return the original event even when retained evidence uses a bounded summary.

## 5. Required executable gates

Before consuming transitions are accepted, pin every role independently,
including a later event introducing a new blocker after earlier roles. Pin
one multi-role event/one witness, chronological witnesses, all 32-role bound,
initial first-bad/later-good retention, unknown start/prefix/binding, reserved
or unsupported markers, first0/later1, first failed/not-checked/undefined SRCC,
secondary-only first failure, repeated1, interleaving, actual source recovery,
zero-headroom first transitions, wrapped sequences and continuous followers.
Use the guide's actual reader outcomes; integrity never creates Incomplete.

Pin initial/update isolation, source/context/receipt substitution, a failure
on the LAST target of a multi-owner marker with exact rollback of the first,
no second text copy, actual source coordinates including sealing packet end,
no core credits after reuse/drop, no rejoin or implicit governing/Complete.
Use real producer admission/ingress artifacts; test-only from_parts/status
constructors cannot certify source or phase authority.

Count the ACTUAL transition/capture/publication path, all scans, role visits,
routing and old/new metadata moves. Per active owner work is bounded by fixed
32-role passes plus actual current-packet spans and configured premises;
there is no old text/fragment/receipt/archive term. Repeated receipt-only,
pre-start/post-seal/other-channel/time floods must allocate nothing, move no
old slots and grow no ledger. Active-owner routing must not scan the archived
sealed inventory. Framed batching must meet whole-append D1, not merely local
role/store counters; existing flat-store growth repair remains a release gate.

The first publicly reachable phase/host slice MUST include an untimed tests/
alloc+realloc counter including source creation/projection, phase routing,
first transitions, sustained floods, pool/refill and event bookkeeping. Keep
library forbid(unsafe_code); no hidden public hook, test-only safety weakening
or new dependency substitutes. Private work counters/source inspection do not
certify that host allocation gate. No release/usable N while registry step 3
and R3/R4/R5 qualification remain unimplemented/unavailable.
