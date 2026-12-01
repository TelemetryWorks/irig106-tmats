# Coupled setup joining, mapped text and transition provenance

Status: **independently APPROVED as #224 at d7f55be6, merged**.
This is the next unblocked part of [#219's construction order](2026-12-01-counter-usable-operand-contract.md),
after #220 A1–A3 (last: #223 APPROVE d19f9bd7, merged). Names describe
responsibilities, not fixed public API spellings. No Complete record, active
definition, effective value or usable N is constructed by this proposal.

## Existing authority and concrete gap

Use [INT-011](../INTERPRETATIONS.md#int-011), the
[signed damaged-A clarification](2026-11-29-int011-damaged-a.md),
[INT-034](../INTERPRETATIONS.md#int-034),
[INT-045](../INTERPRETATIONS.md#int-045),
[INT-048](../INTERPRETATIONS.md#int-048) and
[ADR-0036 setup copy A](../adr/0036-core-reader-and-borrowed-data-spans.md).
Source bearings: 106-24R1 Ch11 §11.2.1.1 f p.11-8 (per-channel sequence and
rollover), §11.2.7.2 pp.11-50–51 (Format 1 setup segmentation), Ch9 §9.4.2
p.9-2 (physical attributes). Recovery follows the signed INTs, not a newly
inferred rule from those passages. Keep the
[assembly development analysis](2026-11-28-assembly-governing-development-analysis.md)
with its later setup-copy and damaged-A amendments.

SetupStream derives joining/stop/unavailable evidence but owns text through
OwnedSetupFragments, without the full packet-piece maps. OwnedSetupSequence
owns mapped text but accepts caller order without joining. AdmittedSetupFrames
binds actual raw source/framing, not the missing history. Running both text
owners in parallel would copy the same setup twice; attaching caller-supplied
join checks afterward would not prove they describe the admitted sequence.

The next mechanism must preview a transition, then commit mapped text, retained
transition evidence and state together. It is useful raw candidate construction,
not an authority wrapper. Existing observations and SetupJoinScope are still
host-supplied; neither a successful check nor the new constructor authenticates
PacketFacts, PacketInfo, profile applicability or source admission.

## 1. Share the existing transition logic without changing its behavior

Extract a private fixed-size join-state component used by the existing
SetupStream in release. It holds that stream's current first/last/stop/unknown
witnesses and same-channel unavailable barrier. A preview consumes scalar
incoming observation/scope and returns the prospective state plus event/check,
without allocation, text retention or mutation. The text-owning caller installs
that state only at its existing successful transaction boundary. For ordinary
non-appending observations, preserve the existing state/event semantics exactly.

Keep the public SetupStream API, wire-field comparisons, event kinds, Debug and
admission behavior unchanged. No new initial-fragment prerequisites, historical
field decoding, phase inference or stronger source authentication is added by
refactoring. Missing channel is not a different channel; known other-channel
traffic never stops this channel. Known failed same-channel guards dominate
unknowns, then unknown gives Unavailable, otherwise Joinable. Known barriers
stay sticky across a full wrap. Exact sequence +1 is measured from the LAST
admitted fragment and cures only unknown-channel evidence; keep that finding.
Unreadable same-channel sequence/other scope evidence stays unavailable.
The accepted 256*k masking limitation remains visible.

This private component may not expose a public constructor for joined history,
seal a phase, classify completeness or turn operational refusal into a stop/EOF.
Do not leave a second implementation of the state machine in the mapped path.

## 2. Couple the actual source and its generated transition receipts

Introduce a mapped candidate owner with one explicit channel, private shared
join state, an embedded OwnedSetupSequence and a flat receipt Vec. Initially
charge its full enclosing inline once, including both child headers and inactive
scalar slots. No public wrapping/adoption/from_parts path may turn an existing
arbitrary sequence or an existing SetupStream into a joined-history owner.

Preview the transition from the actual current state using the original
observation and explicit scope. Only Started/Joined can append text; for that
path validate current-packet Format1Data, reported prefix/text lengths and source
piece geometry through the reviewed #153 preparation before debit/allocation,
preserving its unavailable-coordinate behavior. Do not decode a new CSDW
profile or invent source bounds. OtherChannel returns its original event and
leaves this owner unchanged; it need not inspect irrelevant DATA or create a
redundant per-channel archive of unrelated traffic. INT-011's other-channel
provenance/information obligation remains with the host's charged returned-event
history; returning OtherChannel is not permission to drop that provenance.
Relevant stop/unavailable
observations retain their original diagnostic evidence without reading/copying
DATA, appending text or selecting a new candidate automatically. Preserve the
existing non-appending event-versus-DATA-validation distinction.

For each retained transition, store the original observation, original scope,
generated check/event, before/after assembled text extents and contributing pair
ordinal (or no contribution). Produce these receipts inside the same operation
that admits the mapped pair; do not accept caller-supplied successful receipts.
Unknown findings remain inspectable after damaged-A recovery. Retain relevant
non-appending observations under the same budget policy; no uncharged history
Vec or hidden retry queue. External full-packet archives and retained returned
events remain in their own explicitly accounted domain.

Every admitted pair must have the same observation and source geometry as its
receipt, in the same physical admission order. Validate complete associations,
not just equal source lengths or last-state equality. Receipts do not fabricate
packet identity from equal bytes, digests or numeric origin keys. A private
source-bearing build seam must retain its actual current DATA-view association
through validation so a substituted equal-bytes view refuses; that temporary
borrow is dropped before returning, never retained as a core block credit.
Equal copied host facts alone cannot reveal an unreported foreign packet.
Retain the actual sequence as the sole text owner: never feed the old copying SetupStream
alongside it, re-copy prior buffers or coalesce text to TmatsDocument.

Expose only immutable sequence/receipt views tied to this candidate. Existing
A1/A2/A3 methods can inspect that actual source while its borrow prevents append.
Receipt/map source observations and empty pair ordinals stay visible. A borrow
of these raw controls is not a final record revision, snapshot invalidation
scheme or authenticated semantic context.

## 3. One reservation covers payload, provenance and all growth peaks

Do not compose two public transactions as “admit a pair, then try_adopt”. That
would allocate the payload before the entire append's slot/history growth is
reserved, and a second refusal could leave half the candidate published.
Factor private preparation/building kernels where necessary; preserve every
existing standalone API's charge and rollback contract with its old tests.

Before allocation compute a checked additional peak: new text bytes, planned
map heap, the full replacement pair-slot buffer if growing, and the full
replacement receipt-slot buffer if growing. The old buffers remain charged in
the ledger during replacement. Existing spare slots are already charged; a new
pair header in those slots is not an extra standalone inline owner. The initial
enclosing inline already includes sequence/receipt headers and join state.

Reserve that ENTIRE extra peak once before constructing text, map or either
replacement buffer. Reuse fallible exact copy/map construction and capacity
guards. Check actual text/map/slot/receipt capacities and all pair/receipt
associations before publication. Final managed inventory is enclosing inline +
pair-slot capacity + all retained text/map heap capacities + receipt-slot
capacity, without duplicated embedded headers. On growth, use the existing
peak-before-retirement discipline: check actual extra peak while old buffers
are live, then retire exactly the old pair/receipt slot allocations replaced.
Never retire old payload/map charges or a standalone header never charged here.

Only after the last fallible check and the single commit may infallible moves,
new slot pushes and state installation occur. Move old pair/text/map owners,
never copy their buffers. A receipt-only observation charges any needed receipt
growth before changing first_stop/first_unavailable or other state. If no heap
growth is required, do not invent an allocation or refund already charged slots.

Any count/geometry/allocation/consistency/budget refusal drops all private output
and preserves previous pointers, capacities, receipts, tail/witness state and
ledger exactly. It publishes neither a copied fragment nor a new stop/EOF. No
automatic retry/buffering; the caller must retain or reacquire refused input for
explicit retry. Hold the aggregate ledger's external lock across the complete
operation. Drop does not refund; release the actual complete owner once. The
512 MiB budget and short-attribute density limit remain operational limits,
not a promise to accept arbitrarily dense valid text or a malformed verdict.

## 4. Separate real record production and its dependencies

This owner records decisions made from supplied evidence. The future real
assembler must feed all relevant observations through the reviewed core/types
adapter, retain source/admission/integrity evidence without core block owners,
establish phase binding and derive actual closure/classification under
INT-034/045/048. Missing such evidence remains missing; host-supplied scalar
fields are not upgraded by having passed through this mechanism. The adapter,
shared-types publication and profile/time boundaries require their existing
independent review; no dependency or packet reader is added here.

Only that actual producer can construct the immutable record/revision context
required by #219. No Complete enum, same_record boolean, “reviewed” string,
time-like observation or counter agreement supplies it. Pause/resource refusal
is not EOF; other-channel traffic is not a same-channel follower. Leading cuts,
empty/padding, source unavailability and established field ambiguity cannot be
cured by a final semicolon or checksum. Record-local field-ambiguity discovery
still needs reviewed cardinality and the inactive registry's separate gates.
No snapshot, closure, governance, eligible N or active definition is added in
these mapped-admission slices. The later record design must retain all signed
INT-031/034/039/045/046/048/051/053 distinctions rather than reuse a convenience
host gate. In particular, [INT-053](../INTERPRETATIONS.md#int-053) keeps QM's
comparison with the actually governing setup separate from previous-copy
equality. Receipts preserve per-copy identity for that later decision; they do
not select a governing target or override INT-039/048 multiplicity.

## Slices and independent acceptance oracles

| Slice | Deliverable / oracle |
| --- | --- |
| B1a | Private transition preview used in the existing SetupStream: all old joins, 42 false/unknown guard pairs, 256 successors, full-wrap barriers, pre-start/other-channel and refusal/retry behavior unchanged; no payload ownership change or public API expansion. |
| B1b | Complete enclosing peak-accounting/private mapped-append kernel: text/map/pair-slot/receipt-slot charges independently necessary before a panicking builder; old/new overlap, no-growth and mixed-growth cases, real allocation failure in each private buffer, native/i686 overflow and actual-capacity reconciliation. No half-public pair/history. |
| B1c | Actual candidate/event/source coupling: independent original text/map pointers survive append and slot growth; every accepted fragment has one correctly ordered receipt; 10,11,unknown,12 joins from last with the unknown finding kept; a gap or known stop remains sticky; no observer can forge a successful receipt. |
| Refusal matrix | At each copy/map/slot/receipt/validation/commit failure, compare all prior pointers/capacities/receipts/witnesses and exact ledger; retry only after explicit relief. Rejected input is not buffered and no source disposition or closure is inferred. |
| Provenance | A substituted equal-bytes DATA view at the private source-bearing build seam, or swapped pair/receipt association, refuses before publication; original source-view association is checked while borrowed, then released. Range/map access stays tied to the actual candidate sequence, including empty fragments and unknown labels. Equal copied host facts alone do not prove or disprove packet authentication. |
| Later gate | Merely retaining this candidate, or A3 framing it, cannot construct a Complete/eligible record or usable N. Test the real adapter/record path separately when available. |

Each slice needs tests/design first and independent review before proceeding.
If B1b is too large, split private accounting/build factoring before public
candidate exposure; do not expose a partial multi-owner transaction. Run full
relevant unit and integration targets without cargo name filters, preserve the
legacy public paths, and distinguish unreachable/private-corruption mutants
from production-reachable failures. Add bounded Debug and lifetime tests.

Counter rewriting remains out of scope under INT-066 A. All registry rows stay
inactive pending the exported 733-card review and separate freshness/review/test
gates. Actual timed recording traversal and allocation measurement remain the
setup-copy-plan step-4 follow-up. No new dependency, job-name change, publication
or merge is proposed. Any underivable semantic choice goes through ADR-0033.

## Validation boundary

This PR changes documentation and the requested two-region/second-item Debug
fixture only; library source is byte-identical to the merged #223 baseline.
MSRV 1.85 admitted_setup_frames passes 4/4. Compiled A24 (constant owner count)
and A25 (item span from region 0) are both killed by the new exact assertions;
production source restored. Formatting, trace freshness, 332 relative file links
and diff whitespace pass. No broader build is claimed for the docs/test delta.
All table hashes/checkpoints, requirements/markers, dependencies and workflows
remain unchanged; coverage stays 28/487. The planned B1 oracles above are not
executed tests or acceptance of the proposed construction path.


Independent review: #224 APPROVE at d7f55be64bbae63f026c7bbc003e1663629e330d,
now merged. CI 46551382099 passed 12/12; CodeQL 46551374508 passed 3/3.
The INT-053/per-copy identity references and explicit host other-channel
provenance sentence fold its two non-blocking documentation nits. The Debug
fixture delta killed A24/A25 and reviewer A27; the reviewer corrected and
re-ran an initial harness exit-status error before reporting those results.
[B1a](2026-12-01-setup-transition-preview.md) factors the private transition
preview in the existing stream; no mapped candidate is exposed by that slice.


Implementation staging: B1a [private preview](2026-12-01-setup-transition-preview.md)
merged after #225 APPROVE at 6a78e2ec. B1b first factors
[prepared mapped-fragment building](2026-12-01-prepared-mapped-fragment.md), used
in the existing standalone release path. This is not the complete pair-slot/
receipt-slot transaction; that and B1c exposure remain independently reviewed
follow-ups. No partially admitted candidate is exposed as a shortcut.


B1b now adds the [coupled private transaction kernel](2026-12-01-coupled-candidate-kernel.md)
after #226 APPROVE de76264d (merged). It compiles normally with localized unused
entrypoints until B1c public exposure, and its actual reservation/build/validation/
commit/move path is tested directly. No public staged owner, final record or
semantic authority is fabricated to consume the kernel prematurely.
