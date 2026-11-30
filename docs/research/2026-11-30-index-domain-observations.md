# Positive-domain observations over supplied index witnesses

Authority: INT-038 identity, INT-040's independent cardinality/domain/gap checks,
INT-055's distinct raw numeric-field grammar, and L3-VAL-002's positive 1..N
contract. Indexed-entry context: 106-24R1 Ch9 §9.5.1 a pp.9-5–6; approved
[index/counter development analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 3a1b590). This composes existing mathematical/lexical primitives only.

Current API refinement: [typed upper-tag refusal](2026-11-30-index-domain-upper-refusal.md)
supersedes only this slice's historical two-tag request policy. The API now
returns Result and requires DecimalInteger before cursor construction; the
mathematical, retention and semantic qualification limits below still apply.
The original design/verification record below describes #190 as reviewed.

Add positive_domain_groups(upper: &RawDecimalToken) to SortedIndexWitnesses.
For every distinct group, emit a borrowed IndexDomainGroup retaining every
supplied witness, with IndexDomainRelation Zero / Within / Above. Zero is never
within a positive domain, including when N=0. Every positive canonical identity
is Within iff numerically <= upper, otherwise Above. Compare canonical digit
length then lexical digits, never convert an INDEX to a machine integer. Raw
upper digits have already passed INT-055's 1–10 raw-digit grammar and canonical
zero stripping; indices retain INT-038's arbitrary-length projected identity.
No index projection is used to repair a counter's raw bytes.

The supplied token is only a mathematical upper bound. Neither its representation
tag nor its lexical existence proves a usable counter, reviewed rule/basis,
range, scalar uniqueness, applicability, effective-field/record eligibility,
membership or coverage. This method compares digits only; it does not infer or
change the tag and does not turn a numeric enumeration code into a counter.
The host must separately establish the appropriate usable operand before counter
validation. Missing/Invalid/Ambiguous/unavailable operands must still block that
validation. N=0 is merely the mathematical empty positive domain, not permission
for a counter to be zero. Domains with a disallowed N remain unusable semantically.

Each result is an observation, not a field Invalid finding, complete validation
or pass. {1,3} against 2 has two identities but an Above group; against 3 both
are Within yet #189 reports the hole [2,2]. Zero/excess groups stay visible and
never disappear to make a set look valid. No count inference, leading/trailing
gap collection or rule-bound membership/coverage composition is added.
L3-VAL-001/002/003 stay unmarked; registry rows stay inactive.

Allocation-free, fresh fused traversal; original group references, source spans,
spelling/character notices and ledger stay unchanged. Work follows supplied
witnesses/token bytes, never index magnitude. Results own fixed inline metadata
and borrow only group storage, not the upper token; the cursor borrows both while
classifying. Metadata-only Debug. Retained reference arrays, sources, controls
and collected results still need aggregate memory-A accounting; no RSS/whole-
reader memory bound is claimed. Owner comparison artifacts/hashes stay unchanged.

Tests specified before implementation: literal zero/equal/above and alias groups,
N=0/1 boundaries, {1,3} orthogonality, independent bounded integer oracle, canonical
upper leading zeros, u32 and u64/index-width boundaries, 10,000-digit index,
right/left raw controls, raw-field nonrepair, original pointers/group sizes,
source-relative offsets/notices/ledger, fused fresh cursors and result lifetime
independent of temporary upper storage. No new rule or owner interpretation.

## Local verification

Seven focused fixtures pass, including 5,265 independent bounded index/bound
relations, exact witness retention, zero/equal/above/u32/u64/large-source cases,
raw grammar/tag separation and lifetime/notice/accounting checks. All 443
workspace tests pass; formatting, Clippy/rustdoc with warnings denied, trace
drift and diff checks pass. Coverage remains 28/487 with no new L3 acceptance.

Fourteen compiled mutation probes are killed: classify zero as Within, recognize
zero only by raw spelling, make the upper bound exclusive, compare only lexical
digits or only lengths, use raw upper/index spellings, truncate witnesses, drop
Zero/Above groups, stop after one group, wrap indices through u64, narrow both
operands to u32, or print payload in Debug. The source was restored after the
probes. This is mechanism evidence, not whole-reader intensive completion,
qualified counter validation or a memory/RSS bound. No dependency/CI-job or
owner comparison artifact/hash changes occur.
