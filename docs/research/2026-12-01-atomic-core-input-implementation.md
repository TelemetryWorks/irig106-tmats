# E3b private atomic core-input preparation

Implement [the approved lifecycle](2026-12-01-atomic-core-input-preparation-contract.md)
after #236 APPROVE `e467d013`, merged `8228af27`. Tests/design first. Private
source-to-input preparation only; supplied observation/format/version/scope
remains unqualified. No host policy, public API or real record producer.

Count original DATA slices and nonempty prefix-stripped text spans without
allocation, validate raw prefix/ranges and supplied observation, then reserve
one full temporary/retained peak. Construct the temporary reference/piece Vecs
beneath that token; build/validate through E3a, check actual simultaneous peak
while both temporary buffers live, drop inputs, then commit retained bytes once.
No standalone span-list debit, nested reservation, coalescing or second text copy.
Use actual core ranges/unaltered subslices with unknown block labels as None.

Non-text routing precedes counting/preparation. Existing unchanged events and
prepaid witnesses return all events at zero growth; no resource refusal becomes
a fabricated stop, cut, source-less packet or EOF. No returned-event archive,
summary/discard policy or claim of complete host provenance is introduced.

In-validation geometry must be load-bearing on this new path: a private input
builder may yield two contiguous pieces with the same count/total but a shifted
split, which only the final original-span association must reject. Real-reader
oracles compare against the approved externally prepared path; full snapshots
pin refusal/retry and retained inventory excludes every temporary capacity.
The first-public B1c/E3 tests/-crate allocator counter stays HARD and pending.
No unsafe-policy change, hidden public hook, dependency or registry activation.
