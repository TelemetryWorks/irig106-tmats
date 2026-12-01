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
