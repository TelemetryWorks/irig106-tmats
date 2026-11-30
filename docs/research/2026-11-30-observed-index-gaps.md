# Compact interior gaps in a supplied index inventory

Authority: INT-038 canonical identity, approved #186 numeric ordering, #187
validated witness groups, #188 lazy endpoint digits, and L3-VAL-003's explicit
inclusive compact bounds. Indexed-entry context: 106-24R1 Ch9 §9.5.1 a pp.9-5–6;
[approved index/counter analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 3a1b590). No new rule, vocabulary or interpretation is selected.

Add interior_gaps() to SortedIndexWitnesses. Walk adjacent distinct canonical
groups; if left's successor equals right, no gap exists. Otherwise strict
numeric order proves exactly one nonempty interval [left+1, right-1]. Emit one
ObservedIndexGap borrowing both complete witness groups and the endpoint tokens.
Lower/upper digits use the reviewed #188 views. The right identity is strictly
greater than a nonnegative left, so its predecessor always exists. Private
construction preserves this invariant; no panic or integer conversion is needed.
Each original witness/spelling/repeated reference remains available in its group.

This reports only mathematical holes BETWEEN supplied observations. No lower
or upper domain N is supplied: empty/singleton and contiguous input report no
interior gaps, without proving that a required leading/trailing interval exists
or is complete. Zero and excessive identities remain observations. This is not
semantic absence, a missing-field finding, a member/domain validation result or
a counter pass. Host rule/record/parent binding and complete damage/coverage
qualification remain required. INT-055 field-value parsing is untouched.
L3-VAL-003 remains unmarked until the full rule-bound contract is implemented.

The fresh fused iterator walks borrowed groups, with fixed inline cursor/control
state and fixed-size borrowed interval views. No Vec, allocation, source sorting,
ledger mutation, retained digit copy or represented-value expansion. Work follows
supplied witness occurrences/token bytes plus endpoint traversal, never the
number of integers inside a gap. Collecting gap views/digits is separately
charged caller retention under memory A. Metadata-only Debug; no throughput or
whole-reader memory/RSS claim. Owner comparison artifacts remain unchanged and
all registry rows inactive.

Tests before implementation: literal singleton/multi-value gaps, complete alias
witness groups and pointers, empty/singleton/no-edge behavior, zero and carry/
borrow, >u64 and 10,000-digit bounds, all bounded subsets against an independent
integer set-difference/interval oracle, fresh fused cursors and interval lifetime,
source spans/notices/accounting unchanged. No L3 acceptance marker is claimed.

## Local verification

Seven focused tests pass, including the independent integer set-difference and
run-compression oracle over all 128 subsets of 0..6. All 436 workspace tests
pass. Formatting, Clippy/rustdoc with warnings denied, trace drift and diff
checks pass. Coverage stays 28/487; no L3 acceptance is claimed for this partial
contract. No comparison artifact/hash, dependency or CI job-name changes occur.

Fourteen compiled mutation probes are killed: zip the same group twice, skip a
boundary group, emit adjacent identities, drop all gaps, use raw adjacency digits,
use optional machine-width arithmetic for adjacency, keep either endpoint
exclusive, derive the upper bound from the preceding identity, return the wrong
before group, truncate either witness group, print payload in Debug, or stop
after the first gap. The production source was restored afterward. This is
mechanism evidence, not whole-reader intensive completion or a memory/RSS proof.
