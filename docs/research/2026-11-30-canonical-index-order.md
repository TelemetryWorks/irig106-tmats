# Canonical numeric index comparison — counter prerequisite

Authority: owner-signed INT-038 canonical decimal-string identity, 106-24R1
Ch9 §9.5.1 a pp.9-5–6 (indexed entries), the independently approved/owner-accepted
[index/counter development analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 3a1b590), and L3-VAL-003's explicit digit-length/lexical comparison rule.
This slice supplies only comparison, not member sets, compact gaps or a verdict.

IndexToken::cmp_numeric compares ONE token's canonical decimal identity. Compare
the actual canonical digit counts first, then digit bytes lexicographically when
lengths agree. INT-038 already proves nonempty ASCII digits and removes leading
zeros while retaining one zero; therefore this order is the nonnegative numeric
order at every source-supported length. No u32/u64/usize value conversion, wrap,
clip, saturation, big integer or allocation proportional to the represented value.
Only actual supplied bytes are traversed, with a bounded number of linear passes.

Implementation API choice: an explicit comparison method, not Ord/PartialOrd
traits or a document sorter. This does not choose a source/attribute ordering,
flatten full keys/tuples or imply that an observed zero/huge index is legal.
Eq/Hash stay unchanged and compare equal exactly when numeric comparison does.
The raw span/bytes, original digit offsets and noncanonical findings stay intact.
Never use this projected index kernel for INT-055 numeric FIELD VALUES.

No source/capture copy, heap allocation, ledger mutation or retained sorting
index. Caller-retained controls/sorted indexes/backing still need aggregate
accounting. Work follows input byte length, not numeric magnitude. No throughput
or whole-reader resource bound is claimed. All registry/owner-review artifacts
remain unchanged/inactive. L3-VAL-003 stays unmarked because compact missing
intervals, member-rule binding and coverage evaluation remain unimplemented.

Tests specified before code: independent literal rank classes including zero,
9/10 and 99/100 length boundaries, both machine-width boundaries, 2^64/+1 versus
0/1 and 40/41-digit identities; all-pairs antisymmetry/Equality compatibility;
0..255 against independent bounded std integer oracles; projected internal
controls/nonzero offsets, raw pointers and spelling notices; large supplied
10,000-digit token comparison under an admitted ledger without magnitude-sized
work/storage. No new standard vocabulary or owner interpretation is introduced.

Four executable tests provide 576 literal rank comparisons and 65,536 bounded
integer-oracle pairs, plus source-position/retention and large-magnitude cases.
Ten meaningful compiled mutants are killed: lexical-only, length-only, reversed
order/lexical tie-break, raw spelling/length use, optional/saturated/zero-fallback
u64 conversion and first-digit-only comparison. The production method and all
mutated alternatives compile; no failure is an allocator or undefined-width probe.

Final local checks: all 417 workspace tests pass; formatting, Clippy/rustdoc
with warnings denied, trace and diff checks pass. L3 marker coverage remains
28/487; no comparison-only result claims L3-VAL-003 completion. Dependency
manifests, required CI/CodeQL job names and owner-review artifacts are unchanged.
