# Public core host implementation and whole-host acceptance

Status: ACCEPTED — #282 APPROVE at `09c8638b`, merged
`2381b8aa84f6ed67cc7cd4033742275efeeacbbd`; all 16 checks completed/success.
Earlier review-stop language below records the pre-merge stages, not an open
public-host hold. R3c/R4/R5 and other release obligations remain separate.
The [API contract](2026-12-04-public-core-host-api-contract.md)
merged through #280 (`be61578a`) and #281 (`d89856c4`). The coordinator relayed
owner implementation authorization dated 2026-12-08: **"Go ahead"**. The date's
time zone was not separately supplied. This authorizes implementation of the
reviewed surface, not release or broader semantic/retention policy.
[ADR-0044](../adr/0044-public-core-host-thread-safety-and-input-scope.md)'s two
quoted choices and the ADR-0043 coordinator derivation keep their own provenance.

## Boundary and implementation

One additive `core_host` module re-exports the facade implemented next to the
private strict producer. Host/Scope/Pending preserve the actual reader, buffer,
Result and one ingress projection; tmats performs no I/O. The sealed delivery
endpoint set gains only Host. A second attachment, including after abandonment,
refuses. There is no adoption/conversion from #241, owner/phase override, public
factory/fault/coordinate/permit or unknown-packet constructor.

The existing strict producer performs routing, E3b copy/map/framing, recipient,
Q and retirement publication. Host extends its ONE initial control reservation;
attachment uses reserve(0)/commit(0). No enclosing debit is nested. Opaque query
controls are measured by their actual inferred types using typed None values
that execute no view/factory. The existing catalog output header is subtracted
once from the enclosing public map's layout. Temporary reading-array and
returned-iterator controls are both prepaid. Caller-held extra collections or
repeated retained views remain separately accountable.

Premises resolve once on Host admission into a OnceLock on the borrowed immutable
Context: supported descriptor OR Missing/Unsupported/Conflicting, without a heap
adapter or self-borrow. Even negative results are cached. Existing private
unresolved contexts keep their original select behavior; every public Host has
resolved its context before delivery. Admission costs O(B); delivery does not
scan B premises. A 1-versus-1,024-premise equal-work test pins this, plus repeated
negative-result lookups.

Only the two retained identity pointers change: Recent's context and Plan's
receiver become usize addresses from ptr::addr(), used only for equality and
never converted back/dereferenced. Context borrowing and exclusive staging loans
retain the original identity semantics. Positive compile pins cover every public
type/view and returned iterator; Cursor readers are Send+Sync, Cell readers are
Send, and separate compile-fail controls reject Rc readers for Scope/Pending/
ReadAccess. The library keeps forbid(unsafe_code).

#241's CoreSetupCandidate/error/view signatures and behavior are unchanged.
Its only source-file addition is a crate-private borrowed-summary constructor.
#256's flat growth, views and charges are unchanged. Page/index allocation and
arithmetic errors are now preserved through the private strict adapter rather
than collapsed to Storage; nested payload/map allocation errors remain typed too.
The public matrix distinguishes capacity, checked overflow, unavailable
projection/seed/membership, source mismatch, protocol and allocation/budget
refusals. Capacity exhaustion blocks the scan permanently; resource retries use
the same Pending with no reservation/ledger borrow between calls. The defensive
reserve(0) refusal is tested only in budget's private cfg(test) overdrawn fixture;
the public setter still refuses a limit below charge.

## Fixed inventory and scope

