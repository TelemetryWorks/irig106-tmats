# Atomic private core-input preparation: E3 storage prerequisite

Status: proposed lifecycle review after #234 APPROVE at `8bb648a0`, merged
`e2fde72f`. Documentation only; no new public or private implementation is
claimed. This follows the explicit temporary-input lifecycle review gate in
[the core-receipt contract, section 4](2026-12-01-core-receipt-transaction-contract.md#4-sourceprojection-boundary-is-explicit-not-silently-upgraded).
The [generic transaction](2026-12-01-generic-core-receipt-transaction.md) already
couples both concrete payload modes, but its span list and source-piece array
are separately charged inputs constructed before that transaction starts.

Authority: [ADR-0036 setup copy A](../adr/0036-core-reader-and-borrowed-data-spans.md),
memory A, the reviewed #229/#232 storage
contracts and #234 source/receipt checks. This proposal changes ownership and
accounting only. It neither interprets another wire field nor answers the
pending [ADR-0033](../adr/0033-owner-signoff-and-independent-ai-interpretation-review.md)
host-provenance question. A semantic gap goes to ADR-0033.

## 1. Private concrete operation, no producer or public shortcut

Add a private core-mode operation receiving the actual CorePacketSource, the
original SetupPacketObservation, supplied SetupJoinScope and the shared ledger.
It constructs its own temporary span/piece inputs, rather than requiring the
caller to admit a PairedDataSpans owner first. Keep the existing supplied and
externally prepared paths working through the same join/build/validation code.
No public generic, builder, success receipt, from_parts, snapshot constructor or
adoption/wrapping route is introduced by the implementation of this proposal.

The observation remains explicitly supplied and unqualified. Header fields and
origin offset must still be strict Some(actual header)/Some(info.offset), even
at zero. Validate before preview/routing, including OtherChannel and unchanged
no-text events. Actual core metadata does not establish FRMT/RCCVER, reviewed
binding, candidate phase, recording/input/packet ordinal or record identity.
This operation does not become a real projection producer just because it
constructs the physical descriptors internally. Do not fill missing observation
fields from the packet and call that validation.

Text requires the original four raw prefix bytes and exact packet-relative
text_span; empty text permits None or the exact empty span as #234 does. The
caller does not supply the new temporary pieces. Derive them from actual core
DATA spans, with no fixed header-length assumption, guessed block labels,
coalescing, padding removal or second full text copy. Preserve all source bytes.
One piece corresponds to each nonempty CSDW-stripped original span, exactly.
Core has no stable block label here, so each generated block is None. The
four-byte split reuses Format1Data's existing source: 106-24R1 Chapter 11
section 11.2.7.2 / Figure 11-34, page 11-50. No FRMT/RCCVER layout decoder or
new interpretation is introduced.

Keep the explicit source-less supplied no-text path separate. Operational
allocation/budget/geometry refusals do not become a source-less packet event,
Interrupted, EOF, retained cut or malformed verdict. No complete partial/error
producer is specified here. Missing producer semantics remain separate work.

## 2. Route without allocating, then count from the actual source

Run the existing shared preview after strict header validation. OtherChannel
and unchanged-state no-text events return before input preparation, capture or
reservation. State-changing no-text events use the existing prepaid witnesses:
reserve(0), bound capture/receiver validation, commit(0), infallible witness/state
move. They create no span list, piece Vec, map or text. Every event still reaches
the host; the host's recording obligation is not discharged by that return.

Only a prospective text contribution traverses original DATA to count inputs.
Use repeated allocation-free traversals over the same immutable current packet:

- checked DATA byte total and raw four-byte prefix;
- count D of actual DATA slices for a borrowed reference list;
- count P of nonempty text slices after stripping the prefix exactly once;
- text length and packet-relative start/end from actual core ranges;
- existing candidate pair/text-entry lengths and capacities for replacement.

Check short DATA, sum/range/observation disagreement and arithmetic overflow
before allocation. Do not enumerate bytes to synthesize span lengths, assume a
maximum number of blocks, or retain a core block to avoid the eventual copy.
Empty text still contributes one pair and one text receipt, with zero source
pieces. Its DATA reference list still covers the original prefix.

The planned map heap is the existing one-fragment/P-piece provenance shape.
Factor its checked count-to-capacity charge into one shared helper used by both
PreparedProvenance and this preflight. Do not maintain a second guessed formula
or duplicate a constant for a provenance slot. After the lists exist, the real
PreparedSetupFragment must independently agree with that counted shape and
planned heap before building. Counts are private source-derived facts, never a
caller-supplied plan that bypasses validation.

## 3. One reservation covers temporary and retained capacity simultaneously

The candidate's full concrete inline and three witness entries are already
charged at its initial admission. Keep charging the actual CorePayload entry
size, never the supplied Receipt size or a standalone evidence subtotal.

A private TemporaryInputs owner contains two Vecs: borrowed DATA slices and
SetupSourcePiece descriptors. Charge its enclosing inline once (both headers),
plus D * sizeof(borrowed slice) + P * sizeof(SetupSourcePiece). Temporary views
such as Format1Data borrow these buffers; they do not own another list or text
copy. This does not claim that all Rust stack locals or allocator overhead are
managed heap/RSS. No second PairedDataSpans owner or duplicate inline charge is
hidden inside this preparation.

Let T be that temporary charge, H the new text/map heap, S the replacement pair
backing and E the replacement concrete text-entry backing. Let R be old pair/
entry backing actually replaced. Reserve checked T + H + S + E once, while all
old storage remains live and charged. Take that reservation BEFORE allocating
either temporary Vec, capturing PacketInfo, copying text/maps or allocating
replacement slots. Do not call the existing standalone list admission, publish
its charge, and then start another candidate transaction. Do not nest a second
reservation or commit a pair, list or snapshot independently.

Both temporary Vecs use fallible exact reserve with pre-push count/capacity
tripwires and final-length checks. Fill them only from fresh traversals of the
receiving source. There is no per-span temporary heap, fixed-size limit or
fallback coalescing buffer. Recheck original subslice pointers, complete piece
geometry and exact descriptor count, including extra zero-length descriptors.
An equally sized foreign list cannot substitute for actual receiving bytes.

## 4. Validate privately, release temporary owners, then commit once

Factor the existing text transaction so building/validation and the final
commit/application can share one live reservation with the new temporary
preparation. Both existing concrete modes keep one implementation of pair
building, post-build validate_pair, source validation, replacement-slot checks,
receipt association and final infallible moves. Do not fork a second join or
copy/map algorithm for this entrypoint.

The privately validated result contains only owned pair/empty replacement
buffers, scalar receipt/state facts and the bound core payload. It cannot
borrow TemporaryInputs or Format1Data. Validate all original DATA/piece/pair
associations while those inputs are still alive; retain the bound PacketInfo
borrow to the actual current packet until commit. No externally constructible
"validated" object or adoption API may bypass these checks.

Reconcile actual capacities of BOTH temporary Vecs and all retained buffers.
Compute actual peak T_actual + H_actual + S_actual + E_actual and retained
additional charge H_actual + S_actual + E_actual separately. Check the full
actual simultaneous peak against the PRE-reservation ledger, before retiring
any old slots or forgetting temporary capacity. Planned exact reserves may
return spare capacity, so planned T is never a proxy for T_actual.

Reuse the existing BudgetReservation::check_actual read-only peak check on the
live reservation and its checked overflow/exhaustion arithmetic. It neither
commits, changes the ledger nor retires anything. After it succeeds, drop TemporaryInputs
and all its views; then the existing commit_replacing receives only actual
retained additional bytes and R. It still checks its own retained peak and
retirement bounds. ONE final commit publishes the retained charge. Only then
perform the existing infallible pair/entry/payload/state moves.

This is not commit(temporary + retained) followed by a fallible try_release, nor
retirement of temporary bytes that were never in the pre-reservation charge.
The temporary peak is checked while known and live, then the temporary owners
are gone before the final retained debit. Any count, allocation, consistency,
actual-peak or final-commit failure drops private output and the uncommitted
reservation; the prior ledger and candidate remain exact. Source packet stays
available for caller-explicit retry. The final source-bound check must still
match the receiving packet before commit; it is not discharged by equal bytes.

Hold the external aggregate-ledger lock throughout. Do not refund prior payload
or map charges, buffer refused input, retry automatically or refund on Drop.
Release the actual final candidate once after its last owner, as before.

## 5. Implementation slices and independent acceptance oracles

| Slice | Deliverable and oracle |
| --- | --- |
| E3a shared private factoring | Pure count-based provenance charge reused by old preparation; existing check_actual used on a live reservation; separate validated-build/final-apply path reused by supplied and core modes. Existing tests and charge/layout behavior remain. Integer-only overflow on native/i686, no caller count/proof constructor. No public exposure. |
| E3b private core-input operation | Actual core traversals count and build both temporary inputs beneath the ONE full reservation; source checks run before temporary owners disappear; final retained debit excludes them. Real-reader differential against the already reviewed externally prepared path, with identical events/state/pairs/maps/retained payloads. No producer/host-policy claim. |
| Temporary refusal matrix | Omit temporary inline, each temporary capacity, text/map/pair/entry charge independently before panicking builders. Fail each allocation with late prior output alive; reject short/excess/foreign/misaligned/missing/extra-zero pieces. Compare exact state, all receipts/payload fields, pointers/capacities and ledger; retry explicitly. |
| Actual-capacity peak | Force spare capacities in either temporary Vec. A budget that fits the final retained owner but not simultaneous actual temporary/retained peak refuses with no residue. Relief/retry succeeds; final charge is independent retained inventory, not planned peak and not actual peak. No temporary retirement or second refund. |
| Source and release | Empty and two-/many-span packets, prefix crossing a span, secondary header, checksum/filler crossing a block, all failed/unchecked integrity readings, equal-content foreign receiving source and changed offsets. Owned text/map/evidence survives packet clear/reader/pool drop with zero retained credits and no second setup copy. |
| No-text routing | Pre-start, OtherChannel, first stop/unknown/barrier and sustained post-stop/wrap traffic at zero headroom never reach temporary-input builders. Preserve exact edge bits/scope/pair-count ordering and original returned events. Private pointer/ledger/tripwire oracle only. |

Run all affected legacy unit/integration targets without positional test-name
filters, including old standalone provenance/prepared fragments, supplied/core
mapped paths and source adapter. If shared arithmetic or ordering changes, run
both old and new mutants. Bounded Debug and input/capture lifetimes remain
required; no test-only unsafe-policy relaxation or hidden public hook.

## 6. Public allocator, producer and host-provenance gates stay open

This design and E3a/E3b are private storage work. Neither is the first public
B1c/E3 exposure. At that exposure a committed untimed alloc/realloc counter in a
separate tests/ integration crate is a HARD gate: separate initialization and
setup-text allocation, then count all first no-text transitions and sustained
mixed traffic, including pre-start and OtherChannel, with zero alloc/realloc
calls and zero ledger growth. No weakening forbid(unsafe_code), new dependency
or hidden hook. Buffer/ledger/tripwire tests do not replace that counter.
Whole-host Q9 additionally includes dispatch, event handling, pool/refill and
bookkeeping. The future public API itself needs its own review.

No summary/discard/archive policy is selected. The ADR-0033 provenance answer
still blocks host history implementation and any claim of complete E3 host
provenance; it does not block these private allocations/source-association
steps. A real FRMT/RCCVER/scope/partial-event producer also needs review before
claiming original projections rather than supplied observations. Returning all
events alone fulfills neither missing producer nor host-history obligations.

INT-031/034/039/045/046/048/051/053 record, cut, ambiguity, closure and governing
facets remain separate real-producer work. No record/revision identity, default,
usable N or counter pass follows from this storage. Rewriting stays outside
scope: future INT-066 A recompute requires its unique well-framed existing
reviewed target, established applicability/scope/complete members, contiguous
distinct 1..k, no compatible unassigned evidence and k within the counter's own
range; no insertion, renumbering, highest-index/distinct-count shortcut or
guessed opaque X/private counts. Unknown evidence, duplicate target, gaps or an
out-of-range result refuse while preserving the original. Malformed-old-value
replacement remains separate from validating the old counter.

All registry rows remain inactive pending the owner's exported 733-card
(731-row) comparison at HTML SHA-256
`f9cd00854b27a7e85352cf6c91de382b63786dca759f56a1946389bafc2cda2c`
and separate freshness/interpretation/executable gates. Review artifacts,
dependency pins, workflows and requirement markers remain unchanged. Timed
traversal/metadata-text measurement stays the copy-plan step-4 follow-up.


## Validation boundary

Documentation only against main `e2fde72f`. No source, public export, manifest,
lock, app, workflow, marker or registry artifact changes. All 305 relative Markdown links (including four anchors), trace freshness and
whitespace checks pass. No build, execution, mutant, allocation
measurement or acceptance of the proposed E3a/E3b implementation is claimed.


## Independent review and first implementation

#235 independently APPROVED at `7ac092da6b86b97b7790ba931a8ecfeaf6b46b17`,
merged `eaef48f9`. Exact-head CI 46579848457 passed 12/12 and CodeQL
46579844574 passed 3/3. The reviewer checked the existing check_actual and
commit_replacing arithmetic and all temporary/retained lifetime boundaries.
No allocator or host policy gate was waived. The first implementation is
[E3a private text staging](2026-12-01-private-text-transaction-staging.md);
E3b actual source-input construction remains separate.
