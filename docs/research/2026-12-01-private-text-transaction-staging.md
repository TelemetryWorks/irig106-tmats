# E3a private text transaction staging

After #235 APPROVE `7ac092da`, merged `eaef48f9`, implement the first slice of
[atomic core input preparation](2026-12-01-atomic-core-input-preparation-contract.md).
Tests/design first. No public exposure, host history policy or producer claim.

Expose the existing provenance heap-count arithmetic only within the crate;
old prepared and actual-capacity paths reuse it. It returns arithmetic metadata,
not a validated map or allocation permission. It neither enumerates counts nor
adds an owner/inline charge. Pin multiplication/addition overflow on native/i686.

Separate the shared text path into source/pair/payload validation and a private
ValidatedText holding owned pair/replacement buffers, scalar receipt/plan/state,
actual retained bytes and bound core payload/receiving source. No Format1Data,
input slice, piece list or temporary-owner borrow may escape validation. The
final commit rechecks the bound receiver, commits actual retained capacity with
old-slot retirement, then performs only infallible moves. Both existing concrete
modes use this path; the supplied layout, no-text path and join rules stay fixed.

ValidatedText checks an extra simultaneous temporary peak through the existing
read-only BudgetReservation::check_actual. The test-only driver constructs and
drops temporary input Vecs under the SAME reservation before committing ready
output; it is not a production E3b preparation API. Actual spare temporary
capacity must refuse even when the final retained debit fits. A failed peak or
foreign receiver leaves prior candidate/ledger exact, with explicit retry.
Bound core evidence still borrows only the actual packet until commit.

Keep post-build validate_pair, complete source geometry and exact piece counts.
No unsafe-policy change, dependency, public test hook, registry activation or
requirement marker. The first-public B1c/E3 committed integration allocation
counter remains HARD; private tripwires are not that counter. E3b source-input
construction, real projections/record producer and the pending host-provenance
answer remain separate gates.

## Validation

Tests/design first at `738d7229`; draft #236 opened before implementation
follow-ups. MSRV 1.85 workspace/all features: **706 passed**, including **163
library tests** and **14 doctests**. Stable Clippy across all targets/features,
rustdoc with warnings denied, formatting, trace freshness, diff whitespace and
380 relative Markdown links (eight anchors) pass. No local i686 or allocation
measurement claim; count/overflow seams run as ordinary library tests in CI.

Thirteen compiled mutants were killed by separate full-library invocations,
without positional name filters: omitted temporary bytes, checking retained
rather than full peak, committing planned capacity, missing retirement, missing
final receiver check, missing post-build pair/source checks, using supplied
receipt size for core output, wrong pair ordinal, wrong piece-slot charge,
assuming one fragment, saturating count addition, and retiring old slots before
the temporary peak. All mutated source was restored. Integration suites ran in
the full workspace separately; they were not claimed as part of mutant runs.

The temporary-peak test now starts with a retained text pair and original core
payload. One extra slot in each temporary Vec exceeds the planned peak; even
though final retained bytes fit, refusal preserves all previous pointers,
capacities, bytes, maps, receipts, payloads, state and charge. Relief/retry
succeeds without temporary residue. The temporary driver is test-only; E3b's
production count/build path and complete refusal matrix remain future work.
No host policy, real projection/record producer, allocator acceptance, public
export, dependency/lock/workflow change, unsafe-policy change or registry
artifact/activation is added.


## Independent review and production input follow-up

#236 independently APPROVED at `e467d013461da16ee9171505ee6e1782e08f2202`,
merged `8228af27`. Exact-head CI 46581393831 passed 12/12 and CodeQL
46581387937 passed 3/3. The reviewer confirmed the input-independent validated
output, read-only peak, one retained commit and unchanged production semantics.
[E3b](2026-12-01-atomic-core-input-implementation.md) adds the requested
in-validation geometry refusal on the internally built-input path, where the
old transact precheck is absent. Public allocator and host-policy gates remain.
