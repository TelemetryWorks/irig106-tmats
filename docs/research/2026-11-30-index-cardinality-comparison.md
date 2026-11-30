# Observed distinct cardinality versus a supplied count

Authority: approved INT-038 canonical identity, INT-040 independent cardinality,
domain and gap checks, INT-055 raw-field grammar, #187–192 reviewed inventory/
domain/gap prerequisites, and L3-VAL-001/002/003. Indexed-entry context is
106-24R1 Ch9 §9.5.1 a pp.9-5–6; [approved index/counter analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 3a1b590). No new interpretation, vocabulary or semantic count inference.

compare_distinct_count(upper) first applies the existing DecimalInteger upper-tag
request guard, including for empty input. It then counts every canonical group
once, including Zero/Above observations, and returns IndexCardinalityComparison
with observed_count and Ordering (observed relative to supplied N). Equal is
ONLY cardinality equality; {1,3} versus 2 and {0,2} versus 2 both compare Equal
while their domain/gap observations still prevent any future validation pass.
No greatest-index, source-line or positive-only count is substituted. Repeats,
spelling aliases and repeated pointers contribute one identity, all witnesses
remaining separately available through the original inventory.

The actual observed count is a usize bounded by the supplied reference slice.
Format this scalar into a fixed stack buffer of 3 * size_of::<usize>() bytes,
including one '0' for zero, then compare canonical digit length and bytes with
the raw upper's canonical digits. Proof of buffer capacity: 256 < 1000, so a
b-byte unsigned integer has fewer than 10^(3b) values. No INDEX or upper value
is converted/narrowed to a machine integer. No allocation, bound-sized loop,
represented-index expansion or source rewrite. Formatting loops at most the
fixed architecture-sized buffer length. Private integer-only tests exercise the
production formatter/comparison at usize::MAX cheaply on native and the existing
i686 library-test job, rather than fabricating a huge reference array.

The fixed-size Copy result retains only the observed scalar count and Ordering,
not any source, token, upper, witnesses or semantic validation authority. The
caller must retain full report basis/witnesses/warnings separately and charge
retained controls/backing/results under memory A. No ledger mutation and only
metadata Debug; no whole-reader memory/RSS or throughput claim.

The supplied raw token/tag is still NOT a usable counter, valid range, reviewed
rule/parent/record/applicability or complete membership/coverage. Missing,
Invalid, Ambiguous or unavailable counter operands and compatible unassigned
membership evidence still block later validation. N=0 here is mathematical only.
No pass, field verdict, default N or semantic absence is produced. L3-VAL-001/002/
003 remain unmarked. Registry rows and owner comparison hashes remain unchanged.

Tests specified before code: literal alias/repeat classes, empty/zero/less/equal/
greater comparisons, correct cardinality with bad domain/gaps, count differing
while all positive positions filled, all bounded counts/bounds against integer
oracles, N above usize on i686, maximum raw N, above-u64/10,000-digit identities
counted once, source-relative notices/pointers/ledger unchanged, result lifetime
independent of inputs, typed enum-tag refusal, and integer-only formatter/width
oracles including usize::MAX. Guard comparison is factored privately for reuse;
existing #191 refusals remain data-independent and otherwise unchanged.