Historical #282 inventory (approved at `09c8638b`). Superseded on 2026-12-08
by the [#284 R3c inventory](2026-12-08-paged-immutable-revision-handoff.md#memory-a-and-work),
which gives the successor Host inline, initial managed controls and Owner K.
The table below preserves #282's measurements; “unchanged” compares #282 with
#279, not with the later R3c implementation.

These are measured control layouts, not a public ABI or RSS promise. Both target
pins compile; native pins also execute on MSRV 1.85. i686 runtime pins print in CI.

| Named control | Native 64-bit bytes | i686 bytes |
| --- | ---: | ---: |
| Host inline | 47,080 | 33,224 |
| Scope | 168 | 136 |
| Pending | 192 | 120 |
| ReadAccess | 24 | 12 |
| All public extra controls incl. actual opaque iterators | 9,520 | 5,724 |
| Total initial strict + public managed controls | 112,528 | 73,236 |
| Retained Owner K (unchanged) | 29,200 | 20,856 |

The independent #279 recursive inventory plus the named public controls equals
the ledger at initialization and after publication. R=0; retirement retains
payloads and never refunds. Q <= retained owners <= floor(charged/K) remains
valid, with no Q<=A assumption. The whole-host fixture registers known input
capacity, core pool used_bytes and configuration controls in the SAME ledger
before Host admission, excluding duplicate embedded reader/Vec headers. It
releases external/source/config and Host charges only after actual destruction.
Allocator overhead and process RSS remain outside the claim.

Retirement still reaches only the reviewed combined catalog transaction through
the publication capability. S resolves by logical owner/receipt, not reused slot.
Exactly the #275/ADR-0043 exclusions apply. No new reporting cut is introduced;
#279's exact non-retiring differential and retired-S append regression remain.
Public changes use the same changed-target chain; explicit archive/range queries
are output-sensitive and never called from dispatch.

## Gates carried in this same implementation

- `tests/public_core_host.rs` drives real read/refill -> projection -> routing ->
  closure/reduction -> all current return/evidence/reading bookkeeping. The
  whole-binary System-forwarding allocator separately counts alloc, alloc_zeroed
  and realloc; a fixed TLS ledger checks deallocation pointer/layout pairs.
  Initialization/source creation/setup are counted separately; two pool blocks
  are explicitly primed at initialization, with no reader/transition warm-up.
  No-text windows begin BEFORE the actual read and include first pre-text,
  seal/retirement/Q resolution, sustained traffic, real terminals, fused EOF and
  explicit core-refusal permission. Zero headroom and refill boundaries are real.
- The fixture retains 2,457,600 setup-text bytes, exceeding the 2,097,152-byte
  configured current-packet pool, then verifies retained text/info after reader,
  buffer and pool destruction. Successful no-text windows assert 0/0/0, while
  setup windows see allocations. All tracked initialization/setup allocations
  pair at teardown. Failed realloc keeps the original pair; successful realloc
  replaces it even at the same address. A realloc-only positive control MUST
  trip the same zero-allocation assertion, independently of alloc/alloc_zeroed.
- Allocation failure at every successive staging factory preserves the receiver
  and ledger and permits exactly one successful retry on the same delivery.
  Public tests cover the reachable error matrix; cursor/generation corruption
  and overdrawn-ledger defensive cases stay cfg(test)-only, not public hooks.
- Public return counters repeat 4,096 silent Q links with A=0 and 65,536 real
  unrelated deliveries plus 65,536 private unavailable sideband reductions.
  Catalog has NO A or Q allowance, only changed links/arms. Evidence return adds
  at most 32 witnesses times fixed 32-finding/32-reading passes and <=8 radix
  paths per witness per affected owner. Unchanged traffic stays constant.
  Unknown sideband is honestly private: a delivered core packet always has its
  header channel; actual public unreadable input appears as recovery/tail/error.
- The ten guide fixtures also drive public Host and its reading/summary views.
  ExactEof is Supported, labelled "unconfirmed, last packet", with original
  Unconfirmed(ExactEof) and possible-loss count retained. Case 5 remains a public
  current baseline plus a private future fallback test, never forged evidence.
  The public rustdoc has synthetic hex, adjacent edition/section/figure/page
  citations, separate standard/policy explanations and executable delivery/retry
  examples. Borrow, escape, Clone and conditional-thread controls compile-fail.

## Verification record

Semver checks use cargo-semver-checks 0.52.0 (tool only, no project dependency):

- baseline `d89856c4`, release-type patch: 235 checks passed, 44 skipped; no
  required semver update. This protects main's existing #241/#256 surface.
- crates.io baseline 0.0.2, release-type minor for 0.1: 208 checks passed,
  71 skipped; no required update. This is API compatibility evidence, not a
  complete 0.1 release-readiness claim.

Eight independently injected mutants were rejected, with the sources restored
between invocations:

| Mutant | Separate invocation | Detection |
| --- | --- | --- |
| Rescan all premises on every bind | unfiltered `--lib` | B=1/B=1024 equal-work assertion |
| Report ExactEof as Passed | unfiltered `--lib` | public replay of the ten trust-C guide cases |
| Walk all records from `changes()` | unfiltered `--lib` | public 4,096-Q return counter ceiling |
| Allocate from `changes()` | `--test public_core_host` | whole-host zero-allocation window |
| Zero-allocate from `changes()` | `--test public_core_host` | separate alloc_zeroed count |
| Omit realloc from the zero-allocation assertion | `--test public_core_host` | realloc-only positive control fails to trip the assertion |
| Restore the stored raw context pointer | `--test public_core_host` | E0277 Send/Sync pins |
| Omit the public opaque query controls | focused `--lib` | independently pinned control inventory |

The initial `cargo test --workspace --all-features` run passed: 439 library
unit tests, 545 library integration tests (including 12 public-host tests),
5 CLI integration tests and 24 library doctests. Clippy with warnings denied,
rustdoc with warnings denied, formatting, trace-matrix regeneration, relative
links, MSRV 1.85 and the i686 cross-check also passed. Native and i686 layout
assertions remain in the library suite for exact-head CI execution.

The realloc mutant deliberately weakens the detector; it proves that a
realloc-only defect cannot silently pass that detector. It is not described as
an injected producer realloc. The positive control executes the real allocator
entry point. Exact-head CI and the final full-suite results are recorded with
the implementation PR.
[RELEASE-0.1](../RELEASE-0.1.md) keeps semantic/CLI/distribution obligations open;
this implementation must pass independent review and all same-PR gates before
public exposure is accepted.


## Public mapping review: R1–R4

The initial mapping follow-up at `80f779ad` changed tests and documentation
only. The subsequent coordinator nits change production instructions only in
the two configuration Debug formatters (public Premise/Context names and
public accessor fields); fields, signatures and accounting remain unchanged.

- The ten-guide-case public replay now checks every retained framing reading
  against its original core authorization: WithinSoft/NextHeader are Passed,
  neither is labelled unconfirmed, NextHeader retains the exact offset, StreamOptIn is
  Withheld, and ExactEof remains Supported with its qualification.
- The real clean/non-clean terminal test asserts packet changes have
  terminal_applied=false and actual terminal changes have true; fused EOF
  produces no change.
- A real mismatched-DATA first marker, then setup on an unused channel, refuses
  twice with UnavailableSeed at zero headroom. No owner, ledger, prefix or
  delivery identity changes; abandoning Pending still blocks a new read.
- After core-retry permission, try_apply must return AlreadyAccepted without
  mutation. The resource-retry case checks Preflight, all retained budget
  fields, and requested_additional against the same ledger's independent
  try_add refusal.
- Additional rustdoc compile-fail controls pin Pending not-Clone (E0599) and a
  Send-only reader's Scope not-Sync (E0277), complementing the existing positive
  conditional pins and Rc negatives.

Each mutation below was applied independently and restored before the next run.
The three framing mutants fail an unfiltered library run; the remaining mutants
fail the unfiltered public_core_host integration target. Every failure is the
intended assertion, not a compilation failure.

| Mutant | Test that rejects it |
| --- | --- |
| M15: confirmed size reported Supported | public_core_host_replays_the_ten_guide_cases_without_fabricating_future_authorization |
| M16: NextHeader offset omitted | same public guide replay |
| M17: StreamOptIn reported Unsupported | same public guide replay |
| M06: terminal_applied always false | real_clean_and_nonclean_terminals_return_qualified_changes_once_at_zero_headroom |
| M12: UnavailableSeed reported InconsistentEvidence | an_untrusted_first_candidate_refuses_a_new_channel_seed_without_publication |
| M03: permission does not mark Pending accepted | actual_core_refusals_require_explicit_permission_and_never_advance_the_producer |
| R4: admission_phase accessor returns None | public_text_views_handoff_retirement_and_explicit_retry |
| R4: budget accessor returns None | same public retry test |
| R4: requested_additional accessor returns None | same public retry test |

These pins exercise reachable current-core behavior. They do not claim to
construct a future authorization or traverse 2^64 public ingress ordinals.

The initial follow-up baselines ran in separate Cargo invocations: 439 library unit
tests, 546 library integration tests (13 public-host tests), 5 CLI integration
tests and 26 library doctests, all passing. Clippy with warnings denied, fmt,
trace-matrix consistency, relative links and diff whitespace also passed.


### Coordinator nits: independent differential and public diagnostics

The in-PR public-versus-private differential runs 256 deterministic traces of up
to 12 real packets, plus actual terminal and fused deliveries. It uses separate
readers, ingress state, producers and ledgers with matching source labels.
Per-channel sequences continue through SRCC=0/1 setup, empty/non-empty text,
ordinary/other-channel packets and supported time markers. Cases include
recovery before the first packet, non-clean tails, pauses, capacity refusal and
zero-headroom text refusal followed by relief on the same Pending. Nonzero
coverage assertions require refusals, retries, terminals and retired owners.

Expected values come from the second private producer's retained fields, not a
second public facade or the public reading projector. After each delivery it
compares public results/errors, record/active counts, text and full ranges,
source maps, frames, receipts/scopes/summary intervals and losses, join-facet
witnesses, seals, evidence origins/findings/PacketInfo, framing readings,
continuity and current changes/terminals. On refused resource attempts, both
full snapshots stay exact; each ledger matches its own independent inventory.
This is a bounded mapping regression test, not the allocator/work-bound oracle.
It does not manufacture public unknown-channel or future-authorization input.

Rc-reader compile-fail controls now test Send and Sync separately for Scope,
Pending and ReadAccess. The existing Send-only positive and Sync-only negative
controls remain, as does Pending's independent not-Clone control. Debug tests
assert the public Premise and Context names and bounded fields without printing
caller labels or private request/descriptor names. No Debug snapshot of producer
payloads or archives was added.

Three cheap private conversion checks pin the otherwise impractical u64 ordinal
exhaustion, overflowed budget scalar, and DeliveryError::Budget phase mapping. They are explicitly private adapter tests, not fabricated public
reader executions. The unavailable-future label has an adjacent comment stating
that pinned core 0.3.0 cannot emit that authorization; its existing private
fail-closed evidence remains separate from public guide fixtures.


A supported-call public ledger fixture also reaches the overflowed admission
row: register usize::MAX on a usize::MAX-limit synthetic ledger, then attempt
Host admission. It refuses atomically with SizeOverflow and the original
Preflight/budget/requested-byte scalars; no giant allocation is attempted or
claimed. Thus M09 is not treated as unreachable in the public API. M07 and M10
are pinned directly in the private adapter without adding any public fault hook;
M20's current-core impossibility is documented beside the future fallback.

All six requested mutants were each run separately through unfiltered `--lib`,
`--test '*'` and `--doc` targets, restoring production sources after each
mutant. K means the intended assertion killed that mutant; P means that target
passed. A passing unrelated target is not counted as a kill.

| Mutant | lib | integration | doc |
| --- | --- | --- | --- |
| M15: confirmed framing reported Supported | K | P | P |
| M16: NextHeader offset removed | K | P | P |
| M17: StreamOptIn reported Unsupported | K | P | P |
| M06: terminal_applied always false | K | K | P |
| M12: UnavailableSeed mapped InconsistentEvidence | K | K | P |
| M03: permit leaves Pending unaccepted | P | K | P |

The independent differential itself rejects M15, M06 and M12. Additional
separate sensitivity runs reject M07, M09 and M10 in the private adapter test,
M09 in the public overflow test, and each private configuration name restored
independently in the Debug test. No compilation failure is counted as a kill.

Final coordinator-follow-up baselines, in separate Cargo invocations: 441 library
unit tests, 548 library integration tests (15 public-host tests), 5 CLI tests and
29 doctests, all passing. Clippy with warnings denied, formatting, MSRV 1.85,
trace-matrix consistency, relative links and diff checks pass. Semver checking
against the first public head `a85238b4` with release-type patch passes all 235
applicable checks (44 skipped), with no required update. This does not turn
Debug text into a stable wire format or change the pending implementation-review
gate; exact-head CI remains required.
